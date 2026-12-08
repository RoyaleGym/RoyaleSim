//! THE READERS' EXPORTS FOLLOW THE CLIENT'S ROWS (py.rs `progress_json_text`, `state_json_text`, `ReadNames`;
//! state.rs `tag_for_readers`, `idle_buff_shown`, `taunt_hold`; combat.rs `ObjTag`; tools/extract_flight.py), on the
//! 16.635 and 17.456 tables. Nothing here moves a battle: these are what a reader is handed, pinned to the client's rows
//! by name and value.
//!   1. a shot names the row it was made from: the Princess's CustomFirstProjectile, the Evo Princess's freezing and
//!      plain arrows (her attack entries' CustomFirstProjectile), an attack entry's row (the Evo Archer's far shot, the
//!      Hero Bowler's own shot and siege shells, the Evo Musketeer's snipe), an Evo Electro Dragon's chain rows by hop,
//!      the Firecracker's sparks;
//!   2. a firer killed on the tick it fires (a Fire Spirit, whose shot is its death) keeps its uid on the shot;
//!   3. the objects down a spell chain name their rows: the Rage's bottle, area and its damage, the Goblin Curse's
//!      circle, the Royal Delivery's crate;
//!   4. a 16.635 Earthquake lists its hidden split (EarthquakeHiddenDamage) as an area, and no spell row shows it;
//!   5. an Evo Knight's entity row lists Knight_Fortify_EV1 while it is on, and not while it attacks;
//!   6. a unit the Hero Knight's taunt holds says so: the hero, the ticks left, the buff row;
//!   7. the flight columns carry the hero form rows (ProjectileStartZ, Gravity).
//!
//! Plants (`clash_plant`), each turning its items red:
//!   - shot_row_by_card (combat.rs `ObjTag::fired`) -> 1 (the Princess, the Evo Princess, the Evo Archer);
//!   - spark_row_unnamed (combat.rs `ObjTag::spark_from`) -> 1 (the sparks);
//!   - firer_uid_needs_live_firer (state.rs `tag_for_readers`) -> 2;
//!   - chain_rows_unread (py.rs `progress_json_text`) -> 3;
//!   - split_area_unlisted (py.rs `progress_json_text`) -> 4;
//!   - idle_buff_unshown (state.rs `idle_buff_shown`) -> 5;
//!   - taunt_hold_unread (state.rs `taunt_hold`) -> 6.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_EVOLUTION, FORM_HERO};
use royalesim::combat::ObjTag;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::py::{ids_of_indices, progress_json_text, read_names, state_json_text, ReadNames, ENTITY_FIELDS, IDLE_BUFF_SHOWN_MS};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};
use serde_json::Value;
use std::collections::BTreeMap;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];
const FILL: [&str; 9] = ["Knight", "Archer", "Giant", "Musketeer", "MiniPekka", "HogRider", "Fireball", "Zap", "Minions"];

/// The table's names, read as `Battle` reads them.
fn names(table: CardTable, db: &CardDb) -> ReadNames {
    let (text, _) = CardDb::table_text(table).expect("the table's text");
    read_names(db, &text, table).expect("its names")
}

