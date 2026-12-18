//! knockback.RELOCATION = client16635_one_routine: where a unit is put back that a knockback or a dash leaves off its ground (arena.rs
//! `relocated`, move16402.rs `nearest_land`).
//!
//! WHAT IS PINNED:
//!   1. the routine: the recorded dash's end (5451, 15875) goes to (5201, 14625), by the octagonal length, the lowest row first; a
//!      point past the edge is held 250 inside;
//!   2. a Knight thrown along the river's bank over the corner cells is held 250 inside the arena while he slides, and runs past it
//!      under per_site;
//!   3. a Bandit whose dash ends on the river stands on that routine's point, her heading still the dash's.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test relocation`): `pushback_end_unclamped` (2),
//! `dash_water_straight` (3).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::arena::Arena;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, Relocation};
use royalesim::Team;

const NEW: Relocation = Relocation::Client16635OneRoutine;
const OLD: Relocation = Relocation::PerSite;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// (1)
#[test]
fn the_routine_takes_the_least_octagonal_length() {
    let a = Arena::shipped();
    assert_eq!(a.relocated(n(5451, 15875)), n(5201, 14625));
    assert_eq!(a.nearest_land_grid(n(5451, 15875), Team::Blue), Some(n(4201, 15625)), "by straight distance");
    assert_eq!((a.relocated(n(105, 17987)), a.relocated(n(17990, 14023))), (n(250, 17987), n(17750, 14023)));
    assert_eq!(a.relocated(n(9000, 9000)), n(9000, 9000));
}

/// The x of a red Knight on the left bank on each tick a Fireball's knock carries him at the wall.
fn knocked(arm: Relocation) -> Vec<i32> {
    let mut cfg = config_16635();
    cfg.calib.relocation = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let at = n(700, 14250);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("the Knight");
    s.tick();
    assert!(s.debug_set_pos(knight, at));
    s.scenario_spell_in_flight(Team::Blue, "Fireball", None, n(1400, 14250), n(1400, 14250), 0).expect("the Fireball");
    let mut out = Vec::new();
    for _ in 0..12 {
        s.tick();
        let e = s.entity(knight).expect("the Knight");
        if e.push_active {
            out.push(e.pos.x / K);
        }
    }
    out
}

/// (2) Plant: pushback_end_unclamped.
#[test]
fn a_unit_knocked_over_the_corner_cells_is_held_inside_the_arena() {
    let (new, old) = (knocked(NEW), knocked(OLD));
    let (last, low) = (*new.last().expect("no knock"), *old.iter().min().expect("no knock"));
    assert!(low < 100, "per_site: the scene drifted, he slid to {old:?}");
    assert!((100..=250).contains(&last), "client16635_one_routine: each step starts from 250: {new:?}");
    assert!(new.iter().zip(&old).any(|(a, b)| a > b), "{new:?} against {old:?}");
}

/// A Bandit's point and heading on the tick her dash up the arena ends, at a Giant held on (5451, `gy`): for some `gy` her goal (his
/// centre less both radii, in its 500-cell) lies on the river beside the left bridge.
fn dash_end(arm: Relocation, gy: i32) -> ((i32, i32), (i32, i32)) {
    let mut cfg = config_16635();
    cfg.calib.relocation = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let giant_at = n(5451, gy);
    let bandit = s.scenario_spawn_now(Team::Blue, "Assassin", n(5451, 11800), None).expect("the Bandit");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", giant_at, None).expect("the Giant");
    let mut dashing = false;
    for _ in 0..80 {
        assert!(s.debug_set_pos(giant, giant_at) && s.debug_set_hp(giant, 3000));
        let p = s.entity(bandit).expect("the Bandit").pos;
        s.tick();
        let e = s.entity(bandit).expect("the Bandit");
        let (at, step) = ((e.pos.x / K, e.pos.y / K), ((e.pos.x - p.x) / K, (e.pos.y - p.y) / K));
        let dash_step = (400..=500).contains(&step.1) && step.0.abs() < 100;
        if dashing && !dash_step {
            return (at, (e.facing.x, e.facing.y));
        }
        dashing |= dash_step;
    }
    panic!("{arm:?} ({gy}): the scene drifted: no dash");
}

/// (3) Plant: dash_water_straight.
#[test]
fn a_dash_that_ends_on_the_river_goes_to_the_routines_point_and_keeps_its_heading() {
    let a = Arena::shipped();
    let mut parted = Vec::new();
    for gy in (16900..=18700).step_by(100) {
        let ((at, dir), (old_at, _)) = (dash_end(NEW, gy), dash_end(OLD, gy));
        assert!(!a.on_water_cell(n(at.0, at.1)), "{gy}: on land: {at:?} (per_site {old_at:?})");
        if at != old_at {
            assert!(dir.1 > 250, "{gy}: up the arena, as she dashed: {dir:?} on {at:?} (per_site {old_at:?})");
            parted.push((gy, at, old_at));
        }
    }
    assert!(!parted.is_empty(), "the scene drifted: both rules name one point for every dash");
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(Relocation::from_calibration_name("client16635_one_routine"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.relocation == NEW && c.one_relocation());
    c.card_table = CardTable::Client15535;
    assert!(!c.one_relocation());
}
