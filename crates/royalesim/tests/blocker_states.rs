//! movement.BLOCKER_STATES = client16635_held_and_fired_too: which neighbours block a walker whichever way they face (state.rs
//! `phase_path16402_for`, the bodies' `heading_counts`).
//!
//! THE SCENE: a red Mighty Miner, his swing under way at a blue Giant below him, stunned by a Zap (which restarts his swing, so his
//! phase reads idle), and a red Knight put down behind him on his way to the same Giant, both facing down the arena. Pinned: the
//! Knight turns round him; under engine_phase he walks into his back unturned.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test blocker_states`): `frozen_attacker_faces`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, BlockerStates, Calib, CardTable};
use royalesim::Team;

const NEW: BlockerStates = BlockerStates::Client16635HeldAndFiredToo;
const OLD: BlockerStates = BlockerStates::EnginePhase;

/// The Knight's offsets on his first three ticks behind the stunned Mighty Miner.
fn behind(arm: BlockerStates) -> Vec<i32> {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = config_16635();
    cfg.calib.blocker_states = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let (at, giant_at) = (n(9000, 13000), n(9000, 11300));
    let miner = s.scenario_spawn_now(Team::Red, "MightyMiner", at, None).expect("the Mighty Miner");
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", giant_at, None).expect("the Giant");
    let hold = |s: &mut BattleState| assert!(s.debug_set_pos(giant, giant_at) && s.debug_set_hp(giant, 3000) && s.debug_set_hp(miner, 2000));
    for _ in 0..30 {
        hold(&mut s);
        s.tick();
    }
    assert!(s.entity(miner).expect("the Mighty Miner").attack_phase != AttackPhase::Idle, "the scene drifted: he does not attack");
    s.spawn_unit(Team::Blue, "Zap", s.entity(miner).expect("the Mighty Miner").pos, None).expect("the Zap");
    for _ in 0..60 {
        if s.entity(miner).expect("the Mighty Miner").stun_ms > 0 {
            break;
        }
        hold(&mut s);
        s.tick();
    }
    hold(&mut s);
    s.tick();
    let m = s.entity(miner).expect("the Mighty Miner");
    assert!(m.stun_ms > 0 && m.attack_phase == AttackPhase::Idle, "the scene drifted: his stunned swing has not restarted");
    let behind = m.pos.add(n(60, 1150));
    let knight = s.scenario_spawn_now(Team::Red, "Knight", behind, None).expect("the Knight");
    (0..3)
        .map(|_| {
            hold(&mut s);
            s.tick();
            s.entity(knight).expect("the Knight").avoid_offset
        })
        .collect()
}

/// Plant: frozen_attacker_faces.
#[test]
fn a_unit_stunned_in_its_attack_blocks_one_that_heads_its_way() {
    assert!(behind(NEW).iter().any(|&o| o != 0), "{:?}", behind(NEW));
    assert_eq!(behind(OLD), [0; 3], "engine_phase: the scene drifted");
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(BlockerStates::from_calibration_name("client16635_held_and_fired_too"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.blocker_states == NEW && c.blockers_by_state());
    c.card_table = CardTable::Client15535;
    assert!(!c.blockers_by_state());
}
