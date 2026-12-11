//! status.LEVEL_SET_PHASE = client172612006_rescale_then_heal: on the 17.456 table a hero's level set (the Hero Mini
//! PEKKA's) rescales its hitpoints first and then adds the heal it sized on its old level (state.rs
//! `Calib::level_set_rescales_first`, read by `level_up`).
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
//! group is otherwise unchanged. The arm plays as status_phase on the older tables.
//!
//! THE SCENE: a Blue Hero Mini PEKKA at level 16 held on one point with nothing in its reach, its hitpoints set to H on
//! the press tick P; the press after 40, 500 or 960 ticks (its quest's stack 0, 1 or 2: +1, +2 or +3 levels). The level
//! set lands on P + 4 here (the client's press's first frame + 3).
//!
//! WHAT IS PINNED:
//!   1. under the candidate on the 17.456 table each of the six level sets leaves the client's level, max and hitpoints
//!      on P + 4, and the hero is still at level 16 with H on P + 3;
//!   2. under status_phase on the 17.456 table the same six presses leave the old order's hitpoints (each one apart from
//!      the client's);
//!   3. on the 16.635 table the candidate plays as status_phase (the old order);
//!   4. the arm reads by its ledger name, the shipped value is status_phase, and the order turns only on the 17.456 table.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! level_set_heal_order`):
//!   * `level_set_heal_before_rescale` -- the candidate heals first and rescales the healed hitpoints, as status_phase:
//!     (1) and (4) go red, (2) and (3) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, LevelSetPhase};
use royalesim::{EntityId, Team};

const SHIPPED: LevelSetPhase = LevelSetPhase::StatusPhase;
const CANDIDATE: LevelSetPhase = LevelSetPhase::Client172612006RescaleThenHeal;
const T17: CardTable = CardTable::Client172612006;
const T16: CardTable = CardTable::Client160635007Nov03;

const DECK: [&str; 8] = ["MiniPekka", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const AT: (i32, i32) = (9500, 11500);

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

/// `table` under its own arms, status.LEVEL_SET_PHASE = `arm`, level 16, Blue's first deck card the Hero Mini PEKKA.
fn config_for(table: CardTable, arm: LevelSetPhase) -> BattleConfig {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut c = BattleConfig::with_cards(db);
    c.calib = calib;
    assert_eq!(c.calib.card_table, table, "cards.CARD_TABLE names the table");
    c.calib.level_set_phase = arm;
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
fn level_set(table: CardTable, arm: LevelSetPhase, wait: usize, h: i32) -> [(i32, i32, i32); 2] {
    let mut s = BattleState::try_new(7, config_for(table, arm)).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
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

#[test]
fn under_the_candidate_the_six_level_sets_leave_the_clients_hitpoints() {
    for (h, wait, level, max, hp) in CLIENT {
        let [before, after] = level_set(T17, CANDIDATE, wait, h);
        assert_eq!(before, (16, 2220, h), "{h}: still level 16 with its hitpoints on P + 3");
        assert_eq!(after, (level, max, hp), "{h}: floor({h} x {max} / 2220) + floor((2220 - {h}) x 30 / 100) on P + 4");
        assert_eq!(hp, h * max / 2220 + (2220 - h) * 30 / 100, "the client's reading is the law's");
    }
}

#[test]
fn under_status_phase_the_heal_comes_first() {
    for ((h, wait, level, max, hp), old) in CLIENT.into_iter().zip(OLD_ORDER) {
        let [_, after] = level_set(T17, SHIPPED, wait, h);
        assert_eq!(after, (level, max, old), "{h}: (H + 30 % of what it misses) x {max} / 2220");
        assert_eq!(old, (h + (2220 - h) * 30 / 100) * max / 2220, "the old order's arithmetic");
        // Vacuity: the two orders part on every one of the client's six.
        assert_ne!(old, hp, "{h}: the orders agree");
    }
}

#[test]
fn on_the_16635_table_the_candidate_plays_as_status_phase() {
    for (k, (h, wait, level, max, _)) in CLIENT.into_iter().enumerate().filter(|(k, _)| *k % 2 == 0) {
        let new = level_set(T16, CANDIDATE, wait, h);
        assert_eq!(new, level_set(T16, SHIPPED, wait, h), "{h}: the arms alike on the 16.635 table");
        assert_eq!(new[1], (level, max, OLD_ORDER[k]), "{h}: the old order on the 16.635 table");
    }
}

#[test]
fn the_arm_reads_by_its_ledger_name_and_the_default_is_unchanged() {
    assert_eq!(LevelSetPhase::from_calibration_name("client172612006_rescale_then_heal"), Some(CANDIDATE));
    assert_eq!(royalesim::state::Calib::shipped().level_set_phase, SHIPPED, "the shipped value is status_phase");
    let o: std::collections::BTreeMap<String, String> =
        [("status.LEVEL_SET_PHASE".to_string(), "\"client172612006_rescale_then_heal\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.level_set_phase, CANDIDATE);
    assert!(!c.level_set_rescales_first(), "on the shipped table (16.635) the order does not turn");
    for older in [CardTable::Client15535, CardTable::Client160402017Install, T16] {
        let mut o = c.clone();
        o.card_table = older;
        assert!(!o.level_set_rescales_first(), "{older:?}: the order turns only on the 17.456 table");
    }
    let mut c17 = c.clone();
    c17.card_table = T17;
    assert!(c17.level_set_rescales_first(), "on the 17.456 table it turns");
    c17.level_set_phase = SHIPPED;
    assert!(!c17.level_set_rescales_first(), "status_phase keeps the old order on the 17.456 table");
}
