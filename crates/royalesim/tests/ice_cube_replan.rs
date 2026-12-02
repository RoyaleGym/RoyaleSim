//! pathfinding.ICE_CUBE_REPLAN: a Hero Ice Wizard's cube arms its own side's friendly-occluder replan (state.rs
//! `build_obstacles`, the epoch and `Scratch::cube_key`; `phase_path16402_for`'s SAMEPATH branch).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): the own
//! side's ground walkers that keep their list re-freeze their segment from the start-of-tick position toward the kept
//! next waypoint on the cube's first frame + 1 and on its last frame + 2, and on no tick next to those; the other side's
//! walkers and the own side's fliers do not.
//!
//! THE SCENE (tests/hero_ice_wizard.rs's press, moved to the right lane): a red Knight 4000 ahead of a blue Hero Ice
//! Wizard on (14500, 9000), marked by the hero's first shot; the press fires behind it. Blue Barbarians put down on
//! (3500, 9000) at tick 75 walk up the left lane, pushing each other off their segment lines, through the cube's life.
//! No building comes or goes while they walk.
//!
//! WHAT IS PINNED, per Barbarian, on every tick its route stays the same (a "hold"):
//!   1. the shipped client16635_occluder_box (the Barbarians walk the other lane, so the cube's box leaves their routes as
//!      they were): some holds change the segment, each on the tick after the cube's first frame or two ticks after its
//!      last, each to the direction from the start-of-tick position toward the kept next waypoint;
//!   2. the shipped arm is client16635_occluder_box (parity r106), which keeps this law and stamps the cube's box
//!      (tests/ice_cube_occluder.rs). client16635_ground_replan, the cube that stamped no box (parity r102 to r106), was
//!      removed in RoyaleSim 0.1.65.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test ice_cube_replan`):
//!   * `ice_cube_arms_no_replan` -- the cube arms nothing: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::move16402::segment_dir;
use royalesim::state::{BattleConfig, BattleState, CardTable, IceCubeHeroDeath, IceCubeReplan, SamepathSegment};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["IceWizard", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
const HERO: &str = "IceWizard_hero";
const CUBE: &str = "IceWizardHero_IceCube";
/// The hero's point, on blue's right lane: the red Knight ahead of it is out of the Barbarians' sight.
const AT: (i32, i32) = (14500, 9000);
/// The tick the Barbarians are put down: walking, still in their formation, when the cube comes.
const BARBARIANS_AT: u32 = 75;
const TICKS: u32 = 300;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A point's native millitiles.
fn native(p: Vec2) -> (i32, i32) {
    (p.x.div_euclid(K), p.y.div_euclid(K))
}

fn centre(cell: (i32, i32)) -> (i32, i32) {
    (cell.0 * 500 + 250, cell.1 * 500 + 250)
}

#[derive(Clone, PartialEq, Debug)]
struct Row {
    tick: u32,
    pos: (i32, i32),
    /// half-tile cells, goal first: the last one is the next waypoint
    route: Vec<(i32, i32)>,
    seg: (i32, i32),
}

/// What the scene recorded: per Barbarian, one row per tick it lived (after the tick), and the cube's first and last
/// frames.
struct Run {
    rows: Vec<Vec<Row>>,
    first: Option<u32>,
    last: Option<u32>,
}

/// One tick, then the Barbarians' rows and the cube's frames.
fn step(s: &mut BattleState, ids: &[EntityId], run: &mut Run) {
    s.tick();
    let tick = s.tick_count() - 1;
    let a = s.arena();
    for (k, id) in ids.iter().enumerate() {
        if let Some(e) = s.entity(*id) {
            let route = e.route.iter().map(|p| a.subtile_to_half(*p)).collect();
            run.rows[k].push(Row { tick, pos: native(e.pos), route, seg: (e.seg_dir.x, e.seg_dir.y) });
        }
    }
    if !find_live(s, Team::Blue, CUBE).is_empty() {
        if run.first.is_none() {
            run.first = Some(tick);
        }
        run.last = Some(tick);
    }
}

fn scene(arm: IceCubeReplan) -> Run {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    cfg.calib.ice_cube_replan = arm;
    cfg.calib.samepath_segment = SamepathSegment::ClientRestarted;
    // spawner.ICE_CUBE_HERO_DEATH = cube_comes: the hero is killed after the find, so no shot of its lands.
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
    let mut run = Run { rows: Vec::new(), first: None, last: None };
    let mut ids: Vec<EntityId> = Vec::new();
    let kat = n(AT.0, AT.1 + 4000);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kat, None).expect("the Knight");
    s.spawn_unit(Team::Blue, HERO, n(AT.0, AT.1), None).expect("the hero");
    step(&mut s, &ids, &mut run);
    let hero = find_live(&s, Team::Blue, HERO)[0].id;
    // the hero held on AT past the opening lockout; the Barbarians put down on the way
    while s.tick_count() < 95 {
        if s.tick_count() == BARBARIANS_AT {
            s.spawn_unit(Team::Blue, "Barbarians", n(3500, 9000), None).expect("the Barbarians");
        }
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        step(&mut s, &ids, &mut run);
        if ids.is_empty() && s.tick_count() > BARBARIANS_AT {
            ids = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::Troop && e.card != HERO && e.card != CUBE).map(|e| e.id).collect();
            assert!(ids.len() >= 2, "the scene drifted: {} Barbarians", ids.len());
            run.rows = vec![Vec::new(); ids.len()];
        }
    }
    // the Knight held until the hero's first hit marks it
    let hp0 = s.entity(knight).expect("the Knight").hp;
    let mut hit = false;
    for _ in 0..120 {
        assert!(s.debug_set_pos(knight, kat));
        step(&mut s, &ids, &mut run);
        if s.entity(knight).expect("the Knight").hp < hp0 {
            hit = true;
            break;
        }
    }
    assert!(hit, "the scene drifted: the hero's shot never marked the Knight");
    assert!(s.debug_set_pos(knight, kat));
    s.press_ability_button(Team::Blue, 0).expect("the press");
    step(&mut s, &ids, &mut run); // the find
    assert!(s.debug_set_hp(hero, 0), "the hero killed after the find");
    // The walkers are set 150 sideways on the tick the cube first stands and on the tick after it goes (their rows' points
    // with them, the next tick's start-of-tick points), so a re-freeze on the next tick changes their segments.
    let (mut seen, mut gone) = (false, false);
    while s.tick_count() < TICKS {
        step(&mut s, &ids, &mut run);
        let live = !find_live(&s, Team::Blue, CUBE).is_empty();
        if (live && !seen) || (!live && seen && !gone) {
            if live {
                seen = true;
            } else {
                gone = true;
            }
            for (k, id) in ids.iter().enumerate() {
                let Some(p) = s.entity(*id).map(|e| e.pos) else { continue };
                let to = Vec2::new(p.x + 150 * K, p.y);
                assert!(s.debug_set_pos(*id, to));
                if let Some(r) = run.rows[k].last_mut() {
                    r.pos = native(to);
                }
            }
        }
    }
    run
}

