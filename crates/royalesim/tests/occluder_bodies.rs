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
//!   3. a red Bomb Tower's death re-aims no blue Knight; and a Knight frozen over the tick the list changes has missed it;
//!   4. the arm's ledger name, the shipped value, and that the older tables play the old arm;
//!   5. a battle saved while a bottle and a bomb are on the list plays on as it did.
//!
//!   6. a Mighty Miner's bomb dropped on the route of a Knight of his side: on its first frame + 1 the Knight's search finds its
//!      box new and gives him another list of nodes.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test occluder_bodies`):
//!   * `bomb_box_before_the_list` -- an ability's bomb is stamped on the tick it drops, so a tick later nothing is new: (6) goes red.
//!   * `bomb_arms_no_replan` -- the fused bombs are out of the list: (1) goes red.
//!   * `missed_change_replans` -- a unit that asked for no path on the tick searches when it next walks: (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, OccluderBodies};
use royalesim::Team;
use std::collections::BTreeSet;

const NEW: OccluderBodies = OccluderBodies::Client16635BuildingsTable;
const OLD: OccluderBodies = OccluderBodies::BuildingsOnTheBoard;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The 16.635 table under the shipped ledger.
fn config_16635() -> BattleConfig {
    let db = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

#[derive(Clone, Copy, Debug)]
enum Body {
    BombTower(Team),
    GiantSkeleton,
    SkeletonBarrel,
    Rage,
}

fn battle(arm: OccluderBodies, body: Body) -> (BattleState, royalesim::EntityId, Option<royalesim::EntityId>) {
    let mut cfg = config_16635();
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
        let (route, seg, p) = (e.route.to_vec(), e.seg_dir, e.pos);
        assert!(s.debug_set_pos(knight, Vec2::new(p.x + (if k % 2 == 0 { 30 } else { -30 }) * K, p.y)));
        if let Some(d) = dies.filter(|d| s.entity(*d).is_some()) {
            if k < start {
                let top = s.entity(d).expect("it lives").max_hp;
                assert!(s.debug_set_hp(d, top));
            } else {
                // (a building's own drain takes its last hitpoint)
                let building = s.entity(d).expect("it lives").kind.is_building();
                assert!(s.debug_set_hp(d, i32::from(building)));
            }
        }
        if k == start && dies.is_none() {
            s.spawn_unit(Team::Blue, "Rage", n(3500, 9000), None).expect("the Rage");
        }
        s.tick();
        assert!(k < start || !dies.is_some_and(|d| s.entity(d).is_some()), "the scene drifted: the parent outlived its tick");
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

/// A route and the direction of its first segment.
type Aim = (Vec<Vec2>, Vec2);

/// A Knight frozen on his walk and held 60 to the side of his line through the ice; `kill`: a Bomb Tower of his side dies in the
/// hold's last ticks. His route and his segment as it dies, and after each tick from there to the fifth after the ice.
fn frozen(kill: bool) -> (Aim, Vec<Aim>) {
    let (mut s, knight, dies) = battle(NEW, Body::BombTower(Team::Blue));
    let dies = dies.expect("the tower");
    for _ in 0..24 {
        s.tick();
    }
    let p = s.entity(knight).expect("the Knight").pos;
    s.spawn_unit(Team::Red, "Freeze", p, None).expect("a red Freeze");
    let (mut at_death, mut out, mut free) = (None, Vec::new(), 0);
    for _ in 0..200 {
        let e = s.entity(knight).expect("the Knight lives");
        let (aim, held, y) = ((e.route.to_vec(), e.seg_dir), e.stun_ms, e.pos.y);
        if held > 0 {
            assert!(s.debug_set_pos(knight, Vec2::new(14560 * K, y)));
            if held <= 300 && at_death.is_none() {
                at_death = Some(aim);
                assert!(!kill || s.debug_set_hp(dies, 1));
            }
        } else if at_death.is_some() {
            free += 1;
        }
        s.tick();
        if at_death.is_some() {
            let e = s.entity(knight).expect("the Knight lives");
            out.push((e.route.to_vec(), e.seg_dir));
        }
        if free == 5 {
            assert_eq!(s.entity(dies).is_none(), kill, "the scene drifted");
            return (at_death.expect("the hold"), out);
        }
    }
    panic!("the scene drifted: no hold");
}

/// (3) Plant: missed_change_replans.
#[test]
fn a_walker_held_on_the_tick_the_list_changes_misses_it() {
    let ((route, seg), control) = frozen(false);
    assert!(!route.is_empty() && control.last().is_some_and(|a| a.1 == seg), "vacuous: he takes a new segment as the ice ends: {seg:?} {control:?}");
    assert_eq!(frozen(true), ((route, seg), control));
}

/// A blue Mighty Miner held on the right bridge drops his bomb there, on the route of a blue Knight held at (14250, 9000): the
/// tick the bomb is there first, and the ticks on which the Knight's list of nodes becomes another one.
fn lane_bomb() -> (u32, Vec<u32>) {
    let mut cfg = config_16635();
    let deck: Vec<String> = ["MightyMiner", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let (bridge, below) = (n(14142, 15805), n(14250, 9000));
    let miner = s.scenario_spawn_now(Team::Blue, "MightyMiner", bridge, None).expect("the Mighty Miner");
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", below, None).expect("the Knight");
    let (mut first, mut changed) = (None, Vec::new());
    for k in 0..60u32 {
        if k == 30 {
            s.press_ability_button(Team::Blue, 0).expect("the press");
        }
        if first.is_none() {
            assert!(s.debug_set_pos(miner, bridge));
        }
        assert!(s.debug_set_pos(knight, below));
        let old = s.entity(knight).expect("the Knight").route.to_vec();
        s.tick();
        let new = s.entity(knight).expect("the Knight").route.to_vec();
        if first.is_none() && s.entity(miner).is_some_and(|m| m.tunnel_dest.is_some()) {
            first = Some(k);
        }
        if k > 5 && !old.starts_with(&new) && !new.starts_with(&old) {
            changed.push(k);
        }
    }
    (first.expect("the scene drifted: he never went under"), changed)
}

/// (6) Plant: bomb_box_before_the_list.
#[test]
fn a_bomb_dropped_on_a_walkers_route_gives_him_a_new_one_a_tick_later() {
    let (first, changed) = lane_bomb();
    assert!(changed.contains(&(first + 1)) && !changed.contains(&first), "the bomb's first tick {first}, a new list on {changed:?}");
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
    assert!(s.debug_set_hp(dies.expect("the tower"), 1));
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
