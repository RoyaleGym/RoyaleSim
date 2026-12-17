//! combat.DASH_OFFSET_DECAY = client16635_decays: an avoidance offset that runs as a dash begins (state.rs `phase_path16402_for`,
//! move16402.rs `dash_half_step_turned`).
//!
//! THE LAW (clients 16.635 and 17.456): the offset shrinks by 10 on every tick of the dash, before its steps, and turns them.
//!
//! THE SCENE: a Bandit dashing straight up at a Giant; on her dash's first moving tick her offset is set to 50. Pinned: the offset
//! on the next ticks and the side she steps to, under both arms.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="dash_holds_offset"' CARGO_TARGET_DIR=target/plant cargo test --test dash_offset_decay`):
//! `dash_holds_offset`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, DashOffsetDecay};
use royalesim::Team;

const NEW: DashOffsetDecay = DashOffsetDecay::Client16635Decays;
const OLD: DashOffsetDecay = DashOffsetDecay::Held;

/// (her offset, her step) on the three ticks after her offset was set to 50, native.
fn dash(arm: DashOffsetDecay) -> Vec<(i32, (i32, i32))> {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = config_16635();
    cfg.calib.dash_offset_decay = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let at = n(9250, 13250);
    let bandit = s.scenario_spawn_now(Team::Blue, "Assassin", n(9250, 7750), None).expect("the Bandit");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", at, None).expect("the Giant");
    let mut step = |s: &mut BattleState| {
        assert!(s.debug_set_pos(giant, at) && s.debug_set_hp(giant, 3000));
        let p = s.entity(bandit).expect("the Bandit").pos;
        s.tick();
        let e = s.entity(bandit).expect("the Bandit");
        (e.avoid_offset, ((e.pos.x - p.x) / K, (e.pos.y - p.y) / K))
    };
    for _ in 0..80 {
        if step(&mut s).1 .1 >= 450 {
            assert!(s.debug_set_avoid_offset(bandit, 50));
            return (0..3).map(|_| step(&mut s)).collect();
        }
    }
    panic!("the scene drifted: she never dashed");
}

/// Plant: dash_holds_offset.
#[test]
fn a_running_offset_runs_down_through_the_dash_and_turns_its_steps() {
    let new = dash(NEW);
    assert_eq!(new.iter().map(|r| r.0).collect::<Vec<_>>(), [40, 30, 20]);
    assert!(new.iter().all(|r| r.1 .0 > 0), "turned to her right: {new:?}");
    let old = dash(OLD);
    assert_eq!(old.iter().map(|r| r.0).collect::<Vec<_>>(), [50, 50, 50], "held");
    assert!(old.iter().all(|r| r.1 .0.abs() <= 1), "held: straight on: {old:?}");
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(DashOffsetDecay::from_calibration_name("client16635_decays"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.dash_offset_decay == NEW && c.dash_offset_decays());
    c.card_table = CardTable::Client15535;
    assert!(!c.dash_offset_decays());
}
