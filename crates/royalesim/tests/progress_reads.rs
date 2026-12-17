//! THE READERS' PROGRESS (py.rs `progress_json`; state.rs `ReadTags`, `tag_for_readers`, `shot_steps_left`,
//! `spell_timing`, `leap_ticks_left`; combat.rs `ObjTag`, `arc_height`; tools/extract_flight.py).
//!
//! Nothing here is a rule of the engine: these are values a reader asks for (a teacher's adapter, a viewer) that no
//! phase reads and the state hash leaves out. What is pinned is that each says what its doc says, against the engine
//! itself, never a pasted number:
//!   1. every spell object goes on the tick its `left_ticks` names, over the 15.535 table's spells;
//!   2. a spell that puts units down puts its first one down on the tick its `drop_ticks` names;
//!   3. a shot takes one stable id, never reused, counts each tick it flies, and at a standing target lands on the tick
//!      its steps run out; its row, start height, gravity and height are its firer's and its row's;
//!   4. the tags are not hashed, a save keeps them, and a save from before them loads and is tagged at its next tick;
//!   5. a unit's deploy total is the deploy time it came out with, whether put down between ticks or released by a
//!      spell, and 0 once deployed;
//!   6. a river jump and a dash count their ticks, and land on the tick their ticks left name;
//!   7. the flight columns of the four embedded tables give the three firers combat.rs `DEFLECT_FLIGHT_ROWS` measured.
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, CardTable};
use royalesim::Team;
use serde_json::Value;
use std::collections::BTreeMap;

/// A native point as engine subtiles.
fn at(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The names the 15.535 table's battles read (`common::cards` is that table).
fn reads() -> royalesim::py::ReadNames {
    let (text, _) = CardDb::table_text(CardTable::Client15535).expect("the 15.535 table");
    royalesim::py::read_names(&cards(), &text, CardTable::Client15535).expect("its names")
}

fn progress(s: &BattleState, r: &royalesim::py::ReadNames) -> Value {
    serde_json::from_str(&royalesim::py::progress_json_text(s, r)).expect("progress_json is JSON")
}

fn rows<'a>(v: &'a Value, key: &str) -> &'a Vec<Value> {
    v[key].as_array().unwrap_or_else(|| panic!("{key} is a list"))
}

/// The 15.535 table's spells whose objects run on their own clocks (the Mirror and the Clones play other cards).
const SPELLS: [&str; 22] = [
    "Fireball", "Arrows", "Rage", "Rocket", "GoblinBarrel", "Freeze", "Lightning", "Zap", "Poison", "Graveyard", "Log",
    "Tornado", "Earthquake", "BarbLog", "Heal", "Snowball", "RoyalDelivery", "GoblinPartyRocket", "WarmSpell", "DarkMagic",
    "GoblinCurse", "Vines",
];

/// The SPELLS whose object is made and spent within the tick of the cast (a one-shot area that lands on its first update).
const SPENT_IN_ITS_TICK: [&str; 3] = ["Freeze", "Zap", "Heal"];

/// A battle with `spell` cast by Blue at a point in Red's half, a few Red troops standing in it to be hit.
fn cast(spell: &str) -> BattleState {
    let mut s = BattleState::new(0, config());
    assert!(s.cards().index(spell).is_some(), "{spell} is not in the 15.535 table");
    for (x, y) in [(4000, 24000), (5000, 24500), (4500, 23500)] {
        s.scenario_spawn_now(Team::Red, "Knight", at(x, y), None).expect("a Red Knight");
    }
    s.spawn_unit(Team::Blue, spell, at(4500, 24000), None).unwrap_or_else(|e| panic!("cast {spell}: {e:?}"));
    s
}

// ---------------------------------------------------------------------------
// 1. left_ticks

