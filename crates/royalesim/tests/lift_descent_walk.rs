//! The Hero Wizard's walk through his lift's descent hold (state.rs `phase_path16402_for`, `lift_walk`;
//! `lift_descending`), under status.LIFT_TIMING = client_next_tick_late_descent.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles): the descent's hold (its tick D = T + total /
//! tick - 1 through D + 3) holds his attack, not his walk. A Hero Wizard walking his route as it runs (no swing under way,
//! a walking goal held) is not stopped by his reach: he walks on, his route kept, and stands from D + 4, when the hold is
//! over and his swing may start (or from the tick after he enters his goal cell). Live 20261103-175403-A (the press on
//! 1998): in reach from P + 74, he walked on P + 75 and P + 76, (5, -59) and (10, -59), and stood on P + 77; the engine had
//! stood from P + 75, 118 short. A hero who was in his attack holds no walking goal: he takes the descent's step and
//! stands (tests/lift_descent_step.rs).
//!
//! THE SCENE: the Wizard (hero form, level 11) held 7050 south of the red left Princess Tower's centre, out of his reach of
//! it (7000: his Range 5500, his radius 500 and the tower's 1000), his hit points topped up, through the press and the lift
//! up to its descent (the first tick after his air row on which his own row is back); then free. WHAT IS PINNED:
//!   1. his first free step, on the descent's tick D, takes him into his reach; he walks on D + 1, D + 2 and D + 3 (each
//!      step 40 to 100 native), at least 120 north of his point on D in all, and stands on D + 4. Before this law he
//!      stood from D + 1 (0 north).
//!
//! PLANTS:
//!   * `lift_descent_walk_stands` -- he still stands in his reach through the hold: (1) goes red.
//!     RUSTFLAGS='--cfg clash_plant="lift_descent_walk_stands"' CARGO_TARGET_DIR=target/plant cargo test --test
//!     lift_descent_walk
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, LiftTiming};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Wizard", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];

/// The red left Princess Tower's centre.
const TOWER: (i32, i32) = (3500, 25500);
/// The Wizard's hold: 7050 south of the tower's centre, 50 beyond his reach of it.
const HOLD: (i32, i32) = (3500, 25500 - 7050);
/// His reach of the tower's centre: his Range 5500, his radius 500 and the tower's 1000.
const REACH: i64 = 7000;

/// One frame, after a tick: the Wizard's native point, his row's card index and his attack phase.
type Frame = ((i32, i32), u16, AttackPhase);

/// The Wizard's frames on the 110 ticks after the press, held on HOLD until his descent (the first tick after his air row
/// on which his own row is back), and that tick's frame index.
fn lift() -> (Vec<Frame>, usize) {
    // client 16.635's table: its Hero Wizard lift lasts 3500 ms (the repo's default table, 5000).
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.calib.lift_timing = LiftTiming::ClientNextTickLateDescent;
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
    s.spawn_unit(Team::Blue, "Wizard_hero", n(HOLD.0, HOLD.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Wizard_hero")[0].id;
    let top = s.entity(hero).expect("the hero").max_hp;
    let ground = s.entity(hero).expect("the hero").card_idx;
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(hero, n(HOLD.0, HOLD.1)));
        assert!(s.debug_set_hp(hero, top));
    };
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    assert!(s.entities().all(|e| !e.deploying), "the scene is still deploying");
    hold(&mut s);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut frames: Vec<Frame> = Vec::new();
    let mut descent = None;
    for k in 0..110 {
        let row = s.entity(hero).expect("the hero lives").card_idx;
        let seen_air = frames.iter().any(|f| f.1 != ground);
        if seen_air && row == ground {
            assert!(s.debug_set_hp(hero, top));
        } else {
            hold(&mut s);
        }
        s.tick();
        let e = s.entity(hero).expect("the hero lives");
        if descent.is_none() && seen_air && e.card_idx == ground {
            descent = Some(k);
        }
        frames.push(((e.pos.x / K, e.pos.y / K), e.card_idx, e.attack_phase));
    }
    let d = descent.expect("no descent: his own row never came back after his air row");
    (frames, d)
}

/// The squared native distance between two points.
fn dist2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dy) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    dx * dx + dy * dy
}

/// (1) Plant: lift_descent_walk_stands.
#[test]
fn through_the_descents_hold_a_walking_hero_walks_on_in_his_reach() {
    let (f, d) = lift();
    assert!(d + 4 < f.len(), "the descent came too late: frame {d}");
    // The scene: held out of his reach he never swung, and his first free step took him into it.
    assert!(dist2(HOLD, TOWER) > REACH * REACH, "the hold is in his reach");
    assert!(f[..=d].iter().all(|x| x.2 == AttackPhase::Idle), "the scene drifted: he swung before his descent");
    let first = f[d].0;
    assert!(dist2(first, TOWER) <= REACH * REACH, "the scene drifted: his first step left him out of reach: {first:?}");
    for k in 1..=3 {
        let (a, b) = (f[d + k - 1].0, f[d + k].0);
        let step = dist2(a, b);
        assert!((40 * 40..=100 * 100).contains(&step), "the hold's tick D + {k}: he did not walk on: {a:?} -> {b:?}");
    }
    let north = f[d + 3].0 .1 - f[d].0 .1;
    assert!(north >= 120, "he walked {north} north through the hold (before this law, 0)");
    assert_eq!(f[d + 4].0, f[d + 3].0, "he did not stand on D + 4, the hold over");
}
