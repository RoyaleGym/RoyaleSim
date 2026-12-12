//! THE BUFF ROWS OF THEIR OWN (card.rs `BuffTable::push_own`, `push_row`, `push_mark`; `CardDb::own_buffs`) on all five
//! tables.
//!
//! A row of its own is told apart by its index: the loader never merges it with another row by value, either way. An
//! engine-made one (`OwnBuff::Engine`) carries columns the engine sets for a mechanic of its own, under a name no buff row
//! of the card table carries: a look-up of a `buffs` name in the table gives the columns of the table's row of that name,
//! and would give that row's for the engine's. The others stand for the card table's own rows: the Hero Ice Wizard's marks
//! and freeze carry their rows' own columns (`OwnBuff::Row`), and the Evo Cannon's bomb mark (`OwnBuff::Mark`) carries
//! none, its row's one hit dealt by the bomb's impact, so a unit carries the row the client hangs, for its BuffTime.
//!
//! THE CHECKS:
//!   1. `every_own_row_of_the_five_tables`: on each table the rows of their own, by name and kind, are exactly the list
//!      pinned here (`want`: 10 on 15.535.29, 15 on 16.402 and 16.635, 16 on both 17.456 tables, one Mark, three Rows
//!      from 16.402 on, the rest engine-made); each index carries its one name (nothing merged into it); no engine-made
//!      name is a buff row name of the table (the table's text searched as a look-up searches it: every object with a `name`
//!      and a `spawn_speed_multiplier_raw`); every Row and Mark names one; and no row read after a row of its own
//!      carries its columns, so keeping the rows apart both ways moved no index on any of the five tables;
//!   2. `an_engine_made_row_named_after_a_table_row_is_refused`: the 16.635 table with one more buff row, named
//!      MegaMinion_hero_Damage_Buff (the Hero Mega Minion's engine-made strike row), refuses the Hero Mega Minion,
//!      naming the clash, and every other record loads as it did;
//!   3. `a_mark_names_a_row_of_the_table`: the 16.635 table whose Evo Cannon bomb hangs a row the table does not carry
//!      refuses the Evo Cannon, naming the row, and every other record loads as it did.
//!
//! The unit test card.rs `a_row_of_its_own_takes_no_later_row` pins the merge's other direction: a row interned after a
//! row of its own with its very columns takes an index of its own.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! own_buff_rows`, and `--lib a_row_of_its_own_takes_no_later_row`):
//!   * `own_name_shadow_unchecked` -- an engine-made row takes a table row's name: (2) red, and the unit test;
//!   * `own_row_merges_by_value` -- a later row merges into a row of its own: the unit test red; (1) stays green, as no
//!     shipped table carries such a row.
#![allow(unexpected_cfgs)]

use royalesim::card::{CardDb, CardSource, OwnBuff};
use royalesim::state::CardTable;
use std::collections::BTreeSet;

const TABLES: [CardTable; 5] = [
    CardTable::Client15535,
    CardTable::Client160402017Install,
    CardTable::Client160635007Nov03,
    CardTable::Client172612006,
    CardTable::Client172612006Dec07,
];