#[test]
fn every_spell_object_goes_on_the_tick_its_left_ticks_names() {
    let r = reads();
    let mut bad = Vec::new();
    let mut unseen = Vec::new();
    for spell in SPELLS {
        let mut s = cast(spell);
        // uid -> the last tick it was seen; (uid, tick, left) for every reading
        let mut last: BTreeMap<u64, u32> = BTreeMap::new();
        let mut said: Vec<(u64, u32, u64)> = Vec::new();
        for _ in 0..400 {
            s.tick();
            let t = s.tick_count();
            for sp in rows(&progress(&s, &r), "spells") {
                let uid = sp["uid"].as_u64().unwrap();
                assert!(uid > 0, "{spell}: an object untagged at a tick's end");
                last.insert(uid, t);
                let l = sp["left_ticks"].as_u64().unwrap_or_else(|| panic!("{spell} at t{t}: an object with no clock: {sp}"));
                said.push((uid, t, l));
            }
        }
        if said.is_empty() {
            unseen.push(spell);
        }
        for (uid, t, l) in said {
            let gone = last[&uid] + 1;
            if gone != t + l as u32 {
                bad.push(format!("{spell} object {uid} at t{t}: left_ticks {l} says gone at t{}, gone at t{gone}", t + l as u32));
            }
        }
    }
    // a spell whose object is made and spent within its cast's tick never stands at a tick's end: nothing to read
    assert_eq!(unseen, SPENT_IN_ITS_TICK, "the spells whose objects no tick's end saw");
    assert!(bad.is_empty(), "{} readings off, first: {:#?}", bad.len(), &bad[..bad.len().min(12)]);
}

// ---------------------------------------------------------------------------
// 2. drop_ticks

#[test]
fn a_spell_that_puts_units_down_does_so_on_the_tick_its_drop_ticks_names() {
    let r = reads();
    for spell in ["GoblinBarrel", "Graveyard", "RoyalDelivery", "BarbLog"] {
        let mut s = cast(spell);
        let blue = |s: &BattleState| s.entities().filter(|e| e.team == Team::Blue).count();
        let before = blue(&s);
        let mut said: Vec<(u32, u32)> = Vec::new();
        let mut first = None;
        for _ in 0..300 {
            s.tick();
            let t = s.tick_count();
            if blue(&s) > before {
                first = Some(t);
                break;
            }
            let d = rows(&progress(&s, &r), "spells").iter().filter_map(|sp| sp["drop_ticks"].as_u64()).min();
            if let Some(d) = d {
                said.push((t, d as u32));
            }
        }
        let first = first.unwrap_or_else(|| panic!("{spell}: no unit came"));
        assert!(said.len() >= 3, "{spell}: drop_ticks read on {} ticks only", said.len());
        for (t, d) in said {
            assert_eq!(t + d, first, "{spell}: at t{t} drop_ticks {d}, the first unit came at t{first}");
        }
    }
}

// ---------------------------------------------------------------------------
// 3. shots

