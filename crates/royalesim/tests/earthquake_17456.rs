//! THE EARTHQUAKE ON CLIENT 17.456 (tools/extract_cards.py `normalize_per_hit_buffs`; card.rs `RawBuff::convert`,
//! `area_effect_shape_hits`; status.rs `BuffDef::building_hit`, `BuffDef::damages_hidden`, `BuffSlot::building_amount`;
//! spell.rs `impact`, `building_pulse`, `area_reaches_hidden`; state.rs `buff_pulse_pass`), at level 11.
//!
//! THE LAW, read off the client 17.456 rows. No 17.456 capture exists yet, so nothing here is measured.
//!   - The area is 16.635's: radius 3500, 3000 ms, re-applying its buff (1000 ms, capped to its life) every 100 ms to
//!     every enemy ground character with hitpoints, through a filter that leaves the hidden in. 16.635's area left the
//!     Teslas out by name and put down a second area of the same radius whose ActionTakeDamage hit enemy Teslas alone,
//!     112 every 1000 ms from 1000 ms, flagged DamagesHidden (an unmodelled key: the engine runs neither, so a hidden
//!     Tesla takes nothing under the 16.635 table). 17.456 has no second area and no exclusion.
//!   - The buff (speed -50, stacking, pulsing every 1000 ms on the area's clock) carries one pulse's damage: 32, 19 for a
//!     crown tower, 112 for a building (BuildingDamagePercent 350 still beside it), flagged DamagesHidden. So a hidden
//!     building takes the buff and its pulses where it stands (`BuffHit::reach_hidden`), on the ticks every other victim
//!     takes them.
//!   - An ordinary building takes, a pulse, the scaled building figure (calibration status.BUILDING_DAMAGE_PER_HIT =
//!     building_figure), against BuildingDamagePercent of the scaled base under percent_of_base (the engine before the
//!     key, and 16.635's per-second row under every arm) and the two stacked under figure_times_percent.
//!
//! THE 17.456 TABLE: the engine ships no 17.456 card table yet, so the table here is the 16.635 one with the Earthquake's
//! card record (and its area and buff rows) swapped for the 17.456 ones the extractor writes (tests/data/
//! earthquake_17456.json: the records of `tools/extract_cards.py --vintage 172612006 --census --out`) and the split
//! area's row removed. A battle runs per-hit buffs only under status.BUFF_PULSE_AMOUNT = per_pulse, and only on a table
//! whose buffs are all per hit, so every other pulsing buff of the table is moved to per hit here as a 17.456 table
//! writes it (tests/per_pulse_buffs.rs's share); the Earthquake's are its own.
//!
//! THE SCENE: Blue's Tesla on (7500, 9500), left alone until it is under, and Blue's Cannon on (11500, 9500); Red's
//! Earthquake cast on (9500, 9500), between them. Each building's loss is read against a copy of the battle without the
//! cast, so their LifeTime drain cancels.
//!
//! WHAT IS PINNED:
//!   1. the 17.456 Earthquake loads (its DamagesHidden refused until now): its buff's per-hit figures 32, 19 and 112 and
//!      the flag; the 16.635 buff carries neither new field, and its Debug (inside the card fingerprint) is what it was;
//!      a DamagesHidden buff on an area that does not take hidden targets is refused;
//!   2. under the 17.456 table the hidden Tesla takes the scaled building figure on every pulse, on the Cannon's pulse
//!      ticks, two or more, hidden before each; under 16.635 it takes nothing;
//!   3. the Cannon takes the scaled 112 a pulse under building_figure, 350 % of the scaled 32 under percent_of_base and
//!      under the 16.635 table, 350 % of the scaled 112 under figure_times_percent (the three part at level 11).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test earthquake_17456`):
//!   * `damages_hidden_unread` -- the loader drops the flag: (1) and (2) go red.
//!   * `damages_hidden_any_area` -- the flag loads on an area that does not take hidden targets: (1) goes red.
//!   * `damages_hidden_area_unreached` -- the area passes a hidden building by whatever its buff: (2) goes red.
//!   * `building_figure_unread` -- every building takes the percent of the pulse: (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource, SpellShape, EMBEDDED_CARDS_160635007_20261103_JSON};
use royalesim::entity::HideState;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, BuildingDamagePerHit, CardTable, PulseAmount};
use royalesim::status::BuffDef;
use royalesim::{EntityId, Team};
use serde_json::Value;

