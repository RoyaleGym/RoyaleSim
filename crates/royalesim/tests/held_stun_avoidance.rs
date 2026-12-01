//! A WALKER HELD BY A STUN OR A FREEZE RUNS THE AVOIDANCE SCAN -- calibration collision.HELD_UNIT_AVOIDANCE =
//! client16635_cube_scanned, state.rs `phase_path16402_for` (`held_masked`, `stun_scans`) and `stun_hold_scans`.
//!
//! THE LAW, client 16.635 (parity r103): a unit a stun or a freeze holds while it walks (not while it attacks) runs the
//! avoidance scan in the update it takes at speed 0, as a walker does: a neighbour in its look circle starts its offset
//! (+-190 after the tick's decay) or, a static one, refreshes it; the offset decays 10 a tick and turns its first steps
//! when the hold ends. A hold the engine sets for its own ends (a Little Prince's guard standing out its landing) still
//! runs no scan. Live's 16.635 battles: a Rune Giant stunned for 10 ticks on the bridge with an attacking P.E.K.K.A in
//! its look circle let its running offset decay to 0, started -190 on the hold's fourth tick and stood at -120 on the
//! let-go tick; with that scan its steps after the hold, (+21, -57), (+15, -58), (+8, -60), ..., match the client's point
//! for point for 11 ticks, where the engine before it (the hold masked) started -190 on the let-go tick and turned its
//! first step 70 degrees off its route, (+46, -39). The oracle's il-mg-16635 raw frames: a Bat frozen by an Ice Spirit
//! starts its offset while still frozen.
//!
//! THE SCENE (client 16.635's table; tests/held_unit_avoidance.rs's in miniature): a Blue Knight at (3500, 10000) and a
//! Red Hog Rider at (3750, 14000), set down together; a Red Freeze on the Knight's point three ticks later holds the
//! Knight (not the Hog Rider, its caster's own) while the Hog Rider, which targets buildings, runs down the lane past it.
//!
//! WHAT IS PINNED (the rows are the ticks after the Freeze is cast, the first being 0):
//!   1. the shipped value: the held Knight starts an offset of +-190 on a row it is held through (the Hog Rider in its
//!      look circle), and the offset decays 10 on the next held row; the engine before this law (masked for every hold
//!      but a Hero Ice Wizard cube's) kept 0 on every held row;
//!   2. masked (non-vacuity): 0 on every held row;
//!   3. the shipped value: the Hog Rider's first offset takes the held Knight's sign, read off the Knight's running
//!      offset (move16402.rs `avoidance_scan`: a moving neighbour with an offset names the side).
//!
//! PLANTS:
//!   * `held_stun_masked` -- the shipped arm masks a stun's or a freeze's hold again: (1) and (3) go red.
//!     RUSTFLAGS='--cfg clash_plant="held_stun_masked"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test held_stun_avoidance

use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, HeldUnitAvoidance};
use royalesim::Team;

const KNIGHT_AT: (i32, i32) = (3500, 10000);
const HOG_AT: (i32, i32) = (3750, 14000);
const ROWS: usize = 40;

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * SUBTILE_PER_MILLITILE, p.1 * SUBTILE_PER_MILLITILE)
}

/// One row per tick after the Freeze is cast: the held Knight's offset and hold timer, the Hog Rider's offset.
struct Row {
    held_offset: i32,
    held_stun: i32,
    walker_offset: i32,
}

/// The scene on client 16.635's table under collision.HELD_UNIT_AVOIDANCE = `arm`, `ROWS` rows from the cast.
fn scene(arm: HeldUnitAvoidance) -> Vec<Row> {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.calib.held_unit_avoidance = arm;
    let mut s = BattleState::new(5, cfg);
    let k = s.scenario_spawn_now(Team::Blue, "Knight", at(KNIGHT_AT), None).expect("the Knight");
    let w = s.scenario_spawn_now(Team::Red, "HogRider", at(HOG_AT), None).expect("the Hog Rider");
    for _ in 0..3 {
        s.tick();
    }
    s.spawn_unit(Team::Red, "Freeze", at(KNIGHT_AT), None).expect("cast Freeze");
    let mut out = Vec::new();
    for _ in 0..ROWS {
        s.tick();
        let kv = s.entity(k).expect("the Knight is gone");
        let walker_offset = s.entity(w).map_or(0, |wv| wv.avoid_offset);
        out.push(Row { held_offset: kv.avoid_offset, held_stun: kv.stun_ms, walker_offset });
    }
    out
}

/// The rows the Knight is held through (its timer up after the row and after the row before).
fn held_rows(rows: &[Row]) -> Vec<usize> {
    (1..rows.len()).filter(|&i| rows[i].held_stun > 0 && rows[i - 1].held_stun > 0).collect()
}

/// Plant: held_stun_masked.
#[test]
fn a_held_walker_starts_an_offset_on_a_neighbour_in_its_look_circle_and_lets_it_decay() {
    let rows = scene(Calib::shipped().held_unit_avoidance);
    let held = held_rows(&rows);
    assert!(held.len() >= 25, "the scene drifted: the Knight is held on only {} rows", held.len());
    let first = rows
        .iter()
        .position(|r| r.held_offset != 0)
        .expect("the held Knight never started an offset (the engine before this law)");
    assert!(held.contains(&first), "the held Knight's offset started on row {first}, which it is not held through");
    assert_eq!(rows[first].held_offset.abs(), 190, "the held Knight's first offset (row {first})");
    if held.contains(&(first + 1)) {
        assert_eq!(
            rows[first + 1].held_offset,
            rows[first].held_offset.signum() * 180,
            "the held Knight's offset decays 10 on the next held row (row {})",
            first + 1
        );
    }
}

#[test]
fn masked_keeps_the_held_walkers_offset_at_zero() {
    let rows = scene(HeldUnitAvoidance::Masked);
    let held = held_rows(&rows);
    assert!(held.len() >= 25, "the scene drifted: the Knight is held on only {} rows", held.len());
    let started: Vec<(usize, i32)> = held.iter().map(|&i| (i, rows[i].held_offset)).filter(|r| r.1 != 0).collect();
    assert!(started.is_empty(), "masked: the held Knight's offset moved off 0 on rows {started:?}");
}

/// Plant: held_stun_masked.
#[test]
fn the_walker_meeting_the_held_unit_takes_its_offsets_sign() {
    let rows = scene(Calib::shipped().held_unit_avoidance);
    let first = rows.iter().position(|r| r.walker_offset != 0).expect("the scene drifted: the Hog Rider never met the Knight");
    let knight = rows[first].held_offset;
    assert!(knight != 0, "the held Knight had no offset on row {first}, the Hog Rider's first (the engine before this law)");
    assert_eq!(rows[first].walker_offset, knight.signum() * 190, "the Hog Rider's first offset (row {first}) and the held Knight's sign");
}
