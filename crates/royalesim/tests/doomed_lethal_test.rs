//! WHAT THE SHOTS IN FLIGHT AT A UNIT MAY KILL (targeting.DOOMED_LETHAL_TEST = client16635_shield_and_reduction; combat.rs
//! `doomed_by_shots_in_flight`, `lethal_in_flight`), on the 16.635 table, level 11.
//!
//! THE LAW, read on Guards of recorded battles of clients 16.635 and 17.456 and in the reference engine: an attacker with a
//! projectile lets a target go, or passes it over, when the damage on its way will kill it. Nothing on its way is lethal while a
//! shield is up, however little of it is left; the damage is put through the target's damage reduction first; and a buff that
//! holds its unit at 1 hitpoint spares it.
//!
//! WHAT IS PINNED, a blue Musketeer's shot in flight at a red unit and a second Musketeer put down beside her:
//!   1. a Guard with 100 hitpoints and a shield of 1: the second takes him; under hitpoints_and_shield she passes him over; with his
//!      shield down she passes him over under both;
//!   2. an Evo Knight with his guard up whom the shot would leave standing: she takes him, and passes him over under the old arm;
//!   3. what ships, and the older table on the arm before.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="doomed_adds_shield"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! doomed_lethal_test`): the new arm still adds the shield to the hitpoints: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DoomedLethalTest};
use royalesim::Team;

const NEW: DoomedLethalTest = DoomedLethalTest::Client16635ShieldAndReduction;
const OLD: DoomedLethalTest = DoomedLethalTest::HitpointsAndShield;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Under `arm`: does a Musketeer put down while another's shot flies at red `unit`, at `hp` and `shield`, take it as her target
/// before the shot lands?
fn second_takes_it(arm: DoomedLethalTest, unit: &str, hp: i32, shield: i32) -> bool {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.doomed_lethal_test = arm;
    cfg.decks = [vec!["Musketeer".into()], vec!["Knight".into(), "SkeletonWarriors".into()]];
    cfg.forms = [Vec::new(), vec![1, 0]];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    s.tick();
    let (m, at) = (n(9000, 9000), n(9000, 14500));
    let first = s.scenario_spawn_now(Team::Blue, "Musketeer", m, None).expect("a Musketeer");
    let foe = s.scenario_spawn_now(Team::Red, unit, at, None).expect("the red unit");
    let put = |s: &mut BattleState| {
        assert!(s.debug_set_pos(first, m) && s.debug_set_pos(foe, at) && s.debug_set_hp(foe, hp) && s.debug_set_shield(foe, shield));
    };
    for _ in 0..60 {
        put(&mut s);
        s.tick();
        if s.projectiles().iter().any(|p| p.firer == Some(first)) {
            let second = s.scenario_spawn_now(Team::Blue, "Musketeer", n(10500, 9000), None).expect("the second Musketeer");
            for _ in 0..2 {
                put(&mut s);
                s.tick();
                assert!(s.projectiles().iter().any(|p| p.firer == Some(first)), "the scene drifted: the shot has landed");
                if s.entity(second).expect("the second Musketeer").target == Some(foe) {
                    return true;
                }
            }
            return false;
        }
    }
    panic!("the scene drifted: the first Musketeer never shot");
}

/// Plant: doomed_adds_shield.
#[test]
fn a_shield_still_up_is_never_shot_through() {
    assert!(second_takes_it(NEW, "SkeletonWarriors", 100, 1), "client16635_shield_and_reduction: the Guard's shield is up");
    assert!(!second_takes_it(OLD, "SkeletonWarriors", 100, 1), "hitpoints_and_shield: the shot covers 101");
    assert!(!second_takes_it(NEW, "SkeletonWarriors", 100, 0), "his shield down, the shot is lethal");
}

/// Plant: doomed_adds_shield. Her shot deals 218; an Evo Knight's guard takes 60 in 100 off it.
#[test]
fn the_damage_goes_through_the_targets_reduction() {
    assert!(second_takes_it(NEW, "Knight_EV1", 150, 0), "client16635_shield_and_reduction: 87 of 150");
    assert!(!second_takes_it(OLD, "Knight_EV1", 150, 0), "hitpoints_and_shield: 218 of 150");
    assert!(!second_takes_it(NEW, "Knight_EV1", 50, 0), "87 of 50 is lethal");
}

#[test]
fn the_ledger_ships_client16635_shield_and_reduction_and_the_older_table_plays_the_arm_before() {
    assert_eq!(Calib::shipped().doomed_lethal_test, NEW);
    assert!(Calib::shipped().doom_is_lethal() == Calib::shipped().card_table.follows_client_16635());
    assert!(!BattleState::new(0, config()).config().calib.doom_is_lethal());
}
