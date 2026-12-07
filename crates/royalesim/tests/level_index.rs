//! THE CLIENT'S 0-BASED LEVEL INDEXES (the levels dimension's findings F2, F3 and F4), on the 16.635 table at level 11.
//!
//! Every `*LevelIndex` column of the client's rows counts from 0: the rarities' own `TournamentLevelIndex` is 10 for
//! Common, which is unified level 11 (tools/extract_cards.py prints it). Two rules read one, and neither read it as an
//! index before:
//!
//!   1. THE EVO ELECTRO GIANT'S DE-LEVEL FLOOR (card.rs `DelevelPulseDef`, state.rs `pulse_pass` / `level_down`).
//!      characters/electro_giant_ev1.toml `ElectroGiant_EV1_Reduce_Level_Action` runs its ActionSetCharacterLevel of -1
//!      while `character_level >= 1`, and `character_level` is the VICTIM OBJECT's index. Every unit row of the client's
//!      characters table is Rarity Common with the unified level-1 values (calibration combat.STAT_BASE_LEVEL), so the
//!      floor is unified level 1 for every victim: a level-11 champion (index 10) drops ten times. The engine stopped at
//!      the CARD rarity's first level instead (a Champion's 11, a Legendary's 9), so a tournament-level champion was
//!      never de-leveled at all.
//!   2. THE EVO P.E.K.K.A.'S KILL-HEAL VICTIM (tools/extract_cards.py `kill_heal_block`, card.rs `KillHealDef`,
//!      state.rs `kill_heals`). characters/pekka_ev1.toml `PekkaEV1_WriteVictimHp` writes the victim's hitpoints and
//!      shield at `HitpointsLevelIndex` 10, i.e. unified level 11, and `PekkaEV1_Heal` picks its tier by
//!      `victim_hp + victim_shield_hp` against 990 and 1990. The engine read the index as a level (10), sizing every
//!      victim one ladder step short, and ignored the shield the row sums in.
//!
//! WHAT IS PINNED, each an exact client figure:
//!   * a level-11 Golden Knight and a level-11 Archer Queen (both Champion cards) drop a level on each pulse that reaches
//!     them, to their Common object ladder's 10 and 9: 1799 / 1637 / 1490 and 1000 / 911 / 828;
//!   * a Bowler killed at level 11 (2081, over 1990) heals the level-11 P.E.K.K.A. the third heal, 606, not the 320 the
//!     level-10 size (1894) picks;
//!   * a Hero Knight victim (1766 hitpoints plus its 512 shield at level 11 = 2278, over 1990) heals her the third heal,
//!     606, where its hitpoints alone (1766) pick the 320.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! level_index`):
//!   * `delevel_stops_at_card_rarity` (state.rs `level_down`) -> `a_pulse_takes_a_champion_down_from_level_11` red;
//!   * `kill_heal_level_index_as_level` (card.rs `KillHealDef`'s loader) -> `the_kill_heal_sizes_a_bowler_at_level_11`
//!     red;
//!   * `kill_size_ignores_shield` (state.rs `kill_heals`) -> `the_kill_heal_sizes_a_shielded_victim_with_its_shield` red.
//!
//! The Hero Knight's born-with shield is `CardDef::spawn_shield_pct` (its row's OnStartingAction sets 0 %): the ROW's
//! ShieldHitpoints stays whole on the card, which is what this size reads. tests/hero_knight.rs's `shield_start_ignored`
//! covers the born-with share.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const TABLE: CardTable = CardTable::Client160635007Nov03;

