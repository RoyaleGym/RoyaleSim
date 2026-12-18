//! status.LEVEL_SET_HEAL_ORDER = client172612006_rescale_then_heal: on a table of the 17.456 client a hero's level set
//! (the Hero Mini PEKKA's) rescales its hitpoints first and then adds the heal it sized on its old level (state.rs
//! `Calib::level_set_rescales_first`, read by `level_up`), in whichever phase status.LEVEL_SET_PHASE runs it.
//!
//! THE LAW, measured on client 17.456 (parity r116, 42 recorded 17.456 battles): every Hero Mini PEKKA level set (6, in
//! 4 battles; each on the press's first frame + 3), with H the hitpoints the tick before and M, M' the max before and
//! after, reads floor(H x M' / M) + floor((M - H) x 30 / 100):
//!   - +1 level (2220 to 2443): 617 -> 1158 and 1448 -> 1824;
//!   - +2 levels (2220 to 2687): 166 -> 816, 1244 -> 1797 and 943 -> 1524;
//!   - +3 levels (2220 to 2959): 1401 -> 2112.
//!
//! The old order (the heal first, then the rescale; clients 15.535.29 and 16.635) gives 1207, 1847, 946, 1859, 1604 and
//! 2193 for the same six, so every one of them tells the orders apart. The 17.456 export carries the heal's amount as a
//! BaseValue with a HealData row (no level scaling) where the older exports carried a plain Value; the level set's
//! group is otherwise unchanged. The arm plays as heal_then_rescale on the older tables.
//!
//! THE ORDER IS NOT THE PHASE. None of the six had a hit on its tick, so they do not read the phase (status.LEVEL_SET_PHASE:
//! status_phase sets the level in the Status phase and a hit on that tick comes off the result; client16635_after_hits,
//! 16.635's reading, sets it after the tick's hits, on what they left). The order is its own key, so either phase takes
//! either order.
//!
//! THE SCENES: a Blue Hero Mini PEKKA at level 16 held on one point, its hitpoints set to H on the press tick P; the
//! press after 40, 500 or 960 ticks (its quest's stack 0, 1 or 2: +1, +2 or +3 levels). The level set lands on P + 4
//! here (the client's press's first frame + 3). For (5) a Red Knight at level 16 strikes the held hero (Blue's princess
//! towers down, the Knight's hitpoints topped up), the hero's hitpoints set to 900 on every tick before the press, the
//! press after 40 to 71 ticks, so that for some waits the Knight's blow lands on the level set's tick.
//!
//! WHAT IS PINNED:
//!   1. under the candidate on the 17.456 table each of the six level sets leaves the client's level, max and hitpoints
//!      on P + 4, and the hero is still at level 16 with H on P + 3;
//!   2. under heal_then_rescale on the 17.456 table the same six presses leave the old order's hitpoints (each one apart
//!      from the client's);
//!   3. on the 16.635 table the candidate plays as heal_then_rescale (the old order);
//!   4. the arm reads by its ledger name (status.LEVEL_SET_HEAL_ORDER; status.LEVEL_SET_PHASE no longer names it), the
//!      shipped value is heal_then_rescale, the order turns on every table of the 17.456 client the ledger lists and on
//!      no other, and it turns under either phase;
//!   5. on the 17.456 table under the candidate, a Knight's blow on the level set's tick: status_phase rescales and
//!      heals on H and takes the blow off the result, client16635_after_hits takes the blow first and rescales and heals
//!      on what it left (the candidate's order in both phases, apart from the old order's);
//!   6. the Season 90 table (cards-172612006-20261207, the same client's rows): each of the six level sets leaves the
//!      client's level, max and hitpoints under the candidate and the old order's under heal_then_rescale, as on the
//!      17.456 table.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! level_set_heal_order`):
//!   * `level_set_heal_before_rescale` -- the candidate heals first and rescales the healed hitpoints, as
//!     heal_then_rescale: (1), (4), (5) and (6) go red, (2) and (3) stay green.
//!   * `level_set_order_tied_to_phase` -- the order turns only in the Status phase, as when it was a
//!     status.LEVEL_SET_PHASE arm: (4) and (5) go red, (1), (2), (3) and (6) stay green.
//!   * `client17456_season90_table_left_out` -- `CardTable::is_client_17456` leaves the Season 90 table out: (4) and (6)
//!     go red, (1), (2), (3) and (5) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, LevelSetHealOrder, LevelSetPhase};
use royalesim::{EntityId, Team};

