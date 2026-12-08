//! THE CARD TABLE A BATTLE LOADS (calibration cards.CARD_TABLE; card.rs `CardDb::load_table`, state.rs `CardTable`).
//!
//! Option B moves the engine's card tables to the current client: since RoyaleSim 0.1.65 the ledger ships the 16.635
//! client's table, and a battle picks another by the key. Pinned:
//!   1. the ledger ships the 16.635 table (the Royal Ghost's 450 hitpoints), and the client15535 arm still loads the
//!      15.535.29 one (473);
//!   2. the 16.402 client's tables with its 2026-10-06 and 2026-10-19 content updates (client160402017_20261006,
//!      client160402017_20261019) were removed in RoyaleSim 0.1.65: an override naming either, and a saved battle that
//!      ran either, is refused with an error that names the table, that release and the current client's table (a
//!      save's ending with the remedy a save has, `SAVE_ADVICE`, not the override's advice);
//!   3. a battle saved under each arm restores on its table (`BattleState::load`);
//!   4. the install-time arm (client160402017, content 16.402.2) loads that table, with the values from before the
//!      2026-10-06 update (the Royal Ghost's 473, the Skeletons' 700 ring, where the 16.635 table carries 450 and 500)
//!      and the same cards as the 16.635 table;
//!   5. the 16.635 arm (client160635007_20261103, build 160635007, content 16.635.8) loads that table: the Season 88
//!      values (the Minion Giant's 60 against 66, the Rune Giant's enchant ending 500 ms after his death against 5000,
//!      the Skeletons' 500 ring), the Evo Electro Giant's pulse on CommonAreaDamageFilter (it takes a Clone copy), the
//!      Golden Knight's button refunded until delivered (an unmodelled key, listed), the Evo Giant (a form of that table
//!      alone), and its compiled-in copy the committed file;
//!   6. `BattleConfig::with_cards` names the table its cards are (`CardTable::of_version`): the 15.535.29 cards under
//!      client15535 although the ledger ships another, so a battle on them saved and restored by `BattleState::load`
//!      comes back on them; cards of no listed table keep the ledger's;
//!   7. the 17.456 client (client_arms "17.456": cards.CARD_TABLE = client172612006, status.BUFF_PULSE_AMOUNT =
//!      per_pulse) loads that table: its buffs per hit (the Poison's 36 a hit, 8 on a crown tower), the 16.635 card ids
//!      with the Barbarian King appended, its compiled-in copy the committed file; a battle runs on it under per_pulse,
//!      is refused on it under the shipped pulse arm, and a battle saved under it restores on it.
//!   8. the 17.456 client with its Season 90 content (2026-12-07) (client_arms "17.456-20261207": cards.CARD_TABLE =
//!      client172612006_20261207, per_pulse) loads that table: per-hit buffs, every 17.456 card at its 17.456 id, its
//!      compiled-in copy the committed file; a battle runs on it under per_pulse, is refused on it under the shipped
//!      pulse arm, and a battle saved under it restores on it. Its content is re-extracted when the real 2026-12-07
//!      content lands, so nothing here pins one card's numbers on it: its structure only.
//!
//! Plant card_table_unread: every arm loads the 15.535.29 table and every blob restores on it, so 1, 3, 4, 5, 7 and 8
//! go red.
//! Plant with_cards_keeps_ledger_table: the config names the ledger's table whatever its cards are, so 6 goes red. (2)
//! fails as serde's or the override's plain error without the removed rows (src/removed_arms.rs).
use royalesim::card::{
    CardDb, CardSource, CARDS_160402017_INSTALL_VERSION, CARDS_160635007_20261103_FILE, CARDS_160635007_20261103_VERSION,
    EMBEDDED_CARDS_160635007_20261103_JSON,
    CARDS_172612006_FILE, CARDS_172612006_VERSION, EMBEDDED_CARDS_172612006_JSON,
    CARDS_172612006_20261207_FILE, CARDS_172612006_20261207_VERSION, EMBEDDED_CARDS_172612006_20261207_JSON,
};
use royalesim::fixed::milli;
use royalesim::removed_arms::{ARMS_REMOVED_IN_0_1_65, SAVE_ADVICE};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, PulseAmount};
use std::collections::BTreeMap;

