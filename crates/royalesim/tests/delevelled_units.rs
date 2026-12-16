//! A UNIT BELOW ITS CARD'S PLAYABLE LEVELS (card.rs `CardDb::scaled`, `unit_level`, on the record's own ladder): an Evo
//! Electro Giant's pulse takes a unit down its record's ladder to unified level 1 (card.rs `DelevelPulseDef`, state.rs
//! `level_down`), and everything the unit then does reads its CURRENT level: its hits, its combo, its button, what it
//! spawns and what its death leaves. A read that refused a level below the card's range (a champion's 11) aborted the
//! battle: a Monk taken to level 10 whose third hit landed.
//!
//! THE SCENES: a red unit held on a point, four blue Evo Electro Giants held around it, put down 30 ticks apart so a pulse
//! takes a level every 30 ticks, all topped up; its button pressed whenever it may be; at the ladder's floor, and once more
//! after 40 ticks there, it is killed and its death runs. WHAT IS PINNED, on the 16.635 and the Season 90 17.456 tables:
//!   1. every champion, at every level it is played at, goes down to unified level 1 with no panic and has there its row's
//!      level-1 hitpoints;
//!   2. a card of each other rarity the same: a Knight, a Musketeer, a Witch (who spawns) and a Night Witch (who spawns and
//!      leaves Bats);
//!   3. every troop and building of the table, its evolutions and hero forms included, at level 11, with no panic;
//!   4. `scaled` and `unit_level` read the ladder from its base, and the card's own range still bounds a play
//!      (`check_levels`, `level_multiplier`).
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! delevelled_units`): entity_level_card_range (card.rs: both reads bounded by the card's range again) -> 1, 2, 3 and 4 red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardKind, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006Dec07];
/// The red unit's point, a blue Cannon's beside it (for one that takes buildings alone) and the giants', native, all on dry
/// ground past the blue king's reach.
const UNIT: (i32, i32) = (9000, 12500);
const CANNON: (i32, i32) = (9000, 11000);
const GIANTS: [(i32, i32); 4] = [(6500, 12500), (11500, 12500), (6500, 10500), (11500, 10500)];
/// Ticks between two giants, and between two levels lost: each giant pulses every 120.
const APART: u32 = 30;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// One scene: `card` (a catalogue name, its form `form`) at `level` on `db`'s table. The level its (first) unit stood at last, its
/// maximum there and its row's level-1 hitpoints, or None when it left the board before the floor (a unit that goes of its own
/// hit, or into another).
fn taken_down(db: &CardDb, card: &str, form: u8, level: i32) -> Option<(i32, i32, i32)> {
    let calib = calib_for_table(db);
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.calib = calib;
    cfg.decks = [vec!["ElectroGiant".into(), "Cannon".into()], vec![card.to_string(), if card == "Knight" { "Archers" } else { "Knight" }.into()]];
    cfg.forms = [vec![1, 0], vec![form, 0]];
    cfg.card_level = [11, level];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(5, cfg).unwrap_or_else(|e| panic!("{card} at {level}: {e}"));
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    let cannon = s.scenario_spawn_now(Team::Blue, "Cannon", n(CANNON), None).expect("the Cannon");
    let idx = db.index(card).expect("a loaded card");
    let record = match form {
        0 => idx,
        FORM_HERO => db.hero_forms.iter().find(|(b, _)| *b == idx).expect("its hero form").1,
        _ => db.forms.iter().find(|(b, _, _)| *b == idx).expect("its evolved form").2,
    };
    let name = db.get(record).name.clone();
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    if s.spawn_unit(Team::Red, &name, n(UNIT), Some(level)).is_err() {
        return None; // no unit a scenario can put down alone
    }
    let mut unit: Option<EntityId> = None;
    let mut giants: Vec<(EntityId, (i32, i32))> = Vec::new();
    let mut floor_at: Option<u32> = None;
    let mut last = None;
    for k in 0..900u32 {
        if let Some(i) = (0..GIANTS.len()).find(|i| k == *i as u32 * APART) {
            let g = s.scenario_spawn_now(Team::Blue, "ElectroGiant_EV1", n(GIANTS[i]), None).expect("a giant");
            giants.push((g, GIANTS[i]));
        }
        for (id, at) in giants.iter().copied().chain([(cannon, CANNON)]).chain(unit.map(|u| (u, UNIT))) {
            if let Some(top) = s.entity(id).map(|e| e.max_hp) {
                s.debug_set_hp(id, top);
                s.debug_set_pos(id, n(at));
            }
        }
        s.scenario_set_elixir_milli(Team::Red, 10_000);
        let _ = s.press_ability_button(Team::Red, 0);
        s.tick();
        unit = unit.or_else(|| s.entities().find(|e| e.team == Team::Red && !before.contains(&e.id)).map(|e| e.id));
        let Some((id, at_level, top)) = unit.and_then(|u| s.entity(u)).map(|e| (e.id, e.level, (e.max_hp, db.get(e.card_idx).hitpoints))) else {
            if unit.is_some() && floor_at.is_none() {
                return None;
            }
            continue;
        };
        last = Some((at_level, top.0, top.1));
        if at_level == 1 && floor_at.is_none() {
            floor_at = Some(k);
        }
        // Forty more ticks of hits and presses at the floor, then its death and what it leaves.
        if floor_at.is_some_and(|f| k == f + 40) {
            s.debug_set_hp(id, 0);
            for _ in 0..60 {
                s.tick();
            }
            return last;
        }
    }
    last
}

/// The unified levels `card` is played at.
fn played(db: &CardDb, card: &str) -> Vec<i32> {
    let i = db.index(card).expect("the card");
    (1..=20).filter(|l| db.check_levels(i, *l).is_ok()).collect()
}

fn every_level(db: &CardDb, card: &str) {
    let levels = played(db, card);
    assert!(levels.len() >= 6, "{card}: played at {levels:?}");
    for level in levels {
        let (at, top, base) = taken_down(db, card, 0, level).unwrap_or_else(|| panic!("{card} from {level}: it left the board above the floor"));
        assert_eq!((at, top), (1, base), "{card} from {level}: its level and maximum at the ladder's floor");
    }
}

/// (1) Plant: entity_level_card_range.
#[test]
fn every_champion_fights_down_to_the_ladders_floor_from_every_level() {
    for table in TABLES {
        let db = CardDb::load_table(table).expect("the table");
        let champions: Vec<String> = (0..db.cards.len() as u16)
            .filter(|&i| db.record_form(i) == 0)
            .map(|i| db.get(i))
            .filter(|c| c.rarity == "Champion" && !c.summon_only && c.kind != CardKind::Spell && c.ability.is_some() && db.index(&c.name).is_some())
            .map(|c| c.name.clone())
            .collect();
        assert!(champions.len() >= 8, "{table:?}: {champions:?}");
        for c in champions {
            every_level(&db, &c);
        }
    }
}

/// (2) Plant: entity_level_card_range.
#[test]
fn a_card_of_every_other_rarity_does_too() {
    for table in TABLES {
        let db = CardDb::load_table(table).expect("the table");
        for (card, rarity) in [("Knight", "Common"), ("Musketeer", "Rare"), ("Witch", "Epic"), ("DarkWitch", "Legendary")] {
            assert_eq!(db.get(db.index(card).expect("the card")).rarity, rarity, "{card}");
            every_level(&db, card);
        }
    }
}

/// (3) Plant: entity_level_card_range.
#[test]
fn every_unit_of_the_table_survives_it_from_level_11() {
    for table in TABLES {
        let db = CardDb::load_table(table).expect("the table");
        let mut reached = 0;
        for i in 0..db.cards.len() as u16 {
            let c = db.get(i);
            if c.summon_only || c.kind == CardKind::Spell || db.index(&c.name) != Some(i) || matches!(c.name.as_str(), "KingTower" | "PrincessTower") || db.check_levels(i, 11).is_err() {
                continue;
            }
            let mut forms = vec![0u8];
            forms.extend(db.forms.iter().any(|(b, _, _)| *b == i).then_some(1));
            forms.extend(db.hero_forms.iter().any(|(b, _)| *b == i).then_some(FORM_HERO));
            if db.record_form(i) != 0 {
                continue; // a form's own record: played through its base card
            }
            for form in forms {
                reached += i32::from(matches!(taken_down(&db, &c.name, form, 11), Some((1, _, _))));
            }
        }
        assert!(reached >= 80, "{table:?}: only {reached} units reached the floor");
    }
}

/// (4) Plant: entity_level_card_range.
#[test]
fn the_reads_take_the_records_ladder_and_a_play_keeps_the_cards_range() {
    let db = CardDb::load_table(CardTable::Client172612006Dec07).expect("the table");
    let monk = db.index("Monk").expect("the Monk");
    let hp = db.get(monk).hitpoints;
    assert_eq!((db.scaled(monk, 11, hp), db.scaled(monk, 10, hp), db.scaled(monk, 1, hp)), (Ok(hp * 256 / 100), Ok(hp * 233 / 100), Ok(hp)));
    assert!(db.scaled(monk, 0, hp).is_err(), "no level below the ladder's base");
    assert!(db.level_multiplier(monk, 10).is_err() && db.check_levels(monk, 10).is_err(), "he is still played from 11");
    // A champion's unit at a level he has come down to.
    let prince = db.index("LittlePrince").expect("the Little Prince");
    let (_, guard, ix) = db.unit_refs(prince).into_iter().next().expect("his guard");
    assert_eq!(db.unit_level(prince, guard, ix, 4), Ok(4));
}
