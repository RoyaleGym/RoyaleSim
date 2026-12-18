//! THE TARGET PHASE A HIT'S STUN STILL LETS RUN (status.REFLECT_HOLD_START = client16635_one_more_visit; state.rs
//! `phase_target_with`, `land_reflect_stun`, combat.rs `swing_goes_on`), on the 16.635 table, level 11.
//!
//! THE LAW, read on recorded 16.635 battles: a stun a hit delivers on tick H, an Electro Giant's reflect among them, leaves its
//! victim the whole Target phase of H + 1. Its load timer runs 50 (121 of 121 reflected units: progress 1200 and load timer 650
//! where the engine read 700), and a swing whose target stands past the attack's reach then ends, progress 0 (17 of 17, about
//! 110 inside it kept theirs). From H + 2 both stand to the release.
//!
//! THE SCENE: a blue Knight held 2,400 from a red Electro Giant strikes it on H and is reflected. WHAT IS PINNED:
//!   1. the Giant held there: the load timer runs once, on H + 1, and stands from H + 2 to the release; the progress stands
//!      throughout. Under at_once the load timer stands from H + 1;
//!   2. the Giant put 2,600 off before H + 1: progress 0 on H + 1; under at_once it stands through the stun. Both arms are
//!      read with movement.HELD_FIRST_TICK_ROUTE = plans_on_release: its shipped arm ends that same swing on H + 1 on its own
//!      (an attack a held unit was in whose target stands out of reach is over), whichever arm this rule plays;
//!   3. a red Knight in the blue one's reach beside the Giant that went: the swing goes on at him, and the progress stands;
//!   4. the ledger ships the arm, and the two older tables play at_once.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! reflect_hold_start`): reflect_load_stands_at_once -> (1), (2) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, HeldFirstTickRoute, ReflectHoldStart};
use royalesim::Team;

const NEW: ReflectHoldStart = ReflectHoldStart::Client16635OneMoreVisit;
const OLD: ReflectHoldStart = ReflectHoldStart::AtOnce;
/// movement.HELD_FIRST_TICK_ROUTE, the shipped arm and the one that leaves a held unit's swing to this rule alone.
const PLANS: HeldFirstTickRoute = HeldFirstTickRoute::Client16635Plans;
const NO_PLAN: HeldFirstTickRoute = HeldFirstTickRoute::PlansOnRelease;

type P = (i32, i32);

fn n(p: P) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// (progress, load timer, stunned) of the Knight on H and after each later tick to his release, the Giant on `after` from H + 1
/// on, a second red Knight beside him when `second`, movement.HELD_FIRST_TICK_ROUTE on `route`.
fn struck(arm: ReflectHoldStart, route: HeldFirstTickRoute, after: P, second: bool) -> Vec<(i32, i32, bool)> {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.reflect_hold_start = arm;
    cfg.calib.held_first_tick_route = route;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    let (k_at, g_at, r_at) = ((9000, 12000), (9000, 14400), (10500, 11500));
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", n(k_at), None).expect("the Knight");
    let giant = s.scenario_spawn_now(Team::Red, "ElectroGiant", n(g_at), None).expect("the Electro Giant");
    let mut other = None;
    let mut out: Vec<(i32, i32, bool)> = Vec::new();
    for _ in 0..200 {
        for (id, p) in [(knight, k_at), (giant, if out.is_empty() { g_at } else { after })] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_pos(id, n(p)) && s.debug_set_hp(id, top));
        }
        if let Some(o) = other {
            let top = s.entity(o).map_or(0, |e| e.max_hp);
            assert!(s.debug_set_pos(o, n(r_at)) && s.debug_set_hp(o, top));
        }
        s.tick();
        let e = s.entity(knight).expect("the Knight");
        let stunned = e.stun_ms > 0;
        if out.is_empty() && !stunned {
            continue;
        }
        out.push((e.attack_ms, e.attack_load_ms, stunned));
        if !stunned {
            return out;
        }
        if out.len() == 1 && second {
            other = Some(s.scenario_spawn_now(Team::Red, "Knight", n(r_at), None).expect("the red Knight"));
        }
    }
    panic!("the scene drifted: no reflect, or no release: {out:?}");
}

/// (1) Plant: reflect_load_stands_at_once.
#[test]
fn the_load_timer_of_a_reflected_unit_runs_once_more() {
    let f = struck(NEW, PLANS, (9000, 14400), false);
    let ((p, load, _), held) = (f[0], &f[1..f.len() - 1]);
    assert!(p > 0 && load > 100 && held.len() > 5, "the scene drifted: {f:?}");
    assert!(held.iter().all(|x| (x.0, x.1) == (p, load - 50)), "client16635_one_more_visit: {f:?}");
    let f = struck(OLD, PLANS, (9000, 14400), false);
    assert!(f[1..f.len() - 1].iter().all(|x| (x.0, x.1) == (f[0].0, f[0].1)), "at_once: {f:?}");
}

/// (2) Plant: reflect_load_stands_at_once.
#[test]
fn a_swing_whose_target_has_left_its_reach_ends_on_the_tick_after_the_hit() {
    let f = struck(NEW, NO_PLAN, (9000, 17000), false);
    assert!(f[0].0 > 0 && f[1..f.len() - 1].iter().all(|x| (x.0, x.1) == (0, f[0].1 - 50)), "client16635_one_more_visit: {f:?}");
    let f = struck(OLD, NO_PLAN, (9000, 17000), false);
    assert!(f[..f.len() - 1].iter().all(|x| x.0 == f[0].0), "at_once: {f:?}");
}

/// (3)
#[test]
fn the_swing_goes_on_at_another_enemy_in_its_reach() {
    let f = struck(NEW, PLANS, (9000, 17000), true);
    assert!(f[0].0 > 0 && f[..f.len() - 1].iter().all(|x| x.0 == f[0].0), "client16635_one_more_visit: {f:?}");
}

/// (4)
#[test]
fn the_ledger_ships_the_arm_and_the_older_tables_play_at_once() {
    assert_eq!(ReflectHoldStart::from_calibration_name("client16635_one_more_visit"), Some(NEW));
    assert_eq!(ReflectHoldStart::from_calibration_name("at_once"), Some(OLD));
    let mut c = Calib::shipped();
    assert_eq!(c.reflect_hold_start, NEW);
    for (table, on) in [
        (CardTable::Client160635007Nov03, true),
        (CardTable::Client172612006, true),
        (CardTable::Client172612006Dec07, true),
        (CardTable::Client15535, false),
        (CardTable::Client160402017Install, false),
    ] {
        c.card_table = table;
        assert_eq!(c.hit_hold_visits(), on, "{table:?}");
    }
}