const V15535: &str = "cards-15535.1";
/// The two tables removed in RoyaleSim 0.1.65: (their cards.CARD_TABLE name, the variant a save of theirs carries).
const REMOVED: [(&str, &str); 2] = [("client160402017_20261006", "Client160402017"), ("client160402017_20261019", "Client160402017Oct19")];

/// The shipped ledger with cards.CARD_TABLE = `name`.
fn arm(name: &str) -> Calib {
    try_arm(name).expect("the override applies")
}

fn try_arm(name: &str) -> Result<Calib, String> {
    let mut o = BTreeMap::new();
    o.insert("cards.CARD_TABLE".to_string(), format!("{name:?}"));
    Calib::shipped_with_overrides(&o).map(|c| c.0)
}

fn ghost_hitpoints(db: &CardDb) -> i32 {
    db.get(db.index("Ghost").expect("the Royal Ghost loads")).hitpoints
}

/// The error names the removed table, the release that removed it and the current client's table.
fn says_why(e: &str, name: &str) {
    for want in ["cards.CARD_TABLE", name, ARMS_REMOVED_IN_0_1_65, "client160635007_20261103", "16.402"] {
        assert!(e.contains(want), "the refusal does not name {want:?}: {e}");
    }
}

/// A save's refusal ends with the remedy a save has (`SAVE_ADVICE`), not the override's advice to name the current table.
fn advises_a_save(e: &str) {
    assert!(e.ends_with(SAVE_ADVICE), "a save's refusal does not end with the save's remedy: {e}");
    assert!(!e.contains("name it instead"), "a save's refusal gives an override's advice: {e}");
}

/// (1)
#[test]
fn the_ledger_ships_the_16635_table() {
    assert_eq!(Calib::shipped().card_table, CardTable::Client160635007Nov03);
    let db = CardDb::load_table(Calib::shipped().card_table).expect("the shipped table loads");
    assert_eq!(db.version, CARDS_160635007_20261103_VERSION);
    assert_eq!(ghost_hitpoints(&db), 450, "the 16.635 table's own Royal Ghost");
    let c = arm("client15535");
    assert_eq!(c.card_table, CardTable::Client15535);
    let old = CardDb::load_table(c.card_table).expect("the 15.535.29 table loads");
    assert_eq!((old.version.as_str(), ghost_hitpoints(&old)), (V15535, 473), "the 15.535.29 table by its key");
}

/// (2) an override naming a removed table.
#[test]
fn an_override_naming_a_removed_table_is_refused_saying_why() {
    for (name, _) in REMOVED {
        let e = try_arm(name).expect_err("a removed table loaded");
        says_why(&e, name);
        assert!(e.contains("name it instead"), "an override's refusal does not say what to name: {e}");
        assert_eq!(CardTable::from_calibration_name(name), None, "{name} still parses");
    }
    // the ledger's candidates no longer list them
    let ledger: serde_json::Value = serde_json::from_str(royalesim::py::EMBEDDED_CALIBRATION_JSON).expect("the ledger");
    let cands: Vec<&str> = ledger["cards"]["CARD_TABLE"]["candidates"].as_array().expect("candidates").iter().filter_map(|c| c.as_str()).collect();
    assert_eq!(
        cands,
        ["client15535", "client160402017", "client160635007_20261103", "client172612006", "client172612006_20261207"],
        "the arms the engine runs"
    );
    for c in cands {
        assert!(CardTable::from_calibration_name(c).is_some(), "{c}: a candidate the engine does not parse");
    }
}

