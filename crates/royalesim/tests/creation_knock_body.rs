//! knockback.CREATION_KNOCK_BODY = client172612006_knocked_point: a unit a boulder kills on the tick it comes out still takes its
//! ladder's first step as a body, and pushes the units updated after it (state.rs `phase_path16402_for`, `knocked_bodies`).
//!
//! THE LAW, measured on client 17.456 (parity r124): the Skeletons created after one a Hero Bowler's boulder killed on its
//! creation tick were pushed 150 straight away from the point 199 behind it along the shot, 3 of 3, two of them
//! clear of it where it stood.
//!
//! THE SCENE: a blue Bowler, a red Knight of 1 hitpoint ahead of him and a second red Knight, created after it, 1,002 behind and
//! beside it, all held until the boulder kills the first.
//!
//! WHAT IS PINNED:
//!   1. the second Knight's move of that tick differs between the arms by a push of 100 to 150 away from the knocked point;
//!   2. the arms read by their ledger names; the shipped value is start_point.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="creation_knock_body_unmoved"' CARGO_TARGET_DIR=target/plant cargo test --test
//! creation_knock_body`): the new arm's body stays where it stood: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, CreationKnockBody};
use royalesim::Team;

const NEW: CreationKnockBody = CreationKnockBody::Client172612006KnockedPoint;
const OLD: CreationKnockBody = CreationKnockBody::StartPoint;
const B_AT: (i32, i32) = (9000, 12000);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The second Knight's move on the tick the first dies, native, with the first `d` ahead of the Bowler; None when the boulder
/// was out before that tick, or struck the second Knight too.
fn neighbour_move(arm: CreationKnockBody, d: i32) -> Option<(i32, i32)> {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib_17456());
    cfg.calib.creation_knock_body = arm;
    let mut s = BattleState::new(0, cfg);
    let (v_at, n_at) = (at((B_AT.0, B_AT.1 + d)), at((B_AT.0 + 502, B_AT.1 + d + 867)));
    let bowler = s.scenario_spawn_now(Team::Blue, "Bowler", at(B_AT), None).expect("the Bowler");
    let first = s.scenario_spawn_now(Team::Red, "Knight", v_at, None).expect("the first Knight");
    let second = s.scenario_spawn_now(Team::Red, "Knight", n_at, None).expect("the second Knight");
    for _ in 0..200 {
        let (hb, hn) = (s.entity(bowler)?.max_hp, s.entity(second)?.max_hp);
        assert!(s.debug_set_pos(bowler, at(B_AT)) && s.debug_set_hp(bowler, hb));
        assert!(s.debug_set_pos(first, v_at) && s.debug_set_hp(first, 1));
        assert!(s.debug_set_pos(second, n_at) && s.debug_set_hp(second, hn));
        let shots = s.projectiles().len();
        s.tick();
        if s.entity(first).is_none() {
            let n = s.entity(second)?;
            let m = n.pos.sub(n_at);
            return (shots == 0 && n.hp == hn).then_some((m.x / K, m.y / K));
        }
    }
    None
}

/// (1) Plant: creation_knock_body_unmoved.
#[test]
fn a_unit_a_boulder_kills_as_it_comes_out_pushes_the_units_after_it_from_its_knocked_point() {
    let mut seen = 0;
    for d in (1100..=2000).step_by(100) {
        let (Some(new), Some(old)) = (neighbour_move(NEW, d), neighbour_move(OLD, d)) else { continue };
        let push = (i64::from(new.0 - old.0), i64::from(new.1 - old.1));
        if push == (0, 0) {
            continue; // the boulder passed it: an arrow or the next boulder killed it
        }
        seen += 1;
        let len = royalesim::fixed::isqrt(push.0 * push.0 + push.1 * push.1);
        assert!((100..=151).contains(&len), "{d} ahead: a push of {push:?}");
        // away from the point 199 behind the first Knight: (502, 867 - 199)
        let (ax, ay) = (502i64, 668i64);
        let (dot, cross) = (push.0 * ax + push.1 * ay, (push.0 * ay - push.1 * ax).abs());
        assert!(dot > 0 && cross * 50 <= dot, "{d} ahead: a push of {push:?} is not away from the knocked point");
    }
    assert!(seen >= 2, "the scene drifted: {seen} pushes");
}

/// (2)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(CreationKnockBody::from_calibration_name("client172612006_knocked_point"), Some(NEW));
    assert_eq!(CreationKnockBody::from_calibration_name("start_point"), Some(OLD));
    assert_eq!(Calib::shipped().creation_knock_body, OLD);
}