/// The 16.635 table (tests/common `calib_for_table` gives it the shipped ledger with cards.CARD_TABLE =
/// client160635007_20261103).
fn config_16635() -> BattleConfig {
    let db = CardDb::load_table(TABLE).expect("the 16.635 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

/// The level-`level` maximum of `card` on the 16.635 table, as the engine scales it (the CARD's own playable ladder).
fn max_hp(card: &str, level: i32) -> i32 {
    let db = CardDb::load_table(TABLE).expect("the 16.635 table");
    let i = db.index(card).unwrap_or_else(|| panic!("{card}: {:?}", db.rejected));
    db.scaled(i, level, db.get(i).hitpoints).expect("the level")
}

/// The level-`level` maximum of `card` on the Common ladder, which every unit row of the client's characters table is
/// entered from (calibration combat.STAT_BASE_LEVEL object_rarity_local_1). Read through `CardDb::rarity_scaled`, whose
/// path is the RARITY's ladder from its local 1 and so independent of the card's playable range.
fn common_hp(card: &str, level: i32) -> i32 {
    let db = CardDb::load_table(TABLE).expect("the 16.635 table");
    let i = db.index(card).unwrap_or_else(|| panic!("{card}: {:?}", db.rejected));
    db.rarity_scaled("Common", level, db.get(i).hitpoints).expect("the level")
}

/// A battle on the 16.635 table: blue's deck led by the Evo Electro Giant, red's by `red`, both sides at level 11, blue's
/// princess towers down so no crown tower reaches the scene.
fn battle(red: &[&str]) -> BattleState {
    let mut cfg = config_16635();
    cfg.decks = [vec!["ElectroGiant".into(), "Knight".into()], red.iter().map(|s| s.to_string()).collect()];
    cfg.forms = [vec![1, 0], vec![0; red.len()]];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s
}

/// An evolved Electro Giant put down at `at` (milli-tiles) and the ticks run until he stands: his id.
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

/// THE DE-LEVEL FLOOR (F2): a level-11 champion drops on each pulse, as the row's `character_level >= 1` says.
/// The giant is held at G, the two champions 3000 to either side of him and topped up each tick; the pulses reach them on
/// the 60th, the 180th and the 300th tick after his creation (tests/evo_electro_giant.rs measures the same ring), so each
/// is taken three times in 320 and drops 11 -> 10 -> 9 -> 8.
#[test]
fn a_pulse_takes_a_champion_down_from_level_11() {
    let (g_at, l_at, r_at) = ((9000, 10500), (6000, 10500), (12000, 10500));
    let mut s = battle(&["Knight", "GoldenKnight", "ArcherQueen"]);
    let g = giant(&mut s, g_at);
    let gk = s.scenario_spawn_now(Team::Red, "GoldenKnight", n(r_at.0, r_at.1), None).expect("the Golden Knight");
    let aq = s.scenario_spawn_now(Team::Red, "ArcherQueen", n(l_at.0, l_at.1), None).expect("the Archer Queen");
    assert_eq!([11, 10, 9].map(|l| common_hp("GoldenKnight", l)), [1799, 1637, 1490], "the Golden Knight's ladder, as the client's row reads");
    assert_eq!([11, 10, 9].map(|l| common_hp("ArcherQueen", l)), [1000, 911, 828], "the Archer Queen's ladder");
    let mut seen: [Vec<(i32, i32)>; 2] = [Vec::new(), Vec::new()];
    for _ in 1..=320 {
        for (id, at) in [(g, g_at), (gk, r_at), (aq, l_at)] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_pos(id, n(at.0, at.1)) && s.debug_set_hp(id, top));
        }
        s.tick();
        for (w, id) in [gk, aq].iter().enumerate() {
            let e = s.entity(*id).expect("held alive");
            if seen[w].last().map(|s| s.0) != Some(e.level) {
                seen[w].push((e.level, e.max_hp));
            }
        }
    }
    assert_eq!(seen[0], [(11, 1799), (10, 1637), (9, 1490), (8, 1356)], "the Golden Knight, on each pulse: {seen:?}");
    assert_eq!(seen[1], [(11, 1000), (10, 911), (9, 828), (8, 754)], "the Archer Queen, on each pulse: {seen:?}");
}