/// (2) a saved battle that ran a removed table, restored by `BattleState::load` (which picks its table from the save)
/// and by `load_with` on explicit cards.
#[test]
fn a_saved_battle_that_ran_a_removed_table_is_refused_saying_why() {
    let mut s = BattleState::new(7, BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table")));
    for _ in 0..5 {
        s.tick();
    }
    let blob = s.save();
    BattleState::load(&blob).unwrap_or_else(|e| panic!("the battle's own save does not load: {e}"));
    for (name, variant) in REMOVED {
        let mut v: serde_json::Value = serde_json::from_slice(&blob).expect("a save is JSON");
        v["calib"]["card_table"] = serde_json::Value::String(variant.to_string());
        let edited = serde_json::to_vec(&v).unwrap();
        let e = BattleState::load(&edited).err().unwrap_or_else(|| panic!("a save that ran {name} loaded"));
        says_why(&e, name);
        advises_a_save(&e);
        let e = BattleState::load_with(&edited, s.config().cards.clone(), royalesim::arena::Arena::shipped())
            .err()
            .unwrap_or_else(|| panic!("a save that ran {name} loaded on explicit cards"));
        says_why(&e, name);
        advises_a_save(&e);
    }
}

/// (3)
#[test]
fn a_saved_battle_restores_on_the_table_it_ran() {
    for (name, version) in [
        ("client15535", V15535),
        ("client160402017", CARDS_160402017_INSTALL_VERSION),
        ("client160635007_20261103", CARDS_160635007_20261103_VERSION),
        ("client172612006", CARDS_172612006_VERSION),
        ("client172612006_20261207", CARDS_172612006_20261207_VERSION),
    ] {
        let mut c = arm(name);
        if matches!(c.card_table, CardTable::Client172612006 | CardTable::Client172612006Dec07) {
            c.buff_pulse_amount = PulseAmount::PerPulse; // their buffs are per hit (7, 8)
        }
        let mut cfg = BattleConfig::with_cards(CardDb::load_table(c.card_table).expect("the table loads"));
        cfg.calib = c;
        let mut s = BattleState::new(7, cfg);
        for _ in 0..20 {
            s.tick();
        }
        let back = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(back.config().cards.version, version, "{name}");
        assert_eq!(back.state_hash(), s.state_hash(), "{name}");
    }
}

/// (4)
#[test]
fn the_install_arm_loads_the_table_from_before_the_update() {
    let c = arm("client160402017");
    assert_eq!(c.card_table, CardTable::Client160402017Install);
    let db = CardDb::load_table(c.card_table).expect("the install-time table loads");
    assert_eq!(db.version, CARDS_160402017_INSTALL_VERSION, "the arm loads its own table");
    let now = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    assert_eq!((ghost_hitpoints(&db), ghost_hitpoints(&now)), (473, 450), "the Royal Ghost before the 2026-10-06 update");
    let radius = |db: &CardDb| db.get(db.index("Skeletons").expect("Skeletons load")).formation.summon_radius;
    assert_eq!((radius(&db), radius(&now)), (milli(700), milli(500)), "the updates' Skeletons ring");
    // the catalogue, the records ahead of the towers (the units after them differ: the updates' rows)
    let names = |db: &CardDb| db.cards.iter().take_while(|c| c.name != "PrincessTower").map(|c| c.name.clone()).collect::<Vec<_>>();
    assert!(names(&db).len() > 100, "the catalogue: {}", names(&db).len());
    assert_eq!(names(&db), names(&now), "the updates change values, not the catalogue");
}

/// (5)
#[test]
fn the_20261103_arm_loads_the_16635_table() {
    let c = arm("client160635007_20261103");
    assert_eq!(c.card_table, CardTable::Client160635007Nov03);
    let db = CardDb::load_table(c.card_table).expect("the 16.635 table loads");
    let before = CardDb::load_table(CardTable::Client160402017Install).expect("the install-time 16.402 table");
    assert_eq!(db.version, CARDS_160635007_20261103_VERSION, "the arm loads its own table");
    let damage = |db: &CardDb, n: &str| db.get(db.index(n).unwrap_or_else(|| panic!("{n} loads"))).damage;
    assert_eq!((damage(&db, "MinionGiant"), damage(&before, "MinionGiant")), (60, 66), "the Minion Giant's damage");
    let finish = |db: &CardDb| {
        let g = db.get(db.index("GiantBuffer").expect("the Rune Giant loads"));
        g.enchant.as_ref().expect("his enchant").finish_ms
    };
    assert_eq!((finish(&db), finish(&before)), (500, 5000), "the Rune Giant's enchant after his death");
    let radius = |db: &CardDb| db.get(db.index("Skeletons").expect("Skeletons load")).formation.summon_radius;
    assert_eq!(radius(&db), milli(500), "the Skeletons' ring");
    let clones = |db: &CardDb| {
        let g = db.get(db.index("ElectroGiant_EV1").expect("the form loads"));
        g.evo.as_ref().and_then(|v| v.delevel_pulse).expect("his pulse").skips_clones
    };
    assert!(!clones(&db), "the pulse's filter: CommonAreaDamageFilter");
    let listed = |db: &CardDb, key: &str| db.unmodelled.iter().any(|(n, p)| n == "GoldenKnight" && p == key);
    assert!(listed(&db, "cards[].ability.refund_until_delivered"), "the Golden Knight's button: {:?}", db.unmodelled);
    assert!(!listed(&db, "cards[].ability.refund_window_ms") && listed(&before, "cards[].ability.refund_window_ms"));
    // a map section other than units{}: the Evo Cannon's barrage buff stacks by cast
    let buff = ("Cannon_EV1_barrage_damage_buff".to_string(), "buffs{}.cast_id_specific".to_string());
    assert!(db.unmodelled.contains(&buff) && !before.unmodelled.contains(&buff), "{:?}", db.unmodelled);
    // the Evo Giant, a form of the 16.635 table alone
    let rage = db.index("Giant_EV1").and_then(|i| db.get(i).evo.as_ref()).and_then(|v| v.rage_areas);
    assert!(rage.is_some() && before.index("Giant_EV1").is_none(), "the Evo Giant: {:?}", db.rejected_evolutions);
}

/// The 17.456 client's arms (`client_arms("17.456")`), applied to the shipped ledger.
fn client_17456() -> Calib {
    let o = royalesim::client_arms::client_overrides("17.456").expect("the 17.456 client");
    Calib::shipped_with_overrides(&o).expect("its overrides apply").0
}

#[test]
fn the_17456_client_runs_its_own_table_under_per_pulse() {
    // (7)
    let c = client_17456();
    assert_eq!((c.card_table, c.buff_pulse_amount), (CardTable::Client172612006, PulseAmount::PerPulse));
    let db = CardDb::load_table(c.card_table).expect("the 17.456 table loads");
    assert_eq!(db.version, CARDS_172612006_VERSION, "the arm loads its own table");
    assert_eq!(db.pulse_format(), Ok(Some(true)), "its buffs are per hit");
    let poison = db.buff_names.iter().position(|n| n.split('|').any(|m| m == "Poison")).expect("the Poison's buff");
    assert_eq!((db.buffs[poison].damage_per_hit, db.buffs[poison].crown_hit), (36, 8), "the Poison: 36 a hit, 8 a tower");
    let old = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    let names = |db: &CardDb| db.cards.iter().take_while(|c| c.name != "PrincessTower").map(|c| c.name.clone()).collect::<Vec<_>>();
    let (n17, n16) = (names(&db), names(&old));
    assert_eq!(&n17[..n16.len()], &n16[..], "card ids never move");
    assert_eq!(&n17[n16.len()..], &["BarbarianKing".to_string()], "the one new card, appended");
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.calib = c.clone();
    let mut s = BattleState::try_new(3, cfg).expect("a battle on the 17.456 table under per_pulse");
    for _ in 0..20 {
        s.tick();
    }
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = Calib { buff_pulse_amount: Calib::shipped().buff_pulse_amount, ..c };
    let e = BattleState::try_new(3, cfg).expect_err("the 17.456 table under the shipped pulse arm");
    assert!(e.contains("per hit"), "{e}");
}

/// The 17.456 client's arms with its Season 90 content (2026-12-07) (`client_arms("17.456-20261207")`), on the shipped ledger.
fn client_17456_20261207() -> Calib {
    let o = royalesim::client_arms::client_overrides("17.456-20261207").expect("the 17.456 client's 2026-12-07 content");
    Calib::shipped_with_overrides(&o).expect("its overrides apply").0
}

/// (8) Structure only: the table is re-extracted from the real 2026-12-07 content, so no card's numbers are pinned.
#[test]
fn the_17456_20261207_client_runs_its_own_table_under_per_pulse() {
    let c = client_17456_20261207();
    assert_eq!((c.card_table, c.buff_pulse_amount), (CardTable::Client172612006Dec07, PulseAmount::PerPulse));
    assert_eq!(CardTable::of_version(CARDS_172612006_20261207_VERSION), Some(CardTable::Client172612006Dec07));
    assert_eq!(CardTable::Client172612006Dec07.calibration_name(), "client172612006_20261207");
    let db = CardDb::load_table(c.card_table).expect("the 2026-12-07 17.456 table loads");
    assert_eq!(db.version, CARDS_172612006_20261207_VERSION, "the arm loads its own table");
    assert_eq!(db.pulse_format(), Ok(Some(true)), "its buffs are per hit");
    // CARD IDS NEVER MOVE: every card of the 17.456 table at its own id, a card new to this content after them.
    let old = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    assert_eq!(old.version, CARDS_172612006_VERSION, "the 17.456 arm keeps its own table");
    let names = |db: &CardDb| db.cards.iter().take_while(|c| c.name != "PrincessTower").map(|c| c.name.clone()).collect::<Vec<_>>();
    let (new, n17) = (names(&db), names(&old));
    assert!(n17.len() > 100, "the 17.456 catalogue: {}", n17.len());
    assert!(new.len() >= n17.len(), "a 17.456 card is gone: {} against {}", new.len(), n17.len());
    assert_eq!(&new[..n17.len()], &n17[..], "card ids never move");
    for (i, n) in n17.iter().enumerate() {
        assert_eq!(db.index(n), old.index(n), "{n} (17.456 id {i}) moved");
    }
    // a battle runs on it under per_pulse, and is refused on it under the shipped pulse arm
    let mut cfg = BattleConfig::with_cards(db.clone());
    assert_eq!(cfg.calib.card_table, CardTable::Client172612006Dec07, "the config names the table its cards are");
    cfg.calib = c.clone();
    let mut s = BattleState::try_new(3, cfg).expect("a battle on the 2026-12-07 17.456 table under per_pulse");
    for _ in 0..20 {
        s.tick();
    }
    let back = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("a battle on the 2026-12-07 17.456 table: {e}"));
    assert_eq!((back.config().cards.version.as_str(), back.state_hash()), (CARDS_172612006_20261207_VERSION, s.state_hash()));
    assert_eq!(back.config().calib.card_table, CardTable::Client172612006Dec07);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = Calib { buff_pulse_amount: Calib::shipped().buff_pulse_amount, ..c };
    let e = BattleState::try_new(3, cfg).expect_err("the 2026-12-07 17.456 table under the shipped pulse arm");
    assert!(e.contains("per hit"), "{e}");
}

