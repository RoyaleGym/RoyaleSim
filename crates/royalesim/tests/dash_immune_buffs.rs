//! WHAT LANDS ON A UNIT IN ITS DASH (status.DASH_IMMUNE_BUFFS = client16635_every_dasher_unbuffed; state.rs `apply_effects`), on the
//! 16.635 table.
//!
//! THE LAW, read on 22 shots of recorded 16.635 battles that landed on a dashing Bandit, Boss Bandit or Golden Knight, and in the
//! reference engine that replays those battles: a hit whose damage the dash's immunity drops brings no buff and no stun either, and
//! refreshes none, and an area asks the same; the immunity outlasts the dash by the row's DashImmuneToDamageTime.
//!
//! WHAT IS PINNED: an Ice Wizard's shot put in flight so that it lands on each tick of a Bandit's dash and after it. Under the new
//! arm she walks on unslowed whenever it lands on a tick she is immune on, and is slowed by one that lands after; under
//! client16402_guard_charge_unslowed she is slowed by every one. What ships, and the older table on the arm before.
//!
//! An own side's buff is not left out: a Rage cast on her as she dashes rages her through the dash under the new arm, where
//! client16402_area_buffs_unslowed drops it.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="dashing_bandit_slowed"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! dash_immune_buffs`): the shot's buff lands under the new arm too: the first test goes red. PLANT `own_buff_dropped_on_dash`: her
//! own side's Rage is dropped as an enemy's buff: the Rage test goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DashImmuneBuffs};
use royalesim::Team;

const NEW: DashImmuneBuffs = DashImmuneBuffs::Client16635EveryDasherUnbuffed;
const OLD: DashImmuneBuffs = DashImmuneBuffs::Client16402GuardChargeUnslowed;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// An Ice Wizard's shot put `wait` ticks after a Bandit's dash began, on her point: (did it take hitpoints off her, is she slowed
/// when it has landed).
fn shot_at_the_dash(arm: DashImmuneBuffs, wait: usize) -> (bool, bool) {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.dash_immune_buffs = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    s.tick();
    let wizard = s.scenario_spawn_now(Team::Blue, "IceWizard", n(1500, 1500), None).expect("the Ice Wizard");
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", n(9000, 7000), None).expect("a Giant to dash at");
    let bandit = s.scenario_spawn_now(Team::Red, "Assassin", n(9000, 12800), None).expect("the Bandit");
    let mut at = s.entity(bandit).expect("the Bandit").pos;
    let mut dashing = None;
    for _ in 0..120 {
        assert!(s.debug_set_pos(giant, n(9000, 7000)));
        if dashing == Some(wait) {
            let p = s.entity(bandit).expect("the Bandit").pos;
            s.scenario_projectile_in_flight(wizard, Some(bandit), p, p).expect("his shot");
            let (hp, plain) = (s.entity(bandit).expect("the Bandit").hp, s.entity(bandit).expect("the Bandit").effective_speed);
            for _ in 0..12 {
                assert!(s.debug_set_pos(giant, n(9000, 7000)));
                s.tick();
                if !s.projectiles().iter().any(|q| q.target == bandit) {
                    break;
                }
            }
            assert!(!s.projectiles().iter().any(|q| q.target == bandit), "the scene drifted: the shot still flies");
            let e = s.entity(bandit).expect("the Bandit");
            return (e.hp < hp, e.effective_speed < plain);
        }
        s.tick();
        let p = s.entity(bandit).expect("the Bandit").pos;
        dashing = match dashing {
            Some(k) => Some(k + 1),
            None if (at.y - p.y).abs() > 400 * K => Some(0),
            None => None,
        };
        at = p;
    }
    panic!("the scene drifted: the Bandit never dashed");
}

/// Her own side's Rage cast on (9000, 10500), across her dash's path, `cast` ticks after she is put down (its bottle lands 500 ms
/// later): does she carry a buff on the first tick she stands again after her dash?
fn raged_through_the_dash(arm: DashImmuneBuffs, cast: usize) -> bool {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.dash_immune_buffs = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    s.tick();
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", n(9000, 7000), None).expect("a Giant to dash at");
    let bandit = s.scenario_spawn_now(Team::Red, "Assassin", n(9000, 12800), None).expect("the Bandit");
    let mut at = s.entity(bandit).expect("the Bandit").pos;
    let mut dashing = false;
    for k in 0..160 {
        assert!(s.debug_set_pos(giant, n(9000, 7000)));
        if k == cast {
            s.spawn_unit(Team::Red, "Rage", n(9000, 10500), None).expect("her side's Rage");
        }
        s.tick();
        let p = s.entity(bandit).expect("the Bandit").pos;
        let moved = (at.y - p.y).abs() > 400 * K;
        if dashing && !moved {
            return s.entity(bandit).expect("the Bandit").buffs.iter().any(|b| b.id != 0);
        }
        dashing |= moved;
        at = p;
    }
    panic!("the scene drifted: the Bandit never dashed");
}

/// The new arm leaves an own side's buff alone: a Rage whose pulses fall in her dash alone rages her, where
/// client16402_area_buffs_unslowed drops them; one that met her before the dash rages her under both. Plant: own_buff_dropped_on_dash.
#[test]
fn her_own_sides_rage_lands_on_a_dashing_bandit() {
    let runs: Vec<(bool, bool)> = (0..40).map(|c| (raged_through_the_dash(NEW, c), raged_through_the_dash(DashImmuneBuffs::Client16402AreaBuffsUnslowed, c))).collect();
    assert!(runs.iter().all(|(new, old)| *new || !*old), "what rages her under the old arm rages her under the new: {runs:?}");
    assert!(runs.iter().any(|(new, old)| *new && !*old), "client16635_every_dasher_unbuffed: a Rage met only in the dash rages her: {runs:?}");
}

/// Plant: dashing_bandit_slowed.
#[test]
fn a_shot_that_meets_a_dash_slows_nobody() {
    let new: Vec<(bool, bool)> = (0..16).map(|w| shot_at_the_dash(NEW, w)).collect();
    assert!(new.iter().all(|(hurt, slowed)| hurt == slowed), "the slow lands exactly when the damage does: {new:?}");
    let immune = new.iter().take_while(|x| !x.0).count();
    assert!((4..14).contains(&immune), "the scene drifted: immune to {immune} shots: {new:?}");
    let old: Vec<(bool, bool)> = (0..immune).map(|w| shot_at_the_dash(OLD, w)).collect();
    assert!(old.iter().all(|x| *x == (false, true)), "client16402_guard_charge_unslowed slows her without hurting her: {old:?}");
}

#[test]
fn the_ledger_ships_client16635_every_dasher_unbuffed_and_the_older_table_plays_the_arm_before() {
    assert_eq!(Calib::shipped().dash_immune_buffs, NEW);
    assert_eq!(BattleState::new(0, config()).config().calib.dash_immune_buffs, OLD);
}
