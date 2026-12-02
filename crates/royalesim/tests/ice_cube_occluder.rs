//! pathfinding.ICE_CUBE_REPLAN = client16635_occluder_box: a standing Hero Ice Wizard cube is an occluder of the path grid
//! as a building is (its row sets IsOccluder): a box of its CollisionRadius about its point at the building cost (state.rs
//! `build_obstacles`, `Scratch::cube_occluders`, `Grid16402::refresh`).
//!
//! THE LAW, measured on client 16.635 (parity r106, the oracle's il-mg-16635 set): on the cube's first frame + 1, the replan
//! its epoch arms, a walker whose route ran through the cube's cells takes a new route around them (53d97258 t721: a Skeleton
//! of the cube's side took a 3-node route west around the cube; the engine had kept its route through the cells). Scored
//! over the 450 battles: the first divergence later in 11, earlier in none.
//!
//! THE SCENE (tests/ice_cube_replan.rs's press): a red Knight 4000 ahead of a blue Hero Ice Wizard on (14500, 9000), marked
//! by the hero's first shot; the press puts the cube down behind the Knight (its x, its y + radius + 1000), on blue's right
//! lane. A blue Giant held on (14500, 11000) until the press, then walking north up the lane toward the red tower, its
//! route through the cube's cells while the cube is not there.
//!
//! WHAT IS PINNED (the Giant's walk is a polyline from its point through its route's waypoints, next one first):
//!   1. on the cube's first frame the Giant's walk crosses the cube's box (the scene's own check);
//!   2. client16635_occluder_box: from the cube's first frame + 1 to its last frame, the Giant's walk never crosses the box,
//!      and its route on the first frame + 1 is a new one.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test ice_cube_occluder`):
//!   * `ice_cube_stamps_no_box` -- the cube is in the epoch and stamps nothing: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::path16402::occlusion_box;
use royalesim::state::{BattleConfig, BattleState, CardTable, IceCubeHeroDeath, IceCubeReplan, SamepathSegment};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["IceWizard", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
const HERO: &str = "IceWizard_hero";
const CUBE: &str = "IceWizardHero_IceCube";
/// The hero's point, on blue's right lane.
const AT: (i32, i32) = (14500, 9000);
/// The Giant's point, held there until the press.
const GIANT_AT: (i32, i32) = (14500, 11000);
const TICKS: u32 = 320;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A point's native millitiles.
fn native(p: Vec2) -> (i32, i32) {
    (p.x.div_euclid(K), p.y.div_euclid(K))
}

/// The Giant after one tick: its point and its route (native, goal first: the last one is the next waypoint).
#[derive(Clone, PartialEq, Debug)]
struct Row {
    tick: u32,
    pos: (i32, i32),
    route: Vec<(i32, i32)>,
}

/// What the scene recorded: the Giant's rows, the cube's first and last frames, and the cube's box (native, half-open:
/// x0 <= x < x1, y0 <= y < y1).
struct Run {
    rows: Vec<Row>,
    first: Option<u32>,
    last: Option<u32>,
    cube_box: Option<(i32, i32, i32, i32)>,
}

impl Row {
    /// Does the walk (the point, then each waypoint, next first) cross the box? Read at most 25 native apart along each leg.
    fn crosses(&self, b: (i32, i32, i32, i32)) -> bool {
        let mut pts = vec![self.pos];
        pts.extend(self.route.iter().rev().copied());
        pts.windows(2).any(|w| {
            let (a, z) = (w[0], w[1]);
            let steps = ((z.0 - a.0).abs().max((z.1 - a.1).abs()) / 25).max(1) as i64;
            (0..=steps).any(|k| {
                let x = a.0 + ((z.0 - a.0) as i64 * k / steps) as i32;
                let y = a.1 + ((z.1 - a.1) as i64 * k / steps) as i32;
                x >= b.0 && x < b.1 && y >= b.2 && y < b.3
            })
        })
    }
}

fn step(s: &mut BattleState, giant: EntityId, run: &mut Run) {
    s.tick();
    let tick = s.tick_count() - 1;
    if let Some(e) = s.entity(giant) {
        run.rows.push(Row { tick, pos: native(e.pos), route: e.route.iter().map(|p| native(*p)).collect() });
    }
    if let Some(c) = find_live(s, Team::Blue, CUBE).first() {
        if run.first.is_none() {
            run.first = Some(tick);
            let (x, y) = native(c.pos);
            let a = s.arena();
            let (c0, c1, r0, r1) = occlusion_box(x, y, c.radius / K, c.radius / K, a.cols, a.rows).expect("the cube's box is on the grid");
            run.cube_box = Some((c0 * 500, (c1 + 1) * 500, r0 * 500, (r1 + 1) * 500));
        }
        run.last = Some(tick);
    }
}

fn scene(arm: IceCubeReplan) -> Run {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    cfg.calib.ice_cube_replan = arm;
    cfg.calib.samepath_segment = SamepathSegment::ClientRestarted;
    // the hero is killed after the find, so no shot of its lands on the frozen Knight
    cfg.calib.ice_cube_hero_death = IceCubeHeroDeath::Client16635DeathWindow;
    let deck: Vec<String> = DECK.iter().map(|d| d.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let mut run = Run { rows: Vec::new(), first: None, last: None, cube_box: None };
    let kat = n(AT.0, AT.1 + 4000);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kat, None).expect("the Knight");
    s.spawn_unit(Team::Blue, HERO, n(AT.0, AT.1), None).expect("the hero");
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", n(GIANT_AT.0, GIANT_AT.1), None).expect("the Giant");
    let gat = n(GIANT_AT.0, GIANT_AT.1);
    step(&mut s, giant, &mut run);
    let hero = find_live(&s, Team::Blue, HERO)[0].id;
    // the hero and the Giant held past the opening lockout
    while s.tick_count() < 95 {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        assert!(s.debug_set_pos(giant, gat));
        assert!(s.debug_set_pos(knight, kat));
        step(&mut s, giant, &mut run);
    }
    // the Knight held until the hero's first hit marks it
    let hp0 = s.entity(knight).expect("the Knight").hp;
    let mut hit = false;
    for _ in 0..120 {
        assert!(s.debug_set_pos(knight, kat));
        assert!(s.debug_set_pos(giant, gat));
        step(&mut s, giant, &mut run);
        if s.entity(knight).expect("the Knight").hp < hp0 {
            hit = true;
            break;
        }
    }
    assert!(hit, "the scene drifted: the hero's shot never marked the Knight");
    assert!(s.debug_set_pos(knight, kat));
    assert!(s.debug_set_pos(giant, gat));
    s.press_ability_button(Team::Blue, 0).expect("the press");
    step(&mut s, giant, &mut run); // the find
    assert!(s.debug_set_hp(hero, 0), "the hero killed after the find");
    while s.tick_count() < TICKS && s.entity(giant).is_some() {
        step(&mut s, giant, &mut run);
    }
    run
}

fn row(run: &Run, tick: u32) -> &Row {
    run.rows.iter().find(|r| r.tick == tick).unwrap_or_else(|| panic!("the scene drifted: no Giant row on tick {tick}"))
}

/// (1) and (2). Plant: ice_cube_stamps_no_box.
#[test]
fn under_client16635_occluder_box_a_walker_routes_around_a_standing_cube_from_its_first_frame_plus_1() {
    let run = scene(IceCubeReplan::Client16635OccluderBox);
    let (first, last) = (run.first.expect("the scene drifted: no cube"), run.last.expect("the scene drifted: no cube"));
    let b = run.cube_box.expect("the cube's box");
    let before = row(&run, first);
    assert!(before.crosses(b), "the scene drifted: the Giant's walk misses the cube's box {b:?} on its first frame {first}: {before:?}");
    let after = row(&run, first + 1);
    assert_ne!(after.route, before.route, "the Giant kept its route through the cube's box {b:?} on its first frame + 1: {after:?}");
    let through: Vec<&Row> = run.rows.iter().filter(|r| r.tick > first && r.tick <= last && r.crosses(b)).collect();
    assert!(through.is_empty(), "the Giant's walk crosses the standing cube's box {b:?} (frames {first}..={last}): {through:?}");
}

/// The arm reads by its ledger name; the cube that stamped no box, client16635_ground_replan, is refused by name (removed
/// in RoyaleSim 0.1.65, src/removed_arms.rs).
#[test]
fn client16635_occluder_box_reads_by_its_ledger_name() {
    assert_eq!(IceCubeReplan::from_calibration_name("client16635_occluder_box"), Some(IceCubeReplan::Client16635OccluderBox));
    assert_eq!(IceCubeReplan::from_calibration_name("client16635_ground_replan"), None);
    let o: std::collections::BTreeMap<String, String> =
        [("pathfinding.ICE_CUBE_REPLAN".to_string(), "\"client16635_ground_replan\"".to_string())].into_iter().collect();
    let e = royalesim::state::Calib::shipped_with_overrides(&o).expect_err("the removed arm loaded");
    assert!(e.contains("RoyaleSim 0.1.65") && e.contains("client16635_occluder_box"), "{e}");
}
