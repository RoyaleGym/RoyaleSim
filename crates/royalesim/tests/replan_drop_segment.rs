//! pathfinding.REPLAN_DROP_SEGMENT = client172612006_frozen_at_plan: a unit that plans its route and whose avoidance scan drops
//! that route's next node on the same tick keeps the segment toward the DROPPED node, from the start of the tick (state.rs
//! `phase_path16402_for`, the drop after move16402.rs `avoidance_scan`).
//!
//! MEASURED on client 17.456 (parity r126): an Elixir Golemite born with its first node inside its dying parent's circle shows
//! the segment from its birth point to that node, (-243, 80), and not its heading to the next one, (-218, 132).
//!
//! THE SCENE (tests/avoidance_drop_segment.rs's): Blue Goblins waiting out their deploy stagger as static obstacles, and a Blue
//! Knight put down short of them with no deploy, so his first tick plans his route and drops a node they hold. Knights on a
//! grid of points; those whose first tick drops nothing are passed over.
//!
//! WHAT IS PINNED, on the Knight's first tick with a route:
//!   1. where the arms part, frozen_at_plan's segment is one from his start to a node next to his next one, and frozen_at_step's
//!      the one from his start to his next node; their steps of that tick are the same;
//!   2. the arms read by their ledger names; the shipped value is frozen_at_step.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="replan_drop_segment_at_step"' CARGO_TARGET_DIR=target/plant cargo test --test
//! replan_drop_segment`): the new arm still freezes it at the step: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::SUBTILE_PER_MILLITILE as K;
use royalesim::move16402::segment_dir;
use royalesim::state::{BattleState, Calib, ReplanDropSegment};
use royalesim::Team;

const NEW: ReplanDropSegment = ReplanDropSegment::Client172612006FrozenAtPlan;
const OLD: ReplanDropSegment = ReplanDropSegment::FrozenAtStep;

#[derive(Debug, Clone, PartialEq)]
struct First {
    pos: (i32, i32),
    seg: (i32, i32),
    /// the route after the tick, half-tile cells, goal first
    route: Vec<(i32, i32)>,
}

/// The Knight's first tick with a route, put down at (x, y) (hundredths of a tile) `wait` ticks after the Goblins' play.
fn first(arm: ReplanDropSegment, x: i32, y: i32, wait: usize) -> Option<First> {
    let mut cfg = config();
    cfg.calib.replan_drop_segment = arm;
    under_16635(&mut cfg);
    let mut s = BattleState::new(2, cfg);
    s.spawn_unit(Team::Blue, "Goblins", t(375, 1125), None).expect("play the Goblins");
    for _ in 0..wait {
        s.tick();
    }
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", t(x, y), None).ok()?;
    for _ in 0..3 {
        let from = s.entity(knight)?.pos;
        s.tick();
        let e = s.entity(knight)?;
        if !e.route.is_empty() {
            if from != t(x, y) {
                return None;
            }
            let a = s.arena();
            return Some(First { pos: (e.pos.x / K, e.pos.y / K), seg: (e.seg_dir.x, e.seg_dir.y), route: e.route.iter().map(|p| a.subtile_to_half(*p)).collect() });
        }
    }
    None
}

/// (1) Plant: replan_drop_segment_at_step.
#[test]
fn a_drop_on_the_planning_tick_keeps_the_segment_toward_the_dropped_node() {
    let mut seen = 0;
    for wait in [1, 2, 4] {
        for x in (275..=475).step_by(25) {
            for y in (950..=1100).step_by(25) {
                let (Some(new), Some(old)) = (first(NEW, x, y, wait), first(OLD, x, y, wait)) else { continue };
                assert_eq!(new.pos, old.pos, "({x}, {y}) + {wait}: the step of the planning tick");
                // a node popped by the reached test refreezes the segment from the end of the tick in either arm
                if new.seg == old.seg || new.route != old.route {
                    continue;
                }
                let start = (x * 10, y * 10);
                let next = *new.route.last().unwrap();
                let to = |c: (i32, i32)| segment_dir(start.0, start.1, (c.0 * 500 + 250, c.1 * 500 + 250));
                assert_eq!(old.seg, to(next), "({x}, {y}) + {wait}: the old arm's segment");
                let near = (-3..=3).any(|dx| (-3..=3).any(|dy| (dx, dy) != (0, 0) && to((next.0 + dx, next.1 + dy)) == new.seg));
                assert!(near, "({x}, {y}) + {wait}: {new:?} is no node's beside the next one");
                seen += 1;
            }
        }
    }
    assert!(seen >= 1, "the scene drifted: no drop on a planning tick");
}

/// (2)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(ReplanDropSegment::from_calibration_name("client172612006_frozen_at_plan"), Some(NEW));
    assert_eq!(ReplanDropSegment::from_calibration_name("frozen_at_step"), Some(OLD));
    assert_eq!(Calib::shipped().replan_drop_segment, NEW);
}
