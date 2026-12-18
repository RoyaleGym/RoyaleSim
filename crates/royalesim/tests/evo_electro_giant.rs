//! THE EVO ELECTRO GIANT (16.402 on; card.rs `DelevelPulseDef`; state.rs `pulse_pass`, `level_down`), on the 16.635
//! table (calibration cards.CARD_TABLE) at level 11.
//!
//! Read off the table, not measured (Oracle request 27 asks the client): the first firing's tick, the drop's
//! arithmetic and floor. Pinned here as the engine reads the table:
//!   1. the 16.635 table loads the form, its pulse as written;
//!   2. a clock armed at his creation fires 2750 ms on (the creation tick its first 50) and then every 6000 ms; each
//!      firing puts a ring on him that grows from Radius 1 to 6000 over 550 ms and takes each enemy once when it
//!      reaches the enemy's edge; each enemy it takes drops a level: its max hitpoints its card's on the level below,
//!      its hitpoints kept in proportion (floor);
//!   3. the drop runs down the RECORD's own ladder, not the card's playable range: a level-11 Princess (Legendary, whose
//!      card starts at 9) and a level-11 Golden Knight (Champion, whose card starts at 11) each drop to 8 in three pulses,
//!      the row's `character_level >= 1` counting the victim object's 0-based index (every unit row is a Common object
//!      entered from unified level 1);
//!   4. under CommonAreaDamageFilterNoClones (the 16.402 client's filter from its 2026-10-08 content to the 16.635 client;
//!      its table, client160402017_20261019, was removed in RoyaleSim 0.1.65, so the filter is written into the 16.635
//!      table here, `no_clones_table`) the ring passes over the Clone spell's copy of a Knight and takes the Knight it
//!      copied; on the 16.635 table (CommonAreaDamageFilter) it takes both.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_electro_giant`):
//!   - pulse_never -> 2, 3 and 4 red;
//!   - delevel_keeps_stats -> 2, 3 and 4 red;
//!   - delevel_stops_at_card_rarity -> 3 red;
//!   - pulse_hits_clones -> 4 red;
//!   - pulse_a_tick_late -> `under_client16635_after_the_moves_a_pulse_takes_a_tick_sooner_but_not_after_a_hold` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource, DelevelPulseDef, EMBEDDED_CARDS_160635007_20261103_JSON};
use royalesim::fixed::{milli, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, DelevelPulseAge};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn table() -> CardDb {
    CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table")
}

/// The 16.635 table with the Evo Electro Giant's pulse on CommonAreaDamageFilterNoClones, as the 16.402 client's
/// 2026-10-08 to 2026-10-19 content wrote it (its table was removed in RoyaleSim 0.1.65): the filter's name, and
/// `filter_clones` set.
fn no_clones_table() -> CardDb {
    let mut doc: serde_json::Value = serde_json::from_str(EMBEDDED_CARDS_160635007_20261103_JSON).expect("the 16.635 table parses");
    let evo = doc["evolutions"]
        .as_array_mut()
        .expect("its evolutions")
        .iter_mut()
        .find(|e| e["name"] == "ElectroGiant_EV1")
        .expect("the Evo Electro Giant");
    let filter = evo["evo_delevel_pulse"]["filter"].as_object_mut().expect("his pulse's filter");
    assert_eq!(filter.get("name").and_then(|v| v.as_str()), Some("CommonAreaDamageFilter"), "the 16.635 row's filter moved");
    filter.insert("name".into(), "CommonAreaDamageFilterNoClones".into());
    filter.insert("filter_clones".into(), true.into());
    CardDb::from_json_str(&doc.to_string(), CardSource::DerivedJson).expect("the table with the filter loads")
}

fn battle() -> BattleState {
    battle_at(DelevelPulseAge::Client16635AfterTheMoves)
}

