//! combat.GUARD_LANDING_STRAIGHT_SHOT: what a straight shot (combat.rs `straight_hits`: the Bowler's boulder) does with a
//! Little Prince guard in its charge and its landing.
//!
//! THE LAW, measured on Live's battles (clients 16.635 and 16.402, parity r102; the ledger has the rows): of 13 landed
//! guards a Bowler took, the first loss fell on the last dash frame + 4 (the engine's arrival + 5) in 10, and earlier in
//! none. Under client16635_bodiless_passed_over a straight shot passes over the guard in its charge and through its
//! landing's bodiless window (combat.GUARD_LANDING_AREA's, through the arrival + 4) without counting it as hit.
//!
//! THE SCENE: Blue's Little Prince held on (14500, 10500) presses after `wait` more ticks; a Blue Knight held 2500 west of
//! the guard's landing point and a Red Bowler held 4000 west of it, on the same line, so the Bowler throws at the Knight
//! and its boulders roll on through the landing point; every held unit is topped up each tick. Over 50 waits the boulders
//! meet the landed guard at every phase. WHAT IS PINNED:
//!   1. client16635_bodiless_passed_over: no boulder takes the guard before its arrival + 5, and one takes it on + 5;
//!   2. met (the old arm, the vacuity check): a boulder takes it on its arrival + 3 or + 4;
//!   3. the shipped arm is met.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test guard_landing_straight_shot`):
//!   * `straight_shot_meets_landed_guard` -- the new arm still meets the guard: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, GuardLandingStraightShot};
use royalesim::Team;

const BLUE: [&str; 8] = ["LittlePrince", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const RED: [&str; 8] = ["Bowler", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const AT: (i32, i32) = (14500, 10500);
/// About where the guard lands from AT (its first run measures it).
const GUESS: (i32, i32) = (14700, 13400);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Under combat.GUARD_LANDING_STRAIGHT_SHOT = `arm`, the Knight and the Bowler on the line through `line` (native) and
/// the press `wait` ticks later than the first: the guard's arrival (its last charge tick), its landing point, and the
/// tick of its first hp loss.
fn run(arm: GuardLandingStraightShot, wait: u32, line: (i32, i32)) -> (u32, (i32, i32), Option<u32>) {
    let mut cfg = config();
    cfg.calib.guard_landing_straight_shot = arm;
    cfg.decks = [BLUE.iter().map(|s| s.to_string()).collect(), RED.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let (kp, bp) = (n((line.0 - 2500, line.1)), n((line.0 - 4000, line.1)));
    let lp = s.scenario_spawn_now(Team::Blue, "LittlePrince", n(AT), None).expect("the Little Prince");
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", kp, None).expect("the Knight");
    let bowler = s.scenario_spawn_now(Team::Red, "Bowler", bp, None).expect("the Bowler");
    let held = [(lp, n(AT)), (knight, kp), (bowler, bp)];
    let hold = |s: &mut BattleState| {
        for &(id, p) in held.iter() {
            if let Some(e) = s.entity(id) {
                let full = e.max_hp;
                assert!(s.debug_set_pos(id, p));
                assert!(s.debug_set_hp(id, full));
            }
        }
    };
    for _ in 0..(40 + wait) {
        hold(&mut s);
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut last, mut charged, mut arrival): (Option<Vec2>, bool, Option<(u32, Vec2)>) = (None, false, None);
    let (mut hp, mut loss): (Option<i32>, Option<u32>) = (None, None);
    for _ in 0..140 {
        hold(&mut s);
        s.tick();
        let t = s.tick_count() - 1;
        let Some((pos, now)) = find_live(&s, Team::Blue, "ChampionGuard").first().map(|e| (e.pos, e.hp)) else { continue };
        if let Some(p) = last {
            let (dx, dy) = (i64::from((pos.x - p.x) / K), i64::from((pos.y - p.y) / K));
            if dx * dx + dy * dy >= 200 * 200 {
                charged = true;
            } else if charged && arrival.is_none() {
                arrival = Some((t - 1, p));
            }
        }
        last = Some(pos);
        if hp.is_some_and(|h| now < h) && loss.is_none() {
            loss = Some(t);
        }
        hp = Some(now);
    }
    let (a, at) = arrival.expect("the scene drifted: the guard never charged");
    (a, (at.x / K, at.y / K), loss)
}

/// combat.GUARD_LANDING_STRAIGHT_SHOT = client16635_bodiless_passed_over (Live's battles, parity r102: 13 landed guards a
/// Bowler took, the first loss on the last dash frame + 4 in 10, earlier in none): over 50 waits no boulder takes the
/// guard before its arrival + 5 and one takes it then; under met (the vacuity check) one takes it three or four ticks
/// after its arrival. Plant: straight_shot_meets_landed_guard.
#[test]
fn under_client16635_bodiless_passed_over_a_boulder_takes_a_landed_guard_after_its_window() {
    let (_, line, _) = run(GuardLandingStraightShot::Met, 0, GUESS);
    let (mut new, mut old) = (Vec::new(), Vec::new());
    for wait in 0..50 {
        let (a, _, l) = run(GuardLandingStraightShot::Client16635BodilessPassedOver, wait, line);
        let (a0, _, l0) = run(GuardLandingStraightShot::Met, wait, line);
        assert_eq!(a0, a, "the scene drifted: the arms moved the arrival (wait {wait})");
        if let Some(t) = l {
            new.push(i64::from(t) - i64::from(a));
        }
        if let Some(t) = l0 {
            old.push(i64::from(t) - i64::from(a0));
        }
    }
    assert!(new.iter().all(|&k| k >= 5), "client16635_bodiless_passed_over: a boulder took the guard inside its window: {new:?}");
    assert!(new.contains(&5), "client16635_bodiless_passed_over: no boulder took the guard as its window ended: {new:?}");
    assert!(old.iter().any(|&k| k == 3 || k == 4), "met (the vacuity check): no boulder took the guard on + 3 or + 4: {old:?}");
}

/// Since parity r102 for clients 16.402 and 16.635 (met before it; client 15.535.29 keeps met).
#[test]
fn the_shipped_arm_is_client16635_bodiless_passed_over() {
    assert_eq!(
        royalesim::state::Calib::shipped().guard_landing_straight_shot,
        royalesim::state::GuardLandingStraightShot::Client16635BodilessPassedOver
    );
    assert_eq!(config().calib.guard_landing_straight_shot, royalesim::state::GuardLandingStraightShot::Client16635BodilessPassedOver);
}