#[test]
fn a_shot_keeps_one_id_counts_its_ticks_and_lands_when_its_steps_run_out() {
    let r = reads();
    let mut s = BattleState::new(0, config());
    // a Red Cannon in reach of Blue's left princess tower: each shoots a standing target
    s.scenario_spawn_now(Team::Red, "Cannon", at(3500, 12500), None).expect("a Red Cannon");
    let towers: Vec<u64> = s.entities().filter(|e| e.team == Team::Blue && e.card == "PrincessTower").map(|e| u64::from(e.team_seq) * 2).collect();
    let mut seen: BTreeMap<u64, (u32, Value)> = BTreeMap::new();
    let mut last: BTreeMap<u64, u32> = BTreeMap::new();
    let mut landings: Vec<(u64, u32, u32)> = Vec::new();
    let mut max_uid = 0;
    let mut from: BTreeMap<u64, royalesim::fixed::Vec2> = BTreeMap::new();
    for _ in 0..300 {
        s.tick();
        let t = s.tick_count();
        let v = progress(&s, &r);
        let mut live = std::collections::BTreeSet::new();
        for p in rows(&v, "projectiles") {
            let uid = p["uid"].as_u64().unwrap();
            assert!(live.insert(uid), "t{t}: two shots share id {uid}");
            let flown = p["ticks_flown"].as_u64().unwrap() as u32;
            match seen.get(&uid) {
                None => {
                    assert!(uid > max_uid, "t{t}: a new shot took id {uid}, not above {max_uid}");
                    max_uid = uid;
                    assert_eq!(flown, 0, "t{t}: shot {uid} is new with {flown} ticks flown");
                    seen.insert(uid, (t, p.clone()));
                }
                Some((t0, first)) => {
                    assert_eq!(flown, t - t0, "t{t}: shot {uid} first seen at t{t0}");
                    for k in ["firer_uid", "row", "start_z", "gravity"] {
                        assert_eq!(p[k], first[k], "t{t}: shot {uid}'s {k} changed");
                    }
                }
            }
            let total = p["total_ticks"].as_u64().unwrap() as u32;
            landings.push((uid, t, total - flown));
            last.insert(uid, t);
            // its height is the arc law read off its row, its time counted as the game counts it: the distance from where it
            // was launched over its speed, in whole ticks
            let shot = s.projectiles().iter().find(|q| u64::from(q.tag.uid) == uid).expect("the shot itself");
            let start = *from.entry(uid).or_insert(shot.pos);
            let ticks = |to: royalesim::fixed::Vec2| {
                let k = royalesim::fixed::SUBTILE_PER_MILLITILE;
                let (dx, dy) = (i64::from((to.x - start.x) / k), i64::from((to.y - start.y) / k));
                royalesim::fixed::isqrt(dx * dx + dy * dy) / i64::from(shot.speed / k)
            };
            let (z0, g) = (p["start_z"].as_i64().unwrap(), p["gravity"].as_i64().unwrap());
            assert_eq!(p["z"].as_i64().unwrap(), royalesim::combat::arc_height(z0, g, ticks(shot.pos), ticks(shot.aim)), "t{t}: shot {uid}");
            if flown == 0 {
                assert_eq!(p["z"].as_i64().unwrap(), z0, "t{t}: shot {uid} leaves from its start height");
            }
        }
    }
    let tower_shots: Vec<&Value> = seen.values().map(|(_, p)| p).filter(|p| towers.contains(&p["firer_uid"].as_u64().unwrap_or(u64::MAX))).collect();
    let cannon_shots: Vec<&Value> = seen.values().map(|(_, p)| p).filter(|p| p["row"] == "TowerCannonball").collect();
    assert!(tower_shots.len() >= 3 && cannon_shots.len() >= 3, "{} tower shots, {} cannon shots", tower_shots.len(), cannon_shots.len());
    for p in tower_shots {
        assert_eq!((p["row"].as_str(), p["start_z"].as_i64(), p["gravity"].as_i64()), (Some("TowerPrincessProjectile"), Some(3000), Some(60)));
    }
    for p in cannon_shots {
        assert_eq!((p["start_z"].as_i64(), p["gravity"].as_i64()), (Some(2500), Some(0)));
    }
    // at a standing target a shot lands on the tick its steps run out (the cannon died mid-flight: none after)
    let end = s.tick_count();
    for (uid, t, left) in landings {
        if last[&uid] < end {
            assert_eq!(last[&uid] + 1, t + left, "shot {uid} at t{t} had {left} ticks left");
        }
    }
}

// ---------------------------------------------------------------------------
// 4. hash, save, load

