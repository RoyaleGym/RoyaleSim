//! A Bandit a stun holds in her attack runs the avoidance scan as a held walker does. Read on client 17.456 first
//! (collision.STUNNED_DASHER_AVOIDANCE = client172612006_scans_from_second_held_tick, state.rs `dasher_scans`), it is now one rule
//! with collision.HELD_UNIT_AVOIDANCE = client16635_walkers_scan (state.rs `held_moves`): a unit whose row has a dash resumes its walk
//! under the hold once its target is gone, and a walker scans. Under that arm the old key does nothing.
//!
//! MEASURED on client 17.456: both stunned Bandits with a body in the look circle turned, and none of 59 other
//! stunned attackers. On client 16.635 (the recorded battles and the reference engine): a dasher resumes from the second held
//! tick of a hit's stun, from the first of another hold.
//!
//! THE SCENE: a blue Bandit held beside a red Giant she attacks, a blue Knight held near her, a red Zap on her. The same with a
//! blue Knight in her place.
//!
//! WHAT IS PINNED:
//!   1. client16635_cube_scanned (with movement.HELD_FIRST_TICK_ROUTE and movement.BLOCKER_STATES at their old arms: the engine
//!      before the held units' rule): no offset starts while she is held; client16635_walkers_scan: none on the Zap's own tick, +-190
//!      while she is held;
//!   2. a Knight stunned in his attack keeps 0 under both;
//!   3. the old key's arms read by their ledger names; its shipped value is masked.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="stunned_dasher_masked"' CARGO_TARGET_DIR=target/plant cargo test --test
//! stunned_dasher_avoidance`): a dasher held in her attack never resumes: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, BlockerStates, Calib, CardTable, HeldFirstTickRoute, HeldUnitAvoidance, StunnedDasherAvoidance};
use royalesim::Team;

const NEW: HeldUnitAvoidance = HeldUnitAvoidance::Client16635WalkersScan;
const OLD: HeldUnitAvoidance = HeldUnitAvoidance::Client16635CubeScanned;
const ME_AT: (i32, i32) = (9000, 12000);

fn at(dx: i32, dy: i32) -> Vec2 {
    Vec2::new((ME_AT.0 + dx) * K, (ME_AT.1 + dy) * K)
}

/// `card`'s offsets on the ticks the Zap cast on tick `cast` holds her, from the tick it lands: that tick's move pass ran
/// before the stun, so the hold's first is the next.
fn held_offsets(arm: HeldUnitAvoidance, card: &str, beside: (i32, i32), cast: usize) -> Vec<i32> {
    let mut calib = calib_17456();
    calib.held_unit_avoidance = arm;
    calib.stunned_dasher_avoidance = StunnedDasherAvoidance::Masked;
    if arm == OLD {
        // the engine before the held units' rule: what the hold caught a unit doing is read by none of its three keys
        calib.held_first_tick_route = HeldFirstTickRoute::PlansOnRelease;
        calib.blocker_states = BlockerStates::EnginePhase;
    }
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    let ids = s
        .scenario_spawn_batch(&[(Team::Red, "Giant", at(0, 1400), None), (Team::Blue, card, at(0, 0), None), (Team::Blue, "Knight", at(beside.0, beside.1), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let mut out = Vec::new();
    for t in 0..cast + 60 {
        if t == cast {
            s.spawn_unit(Team::Red, "Zap", at(0, 0), None).expect("the Zap");
        }
        for (id, p) in ids.iter().zip([at(0, 1400), at(0, 0), at(beside.0, beside.1)]) {
            let hp = s.entity(*id).expect("it lives").max_hp;
            assert!(s.debug_set_pos(*id, p) && s.debug_set_hp(*id, hp));
        }
        s.tick();
        let me = s.entity(ids[1]).expect("she lives");
        if t >= cast && me.stun_ms > 0 {
            out.push(me.avoid_offset);
        } else if !out.is_empty() {
            break;
        }
    }
    out
}

const BESIDE: [(i32, i32); 4] = [(500, 700), (-500, 700), (300, 900), (-300, 900)];

/// (1) Plant: stunned_dasher_masked.
#[test]
fn a_bandit_stunned_in_her_attack_turns_as_a_held_walker() {
    let mut seen = 0;
    for beside in BESIDE {
        for cast in [30, 34, 38, 42] {
            let (new, old) = (held_offsets(NEW, "Assassin", beside, cast), held_offsets(OLD, "Assassin", beside, cast));
            assert!(old.len() >= 6, "{beside:?} + {cast}: the Zap held her {} ticks", old.len());
            if old.iter().any(|&o| o != 0) {
                continue; // caught between two swings: a walker
            }
            if new.iter().all(|&o| o == 0) {
                continue;
            }
            seen += 1;
            assert!(new[0] == 0 && new.iter().any(|o| o.abs() == 190), "{beside:?} + {cast}: {new:?}");
        }
    }
    assert!(seen >= 2, "the scene drifted: {seen} turns");
}

/// (2)
#[test]
fn a_knight_stunned_in_his_attack_does_not_turn() {
    for beside in BESIDE {
        for cast in [30, 34, 38, 42] {
            assert_eq!(held_offsets(NEW, "Knight", beside, cast), held_offsets(OLD, "Knight", beside, cast), "{beside:?} + {cast}");
        }
    }
}

/// (3)
#[test]
fn the_arms_read_by_their_ledger_names() {
    let (scans, masked) = (StunnedDasherAvoidance::Client172612006ScansFromSecondHeldTick, StunnedDasherAvoidance::Masked);
    assert_eq!(StunnedDasherAvoidance::from_calibration_name("client172612006_scans_from_second_held_tick"), Some(scans));
    assert_eq!(StunnedDasherAvoidance::from_calibration_name("masked"), Some(masked));
    assert_eq!(Calib::shipped().stunned_dasher_avoidance, masked);
    assert_eq!(Calib::shipped().held_unit_avoidance, NEW);
}
