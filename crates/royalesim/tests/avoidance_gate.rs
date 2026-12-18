//! movement.AVOIDANCE_GATE = client16635_by_state: a unit that stands before its dash turns round nobody (state.rs
//! `phase_path16402_for`, `windup_masked`).
//!
//! THE SCENE: a Bandit standing before her dash at a Giant; a Cannon of her own side is put down in her look circle. Pinned: her
//! avoidance offset stays 0 to the dash's start; under standing_scans the Cannon starts it.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test avoidance_gate`): `windup_steers`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{AvoidanceGate, BattleState, Calib, CardTable};
use royalesim::Team;

const NEW: AvoidanceGate = AvoidanceGate::Client16635ByState;
const OLD: AvoidanceGate = AvoidanceGate::StandingScans;

/// Her offset on each of the eight ticks after the Cannon is put down, all of them before her dash.
fn standing(arm: AvoidanceGate) -> Vec<i32> {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = config_16635();
    cfg.calib.avoidance_gate = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let (at, giant_at) = (n(9250, 8250), n(9250, 13250));
    let bandit = s.scenario_spawn_now(Team::Blue, "Assassin", at, None).expect("the Bandit");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", giant_at, None).expect("the Giant");
    for _ in 0..4 {
        s.tick();
        assert!(s.debug_set_pos(giant, giant_at) && s.debug_set_hp(giant, 3000));
    }
    let stands = s.entity(bandit).expect("the Bandit").pos;
    s.scenario_spawn_now(Team::Blue, "Cannon", stands.add(n(300, 1000)), None).expect("the Cannon");
    (0..8)
        .map(|_| {
            assert!(s.debug_set_pos(giant, giant_at) && s.debug_set_hp(giant, 3000));
            s.tick();
            let e = s.entity(bandit).expect("the Bandit");
            assert!(e.pos.dist(stands) < 200 * K, "the scene drifted: she does not stand");
            e.avoid_offset
        })
        .collect()
}

/// Plant: windup_steers.
#[test]
fn a_bandit_turns_round_nobody_while_she_winds_up_her_dash() {
    assert_eq!(standing(NEW), [0; 8]);
    assert!(standing(OLD).iter().any(|&o| o != 0), "standing_scans: the scene drifted");
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(AvoidanceGate::from_calibration_name("client16635_by_state"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.avoidance_gate == NEW && c.windup_scans_nobody());
    c.card_table = CardTable::Client15535;
    assert!(!c.windup_scans_nobody());
}
