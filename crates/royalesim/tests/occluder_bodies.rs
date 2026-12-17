//! pathfinding.OCCLUDER_BODIES = client16635_buildings_table: the bodies whose coming and going makes the ground walkers of their
//! side search again and aim afresh at their next waypoint (state.rs `note_occluder_bodies`, `build_obstacles`,
//! `phase_path16402_for`'s SAMEPATH branch).
//!
//! THE LAW (client 16.635): the side's list of occluding bodies is taken as the tick begins. A body a death or an action made is
//! on it from its first frame + 1, a played one from its first frame; it leaves it on its last frame + 2. When the list changes,
//! every ground walker of the side that asks for a path on that tick searches again, keeps its list if no cell of it changed, and
//! freezes its segment afresh either way.
//!
//! THE SCENE: a blue Knight walking up the right lane, put 30 to the left and to the right of its line in turn before each tick,
//! so a segment frozen afresh shows. A body of his side comes and goes on the other lane. Read: the ticks on which his route
//! stays and his segment changes.
//!
//! WHAT IS PINNED, each over five start ticks so that no reading hides behind a waypoint he passes:
//!   1. a Bomb Tower dead on D: D + 1 (the tower off the list, its bomb on it) and D + 62, the tick after the tick its bomb burst
//!      on; a Giant Skeleton's bomb the same; a Skeleton Barrel's container D + 1 and D + 14; a Rage played on P: P and P + 11;
//!   2. buildings_on_the_board: the tower's death alone (D + 1), and nothing for the other three;
//!   3. a red Bomb Tower's death re-aims no blue Knight; and a Knight stunned over the tick the list changes has missed it;
//!   4. the arm's ledger name, the shipped value, and that the older tables play the old arm;
//!   5. a battle saved while a bottle and a bomb are on the list plays on as it did.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test occluder_bodies`):
//!   * `bomb_arms_no_replan` -- the fused bombs are out of the list: (1) goes red.
//!   * `missed_change_replans` -- a unit that asked for no path on the tick searches when it next walks: (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, OccluderBodies};
use royalesim::Team;
use std::collections::BTreeSet;

const NEW: OccluderBodies = OccluderBodies::Client16635BuildingsTable;
const OLD: OccluderBodies = OccluderBodies::BuildingsOnTheBoard;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

#[derive(Clone, Copy, Debug)]
enum Body {
    BombTower(Team),
    GiantSkeleton,
    SkeletonBarrel,
    Rage,
}

fn battle(arm: OccluderBodies, body: Body) -> (BattleState, royalesim::EntityId, Option<royalesim::EntityId>) {
    let mut cfg = config();
    cfg.calib.occluder_bodies = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", n(14500, 2500), None).expect("the Knight");
    let far = n(3500, 12000);
    let dies = match body {
        Body::BombTower(Team::Blue) => Some(s.scenario_spawn_now(Team::Blue, "BombTower", far, None)),
        Body::BombTower(Team::Red) => Some(s.scenario_spawn_now(Team::Red, "BombTower", n(3500, 20000), None)),
        Body::GiantSkeleton => Some(s.scenario_spawn_now(Team::Blue, "GiantSkeleton", far, None)),
        Body::SkeletonBarrel => Some(s.scenario_spawn_now(Team::Blue, "SkeletonBalloon", far, None)),
        Body::Rage => None,
    };
    (s, knight, dies.map(|d| d.expect("the body's parent")))
}

/// The ticks, counted from the one the body's parent dies on (a Rage: its play's), on which the Knight keeps his route and takes
/// a new segment. `start`: how many ticks he has walked by then. `stun`: the ticks over which a red Zap's stun holds him, if any.
fn reaims(arm: OccluderBodies, body: Body, start: u32) -> Vec<u32> {
    let (mut s, knight, dies) = battle(arm, body);
    let mut out = Vec::new();
    for k in 0..start + 90 {
        let e = s.entity(knight).expect("the Knight lives");
        let (route, seg, y) = (e.route.to_vec(), e.seg_dir, e.pos.y);
        assert!(s.debug_set_pos(knight, Vec2::new((14500 + if k % 2 == 0 { 30 } else { -30 }) * K, y)));
        if let Some(d) = dies.filter(|d| s.entity(*d).is_some()) {
            if k < start {
                let top = s.entity(d).expect("it lives").max_hp;
                assert!(s.debug_set_hp(d, top));
            } else {
                assert!(s.debug_set_hp(d, 0));
            }
        }
        if k == start && dies.is_none() {
            s.spawn_unit(Team::Blue, "Rage", n(3500, 9000), None).expect("the Rage");
        }
        s.tick();
        let e = s.entity(knight).expect("the Knight lives");
        if k >= start && !route.is_empty() && e.route == &route[..] && e.seg_dir != seg {
            out.push(k - start);
        }
    }
    out
}