/// Every buff row name a cards.json text writes out, found as a look-up of a name finds them.
fn table_rows(doc: &serde_json::Value) -> BTreeSet<String> {
    fn walk(v: &serde_json::Value, out: &mut BTreeSet<String>) {
        match v {
            serde_json::Value::Object(m) => {
                if m.contains_key("spawn_speed_multiplier_raw") {
                    if let Some(n) = m.get("name").and_then(serde_json::Value::as_str) {
                        out.insert(n.to_string());
                    }
                }
                m.values().for_each(|x| walk(x, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = BTreeSet::new();
    walk(doc, &mut out);
    out
}

fn doc(t: CardTable) -> serde_json::Value {
    let (text, _) = CardDb::table_text(t).unwrap_or_else(|e| panic!("{t:?}: {e}"));
    serde_json::from_str(&text).expect("the table parses")
}

fn own_rows(db: &CardDb) -> Vec<(String, OwnBuff)> {
    db.own_buffs.iter().map(|&(k, o)| (db.buff_names[k as usize].clone(), o)).collect()
}

/// THE ROWS OF THEIR OWN OF EACH TABLE, in index order: the cards' (the Monk's deflect, the Little Prince's guard,
/// 17.456's Barbarian King), the evolutions' (the Evo Cannon's bomb mark, the Evo Goblin Cage's captive), then the hero
/// forms' (the Hero Ice Wizard and the Hero Electro Wizard from the 16.402 tables on).
fn want(t: CardTable) -> Vec<(&'static str, OwnBuff)> {
    use OwnBuff::{Engine, Mark, Row};
    let mut v = vec![("Deflect deflect stay", Engine), ("ChampGuardianAbility hold", Engine)];
    if matches!(t, CardTable::Client172612006 | CardTable::Client172612006Dec07) {
        v.push(("BarbarianKing_Ability root", Engine));
    }
    v.extend([
        ("Cannon_EV1_barrage_damage_buff", Mark),
        ("GoblinCage_EV1 captive", Engine),
        ("MegaMinion_hero_Damage_Buff", Engine),
        ("EliteArcherHero_Ability decoy stay", Engine),
        ("BowlerHeroAbility siege rate", Engine),
        ("GoblinHero_Ability flag", Engine),
        ("BarbLogHeroAbility re-roll", Engine),
        ("Tombstone_hero_Ability wait", Engine),
    ]);
    if t != CardTable::Client15535 {
        v.extend([
            ("IceWizardHeroCold", Row),
            ("IceWizardHeroSlow", Row),
            ("IceWizardHero_FreezeBuff", Row),
            ("ElectroWizardHero_Ability surge rate", Engine),
            ("ElectroWizardHero_Ability surge root", Engine),
        ]);
    }
    v
}

/// 1. The rows of their own on every table, and what holds of each.
#[test]
fn every_own_row_of_the_five_tables() {
    for t in TABLES {
        let db = CardDb::load_table(t).unwrap_or_else(|e| panic!("{t:?}: {e}"));
        let rows = table_rows(&doc(t));
        let own = own_rows(&db);
        let pinned: Vec<(String, OwnBuff)> = want(t).into_iter().map(|(n, o)| (n.to_string(), o)).collect();
        assert_eq!(own, pinned, "{t:?}: the rows of their own");
        for &(k, kind) in &db.own_buffs {
            let name = &db.buff_names[k as usize];
            assert!(!name.contains('|'), "{t:?}: a row merged into the row of its own {name}");
            match kind {
                OwnBuff::Engine => assert!(!rows.contains(name), "{t:?}: the engine-made row {name} carries a table row's name"),
                OwnBuff::Row | OwnBuff::Mark => assert!(rows.contains(name), "{t:?}: the {kind:?} {name} names no row of the table"),
            }
            // A row read after it with its very columns would have merged into it before RoyaleSim 0.1.71 (`intern`);
            // none does, so keeping them apart moved no index.
            let def = db.buffs[k as usize];
            let later: Vec<&String> = (k as usize + 1..db.buffs.len())
                .filter(|&j| !db.own_buffs.iter().any(|&(o, _)| o as usize == j) && db.buffs[j] == def)
                .map(|j| &db.buff_names[j])
                .collect();
            assert!(later.is_empty(), "{t:?}: rows read after the row of its own {name} carry its columns: {later:?}");
        }
    }
}

/// The 16.635 table's text with `edit` made, loaded.
fn edited(edit: impl FnOnce(&mut serde_json::Value)) -> CardDb {
    let mut v = doc(CardTable::Client160635007Nov03);
    edit(&mut v);
    CardDb::from_json_str(&serde_json::to_string(&v).unwrap(), CardSource::Embedded).expect("the edited table loads")
}

/// Records refused, each (name, why).
type Refused = Vec<(String, String)>;

/// The records an edit moved: (cards refused, evolutions refused, hero forms refused) beyond the unedited table's.
fn refusals(db: &CardDb) -> (Refused, Refused, Refused) {
    let base = CardDb::load_table(CardTable::Client160635007Nov03).unwrap();
    let new = |now: &[(String, String)], was: &[(String, String)]| now.iter().filter(|r| !was.contains(r)).cloned().collect::<Vec<_>>();
    (new(&db.rejected, &base.rejected), new(&db.rejected_evolutions, &base.rejected_evolutions), new(&db.rejected_forms, &base.rejected_forms))
}

/// 2. A table row named as the Hero Mega Minion's engine-made strike row refuses that form, naming the clash.
#[test]
fn an_engine_made_row_named_after_a_table_row_is_refused() {
    let base = CardDb::load_table(CardTable::Client160635007Nov03).unwrap();
    assert!(base.rejected_forms.iter().all(|(n, _)| n != "MegaMinion_hero"), "the Hero Mega Minion does not load unedited");
    let db = edited(|v| {
        let buffs = v["buffs"].as_object_mut().expect("the table's buffs map");
        let mut row = buffs.get("Rage").cloned().expect("the Rage row");
        row["name"] = serde_json::Value::from("MegaMinion_hero_Damage_Buff");
        buffs.insert("MegaMinion_hero_Damage_Buff".into(), row);
    });
    let (cards, evos, forms) = refusals(&db);
    assert_eq!((cards.len(), evos.len()), (0, 0), "another record moved: {cards:?} {evos:?}");
    assert_eq!(forms.len(), 1, "{forms:?}");
    assert_eq!(forms[0].0, "MegaMinion_hero");
    assert!(forms[0].1.contains("engine-made buff row named MegaMinion_hero_Damage_Buff"), "{}", forms[0].1);
}

/// 3. An Evo Cannon whose bomb hangs a row the table does not carry is refused, naming the row.
#[test]
fn a_mark_names_a_row_of_the_table() {
    let db = edited(|v| {
        let evo = v["evolutions"].as_array_mut().unwrap().iter_mut().find(|e| e.get("evo_barrage").is_some()).expect("the Evo Cannon");
        evo["evo_barrage"]["buff"] = serde_json::Value::from("NoSuchBuffRow");
    });
    let (cards, evos, forms) = refusals(&db);
    assert_eq!((cards.len(), forms.len()), (0, 0), "another record moved: {cards:?} {forms:?}");
    assert_eq!(evos.len(), 1, "{evos:?}");
    assert_eq!(evos[0].0, "Cannon_EV1");
    assert!(evos[0].1.contains("\"NoSuchBuffRow\", which the card table does not carry"), "{}", evos[0].1);
}