const SHIPPED: LevelSetHealOrder = LevelSetHealOrder::HealThenRescale;
const CANDIDATE: LevelSetHealOrder = LevelSetHealOrder::Client172612006RescaleThenHeal;
const T17: CardTable = CardTable::Client172612006;
const T90: CardTable = CardTable::Client172612006Dec07;
const T16: CardTable = CardTable::Client160635007Nov03;

const DECK: [&str; 8] = ["MiniPekka", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const AT: (i32, i32) = (9500, 11500);
const KNIGHT: (i32, i32) = (9500, 13100);
const HP: i32 = 900;

/// The client's six level sets: (H, the ticks before the press that give its gain, the level, max and hitpoints after).
const CLIENT: [(i32, usize, i32, i32, i32); 6] = [
    (617, 40, 17, 2443, 1158),
    (1448, 40, 17, 2443, 1824),
    (166, 500, 18, 2687, 816),
    (1244, 500, 18, 2687, 1797),
    (943, 500, 18, 2687, 1524),
    (1401, 960, 19, 2959, 2112),
];

/// The old order's hitpoints for the same six (the heal first, then the rescale).
const OLD_ORDER: [i32; 6] = [1207, 1847, 946, 1859, 1604, 2193];

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The candidate's arithmetic: the hitpoints rescaled to the new max, then 30 % of what they missed at the old level.
fn rescale_then_heal(h: i32, m0: i32, m1: i32) -> i32 {
    ((h as i64) * (m1 as i64) / (m0 as i64)) as i32 + (m0 - h).max(0) * 30 / 100
}

/// The old order's arithmetic: 30 % of what the hitpoints miss healed, then the healed hitpoints rescaled.
fn heal_then_rescale(h: i32, m0: i32, m1: i32) -> i32 {
    (((h + (m0 - h).max(0) * 30 / 100) as i64) * (m1 as i64) / (m0 as i64)) as i32
}

/// `table` under its own arms, status.LEVEL_SET_PHASE = `phase`, status.LEVEL_SET_HEAL_ORDER = `order`, level 16, Blue's
/// first deck card the Hero Mini PEKKA.
fn config_for(table: CardTable, phase: LevelSetPhase, order: LevelSetHealOrder) -> BattleConfig {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut c = BattleConfig::with_cards(db);
    c.calib = calib;
    assert_eq!(c.calib.card_table, table, "cards.CARD_TABLE names the table");
    c.calib.level_set_phase = phase;
    c.calib.level_set_heal_order = order;
    let deck: Vec<String> = DECK.iter().map(|s| s.to_string()).collect();
    c.decks = [deck.clone(), deck];
    c.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    c.card_level = [16, 16];
    c.tower_level = [16, 16];
    c
}

/// One tick with the hero held on AT.
fn step(s: &mut BattleState, hero: EntityId) {
    assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
    s.tick();
}

/// The hero pressed `wait` ticks after its creation with `h` hitpoints: (level, max, hitpoints) on P + 3 and on P + 4.
fn level_set(table: CardTable, order: LevelSetHealOrder, wait: usize, h: i32) -> [(i32, i32, i32); 2] {
    let cfg = config_for(table, LevelSetPhase::StatusPhase, order);
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.spawn_unit(Team::Blue, "MiniPekka_hero", n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
    let e = s.entity(hero).expect("the hero");
    assert_eq!((e.level, e.max_hp), (16, 2220), "the scene drifted: the hero is not at level 16");
    for _ in 0..wait {
        step(&mut s, hero);
    }
    assert!(s.debug_set_hp(hero, h));
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut f = Vec::new();
    for _ in 0..4 {
        step(&mut s, hero);
        let e = s.entity(hero).expect("the hero alive");
        f.push((e.level, e.max_hp, e.hp));
    }
    [f[2], f[3]]
}

/// What a level set under the Knight's blows saw: the blow (what a tick before the press took off the hero), the
/// hero's hitpoints and max on the tick before the level set's, and on the level set's tick.
struct Seen {
    blow: i32,
    before: (i32, i32),
    after: (i32, i32),
}

/// The press `wait` ticks after the hero's creation on the 17.456 table, a Red Knight striking it.
fn struck_level_set(phase: LevelSetPhase, order: LevelSetHealOrder, wait: usize) -> Seen {
    let mut s = BattleState::try_new(7, config_for(T17, phase, order)).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    // Blue's princess towers down (its king wakes; its reach stops short of the Knight): no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s.spawn_unit(Team::Blue, "MiniPekka_hero", n(AT.0, AT.1), None).expect("the hero");
    s.spawn_unit_resolved(Team::Red, "Knight", n(KNIGHT.0, KNIGHT.1), None).expect("the Knight");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
    let knight = find_live(&s, Team::Red, "Knight")[0].id;
    let e = s.entity(hero).expect("the hero");
    assert_eq!((e.level, e.max_hp), (16, 2220), "the scene drifted: the hero is not at level 16");
    let top = s.entity(knight).expect("the Knight").max_hp;
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        assert!(s.debug_set_pos(knight, n(KNIGHT.0, KNIGHT.1)));
        assert!(s.debug_set_hp(knight, top));
    };
    let mut blow = 0;
    for _ in 0..wait {
        hold(&mut s);
        assert!(s.debug_set_hp(hero, HP));
        s.tick();
        let hp = s.entity(hero).expect("the hero").hp;
        if hp < HP {
            blow = HP - hp;
        }
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let e = s.entity(hero).expect("the hero");
    let mut f = vec![(e.level, e.max_hp, e.hp)];
    for _ in 0..8 {
        hold(&mut s);
        s.tick();
        let e = s.entity(hero).expect("the hero alive");
        f.push((e.level, e.max_hp, e.hp));
    }
    let l = (1..f.len()).find(|&k| f[k].0 != f[k - 1].0).expect("a level set within 8 ticks of the press");
    Seen { blow, before: (f[l - 1].2, f[l - 1].1), after: (f[l].2, f[l].1) }
}

/// (1) Plant: level_set_heal_before_rescale.
#[test]
fn under_the_candidate_the_six_level_sets_leave_the_clients_hitpoints() {
    for (h, wait, level, max, hp) in CLIENT {
        let [before, after] = level_set(T17, CANDIDATE, wait, h);
        assert_eq!(before, (16, 2220, h), "{h}: still level 16 with its hitpoints on P + 3");
        assert_eq!(after, (level, max, hp), "{h}: floor({h} x {max} / 2220) + floor((2220 - {h}) x 30 / 100) on P + 4");
        assert_eq!(hp, rescale_then_heal(h, 2220, max), "the client's reading is the law's");
    }
}

/// (2)
#[test]
fn under_heal_then_rescale_the_heal_comes_first() {
    for ((h, wait, level, max, hp), old) in CLIENT.into_iter().zip(OLD_ORDER) {
        let [_, after] = level_set(T17, SHIPPED, wait, h);
        assert_eq!(after, (level, max, old), "{h}: (H + 30 % of what it misses) x {max} / 2220");
        assert_eq!(old, heal_then_rescale(h, 2220, max), "the old order's arithmetic");
        // Vacuity: the two orders part on every one of the client's six.
        assert_ne!(old, hp, "{h}: the orders agree");
    }
}

/// (3)
#[test]
fn on_the_16635_table_the_candidate_plays_as_heal_then_rescale() {
    for (k, (h, wait, level, max, _)) in CLIENT.into_iter().enumerate().filter(|(k, _)| *k % 2 == 0) {
        let new = level_set(T16, CANDIDATE, wait, h);
        assert_eq!(new, level_set(T16, SHIPPED, wait, h), "{h}: the arms alike on the 16.635 table");
        assert_eq!(new[1], (level, max, OLD_ORDER[k]), "{h}: the old order on the 16.635 table");
    }
}

/// (4) Plants: level_set_heal_before_rescale, level_set_order_tied_to_phase.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_default_is_unchanged() {
    assert_eq!(LevelSetHealOrder::from_calibration_name("client172612006_rescale_then_heal"), Some(CANDIDATE));
    assert_eq!(LevelSetPhase::from_calibration_name("client172612006_rescale_then_heal"), None, "the phase key no longer names it");
    assert_eq!(Calib::shipped().level_set_heal_order, SHIPPED, "the shipped value is heal_then_rescale");
    assert_eq!(Calib::shipped().level_set_phase, LevelSetPhase::Client16635AfterHits, "the phase's shipped value");
    let o: std::collections::BTreeMap<String, String> =
        [("status.LEVEL_SET_HEAL_ORDER".to_string(), "\"client172612006_rescale_then_heal\"".to_string())].into_iter().collect();
    let (c, _) = Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!((c.level_set_heal_order, c.level_set_phase), (CANDIDATE, LevelSetPhase::Client16635AfterHits), "the order alone moves");
    assert!(!c.level_set_rescales_first(), "on the shipped table (16.635) the order does not turn");
    // Every table the ledger lists for cards.CARD_TABLE: the order turns on the 17.456 client's tables (build 172612006,
    // its first table and any later content table of it) and on no other, under either phase.
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/calibration.json")).expect("the ledger");
    let v: serde_json::Value = serde_json::from_str(&text).expect("the ledger is JSON");
    let names = v["cards"]["CARD_TABLE"]["candidates"].as_array().expect("cards.CARD_TABLE lists its tables").clone();
    let mut of_17456 = 0;
    for name in names.iter().map(|n| n.as_str().expect("a table name")) {
        let table = CardTable::from_calibration_name(name).unwrap_or_else(|| panic!("{name}: the ledger's table loads"));
        let want = name.starts_with("client172612006");
        for phase in [LevelSetPhase::StatusPhase, LevelSetPhase::Client16635AfterHits] {
            let mut t = c.clone();
            (t.card_table, t.level_set_phase) = (table, phase);
            assert_eq!(t.level_set_rescales_first(), want, "{name}, {phase:?}: the order turns only on the 17.456 client's tables");
            t.level_set_heal_order = SHIPPED;
            assert!(!t.level_set_rescales_first(), "{name}, {phase:?}: heal_then_rescale keeps the old order");
        }
        of_17456 += usize::from(want);
    }
    // Vacuity: the ledger lists both tables of the 17.456 client, its first one and the Season 90 one.
    assert_eq!(of_17456, 2, "the 17.456 client's two tables in cards.CARD_TABLE's candidates");
}

/// (5) Plants: level_set_heal_before_rescale, level_set_order_tied_to_phase.
#[test]
fn the_order_holds_in_either_phase_on_a_blow_on_the_level_tick() {
    let mut on_tick = 0;
    for wait in 40..72 {
        let now = struck_level_set(LevelSetPhase::StatusPhase, CANDIDATE, wait);
        let late = struck_level_set(LevelSetPhase::Client16635AfterHits, CANDIDATE, wait);
        assert!(now.blow > 0, "the Knight struck the hero before the press ({wait})");
        let ((h, m0), m1) = (now.before, now.after.1);
        assert_eq!((late.blow, late.before, late.after.1), (now.blow, (h, m0), m1), "the phases part only on the level set's tick's hitpoints ({wait})");
        assert_eq!(m0, 2220, "the hero was at level 16 ({wait})");
        if now.after.0 == rescale_then_heal(h, m0, m1) {
            assert_eq!(late.after.0, now.after.0, "no blow on the level set's tick: both phases alike ({wait})");
            continue;
        }
        on_tick += 1;
        let x = now.blow;
        assert_eq!(now.after.0, rescale_then_heal(h, m0, m1) - x, "status_phase: the level set (rescale, then heal), then the blow ({wait})");
        assert_eq!(late.after.0, rescale_then_heal(h - x, m0, m1), "client16635_after_hits: the blow, then the rescale and the heal ({wait})");
        // Vacuity: in the late phase the candidate's order parts from the old order's on what the blow left.
        assert_ne!(late.after.0, heal_then_rescale(h - x, m0, m1), "the orders agree after the blow ({wait})");
    }
    assert!(on_tick > 0, "no wait put the Knight's blow on the level set's tick");
}

/// (6) Plants: level_set_heal_before_rescale, client17456_season90_table_left_out.
#[test]
fn on_the_season_90_table_the_six_level_sets_leave_the_clients_hitpoints() {
    assert_eq!(T90.calibration_name(), "client172612006_20261207");
    for ((h, wait, level, max, hp), old) in CLIENT.into_iter().zip(OLD_ORDER) {
        let [before, after] = level_set(T90, CANDIDATE, wait, h);
        assert_eq!(before, (16, 2220, h), "Season 90, {h}: still level 16 with its hitpoints on P + 3");
        assert_eq!(after, (level, max, hp), "Season 90, {h}: rescaled to {max}, then 30 % of what it missed at 2220");
        let [_, shipped] = level_set(T90, SHIPPED, wait, h);
        assert_eq!(shipped, (level, max, old), "Season 90, {h}: heal_then_rescale keeps the old order");
    }
}