/// `battle` under status.DELEVEL_PULSE_AGE = `arm`.
fn battle_at(arm: DelevelPulseAge) -> BattleState {
    let mut cfg = BattleConfig::with_cards(table());
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    cfg.calib.delevel_pulse_age = arm;
    cfg.decks = [vec!["ElectroGiant".into(), "Knight".into()], vec!["Knight".into(), "Princess".into(), "GoldenKnight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The level-`level` max hitpoints of `card` on the 16.635 table, on its RECORD's ladder (card.rs `ladder_scaled`: what
/// the de-level's floor reads).
fn max_hp(card: &str, level: i32) -> i32 {
    let db = table();
    let i = db.index(card).expect("the card");
    db.ladder_scaled(i, level, db.get(i).hitpoints).expect("the level")
}

/// An evolved Electro Giant put down at `at` (native), the ticks run until he stands; his id. The caller's tick k (from
/// 1) is the k-th after the one he was created on.
fn giant(s: &mut BattleState, at: (i32, i32)) -> EntityId {
    s.spawn_unit(Team::Blue, "ElectroGiant_EV1", n(at.0, at.1), None).expect("the giant");
    for _ in 0..40 {
        s.tick();
        if let Some(g) = find_live(s, Team::Blue, "ElectroGiant_EV1").first() {
            return g.id;
        }
    }
    panic!("the giant never stood");
}

#[test]
fn the_16635_table_loads_the_evo_electro_giant() {
    let db = table();
    let i = db
        .index("ElectroGiant_EV1")
        .unwrap_or_else(|| panic!("refused: {:?}", db.rejected.iter().find(|(r, _)| r == "ElectroGiant_EV1")));
    let p = db.get(i).evo.as_ref().and_then(|v| v.delevel_pulse).expect("its pulse");
    let want = DelevelPulseDef {
        first_ms: 2750,
        every_ms: 6000,
        hit_speed_scaled: true,
        min_radius: milli(1),
        max_radius: milli(6000),
        life_ms: 550,
        hits_air: true,
        hits_ground: true,
        skips_clones: false,
    };
    assert_eq!(p, want);
    let nc = no_clones_table();
    let q = nc.get(nc.index("ElectroGiant_EV1").expect("the form loads")).evo.as_ref().and_then(|v| v.delevel_pulse);
    assert_eq!(q, Some(DelevelPulseDef { skips_clones: true, ..want }), "CommonAreaDamageFilterNoClones: the same, past the copies");
}

/// The ticks (from the giant's creation) on which `each_pulse_takes_a_level_off_each_enemy_it_reaches`'s two Knights first
/// drop a level under status.DELEVEL_PULSE_AGE = `arm`; with `freeze`, a red Freeze cast on the giant on tick 10.
fn first_drops(arm: DelevelPulseAge, freeze: bool) -> (u32, u32) {
    let mut s = battle_at(arm);
    let g = giant(&mut s, (9000, 10500));
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 23000), None).expect("Knight A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(12000, 24000), None).expect("Knight B");
    let mut first = [None, None];
    for k in 1..=300u32 {
        if freeze && k == 10 {
            s.spawn_unit(Team::Red, "Freeze", n(9000, 20000), None).expect("the Freeze");
        }
        let top = s.entity(g).expect("the giant").max_hp;
        assert!(s.debug_set_pos(g, n(9000, 20000)) && s.debug_set_hp(g, top));
        assert!(s.debug_set_pos(a, n(9000, 23000)) && s.debug_set_pos(b, n(12000, 24000)));
        let before = [a, b].map(|id| s.entity(id).expect("a Knight").max_hp);
        s.tick();
        for (w, id) in [a, b].iter().enumerate() {
            if first[w].is_none() && s.entity(*id).expect("a Knight held alive").max_hp != before[w] {
                first[w] = Some(k);
            }
        }
    }
    (first[0].expect("Knight A dropped"), first[1].expect("Knight B dropped"))
}

/// status.DELEVEL_PULSE_AGE = client16635_after_the_moves (recorded battles of client 16.635: 50 of 57 pulses' takes wrong
/// under start_of_tick, 10 of 10 after a hold right): the pulse made on M is n x 50 ms old on M + n and takes on the points
/// after the move pass, so each Knight drops a tick sooner than under start_of_tick; after a Freeze on the giant his clock
/// stands one tick more, and the drops fall on start_of_tick's ticks. Plant: pulse_a_tick_late.
#[test]
fn under_client16635_after_the_moves_a_pulse_takes_a_tick_sooner_but_not_after_a_hold() {
    let (new, old) = (first_drops(DelevelPulseAge::Client16635AfterTheMoves, false), first_drops(DelevelPulseAge::StartOfTick, false));
    assert_eq!(old, (60, 64), "start_of_tick");
    assert_eq!(new, (59, 63), "client16635_after_the_moves");
    let (new, old) = (first_drops(DelevelPulseAge::Client16635AfterTheMoves, true), first_drops(DelevelPulseAge::StartOfTick, true));
    assert!(old.0 > 64, "the scene drifted: the Freeze did not hold his clock: {old:?}");
    assert_eq!(new, old, "after a hold the two agree");
    let shipped = royalesim::state::Calib::shipped().delevel_pulse_age;
    assert_eq!(shipped, DelevelPulseAge::Client16635AfterTheMoves, "shipped");
}

#[test]
fn each_pulse_takes_a_level_off_each_enemy_it_reaches() {
    // The giant (put down on his own half, then held at (9000, 20000) on the red half, the red towers' fire topped up);
    // red Knights held 3000 and 5000 from him on the red half, past a Knight's attack reach (1200 plus both radii) and
    // out of every blue crown tower's (7500 plus both radii). The pulse is made on the 54th tick after his creation tick (2700 ms
    // left after it, 50 a tick); its ring's first update is the next (age 0), and it reaches 3000 - 500 at age 250 (1 +
    // 5999 x 250 / 550 = 2727) and 5000 - 500 at age 450 (4909): ticks 60 and 64. The next pulse is 120 ticks on.
    let mut s = battle();
    let g = giant(&mut s, (9000, 10500));
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 23000), None).expect("Knight A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(12000, 24000), None).expect("Knight B");
    let (m11, m10, m9) = (max_hp("Knight", 11), max_hp("Knight", 10), max_hp("Knight", 9));
    assert_eq!(s.entity(a).expect("A").max_hp, m11, "a level-11 Knight to start");
    assert!(s.debug_set_hp(a, 1000));
    let mut drops: [Vec<(u32, i32, i32)>; 2] = [Vec::new(), Vec::new()];
    for k in 1..=200u32 {
        let top = s.entity(g).expect("the giant").max_hp;
        assert!(s.debug_set_pos(g, n(9000, 20000)) && s.debug_set_hp(g, top));
        assert!(s.debug_set_pos(a, n(9000, 23000)) && s.debug_set_pos(b, n(12000, 24000)));
        let before = [a, b].map(|id| s.entity(id).expect("a Knight").max_hp);
        s.tick();
        for (w, id) in [a, b].iter().enumerate() {
            let e = s.entity(*id).expect("a Knight held alive");
            if e.max_hp != before[w] {
                drops[w].push((k, e.max_hp, e.hp));
            }
        }
    }
    let ticks = |w: usize| drops[w].iter().map(|d| d.0).collect::<Vec<_>>();
    // status.DELEVEL_PULSE_AGE = client16635_after_the_moves: a tick sooner than the reading above (start_of_tick's 60 and 64).
    assert_eq!(ticks(0), [59, 179], "Knight A (3000): {drops:?}");
    assert_eq!(ticks(1), [63, 183], "Knight B (5000): {drops:?}");
    assert_eq!((drops[0][0].1, drops[0][1].1), (m10, m9), "one level a pulse: {drops:?}");
    assert_eq!(drops[0][0].2, (1000_i64 * m10 as i64 / m11 as i64) as i32, "1000 of {m11} kept in proportion: {drops:?}");
}

#[test]
fn the_drop_runs_down_the_records_own_ladder_past_the_cards_first_level() {
    // THE FLOOR IS THE RECORD'S LADDER, not the card's playable range: the debuff's `character_level >= 1` counts the
    // victim OBJECT's 0-based index, and every unit row is a Common object entered from unified level 1. A red Princess
    // (Legendary: level 11 is her third) and a red Golden Knight (Champion: level 11 is his first) held 3000 from the
    // giant, topped up each tick; three pulses reach them (ticks 60, 180 and 300).
    let mut s = battle();
    let g = giant(&mut s, (9000, 10500));
    let p = s.scenario_spawn_now(Team::Red, "Princess", n(6000, 10500), None).expect("the Princess");
    let gk = s.scenario_spawn_now(Team::Red, "GoldenKnight", n(12000, 10500), None).expect("the Golden Knight");
    let mut seen: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
    for _ in 1..=320 {
        for (id, at) in [(g, (9000, 10500)), (p, (6000, 10500)), (gk, (12000, 10500))] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_pos(id, n(at.0, at.1)) && s.debug_set_hp(id, top));
        }
        s.tick();
        for (w, id) in [p, gk].iter().enumerate() {
            let m = s.entity(*id).expect("held alive").max_hp;
            if seen[w].last() != Some(&m) {
                seen[w].push(m);
            }
        }
    }
    assert_eq!(seen[0], [11, 10, 9, 8].map(|l| max_hp("Princess", l)), "the Princess: 11, 10, 9, 8 (her card starts at 9)");
    assert_eq!(seen[1], [11, 10, 9, 8].map(|l| max_hp("GoldenKnight", l)), "the Golden Knight: 11, 10, 9, 8 (his card starts at 11)");
    assert_eq!([max_hp("GoldenKnight", 11), max_hp("GoldenKnight", 8)], [1799, 1356], "the champion's own ladder, as the client's row reads");
}

