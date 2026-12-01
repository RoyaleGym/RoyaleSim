//! The Hero Wizard's route reset at his lift's end (state.rs `phase_path16402_for`, `lift_replan`, `lift_rewalk`;
//! `lift_route_reset`), under status.LIFT_TIMING = client_next_tick_late_descent.
//!
//! THE LAW, measured on client 16.635 (parity r103): on the descent hold's last tick, D + 3 = T + 72, his lift ends back
//! on the ground and resets his path. His walk plans a ground route afresh on that tick, and a Hero Wizard walking on in
//! his reach through the hold (tests/lift_descent_walk.rs) walks it too. 3 of 3 walking descents turned on T + 72: Live's
//! 20261103-175403-A ((5, -59) on P + 75, then (10, -59) on P + 76) and 2 in the oracle's il-mg-16635 set. The engine
//! kept his air route (its goal cell alone) to the hold's end.
//!
//! THE SCENE (tests/lift_descent_walk.rs's): the Wizard (hero form, level 11) held 7050 south of the red left Princess
//! Tower's centre, out of his reach of it, his hit points topped up, through the press and the lift up to its descent (the
//! first tick after his air row on which his own row is back, D); then free. WHAT IS PINNED:
//!   1. he walks on D + 3 (a step of 40 to 100 native) and his step TURNS there: it is not the step he walked on D + 2
//!      (before this law it was: the air route's heading ran on, (-11, 58) on D + 1, D + 2 and D + 3; the fresh ground
//!      route's is (-19, 56)), as the client's turned on T + 72; and he stands on D + 4. The route list itself is not
//!      compared: in this scene the fresh ground route keeps the same single goal node.
//!
//! PLANTS:
//!   * `lift_route_kept` -- his route is kept through the lift's end: (1) goes red.
//!     RUSTFLAGS='--cfg clash_plant="lift_route_kept"' CARGO_TARGET_DIR=target/plant cargo test --test lift_route_reset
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

/// The Wizard's hold: 7050 south of the red left Princess Tower's centre (3500, 25500), 50 beyond his reach of it.
const HOLD: (i32, i32) = (3500, 25500 - 7050);

/// One frame, after a tick: the Wizard's native point, his row's card index, his attack phase and his route.
#[derive(Debug)]
struct Frame {
    at: (i32, i32),
    row: u16,
    phase: AttackPhase,
    route: Vec<Vec2>,
}

/// The Wizard's frames on the 110 ticks after the press, held on HOLD until his descent (the first tick after his air row
/// on which his own row is back), and that tick's frame index.
fn lift() -> (Vec<Frame>, usize) {
    // client 16.635's table: its Hero Wizard lift lasts 3500 ms.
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
        let seen_air = frames.iter().any(|f| f.row != ground);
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
        frames.push(Frame { at: (e.pos.x / K, e.pos.y / K), row: e.card_idx, phase: e.attack_phase, route: e.route.to_vec() });
    }
    let d = descent.expect("no descent: his own row never came back after his air row");
    (frames, d)
}

/// The squared native distance between two points.
fn dist2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dy) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    dx * dx + dy * dy
}

/// (1) Plant: lift_route_kept.
#[test]
fn at_his_lifts_end_a_walking_hero_plans_his_route_afresh() {
    let (f, d) = lift();
    assert!(d + 4 < f.len(), "the descent came too late: frame {d}");
    assert!(f[..=d].iter().all(|x| x.phase == AttackPhase::Idle), "the scene drifted: he swung before his descent");
    assert!(!f[d + 2].route.is_empty(), "the scene drifted: he walked no route on D + 2: {:?}", &f[d..=d + 4]);
    let walked = |k: usize| (f[k].at.0 - f[k - 1].at.0, f[k].at.1 - f[k - 1].at.1);
    assert_ne!(walked(d + 3), walked(d + 2), "D + 3: his step did not turn, his air route was kept through his lift's end (before this law, kept): {:?}", &f[d..=d + 4]);
    let step = dist2(f[d + 2].at, f[d + 3].at);
    assert!((40 * 40..=100 * 100).contains(&step), "D + 3: he did not walk on: {:?}", &f[d..=d + 4]);
    assert_eq!(f[d + 4].at, f[d + 3].at, "he did not stand on D + 4, the hold over: {:?}", &f[d..=d + 4]);
}