fn strip_tags(v: &mut Value) {
    match v {
        Value::Object(m) => {
            m.remove("read_tags");
            m.remove("tag");
            if m.contains_key("flown") && m.contains_key("motion") {
                m.remove("uid");
            }
            for x in m.values_mut() {
                strip_tags(x);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(strip_tags),
        _ => {}
    }
}

#[test]
fn the_tags_are_not_hashed_a_save_keeps_them_and_an_older_save_is_tagged_at_its_next_tick() {
    let r = reads();
    let mut s = cast("Graveyard");
    s.scenario_spawn_now(Team::Red, "Cannon", at(3500, 12500), None).expect("a Red Cannon");
    run_until(&mut s, 300, |s| !s.projectiles().is_empty() && !s.spells().is_empty());
    assert!(!s.projectiles().is_empty() && !s.spells().is_empty(), "a shot and a spell in flight");
    // not hashed: an edit of each loads
    assert!(!edit_is_hashed(&s, |v| v["read_tags"]["next_uid"] = Value::from(7777)));
    assert!(!edit_is_hashed(&s, |v| v["projectiles"][0]["tag"]["uid"] = Value::from(7777)));
    assert!(!edit_is_hashed(&s, |v| v["spells"][0]["uid"] = Value::from(7777)));
    // a save keeps them
    let loaded = BattleState::load(&s.save()).expect("the save loads");
    assert_eq!(progress(&loaded, &r), progress(&s, &r));
    // a save from before them: nothing tagged, and the next tick tags every shot and object once
    let mut v: Value = serde_json::from_slice(&s.save()).unwrap();
    strip_tags(&mut v);
    let mut old = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect("an untagged save loads");
    assert_eq!(old.state_hash(), s.state_hash());
    assert!(rows(&progress(&old, &r), "projectiles").iter().all(|p| p["uid"] == 0));
    old.tick();
    s.tick();
    assert_eq!(old.state_hash(), s.state_hash(), "the tags changed the battle");
    let p = progress(&old, &r);
    let mut uids: Vec<u64> = rows(&p, "projectiles").iter().chain(rows(&p, "spells")).map(|x| x["uid"].as_u64().unwrap()).collect();
    assert!(uids.iter().all(|u| *u > 0), "{uids:?}");
    let n = uids.len();
    uids.sort_unstable();
    uids.dedup();
    assert_eq!(uids.len(), n, "an id taken twice");
}

// ---------------------------------------------------------------------------
// 5. deploy totals

#[test]
fn a_units_deploy_total_is_the_deploy_time_it_came_out_with() {
    let r = reads();
    // put down between ticks: its whole deploy, though the first tick's Upkeep counts it down before any Spawn phase
    let mut s = BattleState::new(0, config());
    s.spawn_unit(Team::Blue, "Knight", at(4500, 9000), None).expect("a Knight");
    let knight_deploy = card_stat(&s, "Knight").deploy_time_ms;
    let mut saw = 0;
    for _ in 0..40 {
        s.tick();
        let v = progress(&s, &r);
        let Some(k) = s.entities().find(|e| e.card == "Knight") else { continue };
        let row = rows(&v, "entities").iter().find(|e| e["uid"] == u64::from(k.team_seq) * 2).expect("the Knight's row");
        let left = row["deploy_ms"].as_i64().unwrap();
        assert_eq!(left, i64::from(k.deploy_ms));
        assert_eq!(row["deploy_total_ms"].as_i64().unwrap(), if left > 0 { i64::from(knight_deploy) } else { 0 }, "t{}", s.tick_count());
        saw += 1;
    }
    assert!(saw > knight_deploy as usize / 50, "the Knight was read through its deploy");
    // released by a spell: the deploy its release gives (the Goblin Barrel's spawn deploy time, not the Goblin's own)
    let mut s = cast("GoblinBarrel");
    run_until(&mut s, 200, |s| s.entities().any(|e| e.team == Team::Blue && e.deploy_ms > 0));
    let v = progress(&s, &r);
    let goblins: Vec<&Value> = rows(&v, "entities").iter().filter(|e| e["deploy_ms"].as_i64() > Some(0)).collect();
    assert!(!goblins.is_empty(), "the barrel's Goblins are deploying");
    let first_deploy = s.entities().filter(|e| e.team == Team::Blue && e.deploy_ms > 0).map(|e| e.deploy_ms).max().unwrap();
    for g in goblins {
        assert_eq!(g["deploy_total_ms"].as_i64().unwrap(), i64::from(first_deploy), "{g}");
    }
    assert_ne!(first_deploy, card_stat(&s, "Goblins").deploy_time_ms, "the release's deploy time is not the Goblin's own");
}

// ---------------------------------------------------------------------------
// 6. leaps

/// Run `s` for `ticks`, checking every unit's leaps: `leap_ticks` counts on from 1, `leap_ticks` + `leap_left_ticks` keeps
/// its first value, and each leap ends on the tick its first reading named. Returns the leaps seen.
fn check_leaps(s: &mut BattleState, r: &royalesim::py::ReadNames, ticks: u32) -> usize {
    // (uid, first tick) -> (its end as first read, last tick in it)
    let mut leaps: BTreeMap<(u64, u32), (u32, u32)> = BTreeMap::new();
    let mut open: BTreeMap<u64, u32> = BTreeMap::new();
    for _ in 0..ticks {
        s.tick();
        let t = s.tick_count();
        for e in rows(&progress(s, r), "entities") {
            let Some(left) = e["leap_left_ticks"].as_u64() else {
                assert_eq!(e["leap_ticks"], 0, "t{t}: {e}");
                continue;
            };
            let (uid, n) = (e["uid"].as_u64().unwrap(), e["leap_ticks"].as_u64().unwrap() as u32);
            if n == 1 {
                open.insert(uid, t);
            }
            let start = *open.get(&uid).unwrap_or_else(|| panic!("t{t}: unit {uid} leaps from tick {n}, never read at 1"));
            let l = leaps.entry((uid, start)).or_insert((t + left as u32, t));
            assert_eq!(n, t - start + 1, "t{t}: unit {uid}'s leap ticks");
            assert_eq!(t + left as u32, l.0, "t{t}: unit {uid}'s leap end moved");
            l.1 = t;
        }
    }
    let end = s.tick_count();
    for ((uid, start), (said, last)) in &leaps {
        if *last < end {
            assert_eq!(last + 1, *said, "unit {uid}'s leap from t{start} ended at t{}, its reading said t{said}", last + 1);
        }
    }
    leaps.len()
}

#[test]
fn a_river_jump_and_a_dash_count_their_ticks_and_land_when_their_ticks_run_out() {
    let r = reads();
    let mut jumps = 0;
    for x in [1500, 2500, 5000, 6000, 7000, 11000, 12000, 13000, 16000] {
        let mut s = BattleState::new(0, config());
        s.scenario_spawn_now(Team::Blue, "HogRider", at(x, 13500), None).expect("a Hog Rider");
        jumps += check_leaps(&mut s, &r, 160);
    }
    assert!(jumps >= 1, "no Hog Rider jumped the river");
    let mut dashes = 0;
    // a dash at a target that stands (a Red Cannon): the Bandit's ends in its range, the Mega Knight's on its clock
    for card in ["Bandit", "MegaKnight"] {
        let mut n = 0;
        for y in [12500, 13500, 14500] {
            let mut s = BattleState::new(0, config());
            s.scenario_spawn_now(Team::Blue, card, at(9000, 6500), None).expect("the dasher");
            s.scenario_spawn_now(Team::Red, "Cannon", at(9000, y), None).expect("a Red Cannon");
            n += check_leaps(&mut s, &r, 200);
        }
        assert!(n >= 1, "no {card} dashed");
        dashes += n;
    }
    assert!(dashes >= 2);
}

// ---------------------------------------------------------------------------
// 7. the flight columns

#[test]
fn the_flight_columns_give_the_three_measured_firers() {
    for table in [CardTable::Client15535, CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let (text, source) = CardDb::table_text(table).expect("the table");
        let db = CardDb::from_json_str(&text, source).expect("it loads");
        let r = royalesim::py::read_names(&db, &text, table).expect("its names");
        for (unit, z, g) in royalesim::combat::DEFLECT_FLIGHT_ROWS {
            let card = db.cards.iter().position(|c| c.unit_name == unit).unwrap_or_else(|| panic!("{table:?}: no {unit}")) as u16;
            let row = r.shot_row(card).unwrap_or_else(|| panic!("{table:?}: {unit} has no shot row"));
            assert_eq!((r.start_z(unit), r.gravity(row)), (Some(i64::from(z)), Some(i64::from(g))), "{table:?}: {unit} ({row})");
        }
    }
    // a table with no flight columns names none
    let r = royalesim::py::read_names(&cards(), &CardDb::table_text(CardTable::Client15535).unwrap().0, CardTable::Client160402017Install).unwrap();
    assert_eq!((r.start_z("PrincessTower"), r.gravity("TowerPrincessProjectile")), (None, None));
}
