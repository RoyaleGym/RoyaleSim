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
//!   2. a third Knight, walking the way the dead one faced, 1,205 from its knocked point and out of reach of where it stood: it
//!      is turned by nothing (client 16.635: the knock ended the dead one's attack, so its heading counts);
//!   3. the arms read by their ledger names; client172612006_knocked_point ships since RoyaleSim 0.1.73 and acts on the tables of
//!      client 16.635 and newer.
//!
//! PLANTS: `knocked_body_still_attacks`: the knocked body turns every walker: (2) goes red. And (`RUSTFLAGS='--cfg clash_plant="creation_knock_body_unmoved"' CARGO_TARGET_DIR=target/plant cargo test --test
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

/// The avoidance offset of a red Knight walking down at the Bowler on the tick the first Knight, `d` ahead of the Bowler and
/// striking him, dies of the boulder that comes out; None as `neighbour_move` has it.
fn walker_offset(d: i32) -> Option<i32> {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    let calib = calib_for_table(&cfg.cards);
    cfg.set_calib(calib);
    cfg.calib.creation_knock_body = NEW;
    let mut s = BattleState::new(0, cfg);
    let b_at = at((9000, 8000));
    let (v_at, w_at) = (at((9000, 8000 + d)), at((9100, 8000 + d + 199 + 1201)));
    let bowler = s.scenario_spawn_now(Team::Blue, "Bowler", b_at, None).expect("the Bowler");
    let first = s.scenario_spawn_now(Team::Red, "Knight", v_at, None).expect("the first Knight");
    let walker = s.scenario_spawn_now(Team::Red, "Knight", w_at, None).expect("the walker");
    for _ in 0..200 {
        let (hb, hw) = (s.entity(bowler)?.max_hp, s.entity(walker)?.max_hp);
        assert!(s.debug_set_pos(bowler, b_at) && s.debug_set_hp(bowler, hb));
        assert!(s.debug_set_pos(first, v_at) && s.debug_set_hp(first, 1));
        assert!(s.debug_set_pos(walker, w_at) && s.debug_set_hp(walker, hw) && s.debug_set_avoid_offset(walker, 0));
        let shots = s.projectiles().len();
        let striking = s.entity(first)?.target == Some(bowler);
        s.tick();
        if s.entity(first).is_none() {
            let w = s.entity(walker)?;
            return (shots == 0 && striking && w.hp == hw).then_some(w.avoid_offset);
        }
    }
    None
}

/// (2) Plant: knocked_body_still_attacks.
#[test]
fn a_walker_going_the_way_of_a_unit_the_boulder_knocks_is_not_turned_by_it() {
    let seen: Vec<i32> = (1200..=1500).step_by(100).filter_map(walker_offset).collect();
    assert!(seen.len() >= 2 && seen.iter().all(|o| *o == 0), "the walker's offsets: {seen:?}");
}

/// (3)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(CreationKnockBody::from_calibration_name("client172612006_knocked_point"), Some(NEW));
    assert_eq!(CreationKnockBody::from_calibration_name("start_point"), Some(OLD));
    let mut c = Calib::shipped();
    assert!(c.creation_knock_body == NEW && c.knocked_bodies_move());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.knocked_bodies_move(), "{older:?}");
    }
}