/// THE KILL-HEAL SIZE LEVEL (F3): `HitpointsLevelIndex` 10 is unified level 11, so a level-11 Bowler (2081) is over the
/// 1990 line and picks the third heal, 606, where the level-10 size (1894) picks the second, 320.
#[test]
fn the_kill_heal_sizes_a_bowler_at_level_11() {
    assert_eq!([11, 10].map(|l| max_hp("Bowler", l)), [2081, 1894], "the Bowler's two sizes, either side of 1990");
    assert_eq!(kill_heal("Bowler"), 606, "the third heal: the victim is sized at level 11");
    assert_eq!(kill_heal("Knight"), 320, "a Knight (1766 at 11, 1607 at 10) is over 990 under both readings");
}

/// THE SHIELD IN THE SIZE (F4): the row sums `victim_hp + victim_shield_hp`. A Hero Knight's 1766 hitpoints plus its 512
/// shield at level 11 is 2278, over 1990, so the third heal (606); its hitpoints alone pick the second (320).
#[test]
fn the_kill_heal_sizes_a_shielded_victim_with_its_shield() {
    let db = CardDb::load_table(TABLE).expect("the 16.635 table");
    let i = db.index("Knight_hero").expect("the Hero Knight");
    let shield = db.scaled(i, 11, db.get(i).shield_hitpoints).expect("the level");
    assert_eq!((max_hp("Knight_hero", 11), shield), (1766, 512), "the Hero Knight's hitpoints and shield at 11");
    assert_eq!(kill_heal("Knight_hero"), 606, "the third heal: 1766 + 512 is over 1990");
}

/// THE LADDER ITSELF (card.rs `ladder_multiplier` / `ladder_scaled`): the record's own levels, from its base (unified 1)
/// up, without the CARD's playable range; and the card's own range still enforced by `level_multiplier`, so a champion is
/// still played from 11 alone.
#[test]
fn a_champions_record_ladder_runs_from_level_1_while_its_card_starts_at_11() {
    let db = CardDb::load_table(TABLE).expect("the 16.635 table");
    let gk = db.index("GoldenKnight").expect("the Golden Knight");
    assert_eq!((db.ladder_multiplier(gk, 11), db.ladder_multiplier(gk, 10), db.ladder_multiplier(gk, 1)), (Ok(256), Ok(233), Ok(100)));
    assert!(db.ladder_multiplier(gk, 0).is_err(), "the ladder starts at unified level 1");
    assert_eq!(db.ladder_scaled(gk, 1, db.get(gk).hitpoints), Ok(703), "the row's level-1 value at its base");
    assert!(db.level_multiplier(gk, 10).is_err(), "the card is still played from 11 alone");
    assert_eq!(db.level_multiplier(gk, 11), Ok(256), "and its level 11 is the same 256 %");
}

/// What killing a red `victim` heals a level-11 Evo P.E.K.K.A. over the 30 ticks after the kill (tests/kill_heal_size.rs's
/// scene, on the 16.635 table under the shipped arms).
fn kill_heal(victim: &str) -> i32 {
    let mut cfg = config_16635();
    cfg.decks = [vec!["Pekka".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let (at, v_at) = (n(9000, 12500), n(9000, 13700));
    s.spawn_unit(Team::Blue, "Pekka_EV1", at, None).expect("the P.E.K.K.A.");
    let v = s.scenario_spawn_now(Team::Red, victim, v_at, None).expect("the victim");
    s.tick();
    let pk = find_live(&s, Team::Blue, "Pekka_EV1").first().expect("the P.E.K.K.A.").id;
    let mut killed = false;
    for _ in 0..200 {
        assert!(s.debug_set_pos(pk, at));
        assert!(s.debug_set_pos(v, v_at));
        assert!(s.debug_set_hp(v, 1));
        assert!(s.debug_set_hp(pk, 2000));
        s.tick();
        if s.entity(v).is_none() {
            killed = true;
            break;
        }
    }
    assert!(killed, "{victim}: no kill in 200 ticks");
    let before = s.entity(pk).expect("the P.E.K.K.A.").hp;
    for _ in 0..30 {
        assert!(s.debug_set_pos(pk, at));
        s.tick();
    }
    s.entity(pk).expect("the P.E.K.K.A.").hp - before
}