/// One restart: (Barbarian, its tick, segment before, segment after, the start-of-tick refreeze).
type Restart = (usize, u32, (i32, i32), (i32, i32), (i32, i32));

/// Every hold that changed the segment: two rows on consecutive ticks, the route the same and not empty, the segment
/// not.
fn restarts(rows: &[Vec<Row>]) -> Vec<Restart> {
    let mut out = Vec::new();
    for (k, one) in rows.iter().enumerate() {
        for pair in one.windows(2) {
            let (before, after) = (&pair[0], &pair[1]);
            if after.tick != before.tick + 1 || before.route.is_empty() || after.route != before.route {
                continue;
            }
            if before.seg == (0, 0) || after.seg == before.seg {
                continue;
            }
            let start = segment_dir(before.pos.0, before.pos.1, centre(*after.route.last().expect("not empty")));
            out.push((k, after.tick, before.seg, after.seg, start));
        }
    }
    out
}

/// (1) Plant: ice_cube_arms_no_replan.
#[test]
fn the_cube_restarts_the_walkers_segments_on_its_first_frame_plus_1_or_last_plus_2() {
    let run = scene(IceCubeReplan::Client16635OccluderBox);
    let (first, last) = (run.first.expect("the scene drifted: no cube"), run.last.expect("the scene drifted: no cube"));
    assert!(last + 3 < TICKS, "the scene drifted: the cube stood to the end ({first}..{last})");
    let got = restarts(&run.rows);
    assert!(!got.is_empty(), "no Barbarian's segment restarted when the cube came or went ({first}..{last})");
    let off: Vec<_> = got.iter().filter(|r| r.1 != first + 1 && r.1 != last + 2).collect();
    assert!(off.is_empty(), "a restart off the cube's first frame + 1 ({}) and last frame + 2 ({}): {off:?}", first + 1, last + 2);
    let bent: Vec<_> = got.iter().filter(|r| r.3 != r.4).collect();
    assert!(bent.is_empty(), "a restart did not refreeze from the start-of-tick position: {bent:?}");
}

/// Since parity r106 for clients 16.402 and 16.635 (client16635_ground_replan from parity r102, removed in RoyaleSim
/// 0.1.65): the arm that keeps this replan law and stamps the cube's box (tests/ice_cube_occluder.rs).
#[test]
fn the_shipped_arm_is_client16635_occluder_box() {
    assert_eq!(
        royalesim::state::Calib::shipped().ice_cube_replan,
        royalesim::state::IceCubeReplan::Client16635OccluderBox
    );
    assert_eq!(config().calib.ice_cube_replan, royalesim::state::IceCubeReplan::Client16635OccluderBox);
}
