//! hide.SHOT_AT_HIDING_BUILDING: whether a shot fired at a hiding building (the Tesla) while it was up lands on it once it
//! has gone under (combat.rs `step_projectiles`, `shot_passes_hide`).
//!
//! THE READING (client 15.535.29, 2 of 2): Oracle's sp-tesla-hide-10/-12/-60, a Bomber's bomb fired at the Tesla on
//! t166, the Tesla under on t177 after killing the Bomber, the bomb's 225 on it on t179; ub-gh7-tesla-7382, a Spear
//! Goblin's spear landing on the Tesla's under-going tick. The engine dropped both (hide.HIDDEN_IMMUNE_TO_DAMAGE).
//!
//! The scene: a blue Tesla, a red Bomber walking in; on the tick its first bomb at the Tesla is in flight the Bomber is
//! put at 0 hitpoints, so the Tesla's target is gone and it goes under while the bomb flies.
//!
//! The bomb lands inside the shipped hide.HIDING_DAMAGE_WINDOW = client16402_hide_time (every hit lands for HideTimeMs after
//! the hide), so that scene pins the landing and not the key. The key acts on a shot landing past that window, on a
//! building shut to every other hit (entity.rs `hide_shut`): the second scene puts a red Musketeer's shot down in flight
//! 3,000 short of a blue Tesla that went under long before (as a shot fired while it was up and flying since), and
//! weighs the Tesla's loss on the landing tick against the same scene under dropped.
//!
//! PLANT (regression): hiding_shot_dropped (combat.rs `shot_passes_hide`: the shot dropped on the hidden building, as the
//! old arm drops it) -> `a_shot_landing_past_the_hide_window_lands_under_client15535_lands` red.
//!   RUSTFLAGS='--cfg clash_plant="hiding_shot_dropped"' CARGO_TARGET_DIR=target/plant cargo test --test
//!   shot_at_hiding_building
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::HideState;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, HidingDamageWindow, ShotAtHidingBuilding};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// (the Tesla's hp loss on the tick the bomb landed, whether it was under then).
fn scene(arm: ShotAtHidingBuilding) -> (i32, bool) {
    let mut cfg = config();
    cfg.calib.shot_at_hiding_building = arm;
    // The shipped hide.HIDING_DAMAGE_WINDOW = client16402_hide_time takes every hit for HideTimeMs after the hide
    // (tests/hide.rs), and this bomb lands inside it.
    assert_eq!(cfg.calib.hide_hiding_damage_window, HidingDamageWindow::Client16402HideTime);
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Tesla", n(14000, 14000), None).expect("the Tesla");
    for _ in 0..30 {
        s.tick();
    }
    let tesla: EntityId = find_live(&s, Team::Blue, "Tesla").first().expect("the Tesla").id;
    let bomber = s.scenario_spawn_now(Team::Red, "Bomber", n(14500, 19500), None).expect("the Bomber");
    let mut fired = false;
    for _ in 0..200 {
        s.tick();
        if s.projectiles().iter().any(|p| p.team == Team::Red && p.target == tesla) {
            fired = true;
            break;
        }
    }
    assert!(fired, "the scene drifted: the Bomber never fired at the Tesla");
    assert!(s.debug_set_hp(bomber, 0));
    for _ in 0..60 {
        let before = s.entity(tesla).expect("the Tesla").hp;
        let flying = s.projectiles().iter().any(|p| p.target == tesla);
        s.tick();
        if flying && !s.projectiles().iter().any(|p| p.target == tesla) {
            let t = s.entity(tesla).expect("the Tesla");
            return (before - t.hp, t.hide_state == HideState::Hidden);
        }
    }
    panic!("the scene drifted: the bomb never landed");
}

/// Inside the hide window (see the module doc): no plant turns it red.
#[test]
fn a_bomb_in_flight_lands_on_the_tesla_gone_under() {
    let (loss, under) = scene(ShotAtHidingBuilding::Client15535Lands);
    assert!(under, "the scene drifted: the Tesla was not under when the bomb landed");
    assert!(loss > 100, "client15535_lands: the Tesla lost {loss} on the bomb's tick");
}

#[test]
fn the_shipped_arm_drops_it() {
    assert_eq!(Calib::shipped().shot_at_hiding_building, ShotAtHidingBuilding::Client15535Lands);
}

/// A blue Tesla played 80 ticks before with nothing to shoot (under since its deploy ended, its going-under window spent,
/// so shut to every other hit), and a red Musketeer's shot at it put down in flight 3,000 short of it, the Musketeer far
/// out of its sight: (the Tesla's hp loss on the tick the shot landed, the shot's damage).
fn shut_scene(arm: ShotAtHidingBuilding) -> (i32, i32) {
    let mut cfg = config();
    cfg.calib.shot_at_hiding_building = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Tesla", n(14000, 14000), None).expect("the Tesla");
    for _ in 0..80 {
        s.tick();
    }
    let tesla: EntityId = find_live(&s, Team::Blue, "Tesla").first().expect("the Tesla").id;
    let t = s.entity(tesla).expect("the Tesla");
    assert!(t.hide_state == HideState::Hidden, "the scene drifted: the Tesla is not under");
    let at = t.pos;
    let musketeer = s.scenario_spawn_now(Team::Red, "Musketeer", n(9000, 24000), None).expect("a red Musketeer");
    s.scenario_projectile_in_flight(musketeer, Some(tesla), Vec2::new(at.x, at.y + 3000 * K), at).expect("her shot at the Tesla");
    let damage = s.projectiles().iter().find(|p| p.target == tesla).expect("her shot flies at the Tesla").damage;
    for _ in 0..20 {
        let before = s.entity(tesla).expect("the Tesla").hp;
        s.tick();
        if !s.projectiles().iter().any(|p| p.target == tesla) {
            return (before - s.entity(tesla).expect("the Tesla").hp, damage);
        }
    }
    panic!("the scene drifted: the shot never landed");
}

/// Past the hide window the Tesla is shut to every hit but this one: client15535_lands takes the shot's whole damage off it
/// on the landing tick, over what the same tick takes under dropped (its own decay, nothing of the shot's). Plant:
/// hiding_shot_dropped.
#[test]
fn a_shot_landing_past_the_hide_window_lands_under_client15535_lands() {
    let (lands, damage) = shut_scene(ShotAtHidingBuilding::Client15535Lands);
    let (dropped, _) = shut_scene(ShotAtHidingBuilding::Dropped);
    assert!(damage > 0, "the scene drifted: the shot carries no damage");
    assert_eq!(lands - dropped, damage, "client15535_lands: the Tesla lost {lands} on the landing tick, {dropped} under dropped; the shot's {damage}");
}
