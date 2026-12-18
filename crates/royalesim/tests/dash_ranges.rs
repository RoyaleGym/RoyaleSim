//! The two ranges of a dash, on client 16.635's table (state.rs `phase_path16402_for`, the dash).
//!
//! WHAT IS PINNED:
//!   1. combat.DASH_MIN_RANGE_TEST = client16635_every_tick: a Bandit whose target stood inside DashMinRange as she first saw it
//!      begins her stand once it no longer does; under first_sight she never does;
//!   2. combat.DASH_GOAL_END = client16635_less_than_a_step: of dashes at a target put a little farther off as each begins (so it
//!      stands past her reach from her goal), some end a half step earlier than under on_the_goal, and those within 500 of her reach
//!      strike it.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test dash_ranges`):
//! `dash_min_range_once` (1), `dash_runs_onto_goal` (2).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, DashGoalEnd, DashMinRangeTest};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Does a Bandit dash at a Giant she first sees 4000 off (DashMinRange 3500 and both radii are more) and who is 5500 off from the fourth
/// tick on?
fn dashes(arm: DashMinRangeTest) -> bool {
    let mut cfg = config_16635();
    cfg.calib.dash_min_range_test = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let bandit = s.scenario_spawn_now(Team::Blue, "Assassin", n(9250, 8000), None).expect("the Bandit");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(9250, 12000), None).expect("the Giant");
    for k in 0..40 {
        let p = s.entity(bandit).expect("the Bandit").pos;
        let at = if k < 3 { n(9250, 12000) } else { n(9250, 13500) };
        assert!(s.debug_set_pos(giant, at) && s.debug_set_hp(giant, 3000));
        s.tick();
        if s.entity(bandit).expect("the Bandit").pos.dist(p) / K > 300 {
            return true;
        }
    }
    false
}

/// (1) Plant: dash_min_range_once.
#[test]
fn a_bandit_stands_for_her_dash_once_her_target_is_far_enough() {
    assert!(dashes(DashMinRangeTest::Client16635EveryTick));
    assert!(!dashes(DashMinRangeTest::FirstSight), "first_sight: the scene drifted");
}

/// The length of each tick's dash at a red Knight 4800 up the arena, put `away` farther up as her dash begins (her goal is fixed
/// as it begins), and whether she struck him.
fn dash(arm: DashGoalEnd, dx: i32, away: i32) -> (Vec<i32>, bool) {
    let mut cfg = config_16635();
    cfg.calib.dash_goal_end = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let mut foe_at = n(9250 + dx, 12800);
    let bandit = s.scenario_spawn_now(Team::Blue, "Assassin", n(9250, 8000), None).expect("the Bandit");
    let foe = s.scenario_spawn_now(Team::Red, "Knight", foe_at, None).expect("a Knight");
    let top = s.entity(foe).expect("the Knight").max_hp;
    let (mut out, mut struck) = (Vec::new(), false);
    for _ in 0..60 {
        let p = s.entity(bandit).expect("the Bandit").pos;
        assert!(s.debug_set_pos(foe, foe_at) && s.debug_set_hp(foe, top));
        s.tick();
        let step = (s.entity(bandit).expect("the Bandit").pos.dist(p) / K) as i32;
        if !out.is_empty() || step > 200 {
            struck |= s.entity(foe).is_some_and(|e| e.hp < top);
        }
        if step > 200 {
            if out.is_empty() {
                foe_at = foe_at.add(n(0, away));
            }
            out.push(step);
        } else if !out.is_empty() {
            break;
        }
    }
    (out, struck)
}

/// (2) Plant: dash_runs_onto_goal.
#[test]
fn a_dash_ends_when_its_goal_is_less_than_a_step_off() {
    let (mut same, mut short, mut struck) = (0, 0, 0);
    for away in (700..=1300).step_by(50) {
        for dx in (-600..=600).step_by(300) {
            let (new, old) = (dash(DashGoalEnd::Client16635LessThanAStep, dx, away), dash(DashGoalEnd::OnTheGoal, dx, away));
            assert!(!new.0.is_empty(), "({dx}, {away}): the scene drifted: no dash");
            if new == old {
                same += 1;
            } else {
                let (a, b): (i32, i32) = (new.0.iter().sum(), old.0.iter().sum());
                assert!(a < b && (new.1 || !old.1), "({dx}, {away}): {new:?} against {old:?}");
                short += 1;
                struck += new.1 as i32;
            }
        }
    }
    assert!(short > 0 && struck > 0, "{short} of {} dashes end short, {struck} of them struck", same + short);
}

#[test]
fn the_arms_ship_for_client_16635_and_newer() {
    let mut c = Calib::shipped();
    assert!(c.dash_min_range_every_tick() && c.dash_ends_short_of_goal());
    c.card_table = CardTable::Client15535;
    assert!(!c.dash_min_range_every_tick() && !c.dash_ends_short_of_goal());
}
