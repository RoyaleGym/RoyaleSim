//! THE READERS' EXPORTS FOLLOW THE CLIENT'S ROWS (py.rs `progress_json_text`, `state_json_text`, `ReadNames`;
//! state.rs `tag_for_readers`, `idle_buff_shown`, `taunt_hold`; combat.rs `ObjTag`; tools/extract_flight.py), on the
//! 16.635 and 17.456 tables and the 17.456 client's Season 90 table. Nothing here moves a battle: these are what a reader is handed, pinned to the client's rows
//! by name and value.
//!   1. a shot names the row it was made from: the Princess's CustomFirstProjectile, the Evo Princess's freezing and
//!      plain arrows (her attack entries' CustomFirstProjectile), an attack entry's row (the Evo Archer's far shot, the
//!      Hero Bowler's own shot and siege shells, the Evo Musketeer's snipe and plain shot, the Evo Elite Barbarian's
//!      spear), an Evo Electro Dragon's chain rows by hop, the Firecracker's sparks, each shot fired by the engine; and
//!      leaves from its attack entry's CustomProjectileStartZ where the entry sets one (the far siege shell 4000, the
//!      near one 0, the spear 1400), else from its unit row's ProjectileStartZ (the Hero Bowler's boulder 1000, which
//!      his siege form, a record of the engine's own, reads too);
//!   2. a firer killed on the tick it fires (a Fire Spirit, whose shot is its death) keeps its uid on the shot; a chain
//!      hop and a spark carry their firer's uid, and a spark its carrier's once the firer is gone and its slot taken;
//!   3. the objects down a spell chain name their rows: the Rage's bottle, area and its damage, the Goblin Curse's
//!      circle, the Royal Delivery's crate; a unit's death area and its child (the Evo Princess's), a card's deploy
//!      area (the Tri-Wizards'), the Hero Musketeer's turret push (its turret a record no section lists, read off its
//!      form's own unit row); an Evo Goblin Barrel's decoy barrel;
//!   4. a 16.635 Earthquake lists its hidden split (EarthquakeHiddenDamage) as an area, and no spell row shows it;
//!   5. an Evo Knight's entity row lists Knight_Fortify_EV1 while it is on, and not while it attacks;
//!   6. a unit the Hero Knight's taunt holds says so: the hero, the ticks left, the buff row; a Giant, whom no taunt turns,
//!      does not;
//!   7. the flight columns carry the hero form rows (ProjectileStartZ, Gravity);
//!   8. a crown tower's arrow flies at the heights a second engine's has in two recorded battles, at a ground unit and at a
//!      flier that stood still, and each tick's height is the last one's and the `vz` it gave.
//!
//! Plants (`clash_plant`), each turning its items red:
//!   - shot_row_by_card (combat.rs `ObjTag::fired`) -> 1 (the Princess, the Evo Princess, the Evo Archer, the Hero
//!     Bowler's siege shells, the Evo Musketeer's snipe, the spear's start height);
//!   - evo_chain_rows_unread (py.rs `ReadNames::shot_row_of`) -> 1 (the Evo Electro Dragon's hops);
//!   - spark_row_unnamed (combat.rs `ObjTag::spark_from`) -> 1 (the sparks);
//!   - entry_start_z_unread (py.rs `ReadNames::shot_start_z`) -> 1 (the siege shells, the spear);
//!   - siege_start_z_own_record (py.rs `read_names`) -> 1 (the siege form's own start height);
//!   - firer_uid_needs_live_firer (state.rs `tag_for_readers`) -> 2 (the Fire Spirit);
//!   - parent_firer_uid_dropped (combat.rs `ObjTag::parent_firer`) -> 2 (the spark once its firer's slot is taken);
//!   - chain_rows_unread (py.rs `progress_json_text`) -> 3 (the Rage, the Goblin Curse, the Royal Delivery, the Evo
//!     Princess's death areas, the Tri-Wizards' spawn area, the turret push);
//!   - decoy_row_unread (py.rs `progress_json_text`) -> 3 (the decoy barrel);
//!   - form_unit_rows_unread (py.rs `read_names`) -> 3 (the turret push);
//!   - split_area_unlisted (py.rs `progress_json_text`) -> 4;
//!   - idle_buff_unshown (state.rs `idle_buff_shown`) -> 5;
//!   - taunt_hold_unread, taunt_holds_everyone (state.rs `taunt_hold`) -> 6;
//!   - launch_point_unread (extras/heights.rs `shot_heights`) -> 8.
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

