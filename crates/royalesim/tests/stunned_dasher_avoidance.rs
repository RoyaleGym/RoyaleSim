//! collision.STUNNED_DASHER_AVOIDANCE = client172612006_scans_from_second_held_tick: a Bandit a stun holds in her attack runs the
//! avoidance scan from the hold's second tick, as a held walker does (state.rs `phase_path16402_for`, `dasher_scans`).
//!
//! MEASURED on client 17.456: both stunned Bandits with a body in the look circle turned, and none of 59 other
//! stunned attackers; she had the body beside her on the hold's first tick in one, and turned on the second.
//!
//! THE SCENE: a blue Bandit held beside a red Giant she attacks, a blue Knight held near her, a red Zap on her. The same with a
//! blue Knight in her place.
//!
//! WHAT IS PINNED:
//!   1. masked: no offset starts while she is held; the new arm: none on the hold's first tick, +-190 on its second;
//!   2. a Knight stunned in his attack keeps 0 under the new arm;
//!   3. the arms read by their ledger names; the shipped value is masked.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="stunned_dasher_masked"' CARGO_TARGET_DIR=target/plant cargo test --test
//! stunned_dasher_avoidance`): the new arm still masks her: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, StunnedDasherAvoidance};
use royalesim::Team;

const NEW: StunnedDasherAvoidance = StunnedDasherAvoidance::Client172612006ScansFromSecondHeldTick;
const OLD: StunnedDasherAvoidance = StunnedDasherAvoidance::Masked;
const ME_AT: (i32, i32) = (9000, 12000);

fn at(dx: i32, dy: i32) -> Vec2 {
    Vec2::new((ME_AT.0 + dx) * K, (ME_AT.1 + dy) * K)
}

/// `card`'s offsets on the ticks the Zap cast on tick `cast` holds her, from the tick it lands: that tick's move pass ran
/// before the stun, so the hold's first is the next.
fn held_offsets(arm: StunnedDasherAvoidance, card: &str, beside: (i32, i32), cast: usize) -> Vec<i32> {
    let mut calib = calib_17456();
    calib.stunned_dasher_avoidance = arm;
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
fn a_bandit_stunned_in_her_attack_turns_from_the_holds_second_tick() {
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
            assert_eq!((new[0], new[1], new[2].abs()), (0, 0, 190), "{beside:?} + {cast}: {new:?}");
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
    assert_eq!(StunnedDasherAvoidance::from_calibration_name("client172612006_scans_from_second_held_tick"), Some(NEW));
    assert_eq!(StunnedDasherAvoidance::from_calibration_name("masked"), Some(OLD));
    assert_eq!(Calib::shipped().stunned_dasher_avoidance, OLD);
}
