//! THE EVO LUMBERJACK'S GHOST (tools/extract_cards.py `rage_ghost_block`; card.rs `RageGhostDef`,
//! RAGE_GHOST_APPEAR_TICKS, RAGE_GHOST_LAPSE_EXTRA_TICKS; state.rs `RageGhostRun`, `rage_ghost_release`,
//! `rage_ghost_bind`, `rage_ghost_pass`), at level 11.
//!
//! THE MEASUREMENTS (client 15.535.29; Oracle's sp-lumber-fight-s0, -arrows-s0, -tower-s0 and -base-s0; D the tick the
//! Lumberjack is gone): the ghost first seen D+12 on his death point at 2 hitpoints, deploying 20 frames; standing on
//! the Rage's point its last frame is its first + 109; flying off (2860 from the point at its first + 60, 3574 at + 66)
//! its last frame is its first + 84; the base Lumberjack leaves none.
//!
//! ITS IgnoreBuff (item 283; the ghost's row lists Rage): the Rage it stands in never speeds it. Client 15.535.29: in
//! his death Rage its walking steps were 125 or less 67 of 67 (the engine's 155-156 before the fix) and its attack
//! progress +50 a tick 261 of 261 (sp-lumber-fight-s0, sp-form-RageBarbarian-evo-s0).
//!
//! THE 17.456 TABLE (client 17.456): the ghost's row still lists IgnoreBuff Rage, and the table adds the Barbarian King's
//! BarbarianKing_Rage_Buff (Base Rage: the Rage's columns, a row of its own). Each row keeps a buff index of its own
//! (card.rs `BuffTable::sigs`), so the form loads on the 16.635 and the 17.456 tables alike, its ghost ignores the Rage
//! alone, and the King's rage is another index; on the 17.456 table the ghost walks at its own speed inside his Rage too.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_lumberjack`): ghost_lapses_early (`under_client16635_its_ghost_out_of_the_rage_goes_a_tick_later` red), rage_ghost_never,
//! rage_ghost_never_killed, ghost_ignore_buffs_unread, ignored_buff_merges_by_value
//! (`its_form_loads_on_the_16635_and_17456_tables_its_ghost_ignoring_the_rage_alone` and
//! `on_the_17456_table_its_ghost_walks_at_its_own_speed_inside_his_rage` go red: the 17.456 form is refused),
//! ghost_centre_reached (`on_the_17456_table_the_rage_reaches_its_ghosts_body_and_holds_it_20_ticks` and
//! `on_the_17456_table_a_ghost_walking_out_goes_20_ticks_after_the_last_pulse_at_its_body` red).
//!
//! status.RAGE_GHOST_LAPSE = client172612006_body_reached (client 17.456, 6 of 6 recorded ghosts): a pulse reaches the ghost
//! within the Rage's 3000 + its own radius (500), and the ghost is gone 20 ticks (the Rage's BuffTime) after the last one.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb, FORM_EVOLUTION};
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, RageGhostLapse};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A point's distance from another, native.
fn dist(a: Vec2, b: Vec2) -> i64 {
    let (dx, dy) = (((a.x - b.x) / K) as i64, ((a.y - b.y) / K) as i64);
    isqrt(dx * dx + dy * dy)
}

const AT: (i32, i32) = (9000, 12500);
const GHOST: &str = "RageBarbarianEvoGhost";