const TABLES: [CardTable; 3] = [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07];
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

/// A shot of the firer's at its first reading in `progress_json`.
#[derive(Clone, Debug)]
struct Shot {
    uid: u64,
    row: Option<String>,
    firer_uid: i64,
    hop: Option<u64>,
    start_z: Option<i64>,
    gravity: Option<i64>,
}

/// The firer's shots, in the order they were first seen.
type Shots = Vec<Shot>;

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
            if q.firer != Some(me) || out.iter().any(|x| x.uid == uid) {
                continue;
            }
            out.push(Shot {
                uid,
                row: p["row"].as_str().map(str::to_string),
                firer_uid: p["firer_uid"].as_i64().expect("a firer uid"),
                hop: p["hop"].as_u64(),
                start_z: p["start_z"].as_i64(),
                gravity: p["gravity"].as_i64(),
            });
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
    shots.iter().map(|x| x.row.as_deref().unwrap_or("null")).collect()
}

/// (row, start_z, gravity) of each shot.
fn flights_of(shots: &Shots) -> Vec<(&str, Option<i64>, Option<i64>)> {
    shots.iter().map(|x| (x.row.as_deref().unwrap_or("null"), x.start_z, x.gravity)).collect()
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
fn the_hero_bowler_names_his_boulder_and_his_siege_shells_and_where_they_leave_from() {
    for table in TABLES {
        // A red Knight held 2561 off: his boulder (his entry 0, BowlerHeroProjectile, from his row's ProjectileStartZ
        // 1000), then after the press his near entry 2's shells (BowlerHero_SiegeProjectile_CloseRange, its
        // ConstantHeight 2000, which stands in place of its CustomProjectileStartZ 0, Gravity 40).
        let (mut s, r, me, held) = firing(table, "Bowler", FORM_HERO, "Bowler_hero", (9000, 9000), &[("Knight", (10600, 11000))]);
        let before = shots(&mut s, &r, me, &held, 40);
        assert!(!before.is_empty(), "{table:?}: he throws his boulder");
        assert!(flights_of(&before).iter().all(|f| *f == ("BowlerHeroProjectile", Some(1000), Some(0))), "{table:?}: {:?}", flights_of(&before));
        s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: the press: {e:?}"));
        let after = shots(&mut s, &r, me, &held, 140);
        let near: Vec<_> = flights_of(&after).into_iter().filter(|f| f.0 != "BowlerHeroProjectile").collect();
        assert!(near.len() >= 2, "{table:?}: his near shells: {:?}", flights_of(&after));
        assert!(near.iter().all(|f| *f == ("BowlerHero_SiegeProjectile_CloseRange", Some(2000), Some(40))), "{table:?}: {near:?}");
        // A red Knight held 9000 ahead, past his boulder's reach: after the press, his far entry 1's shells only
        // (BowlerHero_SiegeProjectile, its CustomProjectileStartZ 4000, Gravity 100).
        let (mut s, r, me, held) = firing(table, "Bowler", FORM_HERO, "Bowler_hero", (9000, 9000), &[("Knight", (9000, 18000))]);
        assert!(shots(&mut s, &r, me, &held, 40).is_empty(), "{table:?}: nothing in his reach before the press");
        s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: the press: {e:?}"));
        let far = shots(&mut s, &r, me, &held, 120);
        assert!(far.len() >= 2, "{table:?}: his far shells: {:?}", flights_of(&far));
        assert!(flights_of(&far).iter().all(|f| *f == ("BowlerHero_SiegeProjectile", Some(4000), Some(100))), "{table:?}: {:?}", flights_of(&far));
        // His siege form is a record of the engine's own (BowlerHero_Siege), the client's BowlerHero on another entry:
        // a shot of it that its entry gives no height (its entry 0, a spark) leaves from BowlerHero's ProjectileStartZ.
        // The engine's siege form fires entries 1 and 2 alone, so this is read off the names, not a fired shot.
        let siege = s.cards().index("BowlerHero_Siege").unwrap_or_else(|| panic!("{table:?}: the siege record"));
        for (tag, z) in [(ObjTag::default(), 1000), (ObjTag { spark: true, seq: 1, ..ObjTag::default() }, 1000), (ObjTag { seq: 1, ..ObjTag::default() }, 4000), (ObjTag { seq: 2, ..ObjTag::default() }, 0)] {
            assert_eq!(r.shot_start_z(siege, &tag), Some(z), "{table:?}: {tag:?}");
        }
    }
}

#[test]
fn the_evo_musketeer_names_her_snipe_and_her_plain_shot_as_she_fires_them() {
    for table in TABLES {
        // A red Knight held 12000 ahead, past her reach (6000) and inside her snipe's (30000): her snipe entry 1.
        let (mut s, r, me, held) = firing(table, "Musketeer", FORM_EVOLUTION, "Musketeer_EV1", (9000, 8000), &[("Knight", (9000, 20000))]);
        let far = shots(&mut s, &r, me, &held, 160);
        assert!(far.len() >= 2, "{table:?}: she snipes: {:?}", rows_of(&far));
        assert!(rows_of(&far).iter().all(|r| *r == "Musketeer_EV1_snipe_projectile"), "{table:?}: far {:?}", rows_of(&far));
        // One held 4500 ahead, inside her reach: her plain entry 0.
        let (mut s, r, me, held) = firing(table, "Musketeer", FORM_EVOLUTION, "Musketeer_EV1", (9000, 8000), &[("Knight", (9000, 12500))]);
        let near = shots(&mut s, &r, me, &held, 120);
        assert!(near.len() >= 2, "{table:?}: she fires: {:?}", rows_of(&near));
        assert!(rows_of(&near).iter().all(|r| *r == "Musketeer_EV1_normal_projectile"), "{table:?}: near {:?}", rows_of(&near));
    }
}

#[test]
fn the_evo_elite_barbarians_spear_names_its_entry_and_leaves_from_its_height() {
    for table in TABLES {
        // A red Golem held 5000 ahead: outside the spear's minimum, inside its reach (as attack reaches). The thrown
        // entry 1 names AngryBarbarian_EV1_RangedProjectile, CustomProjectileStartZ 1400 (the unit row's own 450 is not
        // its height), Gravity 70.
        let (mut s, r, me, held) = firing(table, "AngryBarbarians", FORM_EVOLUTION, "AngryBarbarians_EV1", (9000, 8500), &[("Golem", (9000, 13500))]);
        let got = shots(&mut s, &r, me, &held, 120);
        assert!(!got.is_empty(), "{table:?}: it throws its spear");
        assert!(flights_of(&got).iter().all(|f| *f == ("AngryBarbarian_EV1_RangedProjectile", Some(1400), Some(70))), "{table:?}: {:?}", flights_of(&got));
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
        let mine = uid_of(&s, me);
        assert!(got.iter().all(|x| x.firer_uid == mine), "{table:?}: every hop names him ({mine}): {got:?}");
        let want = |hop: u64| match hop {
            0 => "electro_dragon_ev1_lightning_1",
            1 | 2 => "electro_dragon_ev1_lightning_1_continued",
            _ => "electro_dragon_ev1_lightning_2",
        };
        let hops: Vec<(u64, &str)> = got.iter().map(|x| (x.hop.expect("a chained shot"), x.row.as_deref().unwrap_or("null"))).collect();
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
            let mine = uid_of(&s, me);
            let sparks: Vec<&str> = got.iter().filter_map(|x| x.row.as_deref()).filter(|r| r.contains("Explosion")).collect();
            assert!(!sparks.is_empty(), "{table:?}: {record}'s sparks: {:?}", rows_of(&got));
            assert!(sparks.iter().all(|r| *r == spark), "{table:?}: {record}: {sparks:?}");
            assert!(got.iter().all(|x| x.firer_uid == mine), "{table:?}: {record}: every shot and spark names it ({mine}): {got:?}");
            let nulls = got.iter().filter(|x| x.row.is_none()).count();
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

#[test]
fn a_spark_keeps_its_firers_uid_once_the_firer_is_gone_and_its_slot_taken() {
    for table in TABLES {
        // The Firecracker fires its rocket at a red Golem held 5000 ahead, and is killed on the next tick; a red Knight
        // put down once it is gone takes its slot (the most recently freed, entity.rs `spawn`), so the slot no longer
        // names it. The sparks its rocket releases after that still name it: they carry the rocket's firer uid.
        let (mut s, r, me, held) = firing(table, "Firecracker", 0, "Firecracker", (9000, 9000), &[("Golem", (9000, 14000))]);
        let mine = uid_of(&s, me);
        let hold = |s: &mut BattleState| {
            for (id, p) in held.iter().filter(|(id, _)| *id != me) {
                let full = s.entity(*id).expect("held").max_hp;
                assert!(s.debug_set_pos(*id, *p));
                assert!(s.debug_set_hp(*id, full));
            }
        };
        let mut fired = false;
        for _ in 0..160 {
            hold(&mut s);
            assert!(s.debug_set_pos(me, n(9000, 9000)));
            s.tick();
            if s.projectiles().iter().any(|q| q.firer == Some(me)) {
                fired = true;
                break;
            }
        }
        assert!(fired, "{table:?}: it fires its rocket");
        assert!(s.debug_set_hp(me, 0));
        hold(&mut s);
        s.tick();
        assert!(s.entity(me).is_none(), "{table:?}: it is gone");
        let taker = s.scenario_spawn_now(Team::Red, "Knight", n(2000, 20000), None).expect("a red Knight");
        assert_eq!(taker.index, me.index, "{table:?}: the Knight takes its slot");
        let mut sparks = 0;
        for _ in 0..60 {
            hold(&mut s);
            s.tick();
            let v = progress(&s, &r);
            for (p, q) in v["projectiles"].as_array().expect("projectiles").iter().zip(s.projectiles()) {
                if q.firer == Some(me) && p["row"].as_str() == Some("FirecrackerExplosion") && p["ticks_flown"].as_u64() == Some(0) {
                    assert_eq!(p["firer_uid"].as_i64(), Some(mine), "{table:?}: a spark names the Firecracker: {p}");
                    sparks += 1;
                }
            }
        }
        assert!(sparks > 0, "{table:?}: its rocket releases its sparks after the slot is taken");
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

/// Every (depth, row) the spell objects show over `ticks` ticks of `s` (the scenes' only objects are blue's).
fn rows_seen(s: &mut BattleState, r: &ReadNames, ticks: u32) -> Vec<(u64, Option<String>)> {
    let mut seen: Vec<(u64, Option<String>)> = Vec::new();
    for _ in 0..ticks {
        s.tick();
        for sp in progress(s, r)["spells"].as_array().expect("spells") {
            let k = (sp["depth"].as_u64().expect("a depth"), sp["row"].as_str().map(str::to_string));
            if !seen.contains(&k) {
                seen.push(k);
            }
        }
    }
    seen
}

fn want(d: u64, n: &str) -> (u64, Option<String>) {
    (d, Some(n.to_string()))
}

#[test]
fn an_evo_goblin_barrels_barrel_and_its_decoy_name_their_rows() {
    for table in TABLES {
        // a deck of the Goblin Barrel (its evolution) and a Knight, so the barrel is always in hand
        let db = CardDb::load_table(table).expect("the table loads");
        let r = names(table, &db);
        let calib = calib_for_table(&db);
        let mut cfg = BattleConfig::with_cards(db);
        cfg.calib = calib;
        cfg.decks = [vec!["GoblinBarrel".into(), "Knight".into()], vec!["Knight".into()]];
        cfg.forms = [vec![FORM_EVOLUTION, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("{table:?}: the deck does not load: {e}"));
        let lockout = s.config().calib.deploy_lockout_ticks as u32;
        s.scenario_set_tick(lockout);
        // basic plays far off until the next play is the form (state.rs `resolve_play`)
        let next = |s: &BattleState| -> String {
            let slot = s.hand(Team::Blue).iter().position(|c| *c == "GoblinBarrel").expect("the Goblin Barrel in hand");
            let p = s.resolve_play(Team::Blue, slot).expect("a play resolves");
            s.cards().get(p.card).name.clone()
        };
        let mut plays = 0;
        while next(&s) != "GoblinBarrel_EV1" {
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            s.deploy(Team::Blue, "GoblinBarrel", n(3000, 28000)).expect("a basic play");
            s.tick();
            run_until(&mut s, 200, |s| s.spells().is_empty());
            assert!(s.spells().is_empty(), "{table:?}: the basic barrel has landed");
            plays += 1;
            assert!(plays < 6, "{table:?}: no evolved play after {plays}");
        }
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "GoblinBarrel", n(14500, 13500)).expect("the evolved play");
        // its own barrel (the form's GoblinBarrelSpell_EV1) and the decoy its evolution flies to the mirrored point
        // (GoblinBarrelSpell_EV1_Decoy, the form's DecoyProjectile), both first objects of their records
        assert_eq!(rows_seen(&mut s, &r, 60), vec![want(0, "GoblinBarrelSpell_EV1"), want(0, "GoblinBarrelSpell_EV1_Decoy")], "{table:?}");
    }
}

#[test]
fn an_evo_princesss_death_area_and_its_damage_name_their_rows() {
    for table in TABLES {
        let (mut s, r, me, _held) = firing(table, "Princess", FORM_EVOLUTION, "Princess_EV1", (9000, 8000), &[]);
        for _ in 0..30 {
            s.tick();
        }
        assert!(s.spells().is_empty(), "{table:?}: nothing under way before her death");
        assert!(s.debug_set_hp(me, 0));
        // DeathAreaEffect Princess_EV1_DeathFreeze (LifeDuration 3500), its SpawnAreaEffectObject
        // Princess_EV1_DeathFreeze_Damage
        assert_eq!(rows_seen(&mut s, &r, 20), vec![want(0, "Princess_EV1_DeathFreeze"), want(1, "Princess_EV1_DeathFreeze_Damage")], "{table:?}");
    }
}

#[test]
fn the_tri_wizards_spawn_area_names_its_row() {
    for table in TABLES {
        let (mut s, r) = scene(table, "TriWizards", 0);
        s.spawn_unit(Team::Blue, "TriWizards", n(9000, 9000), None).unwrap_or_else(|e| panic!("{table:?}: the play: {e:?}"));
        // the card's AreaEffectObject, TriWizardSpawn
        assert_eq!(rows_seen(&mut s, &r, 30), vec![want(0, "TriWizardSpawn")], "{table:?}");
    }
}

#[test]
fn the_hero_musketeers_turret_push_names_its_row() {
    for table in TABLES {
        let (mut s, r, _me, _held) = firing(table, "Musketeer", FORM_HERO, "Musketeer_hero", (9000, 9000), &[]);
        for _ in 0..40 {
            s.tick();
        }
        s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: the press: {e:?}"));
        // the turret (MusketeerTurret, a unit row of the hero form's own) lands its DeployProjectile,
        // MusketeerTurret_KnockBack
        assert_eq!(rows_seen(&mut s, &r, 40), vec![want(0, "MusketeerTurret_KnockBack")], "{table:?}");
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
        if matches!(table, CardTable::Client172612006 | CardTable::Client172612006Dec07) {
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
        let deaf = s.scenario_spawn_now(Team::Red, "Giant", n(7000, 13000), None).expect("a red Giant");
        held.push((deaf, n(7000, 13000)));
        for _ in 0..30 {
            for (id, p) in &held {
                assert!(s.debug_set_pos(*id, *p));
            }
            s.tick();
        }
        let v = progress(&s, &r);
        assert!(v["entities"].as_array().expect("entities").iter().all(|e| e["taunted"].is_null()), "{table:?}: no taunt before the press");
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let (hu, ru, du) = (uid_of(&s, hero), uid_of(&s, red), uid_of(&s, deaf));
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
            assert!(v["entities"].as_array().unwrap().iter().all(|e| e["uid"].as_i64() != Some(du) || e["taunted"].is_null()), "{table:?}: a Giant is not turned");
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

// ---------------------------------------------------------------------------
// 8. heights

/// The points and heights of the first arrow a red or blue crown tower shoots at `unit`, held at `at`. Each tick's height
/// is the one before and the `vz` it gave (`shot_heights`): its time in flight is counted from where it was launched, so
/// the tick its step falls short of a whole tick's flight it stays where it was, and its `vz` says so.
fn arrow_at(team: Team, unit: &str, at: (i32, i32), tower: (i32, i32)) -> Vec<(i32, i32, i64)> {
    let (mut s, r) = scene(CardTable::Client160635007Nov03, "Giant", 0);
    let id = s.scenario_spawn_now(team, unit, n(at.0, at.1), None).expect("the unit");
    let by = s.entities().find(|e| e.pos == n(tower.0, tower.1)).expect("the crown tower").id;
    let (mut uid, mut out, mut said) = (None, Vec::new(), None);
    for _ in 0..80 {
        let full = s.entity(id).expect("it lives").max_hp;
        assert!(s.debug_set_pos(id, n(at.0, at.1)) && s.debug_set_hp(id, full));
        s.tick();
        let v = progress(&s, &r);
        for (p, q) in v["projectiles"].as_array().unwrap().iter().zip(s.projectiles()) {
            if q.firer == Some(by) && *uid.get_or_insert(p["uid"].as_u64()) == p["uid"].as_u64() {
                let z = p["z"].as_i64().expect("a height");
                let (_, own, vz) = s.shot_heights(q, &r.shot_flight(q));
                assert_eq!(own, z, "the row's height is the one the engine gives");
                if let Some(next) = said {
                    assert_eq!(z, next, "the height the last tick's vz said, at {out:?}");
                }
                said = Some(z + vz);
                out.push((q.pos.x / K, q.pos.y / K, z));
            }
        }
    }
    out
}

/// The same arrow: each height equal, each point within 50 (there the target walks, the scene's is put back on its point).
fn same_arrow(ours: &[(i32, i32, i64)], recorded: &[(i32, i32, i64)]) {
    let heights = |a: &[(i32, i32, i64)]| a.iter().map(|p| p.2).collect::<Vec<_>>();
    assert_eq!(heights(ours), heights(recorded), "{ours:?}");
    assert!(ours.iter().zip(recorded).all(|(a, b)| (a.0 - b.0).abs() <= 50 && (a.1 - b.1).abs() <= 50), "{ours:?} {recorded:?}");
}

#[test]
fn a_tower_arrow_flies_as_high_as_it_should() {
    // an Elite Barbarian at (10775, 12264) and a Minion Giant, 3000 high, at (16312, 20046)
    let ground = [
        (14338, 6751, 3000), (14013, 7254, 3000), (13688, 7757, 2970), (13363, 8260, 2880), (13038, 8763, 2730), (12713, 9266, 2520),
        (12388, 9770, 2250), (12063, 10273, 1920), (11738, 10776, 1530), (11412, 11279, 1080), (11087, 11782, 570),
    ];
    same_arrow(&arrow_at(Team::Red, "AngryBarbarians", (10775, 12264), (14500, 6500)), &ground);
    let flier = [
        (14594, 25216, 3000), (14783, 24647, 3000), (14972, 24078, 3240), (15161, 23509, 3420), (15350, 22940, 3540),
        (15539, 22371, 3600), (15728, 21802, 3600), (15917, 21233, 3540), (16106, 20664, 3420), (16295, 20095, 3240),
    ];
    same_arrow(&arrow_at(Team::Blue, "MinionGiant", (16312, 20046), (14500, 25500)), &flier);
}
