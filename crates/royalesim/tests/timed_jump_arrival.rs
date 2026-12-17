//! combat.TIMED_JUMP_ARRIVAL = client172612006_steps_on: a timed jump (a dash with DashConstantTime: the Mega Knight's) that
//! reaches its goal a native short steps the native left on the next tick (state.rs `phase_path16402_for`'s dash block).
//!
//! MEASURED on client 17.456 (parity r131): 9 of 9 recorded jumps that arrived short before their blow's tick.
//!
//! THE SCENE, on the 17.456 table: a Blue Mega Knight stands for his jump at a Red Giant, who is moved nearer inside the stand, so
//! the jump arrives well before its blow.
//!
//! WHAT IS PINNED:
//!   1. steps_on: he rests on a half-tile centre in every jump; rests_short: a native off it in some;
//!   2. the arms read by their ledger names; the shipped value is rests_short.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="timed_jump_rests_short"' CARGO_TARGET_DIR=target/plant cargo test --test
//! timed_jump_arrival`): the new arm still rests short: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, TimedJumpArrival};
use royalesim::Team;

const NEW: TimedJumpArrival = TimedJumpArrival::Client172612006StepsOn;
const OLD: TimedJumpArrival = TimedJumpArrival::RestsShort;

fn at(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Where he rests on the tick before his blow, native, the Giant moved `dx` sideways and 1400 nearer in the stand.
fn rest(arm: TimedJumpArrival, dx: i32) -> (i32, i32) {
    let mut calib = calib_17456();
    calib.timed_jump_arrival = arm;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    let ids = s
        .scenario_spawn_batch(&[(Team::Red, "Giant", at(9500, 14500), None), (Team::Blue, "MegaKnight", at(9500, 7500), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (giant, me) = (ids[0], ids[1]);
    let (gmax, mmax) = (s.entity(giant).expect("the Giant").max_hp, s.entity(me).expect("the Mega Knight").max_hp);
    let (mut stood, mut flown) = (0, 0);
    for _ in 0..110 {
        let by = if stood >= 5 { at(9500 + dx, 13100) } else { at(9500, 14500) };
        assert!(s.debug_set_pos(giant, by) && s.debug_set_hp(giant, gmax) && s.debug_set_hp(me, mmax));
        s.tick();
        match s.entity_extras(me).expect("the Mega Knight")[2] {
            1 => stood += 1,
            2 => flown += 1,
            _ => {}
        }
        // the 17th move is the blow's
        if flown == 16 {
            let p = s.entity(me).expect("the Mega Knight").pos;
            return (p.x / K, p.y / K);
        }
    }
    panic!("the scene drifted: no jump");
}

/// (1) Plant: timed_jump_rests_short.
#[test]
fn a_jump_with_a_tick_to_spare_ends_on_its_goals_centre() {
    let centred = |p: (i32, i32)| p.0.rem_euclid(500) == 250 && p.1.rem_euclid(500) == 250;
    let mut short = 0;
    for dx in (-1500..=1500).step_by(300) {
        let (new, old) = (rest(NEW, dx), rest(OLD, dx));
        assert!(centred(new), "dx {dx}: rests on {new:?}");
        assert!((new.0 - old.0).abs() <= 1 && (new.1 - old.1).abs() <= 1, "dx {dx}: {new:?} against {old:?}");
        short += i32::from(!centred(old));
    }
    assert!(short >= 3, "the scene drifted: {short} jumps rest short under the old arm");
}

/// (2)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(TimedJumpArrival::from_calibration_name("client172612006_steps_on"), Some(NEW));
    assert_eq!(TimedJumpArrival::from_calibration_name("rests_short"), Some(OLD));
    assert_eq!(Calib::shipped().timed_jump_arrival, OLD);
}