/// The 17.456 table under its client's arms (tests/common `calib_for_table`).
fn config_17456() -> BattleConfig {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

fn battle(mut cfg: BattleConfig) -> BattleState {
    cfg.decks = [vec!["RageBarbarian".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    // Blue's princess towers down (its king wakes; its reach stops short of y 12000): no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s
}

/// `unit` put at AT on 1 hitpoint with a red Knight held 1200 ahead, until the Knight's blow kills it: the battle, the
/// Knight and D (the first tick it is gone).
fn killed(unit: &str) -> (BattleState, EntityId, u32) {
    killed_on(config(), unit)
}

/// `killed` on the table of `cfg`.
fn killed_on(cfg: BattleConfig, unit: &str) -> (BattleState, EntityId, u32) {
    let mut s = battle(cfg);
    let (at, k_at) = (n(AT.0, AT.1), n(AT.0, AT.1 + 1200));
    s.spawn_unit(Team::Blue, unit, at, None).expect("the Lumberjack");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", k_at, None).expect("the Knight");
    s.tick();
    let lj = find_live(&s, Team::Blue, unit).first().expect("the Lumberjack").id;
    for _ in 0..200 {
        assert!(s.debug_set_pos(lj, at));
        assert!(s.debug_set_pos(knight, k_at));
        assert!(s.debug_set_hp(lj, 1));
        s.tick();
        if s.entity(lj).is_none() {
            let died = s.tick_count() - 1;
            return (s, knight, died);
        }
    }
    panic!("{unit}: not killed in 200 ticks");
}

/// Each tick from D: the ghost's point and whether it deploys, while `hold` puts it back on AT (None: no ghost).
fn ghost_rows(s: &mut BattleState, knight: EntityId, ticks: u32, hold: bool) -> Vec<(u32, Option<(Vec2, bool)>)> {
    let mut rows = Vec::new();
    for _ in 0..ticks {
        // The Knight out of the scene: far off on red's side, held there.
        assert!(s.debug_set_pos(knight, n(3500, 28000)));
        if hold {
            if let Some(g) = find_live(s, Team::Blue, GHOST).first().map(|e| e.id) {
                assert!(s.debug_set_pos(g, n(AT.0, AT.1)));
            }
        }
        s.tick();
        let g = find_live(s, Team::Blue, GHOST).first().map(|e| (e.pos, e.deploying));
        rows.push((s.tick_count() - 1, g));
    }
    rows
}

#[test]
fn its_ghost_appears_on_his_death_point_twelve_ticks_on_and_lives_110_ticks_on_the_rage() {
    let (mut s, knight, d) = killed("RageBarbarian_EV1");
    let rows = ghost_rows(&mut s, knight, 150, true);
    let seen: Vec<_> = rows.iter().filter(|r| r.1.is_some()).collect();
    let first = seen.first().map(|r| r.0).expect("a ghost");
    assert_eq!(first, d + 12, "the ghost's first frame, from D {d}");
    let (at, deploying) = seen[0].1.expect("seen");
    assert!(dist(at, n(AT.0, AT.1)) <= 1 && deploying, "on his death point, deploying: {:?}", seen[0]);
    let hp = find_live(&s, Team::Blue, GHOST).first().map(|e| e.max_hp);
    let last = seen.last().expect("seen").0;
    assert_eq!(last, first + 109, "its last frame, held on the Rage's point (max hp {hp:?})");
}

#[test]
fn its_ghost_out_of_the_rage_goes_a_second_and_five_ticks_after_the_last_pulse_that_reached_it() {
    let (mut s, knight, _) = killed("RageBarbarian_EV1");
    let rows = ghost_rows(&mut s, knight, 150, false);
    let seen: Vec<_> = rows.iter().filter_map(|r| r.1.map(|g| (r.0, g.0))).collect();
    let first = seen.first().expect("a ghost").0;
    // The Rage's pulses reach it at ages 0, 6, 12, ... while its centre stands within 3000 of the point.
    let last_in = seen.iter().filter(|(t, p)| (t - first) % 6 == 0 && t - first < 110 && dist(*p, n(AT.0, AT.1)) <= 3000).map(|(t, _)| *t).max().expect("a pulse reached it");
    assert!(last_in < first + 84, "it left the Rage before its life ran out: {seen:?}");
    let last = seen.last().expect("seen").0;
    assert_eq!(last, last_in + 24, "its last frame, from its last reached pulse {last_in}");
}

/// status.RAGE_GHOST_LAPSE = client16635_six_ticks (recorded battles of client 16.635: 5 of 5 ghosts out of the Rage lived a
/// frame longer than the engine's): on the 16.635 table the ghost out of the Rage goes a tick later, its last frame its last
/// reached pulse + 25; the test above, on the 15.535.29 table, keeps + 24. Plant: ghost_lapses_early.
#[test]
fn under_client16635_its_ghost_out_of_the_rage_goes_a_tick_later() {
    let mut cfg = config();
    under_16635(&mut cfg);
    assert_eq!(cfg.calib.rage_ghost_lapse, royalesim::state::RageGhostLapse::Client16635SixTicks, "shipped");
    let (mut s, knight, _) = killed_on(cfg, "RageBarbarian_EV1");
    let rows = ghost_rows(&mut s, knight, 150, false);
    let seen: Vec<_> = rows.iter().filter_map(|r| r.1.map(|g| (r.0, g.0))).collect();
    let first = seen.first().expect("a ghost").0;
    let last_in = seen.iter().filter(|(t, p)| (t - first) % 6 == 0 && t - first < 110 && dist(*p, n(AT.0, AT.1)) <= 3000).map(|(t, _)| *t).max().expect("a pulse reached it");
    assert!(last_in < first + 84, "it left the Rage before its life ran out: {seen:?}");
    assert_eq!(seen.last().expect("seen").0, last_in + 25, "its last frame, from its last reached pulse {last_in}");
}

#[test]
fn the_base_lumberjack_leaves_no_ghost() {
    let (mut s, knight, _) = killed("RageBarbarian");
    let rows = ghost_rows(&mut s, knight, 40, false);
    assert!(rows.iter().all(|r| r.1.is_none()), "a ghost from the base: {rows:?}");
}

/// Plant: ghost_ignore_buffs_unread.
#[test]
fn its_ghost_walks_at_its_own_speed_inside_his_rage() {
    let (s, knight, _) = killed("RageBarbarian_EV1");
    walks_at_its_own_speed(s, knight);
}

/// Plant: ignored_buff_merges_by_value.
#[test]
fn on_the_17456_table_its_ghost_walks_at_its_own_speed_inside_his_rage() {
    let (s, knight, _) = killed_on(config_17456(), "RageBarbarian_EV1");
    walks_at_its_own_speed(s, knight);
}

/// THE ROWS KEPT APART (card.rs `BuffTable::sigs`): on each compiled table every evolution loads, the Evo Lumberjack
/// among them, and its ghost ignores exactly the buff indices the Rage interned to, each of them the Rage's alone. On
/// the 17.456 table the King's rage quest hangs BarbarianKing_Rage_Buff, whose columns are the Rage's: an index of its
/// own, which the ghost does not ignore.
/// Plant: ignored_buff_merges_by_value.
#[test]
fn its_form_loads_on_the_16635_and_17456_tables_its_ghost_ignoring_the_rage_alone() {
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let db = CardDb::load_table(table).expect("the table");
        assert_eq!(db.rejected_evolutions, Vec::<(String, String)>::new(), "{table:?}: an evolution refused");
        let base = db.index("RageBarbarian").expect("the Lumberjack");
        let form = db.index("RageBarbarian_EV1").expect("the form");
        assert_eq!(db.form_card(base, FORM_EVOLUTION), Some(form), "{table:?}: the Lumberjack's evolution");
        let ghost = db.index(GHOST).expect("the ghost");
        let rage: Vec<u16> = (0..db.buff_names.len()).filter(|&k| db.buff_names[k].split('|').any(|n| n == "Rage")).map(|k| k as u16).collect();
        assert!(!rage.is_empty(), "{table:?}: no Rage buff");
        assert!(rage.iter().all(|&b| db.buff_names[b as usize] == "Rage"), "{table:?}: a Rage index shared: {:?}", rage.iter().map(|&b| &db.buff_names[b as usize]).collect::<Vec<_>>());
        assert_eq!(db.get(ghost).ignore_buffs, rage, "{table:?}: the ghost's IgnoreBuff");
        let king = db.index("BarbarianKing");
        if table == CardTable::Client160635007Nov03 {
            assert!(king.is_none(), "the 16.635 table has no Barbarian King");
            continue;
        }
        let king = king.expect("the 17.456 Barbarian King");
        let quest = match db.get(king).ability.as_ref().map(|a| &a.effect) {
            Some(AbilityEffect::ArcPull(d)) => d.rage.buff.buff,
            other => panic!("the King's button: {other:?}"),
        };
        assert_eq!(db.buff_names[quest as usize], "BarbarianKing_Rage_Buff", "the King's rage, its own index");
        assert_eq!(db.buffs[quest as usize], db.buffs[rage[0] as usize], "the King's rage has the Rage's columns");
        assert!(!db.get(ghost).ignore_buffs.contains(&quest), "the ghost ignores the King's rage too");
    }
}

/// From the Lumberjack's death: the ghost walks at most its own 125 a tick inside his Rage, at least five steps of it.
fn walks_at_its_own_speed(mut s: BattleState, knight: EntityId) {
    let rows = ghost_rows(&mut s, knight, 100, false);
    // Each walking step (both ticks seen, neither deploying) and whether it ends inside the Rage (3000 of the point).
    let steps: Vec<(u32, i64, bool)> = rows
        .windows(2)
        .filter_map(|w| match (w[0].1, w[1].1) {
            (Some((a, false)), Some((b, false))) => Some((w[1].0, dist(a, b), dist(b, n(AT.0, AT.1)) <= 3000)),
            _ => None,
        })
        .collect();
    let inside: Vec<_> = steps.iter().filter(|s| s.2 && s.1 > 0).collect();
    // NOT VACUOUS: the ghost walks inside the Rage for at least five ticks.
    assert!(inside.len() >= 5, "the scene drifted: the ghost took {} steps inside the Rage: {steps:?}", inside.len());
    assert!(steps.iter().all(|s| s.1 <= 125), "a ghost step past its own speed (the Rage landed on it): {steps:?}");
}

/// The ghost of a Lumberjack killed on the 17.456 table under `arm`, held `off` native aside of its first point from the tick
/// after its first frame through the pulse of its age 18 (it deploys to age 19, so it does not move), then 6000 aside: the
/// age of its last frame.
fn last_age_held_aside(arm: RageGhostLapse, off: i32) -> u32 {
    let mut cfg = config_17456();
    cfg.calib.rage_ghost_lapse = arm;
    let (mut s, knight, _) = killed_on(cfg, "RageBarbarian_EV1");
    let mut first: Option<(u32, Vec2, EntityId)> = None;
    let mut last = 0;
    for _ in 0..150 {
        assert!(s.debug_set_pos(knight, n(3500, 28000)));
        let mut aside = None;
        if let Some((t0, p, g)) = first {
            let age = s.tick_count() - t0;
            let by = if age <= 18 { off } else { 6000 };
            let to = Vec2::new(p.x - by * K, p.y);
            if s.debug_set_pos(g, to) && age <= 18 {
                aside = Some(to);
            }
        }
        s.tick();
        let Some(g) = find_live(&s, Team::Blue, GHOST).first().map(|e| (e.id, e.pos, e.radius)) else {
            if first.is_some() {
                break;
            }
            continue;
        };
        let now = s.tick_count() - 1;
        if let Some(to) = aside {
            assert_eq!(g.1, to, "precondition: a deploying ghost stays where it is put");
        }
        let t0 = first.get_or_insert_with(|| {
            assert_eq!(g.2, 500 * K, "precondition: the ghost's radius");
            (now, g.1, g.0)
        });
        last = now - t0.0;
    }
    assert!(first.is_some(), "the scene drifted: no ghost");
    last
}

/// status.RAGE_GHOST_LAPSE = client172612006_body_reached: at 3,490 the pulse of age 18 is its last, so its last frame is of age
/// 37; at 3,510 the pulse of its first frame is, so 19. Under client16635_six_ticks the centre alone is reached: at 3,490 as
/// at 3,510 the first frame's pulse is its last, and 26 ticks after it the ghost is gone. Plant: ghost_centre_reached.
#[test]
fn on_the_17456_table_the_rage_reaches_its_ghosts_body_and_holds_it_20_ticks() {
    let new = RageGhostLapse::Client172612006BodyReached;
    assert_eq!(last_age_held_aside(new, 3490), 18 + 19, "inside 3000 + 500");
    assert_eq!(last_age_held_aside(new, 3510), 19, "outside 3000 + 500");
    for off in [3490, 3510] {
        assert_eq!(last_age_held_aside(RageGhostLapse::Client16635SixTicks, off), 25, "client16635_six_ticks, {off}");
    }
    assert_eq!(last_age_held_aside(RageGhostLapse::Client16635SixTicks, 2990), 18 + 25, "client16635_six_ticks: the centre inside 3000");
}

/// The same law on a ghost that walks out of the Rage, held on its first point 0 to 5 ticks past its deploy, so the pulses find
/// it at other distances. On most walks both laws end it on the same tick (the pulse the centre misses is worth the 6 ticks
/// client16635_six_ticks adds); they part when one pulse finds it inside 3000 and the next outside 3500, which the last assert
/// asks of one walk or more. Plant: ghost_centre_reached.
#[test]
fn on_the_17456_table_a_ghost_walking_out_goes_20_ticks_after_the_last_pulse_at_its_body() {
    let mut parted = 0;
    for delay in 0..6 {
        let (mut s, knight, _) = killed_on(config_17456(), "RageBarbarian_EV1");
        // Its first frame comes 12 ticks after his death, and it deploys for 20.
        let mut rows = ghost_rows(&mut s, knight, 12 + 20 + delay, true);
        rows.extend(ghost_rows(&mut s, knight, 150, false));
        let seen: Vec<_> = rows.iter().filter_map(|r| r.1.map(|g| (r.0, g.0))).collect();
        let first = seen.first().expect("a ghost").0;
        let at = |reach: i64| seen.iter().filter(|(t, p)| (t - first) % 6 == 0 && t - first < 110 && dist(*p, n(AT.0, AT.1)) <= reach).map(|(t, _)| *t).max().expect("a pulse reached it");
        let (body, centre) = (at(3500), at(3000));
        assert!(body < first + 84, "held {delay}: it left the Rage before its life ran out: {seen:?}");
        assert_eq!(seen.last().expect("seen").0, body + 19, "held {delay}: its last frame, from its last reached pulse {body}");
        if centre + 25 != body + 19 {
            parted += 1;
        }
    }
    assert!(parted > 0, "the scene drifted: client16635_six_ticks ends every one of these ghosts on the same tick");
}

/// The arm's name, the ledger's value, both 17.456 setups (plant: client17456_measured_arms_dropped).
#[test]
fn both_17456_setups_reach_the_ghosts_body_and_the_ledger_keeps_six_ticks() {
    let new = RageGhostLapse::Client172612006BodyReached;
    assert_eq!(RageGhostLapse::from_calibration_name("client172612006_body_reached"), Some(new));
    assert_eq!(Calib::shipped().rage_ghost_lapse, RageGhostLapse::Client16635SixTicks);
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.rage_ghost_lapse, new);
    }
}