/// A battle on `table` under its client's arms: blue's deck `card` (as `form`) and seven FILL cards, levels 11, past the
/// deploy lockout, with full elixir; and the table's names.
fn scene(table: CardTable, card: &str, form: u8) -> (BattleState, ReadNames) {
    let db = CardDb::load_table(table).expect("the table loads");
    let reads = names(table, &db);
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    let mut deck = vec![card.to_string()];
    deck.extend(FILL.iter().filter(|c| **c != card).take(7).map(|c| c.to_string()));
    cfg.decks = [deck.clone(), deck];
    let mut forms = vec![0u8; 8];
    forms[0] = form;
    cfg.forms = [forms, Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("{table:?}: the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    (s, reads)
}

fn progress(s: &BattleState, r: &ReadNames) -> Value {
    serde_json::from_str(&progress_json_text(s, r)).expect("progress_json is JSON")
}

fn uid_of(s: &BattleState, id: EntityId) -> i64 {
    let e = s.entity(id).expect("it lives");
    (e.team_seq as i64) * 2 + e.home_team as i64
}

/// Blue's shots by uid, in the order they were first seen: (row, firer_uid, hop) at their first reading.
type Shots = Vec<(u64, Option<String>, i64, Option<u64>)>;

/// Run `ticks` ticks, holding the units of `held` on their points at full hitpoints, and collect the shots `me` fired
/// (its chain hops and sparks with them: they keep their firer).
fn shots(s: &mut BattleState, r: &ReadNames, me: EntityId, held: &[(EntityId, Vec2)], ticks: u32) -> Shots {
    let mut out: Shots = Vec::new();
    for _ in 0..ticks {
        for (id, p) in held {
            if let Some(e) = s.entity(*id) {
                let full = e.max_hp;
                assert!(s.debug_set_pos(*id, *p));
                assert!(s.debug_set_hp(*id, full));
            }
        }
        s.tick();
        let v = progress(s, r);
        for (p, q) in v["projectiles"].as_array().expect("projectiles").iter().zip(s.projectiles()) {
            let uid = p["uid"].as_u64().expect("a uid");
            if q.firer != Some(me) || out.iter().any(|(u, ..)| *u == uid) {
                continue;
            }
            out.push((uid, p["row"].as_str().map(str::to_string), p["firer_uid"].as_i64().expect("a firer uid"), p["hop"].as_u64()));
        }
    }
    out
}

/// `record` put down for blue at `at` (its deck card `card` as `form`) and red's `reds` put on their points; the battle,
/// the names, the firer and the held units (the firer included).
fn firing(table: CardTable, card: &str, form: u8, record: &str, at: (i32, i32), reds: &[(&str, (i32, i32))]) -> (BattleState, ReadNames, EntityId, Vec<(EntityId, Vec2)>) {
    let (mut s, r) = scene(table, card, form);
    let mut held: Vec<(EntityId, Vec2)> = reds.iter().map(|(c, p)| (s.scenario_spawn_now(Team::Red, c, n(p.0, p.1), None).expect("a red unit"), n(p.0, p.1))).collect();
    s.spawn_unit(Team::Blue, record, n(at.0, at.1), None).unwrap_or_else(|e| panic!("{table:?}: {record}: {e:?}"));
    s.tick();
    let me = find_live(&s, Team::Blue, record).first().unwrap_or_else(|| panic!("{table:?}: {record} on the board")).id;
    held.push((me, n(at.0, at.1)));
    (s, r, me, held)
}

fn rows_of(shots: &Shots) -> Vec<&str> {
    shots.iter().map(|(_, row, ..)| row.as_deref().unwrap_or("null")).collect()
}

// ---------------------------------------------------------------------------
// 1. shot rows

#[test]
fn the_princess_names_her_custom_first_projectile_on_every_shot() {
    for table in TABLES {
        let (mut s, r, me, held) = firing(table, "Princess", 0, "Princess", (9000, 8000), &[("Golem", (9000, 14000))]);
        let got = shots(&mut s, &r, me, &held, 200);
        assert!(got.len() >= 2, "{table:?}: she fires: {got:?}");
        assert!(rows_of(&got).iter().all(|r| *r == "PrincessProjectile"), "{table:?}: {:?}", rows_of(&got));
    }
}

#[test]
fn the_evo_princess_names_her_freezing_then_her_plain_arrow() {
    for table in TABLES {
        let (mut s, r, me, held) = firing(table, "Princess", FORM_EVOLUTION, "Princess_EV1", (9000, 8000), &[("Golem", (9000, 14000))]);
        let got = shots(&mut s, &r, me, &held, 200);
        let rows = rows_of(&got);
        assert!(rows.len() >= 3, "{table:?}: three volleys: {rows:?}");
        // her volleys from 0: every second one (the first, the third) the freezing arrow
        assert_eq!(&rows[..3], &["Princess_EV1_FreezeProjectile", "Princess_EV1_Projectile", "Princess_EV1_FreezeProjectile"], "{table:?}");
    }
}

#[test]
fn the_evo_archer_names_her_far_shot_projectile2_and_her_near_shot_her_projectile() {
    for table in TABLES {
        // her far entry is a target past 4500 (`!target_in_range(4500)`, both radii added: 5750 between centres) and her
        // reach 6000 (7250): a Golem 6500 off, then one 3000 off
        let (mut s, r, me, held) = firing(table, "Archer", FORM_EVOLUTION, "Archer_EV1", (9000, 8000), &[("Golem", (9000, 14500))]);
        let far = shots(&mut s, &r, me, &held, 120);
        assert!(!far.is_empty(), "{table:?}: she fires at the far Golem");
        assert!(rows_of(&far).iter().all(|r| *r == "Archer_EV1_ArrowDoubleDamage"), "{table:?}: far {:?}", rows_of(&far));
        let (mut s, r, me, held) = firing(table, "Archer", FORM_EVOLUTION, "Archer_EV1", (9000, 8000), &[("Golem", (9000, 11000))]);
        let near = shots(&mut s, &r, me, &held, 120);
        assert!(!near.is_empty(), "{table:?}: she fires at the near Golem");
        assert!(rows_of(&near).iter().all(|r| *r == "Archer_EV1_Arrow"), "{table:?}: near {:?}", rows_of(&near));
    }
}

#[test]
fn the_hero_bowler_names_his_attack_entries() {
    for table in TABLES {
        let (mut s, r, me, held) = firing(table, "Bowler", FORM_HERO, "Bowler_hero", (9000, 9000), &[("Golem", (9000, 13000))]);
        let got = shots(&mut s, &r, me, &held, 120);
        assert!(!got.is_empty(), "{table:?}: he fires");
        assert!(rows_of(&got).iter().all(|r| *r == "BowlerHeroProjectile"), "{table:?}: {:?}", rows_of(&got));
        // his siege form's entries 1 and 2: the far and the near shell
        let db = s.cards();
        let siege = db.index("BowlerHero_Siege").unwrap_or_else(|| panic!("{table:?}: the siege record"));
        for (seq, want) in [(0, "BowlerHeroProjectile"), (1, "BowlerHero_SiegeProjectile"), (2, "BowlerHero_SiegeProjectile_CloseRange")] {
            let tag = ObjTag { seq, ..ObjTag::default() };
            assert_eq!(r.shot_row_of(siege, &tag, None).as_deref(), Some(want), "{table:?}: entry {seq}");
        }
    }
}

#[test]
fn the_evo_musketeer_names_her_snipe_and_her_plain_shot_by_their_entries() {
    for table in TABLES {
        let (s, r) = scene(table, "Musketeer", FORM_EVOLUTION);
        let db = s.cards();
        let me = db.index("Musketeer_EV1").unwrap_or_else(|| panic!("{table:?}: her record"));
        for (seq, want) in [(0, "Musketeer_EV1_normal_projectile"), (1, "Musketeer_EV1_snipe_projectile")] {
            let tag = ObjTag { seq, ..ObjTag::default() };
            assert_eq!(r.shot_row_of(me, &tag, None).as_deref(), Some(want), "{table:?}: entry {seq}");
        }
    }
}

#[test]
fn the_evo_electro_dragon_names_his_chain_rows_by_hop() {
    for table in TABLES {
        let (mut s, r, me, held) = firing(
            table,
            "ElectroDragon",
            FORM_EVOLUTION,
            "ElectroDragon_EV1",
            (9000, 9000),
            &[("Golem", (9000, 13000)), ("Golem", (11000, 13500)), ("Golem", (7000, 13500))],
        );
        let got = shots(&mut s, &r, me, &held, 200);
        let want = |hop: u64| match hop {
            0 => "electro_dragon_ev1_lightning_1",
            1 | 2 => "electro_dragon_ev1_lightning_1_continued",
            _ => "electro_dragon_ev1_lightning_2",
        };
        let hops: Vec<(u64, &str)> = got.iter().map(|(_, row, _, hop)| (hop.expect("a chained shot"), row.as_deref().unwrap_or("null"))).collect();
        assert!(hops.iter().any(|(h, _)| *h >= 3), "{table:?}: a weak hop: {hops:?}");
        for (h, row) in &hops {
            assert_eq!(*row, want(*h), "{table:?}: hop {h} in {hops:?}");
        }
    }
}

#[test]
fn the_firecrackers_sparks_name_their_spawn_projectile() {
    for table in TABLES {
        for (form, record, spark) in [(0, "Firecracker", "FirecrackerExplosion"), (FORM_EVOLUTION, "Firecracker_EV1", "FirecrackerExplosion_EV1")] {
            let (mut s, r, me, held) = firing(table, "Firecracker", form, record, (9000, 9000), &[("Golem", (9000, 13500))]);
            let got = shots(&mut s, &r, me, &held, 160);
            let sparks: Vec<&str> = got.iter().filter_map(|(_, row, ..)| row.as_deref()).filter(|r| r.contains("Explosion")).collect();
            assert!(!sparks.is_empty(), "{table:?}: {record}'s sparks: {:?}", rows_of(&got));
            assert!(sparks.iter().all(|r| *r == spark), "{table:?}: {record}: {sparks:?}");
            let nulls = got.iter().filter(|(_, row, ..)| row.is_none()).count();
            assert_eq!(nulls, 0, "{table:?}: {record}: every shot named: {:?}", rows_of(&got));
        }
    }
}

// ---------------------------------------------------------------------------
// 2. firer uid

#[test]
fn a_fire_spirit_keeps_its_uid_on_the_shot_its_death_fires() {
    for table in TABLES {
        let (mut s, r) = scene(table, "FireSpirits", 0);
        let red = s.scenario_spawn_now(Team::Red, "Golem", n(9000, 13000), None).expect("a red Golem");
        s.spawn_unit(Team::Blue, "FireSpirits", n(9000, 9000), None).expect("the spirits");
        s.tick();
        let spirit_card = find_live(&s, Team::Blue, "FireSpirits").first().expect("a spirit").card_idx;
        let mut spirits: BTreeMap<i64, EntityId> = BTreeMap::new();
        let mut checked = 0;
        for _ in 0..120 {
            assert!(s.debug_set_pos(red, n(9000, 13000)));
            for e in find_live(&s, Team::Blue, "FireSpirits") {
                spirits.insert(uid_of(&s, e.id), e.id);
            }
            s.tick();
            let v = progress(&s, &r);
            for (p, q) in v["projectiles"].as_array().expect("projectiles").iter().zip(s.projectiles()) {
                if q.team != Team::Blue || q.firer_card != Some(spirit_card) || p["ticks_flown"].as_u64() != Some(0) {
                    continue;
                }
                let f = p["firer_uid"].as_i64().expect("a firer uid");
                let id = spirits.get(&f).unwrap_or_else(|| panic!("{table:?}: shot {p} names {f}, no spirit's uid ({spirits:?})"));
                assert!(s.entity(*id).is_none(), "{table:?}: the spirit that fired it is gone on its fire tick");
                assert_eq!(p["row"].as_str(), Some("FireSpiritsProjectile"), "{table:?}");
                checked += 1;
            }
        }
        // the card puts one spirit down on these tables, and its one shot is its death
        assert!(checked >= 1, "{table:?}: the spirit fires");
        assert_eq!(checked, spirits.len(), "{table:?}: each spirit's death is one shot: {spirits:?}");
    }
}

// ---------------------------------------------------------------------------
// 3. spell chains

/// Every (depth, row) the spell objects of `spell`, cast by blue at `at`, show while they run.
fn chain_rows_seen(table: CardTable, spell: &str, at: (i32, i32)) -> Vec<(u64, Option<String>)> {
    let (mut s, r) = scene(table, spell, 0);
    for p in [(9000, 21000), (8000, 21500)] {
        s.scenario_spawn_now(Team::Red, "Knight", n(p.0, p.1), None).expect("a red Knight");
    }
    s.spawn_unit(Team::Blue, "Knight", n(9000, 20000), None).ok();
    s.spawn_unit(Team::Blue, spell, n(at.0, at.1), None).unwrap_or_else(|e| panic!("{table:?}: cast {spell}: {e:?}"));
    let mut seen: Vec<(u64, Option<String>)> = Vec::new();
    for _ in 0..200 {
        s.tick();
        for sp in progress(&s, &r)["spells"].as_array().expect("spells") {
            let k = (sp["depth"].as_u64().expect("a depth"), sp["row"].as_str().map(str::to_string));
            if !seen.contains(&k) {
                seen.push(k);
            }
        }
    }
    seen
}

#[test]
fn the_objects_down_a_spell_chain_name_their_rows() {
    for table in TABLES {
        let rage = chain_rows_seen(table, "Rage", (9000, 20500));
        let want = |d: u64, n: &str| (d, Some(n.to_string()));
        assert_eq!(rage, vec![want(0, "RageBottle"), want(1, "Rage"), want(2, "RageDamage")], "{table:?}: Rage");
        let curse = chain_rows_seen(table, "GoblinCurse", (9000, 20500));
        assert_eq!(curse, vec![want(1, "GoblinCurseBase")], "{table:?}: the Goblin Curse's circle (its parent is spent on the cast tick)");
        let delivery = chain_rows_seen(table, "RoyalDelivery", (9000, 10000));
        assert_eq!(delivery, vec![want(0, "RoyalDeliveryArea"), want(1, "RoyalDeliveryProjectile")], "{table:?}: Royal Delivery");
    }
}

// ---------------------------------------------------------------------------
// 4. the hidden split

#[test]
fn a_16635_earthquake_lists_its_hidden_split_as_an_area() {
    for table in TABLES {
        let (mut s, r) = scene(table, "Earthquake", 0);
        s.spawn_unit(Team::Blue, "Earthquake", n(9000, 21000), None).expect("the Earthquake");
        let mut splits: Vec<Value> = Vec::new();
        let mut at = Vec2::default();
        for _ in 0..80 {
            s.tick();
            if let Some(p) = s.spells().iter().find_map(|sp| match &sp.motion {
                royalesim::spell::SpellMotion::Pulsing(p) => Some(p.pos),
                _ => None,
            }) {
                at = p;
            }
            let v = progress(&s, &r);
            let quake = v["spells"].as_array().expect("spells").iter().filter(|sp| sp["row"].as_str() == Some("Earthquake")).count();
            assert!(quake <= 1, "{table:?}: one Earthquake row");
            splits.extend(v["areas"].as_array().expect("areas").iter().filter(|a| a["kind"] == "split").cloned());
        }
        if table == CardTable::Client172612006 {
            assert!(splits.is_empty(), "17.456 carries no hidden split: {splits:?}");
            continue;
        }
        assert!(!splits.is_empty(), "16.635: the split is listed");
        let first = &splits[0];
        assert_eq!(first["row"], "EarthquakeHiddenDamage");
        assert_eq!(first["owner_uid"], -1);
        assert_eq!(first["team"], 0);
        assert_eq!((first["x"].as_i64(), first["y"].as_i64()), (Some(i64::from(at.x)), Some(i64::from(at.y))), "on the Earthquake's point");
        // Earthquake's Radius 3500 (milli-tiles), as the split's own area takes it
        assert_eq!(first["radius"], 3500 * K);
        let lefts: Vec<u64> = splits.iter().map(|a| a["left_ticks"].as_u64().expect("left_ticks")).collect();
        assert!(lefts.windows(2).all(|w| w[1] + 1 == w[0]), "16.635: its clock counts down a tick a tick: {lefts:?}");
    }
}

// ---------------------------------------------------------------------------
// 5. the Evo Knight's fortify

/// The buffs column of `id`'s entity row in `state_json`.
fn buffs_of(s: &BattleState, id: EntityId) -> Vec<(String, i64)> {
    let db = s.cards();
    let catalogue: Vec<u16> = (0..db.cards.len() as u16).filter(|i| !db.get(*i).summon_only && db.index(&db.get(*i).name) == Some(*i)).collect();
    let ids = ids_of_indices(db, &catalogue);
    let text = state_json_text(s, db, &ids, &[[0, 1, 2], [0, 1, 2]], &BTreeMap::new()).expect("state_json");
    let v: Value = serde_json::from_str(&text).expect("JSON");
    let col = ENTITY_FIELDS.iter().position(|f| *f == "buffs").expect("ENTITY_FIELDS names the buffs");
    let uid = uid_of(s, id);
    let row = v["entities"].as_array().expect("entities").iter().find(|e| e[0].as_i64() == Some(uid)).expect("its row");
    row[col].as_array().expect("a list").iter().map(|b| (b[0].as_str().expect("a name").to_string(), b[1].as_i64().expect("ms"))).collect()
}

#[test]
fn an_evo_knight_lists_his_fortify_while_it_is_on() {
    for table in TABLES {
        let (mut s, _r, me, held) = firing(table, "Knight", FORM_EVOLUTION, "Knight_EV1", (9000, 9000), &[("Golem", (9000, 10600))]);
        let fortify = ("Knight_Fortify_EV1".to_string(), i64::from(IDLE_BUFF_SHOWN_MS));
        assert_eq!(IDLE_BUFF_SHOWN_MS, i32::MAX / 4);
        let (mut on, mut off) = (0, 0);
        for _ in 0..160 {
            for (id, p) in &held {
                let full = s.entity(*id).expect("held").max_hp;
                assert!(s.debug_set_pos(*id, *p));
                assert!(s.debug_set_hp(*id, full));
            }
            s.tick();
            let shown = buffs_of(&s, me).contains(&fortify);
            let i = me.index as usize;
            let runs = s.idle_buff_shown(i).is_some();
            assert_eq!(shown, runs, "{table:?}: the row lists it exactly while it runs");
            if shown {
                on += 1;
            } else {
                off += 1;
            }
        }
        assert!(on > 0 && off > 0, "{table:?}: on through his deploy, off while he swings: on {on}, off {off}");
    }
}

// ---------------------------------------------------------------------------
// 6. the taunt

#[test]
fn a_unit_the_hero_knights_taunt_holds_says_so() {
    for table in TABLES {
        let (mut s, r, hero, mut held) = firing(table, "Knight", FORM_HERO, "Knight_hero", (9000, 10000), &[]);
        let red = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 14500), None).expect("a red Knight");
        held.push((red, n(9000, 14500)));
        for _ in 0..30 {
            for (id, p) in &held {
                assert!(s.debug_set_pos(*id, *p));
            }
            s.tick();
        }
        let v = progress(&s, &r);
        assert!(v["entities"].as_array().expect("entities").iter().all(|e| e["taunted"].is_null()), "{table:?}: no taunt before the press");
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let (hu, ru) = (uid_of(&s, hero), uid_of(&s, red));
        let mut lefts = Vec::new();
        for _ in 0..100 {
            for (id, p) in &held {
                if s.entity(*id).is_some() {
                    assert!(s.debug_set_pos(*id, *p));
                    let full = s.entity(*id).expect("held").max_hp;
                    assert!(s.debug_set_hp(*id, full));
                }
            }
            s.tick();
            let v = progress(&s, &r);
            let row = v["entities"].as_array().expect("entities").iter().find(|e| e["uid"].as_i64() == Some(ru)).expect("the red Knight");
            if row["taunted"].is_null() {
                continue;
            }
            assert_eq!(row["taunted"]["by_uid"].as_i64(), Some(hu), "{table:?}");
            assert_eq!(row["taunted"]["row"], "Knight_hero_IsTauntedBuff", "{table:?}");
            lefts.push(row["taunted"]["left_ticks"].as_u64().expect("left_ticks"));
        }
        // ValidDuration 4000 ms: 80 ticks from the take, whose own tick runs untaunted (state.rs `taunt_override`,
        // taken after the update): 79 held ticks, counted down a tick a tick to 1
        assert_eq!(lefts.first(), Some(&79), "{table:?}: {lefts:?}");
        assert_eq!(lefts.len(), 79, "{table:?}: {lefts:?}");
        assert!(lefts.windows(2).all(|w| w[1] + 1 == w[0]), "{table:?}: {lefts:?}");
    }
}

// ---------------------------------------------------------------------------
// 7. flight columns

#[test]
fn the_flight_columns_carry_the_hero_form_rows() {
    for table in TABLES {
        let db = CardDb::load_table(table).expect("the table loads");
        let r = names(table, &db);
        // the client's hero_form rows (characters/hero_form/*.toml), on both tables
        for (unit, z) in [("BowlerHero", 1000), ("MusketeerHero", 1200), ("WizardHero", 1200), ("IceWizardHero", 1500), ("EliteArcherHero", 500), ("MusketeerTurret", 800)] {
            assert_eq!(r.start_z(unit), Some(z), "{table:?}: {unit}'s ProjectileStartZ");
        }
        for (row, g) in [("BarbLogHeroProjectile", 30), ("BowlerHero_SiegeProjectile", 100), ("BowlerHero_SiegeProjectile_CloseRange", 40), ("IceWizardHeroProjectile", 50)] {
            assert_eq!(r.gravity(row), Some(g), "{table:?}: {row}'s Gravity");
        }
        // a base row is as it was
        assert_eq!(r.start_z("Princess"), Some(450), "{table:?}");
    }
}
