//! pathfinding.PLAN_ON_NEW_TARGET = client16635_at_the_take: a unit plans its route as it takes a new target, from both points as the
//! tick began, and again in its move if the goal has gone on (state.rs `phase_path16402_for`).
//!
//! WHAT IS PINNED:
//!   1. a Knight on his way to a tower as a Hog Rider and a Giant cross his lane: of many crossings most leave the same track under
//!      both arms;
//!   2. a Knight whose target is taken out of his reach while another stands in it holds the route he planned to that one aside,
//!      saved and hashed, and none under in_the_move.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test plan_on_new_target`): `take_keeps_old_route`
//! (2).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, PlanOnNewTarget};
use royalesim::Team;

const NEW: PlanOnNewTarget = PlanOnNewTarget::Client16635AtTheTake;
const OLD: PlanOnNewTarget = PlanOnNewTarget::InTheMove;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn battle(arm: PlanOnNewTarget) -> BattleState {
    let mut cfg = config_16635();
    cfg.calib.plan_on_new_target = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// A blue Knight's points over 60 ticks, a red Hog Rider running down past him from `x`, `y` and a red Giant walking behind it.
fn track(arm: PlanOnNewTarget, x: i32, y: i32) -> Vec<Vec2> {
    let mut s = battle(arm);
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", n(3500, 9000), None).expect("the Knight");
    for _ in 0..12 {
        s.tick();
    }
    s.scenario_spawn_now(Team::Red, "HogRider", n(x, y), None).expect("the Hog Rider");
    s.scenario_spawn_now(Team::Red, "Giant", n(x + 900, y - 1200), None).expect("the Giant");
    (0..60)
        .map(|_| {
            s.tick();
            s.entity(knight).map_or(Vec2::default(), |e| e.pos)
        })
        .collect()
}

/// (1) Most such tracks are the same under both arms (the recordings tell the arms apart on a few ticks of a few battles; these
/// crossings need not).
#[test]
fn most_walkers_track_alike_under_both_arms() {
    let (mut same, mut parted) = (0, 0);
    for y in (13000..15000).step_by(170) {
        for x in (2000..5200).step_by(310) {
            if track(NEW, x, y) == track(OLD, x, y) {
                same += 1;
            } else {
                parted += 1;
            }
        }
    }
    assert!(parted < same, "{parted} of {} tracks part", same + parted);
}

/// (2) Plant: take_keeps_old_route.
#[test]
fn a_unit_that_changes_its_target_in_its_attack_plans_to_the_new_one() {
    for (arm, routes) in [(NEW, 1), (OLD, 0)] {
        let mut s = battle(arm);
        // the Golem 2440 off: in his reach (1200 and both radii: 2450) and farther than the Giant; the goal cells (their centres within 1200
        // and his 500 of it) end at the column of 7750, 1090 from him, so the route keeps a node past the reached test's 1000
        let at = n(8840, 10250);
        let (first, second) = (n(8840, 11950), n(6400, 10250));
        let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("the Knight");
        let a = s.scenario_spawn_now(Team::Red, "Giant", first, None).expect("a Giant");
        let b = s.scenario_spawn_now(Team::Red, "Golem", second, None).expect("a Golem");
        for _ in 0..40 {
            assert!(s.debug_set_pos(knight, at) && s.debug_set_hp(knight, 1500) && s.debug_set_pos(a, first) && s.debug_set_hp(a, 3000) && s.debug_set_pos(b, second));
            s.tick();
        }
        assert_eq!(s.entity(knight).expect("the Knight").target, Some(a), "the scene drifted");
        assert!(s.debug_set_pos(knight, at) && s.debug_set_pos(b, second) && s.debug_set_pos(a, n(8840, 14500)));
        s.tick();
        assert_eq!(s.entity(knight).expect("the Knight").target, Some(b), "{arm:?}: the scene drifted: he did not turn to the Golem");
        let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
        assert_eq!(v["warps"]["attack_routes"].as_array().map_or(0, |a| a.len()), routes, "{arm:?}");
        if routes > 0 {
            assert!(edit_is_hashed(&s, |v| v["warps"]["attack_routes"] = serde_json::json!([])));
            let mut twin = BattleState::load(&s.save()).expect("the save loads");
            for _ in 0..40 {
                s.tick();
                twin.tick();
                assert_eq!(s.state_hash(), twin.state_hash());
            }
        }
    }
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(PlanOnNewTarget::from_calibration_name("client16635_at_the_take"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.plan_on_new_target == NEW && c.plans_at_the_take());
    c.card_table = CardTable::Client15535;
    assert!(!c.plans_at_the_take());
}