/// Which of a red Knight and the Clone spell's copy of it the pulses took a level off, on `db`: (the Knight, the copy).
/// Both are held 3000 and 3162 from the giant, topped up, for 200 ticks (two pulses reach them).
fn knight_and_copy_dropped(db: CardDb) -> (bool, bool) {
    let mut cfg = BattleConfig::with_cards(db);
    cfg.decks = [vec!["ElectroGiant".into(), "Knight".into()], vec!["Knight".into(), "Clone".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let g = giant(&mut s, (9000, 10500));
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 23000), None).expect("the Knight");
    s.spawn_unit(Team::Red, "Clone", n(9000, 23000), None).expect("cast the Clone");
    let (mut copy, mut first) = (None, [None, None]);
    for _ in 1..=200u32 {
        let top = s.entity(g).expect("the giant").max_hp;
        assert!(s.debug_set_pos(g, n(9000, 20000)) && s.debug_set_hp(g, top));
        assert!(s.debug_set_pos(a, n(9000, 23000)));
        if copy.is_none() {
            copy = s.entities().find(|v| v.team == Team::Red && v.card == "Knight" && v.cloned).map(|v| v.id);
            if let Some(c) = copy {
                first = [Some(s.entity(a).expect("the Knight").max_hp), Some(s.entity(c).expect("the copy").max_hp)];
            }
        }
        if let Some(c) = copy {
            assert!(s.debug_set_pos(c, n(8000, 23000)) && s.debug_set_hp(c, 1000), "the copy held alive");
        }
        s.tick();
    }
    let c = copy.expect("the scene drifted: the Clone made no copy");
    let now = [s.entity(a).expect("the Knight").max_hp, s.entity(c).expect("the copy held alive").max_hp];
    (Some(now[0]) != first[0], Some(now[1]) != first[1])
}

#[test]
fn under_the_no_clones_filter_the_pulse_passes_over_a_clone_copy() {
    assert_eq!(knight_and_copy_dropped(no_clones_table()), (true, false), "the Knight drops, its copy does not");
    assert_eq!(knight_and_copy_dropped(table()), (true, true), "the 16.635 table's ring takes both");
}
