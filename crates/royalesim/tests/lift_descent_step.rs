//! status.LIFT_DESCENT_STEP: the Hero Wizard's step on his lift's descent tick (state.rs `lift_pass`,
//! `lift_descent_step`), under status.LIFT_TIMING = client_next_tick_late_descent.
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set and Live's 16.635 battles; the ledger has
//! the rows): on the descent's tick, his attack reset, a Hero Wizard who was in his attack with his target in reach takes
//! one tunnel step at 90 (his 60 at the lift's 150 %) toward the centre of his goal cell, the cell nearest him within his
//! reach of the target (rows scanned upward, the first scanned winning a tie), and stands on to his next swing.
//!
//! THE SCENE: the Wizard (hero form, level 11) held on `at` until the press, a red Knight held 4000 north of him (in his
//! reach, out of its own) and topped up; then the press and 90 frames with the Wizard free. WHAT IS PINNED:
//!   1. client16635_goal_cell_step: from (7163, 7836), Live 183005's descent, he stands to the descent's tick, then steps
//!      to the client's (7226, 7773), toward his own cell's centre (7250, 7750), and stands there to the end; under stands
//!      (the old arm, the vacuity check) he never moves;
//!   2. client16635_goal_cell_step: from the cell corner (11500, 9500), the il-mg-16635 set's bf68b14e descent, the scan's
//!      tie order (the lower row first, and right of the centre line the right column first) sends him to the client's
//!      (11563, 9437), where his own floored cell would give (11563, 9563); under stands he never moves;
//!   3. the shipped arm is stands.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test lift_descent_step`):
//!   * `lift_descent_stands` -- the new arm still stands on the descent's tick: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, LiftDescentStep, LiftTiming};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Wizard", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];

/// The Wizard's native point on each of the 90 frames after the press under `arm`, held on `at` until the press with a
/// red Knight held 4000 north of him.
fn descent(arm: LiftDescentStep, at: (i32, i32)) -> Vec<(i32, i32)> {
    // client 16.635's table: its Hero Wizard lift lasts 3500 ms (the repo's default table, 5000), so the descent falls
    // on the frames the law reads.
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.calib.lift_timing = LiftTiming::ClientNextTickLateDescent;
    cfg.calib.lift_descent_step = arm;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    let knight = (at.0, at.1 + 4000);
    s.spawn_unit(Team::Blue, "Wizard_hero", n(at.0, at.1), None).expect("the hero");
    s.spawn_unit_resolved(Team::Red, "Knight", n(knight.0, knight.1), None).expect("the Knight");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Wizard_hero")[0].id;
    let red = s.entities().find(|e| e.team == Team::Red && e.card == "Knight").expect("the Knight").id;
    let top = s.entity(red).expect("the Knight").max_hp;
    let hold_red = |s: &mut BattleState| {
        if s.entity(red).is_some() {
            assert!(s.debug_set_pos(red, n(knight.0, knight.1)));
            assert!(s.debug_set_hp(red, top));
        }
    };
    for _ in 0..40 {
        assert!(s.debug_set_pos(hero, n(at.0, at.1)));
        hold_red(&mut s);
        s.tick();
    }
    assert!(s.entities().all(|e| !e.deploying), "the scene is still deploying");
    assert!(s.debug_set_pos(hero, n(at.0, at.1)));
    hold_red(&mut s);
    let held = s.entity(hero).expect("the hero").target;
    assert_eq!(held, Some(red), "the scene drifted: the Wizard does not hold the Knight");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut out = Vec::new();
    for _ in 0..90 {
        hold_red(&mut s);
        s.tick();
        let p = s.entity(hero).expect("the hero lives").pos;
        out.push((p.x / K, p.y / K));
    }
    out
}

/// The new arm's walk from `at`: still to one frame between P + 70 and P + 76, on `to` from it to the end.
fn steps_once_to(at: (i32, i32), to: (i32, i32)) {
    let f = descent(LiftDescentStep::Client16635GoalCellStep, at);
    let k = f.iter().position(|p| *p != at).unwrap_or_else(|| panic!("client16635_goal_cell_step: no step from {at:?}"));
    assert!((70..=76).contains(&k), "client16635_goal_cell_step: the first step from {at:?} came on frame {k}");
    assert_eq!(f[k], to, "client16635_goal_cell_step: the descent's step from {at:?}");
    assert!(f[k..].iter().all(|p| *p == to), "client16635_goal_cell_step: he did not stand after the step: {:?}", &f[k..]);
}

/// The old arm's: never a step.
fn never_moves(at: (i32, i32)) {
    let f = descent(LiftDescentStep::Stands, at);
    assert!(f.iter().all(|p| *p == at), "stands: the Wizard moved from {at:?}: {f:?}");
}

/// (1) Plant: lift_descent_stands.
#[test]
fn under_client16635_goal_cell_step_he_steps_toward_his_cells_centre() {
    steps_once_to((7163, 7836), (7226, 7773));
    never_moves((7163, 7836));
}

/// (2) Plant: lift_descent_stands.
#[test]
fn under_client16635_goal_cell_step_a_cell_corner_takes_the_first_scanned_cell() {
    steps_once_to((11500, 9500), (11563, 9437));
    never_moves((11500, 9500));
}

/// Since parity r102 for clients 16.402 and 16.635 (stands before it; client 15.535.29 keeps stands).
#[test]
fn the_shipped_arm_is_client16635_goal_cell_step() {
    assert_eq!(
        royalesim::state::Calib::shipped().lift_descent_step,
        royalesim::state::LiftDescentStep::Client16635GoalCellStep
    );
    assert_eq!(config().calib.lift_descent_step, royalesim::state::LiftDescentStep::Client16635GoalCellStep);
}