/// (8)
#[test]
fn the_compiled_in_172612006_20261207_table_is_the_committed_file() {
    let on_disk = std::fs::read_to_string(CardDb::repo_file_path(CARDS_172612006_20261207_FILE)).expect("the committed table");
    assert_eq!(EMBEDDED_CARDS_172612006_20261207_JSON.replace("\r\n", "\n"), on_disk.replace("\r\n", "\n"));
    let embedded = CardDb::from_json_str(EMBEDDED_CARDS_172612006_20261207_JSON, CardSource::Embedded).expect("the copy parses");
    let file = CardDb::load_repo_file(CARDS_172612006_20261207_FILE).expect("the file loads");
    let names = |db: &CardDb| db.cards.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
    assert_eq!(embedded.version, CARDS_172612006_20261207_VERSION);
    assert_eq!(names(&embedded), names(&file));
    assert_eq!(CardDb::table_file_name(CardTable::Client172612006Dec07), CARDS_172612006_20261207_FILE);
}

#[test]
fn the_compiled_in_172612006_table_is_the_committed_file() {
    let on_disk = std::fs::read_to_string(CardDb::repo_file_path(CARDS_172612006_FILE)).expect("the committed table");
    assert_eq!(EMBEDDED_CARDS_172612006_JSON.replace("\r\n", "\n"), on_disk.replace("\r\n", "\n"));
    let embedded = CardDb::from_json_str(EMBEDDED_CARDS_172612006_JSON, CardSource::Embedded).expect("the copy parses");
    assert_eq!(embedded.version, CARDS_172612006_VERSION);
}