const LEVEL: i32 = 11;
const BLUE: [&str; 8] = ["Tesla", "Cannon", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"];
const RED: [&str; 8] = ["Earthquake", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const TESLA_AT: (i32, i32) = (7500, 9500);
const CANNON_AT: (i32, i32) = (11500, 9500);
const CAST_AT: (i32, i32) = (9500, 9500);
/// Ticks read after the cast: the area's 3000 ms and its last pulse, with room.
const TICKS: u32 = 90;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The 16.635 table as JSON, with the Earthquake's 17.456 records in place of its own when `c17456`; `hidden` false
/// rewrites the 17.456 area as one that does not take hidden targets.
fn table_doc(c17456: bool, hidden: bool) -> Value {
    let mut doc: Value = serde_json::from_str(EMBEDDED_CARDS_160635007_20261103_JSON).expect("the 16.635 table is JSON");
    if !c17456 {
        return doc;
    }
    let rec: Value = serde_json::from_str(include_str!("data/earthquake_17456.json")).expect("the Earthquake's records are JSON");
    for c in rec["cards"].as_array().expect("the records' cards") {
        let cards = doc["cards"].as_array_mut().expect("the table's cards");
        let k = cards.iter().position(|x| x["name"] == c["name"]).expect("the card is in the 16.635 table");
        cards[k] = c.clone();
    }
    for sec in ["area_effect_objects", "buffs"] {
        for (name, r) in rec[sec].as_object().expect("a map of records") {
            doc[sec][name.as_str()] = r.clone();
        }
    }
    doc["area_effect_objects"].as_object_mut().expect("the table's areas").remove("EarthquakeHiddenDamage");
    if !hidden {
        let k = doc["cards"].as_array().expect("the table's cards").iter().position(|c| c["name"] == "Earthquake").expect("the Earthquake");
        doc["cards"][k]["spell"]["area_effect_object"]["affects_hidden"] = Value::from(false);
    }
    doc
}

/// The table (the module doc): under the 17.456 records every other pulsing buff moved to per hit.
fn table(c17456: bool) -> CardDb {
    let mut db = CardDb::from_json_str(&table_doc(c17456, true).to_string(), CardSource::DerivedJson).unwrap_or_else(|e| panic!("the table does not load: {e}"));
    if c17456 {
        for b in db.buffs.iter_mut().filter(|b| b.pulses() && !b.per_hit()) {
            let f = b.hit_frequency_ms;
            let share = |ps: i32| if f > 0 { (ps as i64 * f as i64 / 1000) as i32 } else { ps };
            *b = BuffDef { damage_per_hit: share(b.damage_per_second), heal_per_hit: share(b.heal_per_second), damage_per_second: 0, heal_per_second: 0, ..*b };
        }
    }
    db
}

fn battle(c17456: bool, arm: BuildingDamagePerHit) -> BattleState {
    let mut cfg = BattleConfig::with_cards(table(c17456));
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    if c17456 {
        cfg.calib.buff_pulse_amount = PulseAmount::PerPulse;
    }
    cfg.calib.building_damage_per_hit = arm;
    cfg.decks = [BLUE.iter().map(|s| s.to_string()).collect(), RED.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    BattleState::try_new(5, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"))
}

/// The Earthquake's buff as the battle's table loads it.
fn quake_buff(s: &BattleState) -> BuffDef {
    let shape = &card_stat(s, "Earthquake").spell.as_ref().expect("the Earthquake is a spell").shape;
    let SpellShape::PulsingAreaEffect { hit, .. } = shape else { panic!("the Earthquake is not a pulsing area: {shape:?}") };
    s.cards().buffs[hit.buff.expect("the area hangs a buff").buff as usize]
}

/// `base` scaled at the battle's level on the Earthquake's card.
fn scaled(s: &BattleState, base: i32) -> i32 {
    let idx = s.cards().index("Earthquake").expect("the Earthquake is a card");
    s.cards().scaled(idx, LEVEL, base).expect("a valid level")
}

/// What the scene read: per tick from the cast, (the tick, the Tesla's loss, whether it was hidden before the tick) and
/// (the tick, the Cannon's loss), each loss a drop the cast made, nonzero ones only.
struct Drops {
    tesla: Vec<(u32, i32, bool)>,
    cannon: Vec<(u32, i32)>,
}

fn scene(mut s: BattleState) -> Drops {
    past_deploy_lockout(&mut s);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(TESLA_AT), None).expect("the Tesla");
    let cannon = s.scenario_spawn_now(Team::Blue, "Cannon", n(CANNON_AT), None).expect("the Cannon");
    // Under and shut: past the window in which a building going under still takes hits (hide.HIDING_DAMAGE_WINDOW).
    let shut = |s: &BattleState| s.entity(tesla).is_some_and(|e| e.hide_state == HideState::Hidden && e.hide_ms <= 0);
    let under = run_until(&mut s, 200, shut);
    assert!(under < 200, "the scene drifted: the Tesla never went under");
    let mut control = s.clone();
    s.spawn_unit(Team::Red, "Earthquake", n(CAST_AT), None).expect("the cast");
    let hp = |s: &BattleState, id: EntityId| s.entity(id).map_or(0, |e| e.hp);
    let mut drops = Drops { tesla: Vec::new(), cannon: Vec::new() };
    let (mut lost_t, mut lost_c) = (0, 0);
    for _ in 0..TICKS {
        let hidden = shut(&s);
        s.tick();
        control.tick();
        let tick = s.tick_count() - 1;
        let (t, c) = (hp(&control, tesla) - hp(&s, tesla), hp(&control, cannon) - hp(&s, cannon));
        if t != lost_t {
            drops.tesla.push((tick, t - lost_t, hidden));
        }
        if c != lost_c {
            drops.cannon.push((tick, c - lost_c));
        }
        (lost_t, lost_c) = (t, c);
    }
    drops
}

/// (1) Plants: damages_hidden_unread, damages_hidden_any_area.
#[test]
fn the_17456_earthquake_loads_its_per_hit_figures_and_its_hidden_flag() {
    let s = battle(true, BuildingDamagePerHit::BuildingFigure);
    let b = quake_buff(&s);
    assert_eq!((b.damage_per_hit, b.crown_hit, b.building_hit, b.building_pct, b.hit_frequency_ms), (32, 19, 112, 350, 1000), "{b:?}");
    assert!(b.damages_hidden && b.damage_per_second == 0, "{b:?}");
    let text = format!("{b:?}");
    assert!(text.ends_with("damage_per_hit: 32, building_hit: 112, damages_hidden: true }"), "{text}");

    // 16.635: neither new field, and the Debug the card fingerprint read before they came.
    let s0 = battle(false, BuildingDamagePerHit::BuildingFigure);
    let b0 = quake_buff(&s0);
    assert_eq!((b0.damage_per_second, b0.building_hit, b0.damages_hidden), (32, 0, false), "{b0:?}");
    let text = format!("{b0:?}");
    assert!(text.ends_with("switch_team: false }") && !text.contains("building_hit") && !text.contains("damages_hidden"), "{text}");

    // The flag on an area that does not take hidden targets: the card is refused, by its reason.
    let db = CardDb::from_json_str(&table_doc(true, false).to_string(), CardSource::DerivedJson).expect("the table loads");
    assert!(db.index("Earthquake").is_none(), "an Earthquake whose area leaves the hidden out loaded with the flag");
    let why = db.rejected.iter().find(|(n, _)| n == "Earthquake").map(|(_, w)| w.as_str()).unwrap_or("");
    assert!(why.contains("reaches hidden buildings"), "refused for another reason: {why:?}");
}

/// (2) Plants: damages_hidden_unread, damages_hidden_area_unreached.
#[test]
fn under_the_17456_table_a_hidden_tesla_takes_every_pulse_where_16635_took_none() {
    let s = battle(true, BuildingDamagePerHit::BuildingFigure);
    let figure = scaled(&s, 112);
    let d = scene(s);
    assert!(d.cannon.len() >= 2, "the scene drifted: the Cannon took {:?}", d.cannon);
    assert!(d.cannon.iter().all(|c| c.1 == figure), "the scene drifted: the Cannon took {:?}, not {figure} a pulse", d.cannon);
    let pulses: Vec<(u32, i32, bool)> = d.cannon.iter().map(|c| (c.0, figure, true)).collect();
    assert_eq!(d.tesla, pulses, "the hidden Tesla: (tick, loss, hidden before it), against the Cannon's pulse ticks");

    let d0 = scene(battle(false, BuildingDamagePerHit::BuildingFigure));
    assert!(d0.cannon.len() >= 2, "the scene drifted under 16.635: the Cannon took {:?}", d0.cannon);
    assert_eq!(d0.tesla, Vec::new(), "under the 16.635 table the hidden Tesla took the Earthquake");
}

/// (3) Plant: building_figure_unread.
#[test]
fn the_cannon_takes_the_building_figure_by_the_arm() {
    let s = battle(true, BuildingDamagePerHit::BuildingFigure);
    let (base, figure) = (scaled(&s, 32), scaled(&s, 112));
    assert_ne!(figure, base * 350 / 100, "the scene proves nothing: the scaled figure is 350 % of the scaled base at this level");
    for (arm, want) in [
        (BuildingDamagePerHit::BuildingFigure, figure),
        (BuildingDamagePerHit::PercentOfBase, base * 350 / 100),
        (BuildingDamagePerHit::FigureTimesPercent, figure * 350 / 100),
    ] {
        let d = scene(battle(true, arm));
        assert!(d.cannon.len() >= 2 && d.cannon.iter().all(|c| c.1 == want), "{arm:?}: the Cannon took {:?}, not {want} a pulse", d.cannon);
    }
    // The 16.635 row (per second) under every arm: 350 % of its scaled pulse.
    for arm in [BuildingDamagePerHit::BuildingFigure, BuildingDamagePerHit::FigureTimesPercent] {
        let d = scene(battle(false, arm));
        assert!(d.cannon.len() >= 2 && d.cannon.iter().all(|c| c.1 == base * 350 / 100), "16.635, {arm:?}: the Cannon took {:?}", d.cannon);
    }
}

#[test]
fn the_shipped_arm_is_the_building_figure() {
    assert_eq!(royalesim::state::Calib::shipped().building_damage_per_hit, BuildingDamagePerHit::BuildingFigure);
}
