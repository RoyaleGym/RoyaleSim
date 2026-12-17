//! collision.ALIGNED_STATIC_PUSH = client16635_copied: the push on a unit in line with two static bodies (move16402.rs
//! `align_static_push`, state.rs `phase_path16402_for`).
//!
//! THE LAW (client 16.635): when two bodies without motion near a unit stand on exactly its x or exactly its y, and the push its
//! neighbours give it is along one axis alone, it goes as far along the other axis too. A Hero Tombstone and its dummy stand on one
//! point, so every Skeleton it emits, touching it at exactly both radii, is pushed (1, 1) or (-1, -1).
//!
//! WHAT IS PINNED:
//!   1. a Knight held below a Cannon and beside another, on the column of the one and the row of the other: (-106, -106) where
//!      one_axis gives (0, -150); the second Cannon 1 off his row: (0, -150) under both;
//!   2. the first Skeleton of a red Hero Tombstone by the river, which comes out to its side, and of a blue one in the open, ahead
//!      of it: each 1 off the radial push along the other axis, and no nudge of the older arm added;
//!   3. the ledger's value, the tables it acts on, and that a battle that runs it runs no spawner.HERO_TOMB_EMISSION_NUDGE.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test aligned_static_push`):
//! `aligned_push_one_axis`: (1) and (2) go red; `tomb_dummy_out_of_line`: (2); `hero_tomb_nudged_twice`: (3) (the nudge asks for a
//! push of 1 along one axis, so it never joins the aligned one).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{AlignedStaticPush, BattleConfig, BattleState, Calib, CardTable, HeroTombEmissionNudge};
use royalesim::{EntityId, Team};

const NEW: AlignedStaticPush = AlignedStaticPush::Client16635Copied;
const OLD: AlignedStaticPush = AlignedStaticPush::OneAxis;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The 16.635 table under the shipped ledger.
fn config_16635() -> BattleConfig {
    let db = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

/// The push a blue Knight at (9000, 12000) takes from a blue Cannon 900 above it, another one at (10500, `row`).
fn pushed(arm: AlignedStaticPush, row: i32) -> (i32, i32) {
    let mut cfg = config_16635();
    cfg.calib.aligned_static_push = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let at = n(9000, 12000);
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("the Knight");
    s.scenario_spawn_now(Team::Blue, "Cannon", n(9000, 12900), None).expect("the Cannon above him");
    s.scenario_spawn_now(Team::Blue, "Cannon", n(10500, row), None).expect("the Cannon beside him");
    for _ in 0..3 {
        assert!(s.debug_set_pos(knight, at));
        s.tick();
    }
    let e = s.entity(knight).expect("the Knight");
    assert_eq!(e.push_neighbours, 1, "the scene drifted: he touches one Cannon");
    (e.push_applied.x, e.push_applied.y)
}

/// (1) Plant: aligned_push_one_axis.
#[test]
fn a_knight_between_two_cannons_in_line_is_pushed_along_both_axes() {
    assert_eq!(pushed(NEW, 12000), (-106, -106));
    assert_eq!(pushed(OLD, 12000), (0, -150), "one_axis");
    assert_eq!((pushed(NEW, 12001), pushed(OLD, 12001)), ((0, -150), (0, -150)), "1 off the line");
}

/// The first-frame point of the first Skeleton `team`'s Hero Tombstone at `at` emits, alone on the board, native.
fn first_skeleton(arm: AlignedStaticPush, nudge: HeroTombEmissionNudge, team: Team, at: Vec2) -> (i32, i32) {
    let mut cfg = config_16635();
    let deck: Vec<String> = ["Tombstone", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0]];
    cfg.calib.aligned_static_push = arm;
    cfg.calib.hero_tomb_emission_nudge = nudge;
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(team, 10_000);
    s.deploy(team, "Tombstone", at).expect("the play");
    let mut before: Vec<EntityId> = Vec::new();
    for _ in 0..200 {
        s.tick();
        if let Some(e) = s.entities().find(|e| e.team == team && !before.contains(&e.id) && e.card.contains("Skeleton")) {
            return (e.pos.x / K, e.pos.y / K);
        }
        before = s.entities().map(|e| e.id).collect();
    }
    panic!("{team:?}: the scene drifted: no Skeleton emitted");
}

/// (2) Plants: aligned_push_one_axis, tomb_dummy_out_of_line.
#[test]
fn a_hero_tombstones_skeleton_is_pushed_off_the_tomb_along_both_axes_on_whichever_side_it_comes_out() {
    let (none, fitted) = (HeroTombEmissionNudge::None, HeroTombEmissionNudge::Client15535RightOne);
    // (ahead of a blue tomb in the open: the radial push is (0, 1); to the left of a red one by the river: (-1, 0))
    for (team, at, other) in [(Team::Blue, n(14500, 11500), (1, 0)), (Team::Red, n(8500, 18500), (0, -1))] {
        let (new, radial) = (first_skeleton(NEW, fitted, team, at), first_skeleton(OLD, none, team, at));
        assert_eq!((new.0 - radial.0, new.1 - radial.1), other, "{team:?}: {new:?} against the radial push's {radial:?}");
    }
}

/// (3) Plant: hero_tomb_nudged_twice.
#[test]
fn the_arm_ships_for_client_16635_and_newer_and_replaces_the_nudge() {
    assert_eq!(AlignedStaticPush::from_calibration_name("client16635_copied"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.aligned_static_push == NEW && c.aligned_static_push_copied());
    c.aligned_push_replaces_its_nudge();
    assert_eq!(c.hero_tomb_emission_nudge, HeroTombEmissionNudge::None);
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        let mut c = Calib::shipped();
        c.card_table = older;
        c.aligned_push_replaces_its_nudge();
        assert!(!c.aligned_static_push_copied() && c.hero_tomb_emission_nudge == HeroTombEmissionNudge::Client15535RightOne, "{older:?}");
    }
}