/// (5)
#[test]
fn the_compiled_in_20261103_table_is_the_committed_file() {
    let on_disk = std::fs::read_to_string(CardDb::repo_file_path(CARDS_160635007_20261103_FILE)).expect("the committed table");
    // A Windows checkout may hand include_str! the file with \r\n; the engine's JSON reader does not care.
    assert_eq!(EMBEDDED_CARDS_160635007_20261103_JSON.replace("\r\n", "\n"), on_disk.replace("\r\n", "\n"));
    let embedded = CardDb::from_json_str(EMBEDDED_CARDS_160635007_20261103_JSON, CardSource::Embedded).expect("the copy parses");
    let file = CardDb::load_repo_file(CARDS_160635007_20261103_FILE).expect("the file loads");
    let names = |db: &CardDb| db.cards.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
    assert_eq!(embedded.version, CARDS_160635007_20261103_VERSION);
    assert_eq!(names(&embedded), names(&file));
}

/// (6) Plant: with_cards_keeps_ledger_table.
#[test]
fn a_config_names_the_table_its_cards_are() {
    let old = CardDb::load_table(CardTable::Client15535).expect("the 15.535.29 table");
    let cfg = BattleConfig::with_cards(old);
    assert_eq!(cfg.calib.card_table, CardTable::Client15535, "the 15.535.29 cards under the 16.635 ledger");
    let mut s = BattleState::new(7, cfg);
    for _ in 0..20 {
        s.tick();
    }
    let back = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("a battle on the 15.535.29 cards: {e}"));
    assert_eq!((back.config().cards.version.as_str(), back.state_hash()), (V15535, s.state_hash()));
    let new = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    assert_eq!(BattleConfig::with_cards(new).calib.card_table, CardTable::Client160635007Nov03);
    let c17 = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    assert_eq!(BattleConfig::with_cards(c17).calib.card_table, CardTable::Client172612006);
    let c17_dec07 = CardDb::load_table(CardTable::Client172612006Dec07).expect("the 2026-12-07 17.456 table");
    assert_eq!(BattleConfig::with_cards(c17_dec07).calib.card_table, CardTable::Client172612006Dec07);
    let y2018 = CardDb::load_repo_file("cards-2018.json").expect("cards-2018.json (tools/extract_cards.py --vintage 2018)");
    assert_eq!(CardTable::of_version(&y2018.version), None, "the 2018 table is no cards.CARD_TABLE arm");
    assert_eq!(BattleConfig::with_cards(y2018).calib.card_table, Calib::shipped().card_table, "no listed table: the ledger's");
}