fn over(arm: OccluderBodies, body: Body) -> Vec<u32> {
    let all: BTreeSet<u32> = (20..25).flat_map(|start| reaims(arm, body, start)).collect();
    all.into_iter().collect()
}

/// (1), (2), (3) Plant: bomb_arms_no_replan.
#[test]
fn a_bomb_a_container_and_a_bottle_aim_the_walkers_of_their_side_afresh_as_they_come_and_go() {
    for (body, new, old) in [
        (Body::BombTower(Team::Blue), vec![1, 62], vec![1]),
        (Body::GiantSkeleton, vec![1, 62], vec![]),
        (Body::SkeletonBarrel, vec![1, 14], vec![]),
        (Body::Rage, vec![0, 11], vec![]),
        (Body::BombTower(Team::Red), vec![], vec![]),
    ] {
        assert_eq!(over(OLD, body), old, "buildings_on_the_board: {body:?}");
        assert_eq!(over(NEW, body), new, "client16635_buildings_table: {body:?}");
    }
}

/// (3) Plant: missed_change_replans.
#[test]
fn a_walker_held_on_the_tick_the_list_changes_misses_it() {
    let (mut s, knight, dies) = battle(NEW, Body::BombTower(Team::Blue));
    let dies = dies.expect("the tower");
    for _ in 0..24 {
        s.tick();
    }
    let y = s.entity(knight).expect("the Knight").pos.y;
    s.spawn_unit(Team::Red, "Zap", Vec2::new(14500 * K, y), None).expect("a red Zap");
    let mut held = 0;
    for k in 0..30 {
        let e = s.entity(knight).expect("the Knight lives");
        let (route, seg, stunned, y) = (e.route.to_vec(), e.seg_dir, e.stun_ms > 0, e.pos.y);
        if stunned {
            held += 1;
            // off his line through the hold, and the tower dies inside it
            assert!(s.debug_set_pos(knight, Vec2::new(14560 * K, y)));
            if held == 3 {
                assert!(s.debug_set_hp(dies, 0));
            }
        }
        s.tick();
        let e = s.entity(knight).expect("the Knight lives");
        assert!(e.route != &route[..] || e.seg_dir == seg, "tick {k} (held {held}): a segment frozen afresh: {seg:?} -> {:?}", e.seg_dir);
    }
    assert!(held >= 6 && s.entity(dies).is_none(), "the scene drifted: held {held} ticks");
}

/// (4)
#[test]
fn the_arm_reads_by_its_ledger_name_and_acts_on_the_tables_of_client_16635_and_newer() {
    assert_eq!(OccluderBodies::from_calibration_name("client16635_buildings_table"), Some(NEW));
    assert_eq!(OccluderBodies::from_calibration_name("buildings_on_the_board"), Some(OLD));
    let mut c = Calib::shipped();
    assert!(c.occluder_bodies == NEW && c.occluders_from_the_table());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.occluders_from_the_table(), "{older:?}");
    }
}

/// (5)
#[test]
fn a_battle_saved_while_the_bodies_are_listed_plays_on() {
    let (mut s, _, dies) = battle(NEW, Body::BombTower(Team::Blue));
    for _ in 0..20 {
        s.tick();
    }
    assert!(s.debug_set_hp(dies.expect("the tower"), 0));
    s.spawn_unit(Team::Blue, "Rage", n(3500, 9000), None).expect("the Rage");
    for _ in 0..10 {
        s.tick();
    }
    let mut l = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("the save does not load: {e}"));
    for k in 0..90 {
        assert_eq!(l.state_hash(), s.state_hash(), "apart {k} ticks after the load");
        s.tick();
        l.tick();
    }
}
