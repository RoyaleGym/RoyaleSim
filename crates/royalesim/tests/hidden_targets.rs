//! A BUILDING HIDDEN UNDER GROUND UNDER THE LIGHTNING AND THE EARTHQUAKE (spell.rs `strike`, `impact`'s `Named`, the
//! `SpellShape::HiddenSplit` step and `objects_for`; card.rs `strike_shape`, `hidden_split_shape`, `HiddenSplitDef`;
//! state.rs `release_orphaned_buffs`), at level 11.
//!
//! THE LAW, read off the client's rows of clients 16.635 and 17.456. No capture of either spell on a hidden Tesla exists,
//! so nothing here is measured.
//!   - THE LIGHTNING's area (both clients) takes its targets through CommonAreaDamageFilter, whose Filters leave Hidden
//!     out (the table's AffectsHidden false): no strike picks a building hidden under ground, and the strikes go to the
//!     other enemies by hitpoints. A striking area that takes hidden targets is refused by the loader.
//!   - THE 16.635 EARTHQUAKE's own area leaves the Teslas out by name (EarthquakeMainTargets: ExcludeCharactersWithData
//!     Tesla, Tesla_EV1), and its OnStartingAction puts EarthquakeHiddenDamage down at the tap: Radius 3500, HitSpeed
//!     1000, HitSpeedOffset 1000, LifeDuration 3050, over enemy buildings on those records alone, each hit an
//!     ActionTakeDamage of 112 (level-scaled on the card) flagged DamagesHidden. So a Tesla, up or under ground, takes
//!     three hits of the scaled 112 and never the Earthquake's buff. The ticks are the engine's reading of an area
//!     another area makes (spells.CHILD_AREA_BIRTH: it acts from the tick after its parent's first update) and of an
//!     offset (spells.PULSING_AREA_EFFECT = hit_speed_offset_full_wait): the parent's first update + 21, + 41 and + 61,
//!     two ticks after the Earthquake's own pulses on an ordinary building (+ 19, + 39, + 59). The 17.456 Earthquake has
//!     no such area: its buff reaches a hidden building itself (tests/earthquake_17456.rs).
//!
//! THE SCENES: Blue's buildings in Blue's half, each with hitpoints set so the cast cannot kill it, Red's spell cast
//! between them. A Tesla is "hidden" once it is under ground and shut (hide.HIDING_DAMAGE_WINDOW spent). Each building's
//! loss is read against a copy of the battle without the cast, so their LifeTime drain cancels.
//!
//! WHAT IS PINNED:
//!   1. the Lightning on a hidden Tesla (hitpoints 50,000) between two Cannons (20,000 and 10,000), on the 16.635 and
//!      17.456 tables: the Cannons take one strike each (the scaled 413), the Tesla nothing, hidden throughout;
//!   2. a Lightning whose area takes hidden targets does not load;
//!   3. the 16.635 Earthquake's hidden-target area as the loader reads it (names, figures, both names records of the
//!      table); the 17.456 Earthquake has none;
//!   4. the 16.635 Earthquake on a hidden Tesla beside a Cannon: the Tesla takes the scaled 112 on the Cannon's pulse
//!      ticks + 2, three times, hidden before each, and never the buff;
//!   5. the same with the Tesla up, shooting a Red Knight held beside it: the same three hits, and never the buff.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test hidden_targets`):
//!   * `strike_picks_hidden` -- the strike picks the hidden Tesla, and its shot lands through the hide: (1) goes red.
//!   * `strike_hidden_area_loads` -- the loader does not read the area's AffectsHidden: (2) goes red.
//!   * `hidden_split_unread` -- the loader drops the hidden-target area: (3), (4) and (5) go red.
//!   * `hidden_split_blocked_by_hide` -- the area's hits do not pass the hide: (4) goes red.
//!   * `hidden_split_spares_nothing` -- the Earthquake's own area takes the Teslas too: (5) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource, SpellShape, EMBEDDED_CARDS_160635007_20261103_JSON, EMBEDDED_CARDS_172612006_JSON};
use royalesim::entity::HideState;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};
use serde_json::Value;

const LEVEL: i32 = 11;
const BLUE: [&str; 8] = ["Tesla", "Cannon", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"];
const RED: [&str; 8] = ["Lightning", "Earthquake", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"];
const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A battle on `db` under its own client's arms (tests/common `calib_for_table`), both sides at level 11.
fn battle(db: CardDb) -> BattleState {
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.decks = [BLUE.iter().map(|s| s.to_string()).collect(), RED.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    let mut s = BattleState::try_new(5, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"));
    past_deploy_lockout(&mut s);
    s
}

fn table(t: CardTable) -> CardDb {
    CardDb::load_table(t).unwrap_or_else(|e| panic!("{t:?}: the table does not load: {e}"))
}

/// `base` scaled at level 11 on `card`.
fn scaled(s: &BattleState, card: &str, base: i32) -> i32 {
    let idx = s.cards().index(card).expect("the card loads");
    s.cards().scaled(idx, LEVEL, base).expect("a valid level")
}

/// Under ground and shut: past the window in which a building going under still takes hits (hide.HIDING_DAMAGE_WINDOW).
fn shut(s: &BattleState, id: EntityId) -> bool {
    s.entity(id).is_some_and(|e| e.hide_state == HideState::Hidden && e.hide_ms <= 0)
}

/// A Blue Tesla at `at`, hitpoints `hp`, left alone until it is hidden.
fn hidden_tesla(s: &mut BattleState, at: (i32, i32), hp: i32) -> EntityId {
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(at), Some(hp)).expect("the Tesla");
    let under = run_until(s, 200, |s| shut(s, tesla));
    assert!(under < 200, "the scene drifted: the Tesla never went under");
    tesla
}

/// Cast Red's `spell` at `at` and read `ticks` ticks against a copy without the cast: per tick, (the tick, each id's
/// loss that tick, whether the Tesla `tesla` was hidden before the tick, whether it carried the buff `buff` after it).
fn read(mut s: BattleState, spell: &str, at: (i32, i32), ids: &[EntityId], tesla: EntityId, buff: Option<u16>, ticks: u32) -> Vec<(u32, Vec<i32>, bool, bool)> {
    let mut control = s.clone();
    s.spawn_unit(Team::Red, spell, n(at), None).expect("the cast");
    let hp = |s: &BattleState, id: EntityId| s.entity(id).map_or(0, |e| e.hp);
    let mut lost = vec![0; ids.len()];
    let mut out = Vec::new();
    for _ in 0..ticks {
        let hidden = shut(&s, tesla);
        s.tick();
        control.tick();
        let tick = s.tick_count() - 1;
        let now: Vec<i32> = ids.iter().map(|&id| hp(&control, id) - hp(&s, id)).collect();
        let step: Vec<i32> = now.iter().zip(&lost).map(|(a, b)| a - b).collect();
        lost = now;
        let buffed = buff.is_some_and(|b| s.entity(tesla).is_some_and(|e| e.buffs.iter().any(|slot| slot.id == b + 1)));
        out.push((tick, step, hidden, buffed));
    }
    out
}

/// (1) Plant: strike_picks_hidden.
#[test]
fn no_strike_picks_a_hidden_tesla() {
    for t in TABLES {
        let mut s = battle(table(t));
        let tesla = hidden_tesla(&mut s, (7000, 9500), 50_000);
        let a = s.scenario_spawn_now(Team::Blue, "Cannon", n((11000, 9500)), Some(20_000)).expect("the first Cannon");
        let b = s.scenario_spawn_now(Team::Blue, "Cannon", n((9000, 12000)), Some(10_000)).expect("the second Cannon");
        assert!(shut(&s, tesla), "{t:?}: the scene drifted: the Tesla is up at the cast");
        let strike = scaled(&s, "Lightning", 413);
        let r = read(s, "Lightning", (9000, 9500), &[tesla, a, b], tesla, None, 60);
        let losses = |k: usize| r.iter().map(|x| x.1[k]).filter(|l| *l != 0).collect::<Vec<i32>>();
        assert!(r.iter().all(|x| x.2), "{t:?}: the Tesla rose during the cast");
        assert_eq!((losses(0), losses(1), losses(2)), (vec![], vec![strike], vec![strike]), "{t:?}: (the hidden Tesla, the Cannons) against one strike each");
    }
}

/// (2) Plant: strike_hidden_area_loads.
#[test]
fn a_striking_area_that_takes_hidden_targets_is_refused() {
    for json in [EMBEDDED_CARDS_160635007_20261103_JSON, EMBEDDED_CARDS_172612006_JSON] {
        let mut doc: Value = serde_json::from_str(json).expect("the table is JSON");
        let k = doc["cards"].as_array().expect("the table's cards").iter().position(|c| c["name"] == "Lightning").expect("the Lightning");
        let shipped = CardDb::from_json_str(&doc.to_string(), CardSource::DerivedJson).expect("the table loads");
        assert!(shipped.index("Lightning").is_some(), "the shipped Lightning does not load: {:?}", shipped.rejected);
        doc["cards"][k]["spell"]["area_effect_object"]["affects_hidden"] = Value::from(true);
        let db = CardDb::from_json_str(&doc.to_string(), CardSource::DerivedJson).expect("the table loads");
        assert!(db.index("Lightning").is_none(), "a Lightning whose area takes hidden targets loaded");
        let why = db.rejected.iter().find(|(n, _)| n == "Lightning").map(|(_, w)| w.as_str()).unwrap_or("");
        assert!(why.contains("takes hidden targets"), "refused for another reason: {why:?}");
    }
}

/// (3) Plant: hidden_split_unread.
#[test]
fn the_16635_earthquake_puts_down_its_hidden_target_area() {
    for t in TABLES {
        let db = table(t);
        let idx = db.index("Earthquake").expect("the Earthquake loads");
        let shape = &db.get(idx).spell.as_ref().expect("a spell").shape;
        let SpellShape::PulsingAreaEffect { hit, child, .. } = shape else { panic!("{t:?}: the Earthquake is not a pulsing area: {shape:?}") };
        if t == CardTable::Client172612006 {
            assert!(child.is_none(), "the 17.456 Earthquake carries a child: {child:?}");
            continue;
        }
        let Some(SpellShape::HiddenSplit(h)) = child.as_deref() else { panic!("the 16.635 Earthquake has no hidden-target area: {child:?}") };
        assert_eq!(h.units, ["Tesla", "Tesla_EV1"], "the units it takes");
        assert_eq!((h.hit.damage, h.hit.radius, h.first_ms, h.every_ms, h.life_ms), (112, 3500 * K, 1000, 1000, 3050), "{h:?}");
        assert_eq!(h.hit.radius, hit.radius, "the parent's Radius");
        assert!(h.hit.only_enemies && h.hit.buff.is_none() && h.hit.buff2.is_none(), "{h:?}");
        for u in &h.units {
            assert!(db.index(u).is_some(), "{u} is no record of the table");
        }
    }
}

/// The Earthquake's buff on the 16.635 table, and the scaled figures: (the buff's index, the Tesla's hit, the Cannon's
/// pulse).
fn quake_figures(s: &BattleState) -> (u16, i32, i32) {
    let shape = &card_stat(s, "Earthquake").spell.as_ref().expect("the Earthquake is a spell").shape;
    let SpellShape::PulsingAreaEffect { hit, .. } = shape else { panic!("the Earthquake is not a pulsing area: {shape:?}") };
    let buff = hit.buff.expect("the area hangs a buff").buff;
    (buff, scaled(s, "Earthquake", 112), scaled(s, "Earthquake", 32) * 350 / 100)
}

/// The Tesla's and the Cannon's nonzero losses, as (tick, loss, hidden before it) and (tick, loss), and whether the Tesla
/// ever carried the buff.
type Drops = (Vec<(u32, i32, bool)>, Vec<(u32, i32)>, bool);

fn drops(r: &[(u32, Vec<i32>, bool, bool)]) -> Drops {
    let tesla = r.iter().filter(|x| x.1[0] != 0).map(|x| (x.0, x.1[0], x.2)).collect();
    let cannon = r.iter().filter(|x| x.1[1] != 0).map(|x| (x.0, x.1[1])).collect();
    (tesla, cannon, r.iter().any(|x| x.3))
}

/// (4) Plants: hidden_split_unread, hidden_split_blocked_by_hide.
#[test]
fn the_16635_earthquake_hits_a_hidden_tesla_three_times() {
    let mut s = battle(table(CardTable::Client160635007Nov03));
    let (buff, hit, pulse) = quake_figures(&s);
    assert_ne!(hit, pulse, "the scene proves nothing: the scaled 112 is 350 % of the scaled 32 at this level");
    let tesla = hidden_tesla(&mut s, (7500, 9500), 100_000);
    let cannon = s.scenario_spawn_now(Team::Blue, "Cannon", n((11500, 9500)), Some(100_000)).expect("the Cannon");
    let (t, c, buffed) = drops(&read(s, "Earthquake", (9500, 9500), &[tesla, cannon], tesla, Some(buff), 90));
    assert!(c.len() == 3 && c.iter().all(|x| x.1 == pulse), "the scene drifted: the Cannon took {c:?}, not {pulse} three times");
    assert_eq!((c[1].0 - c[0].0, c[2].0 - c[1].0), (20, 20), "the scene drifted: the Cannon's pulses {c:?}");
    let want: Vec<(u32, i32, bool)> = c.iter().map(|x| (x.0 + 2, hit, true)).collect();
    assert_eq!(t, want, "the hidden Tesla: (tick, loss, hidden before it), against the Cannon's pulse ticks + 2");
    assert!(!buffed, "the hidden Tesla carried the Earthquake's buff");
}

/// (5) Plants: hidden_split_unread, hidden_split_spares_nothing.
#[test]
fn the_16635_earthquake_leaves_an_up_tesla_to_its_hidden_target_area() {
    let mut s = battle(table(CardTable::Client160635007Nov03));
    let (buff, hit, pulse) = quake_figures(&s);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n((7500, 9500)), Some(100_000)).expect("the Tesla");
    let cannon = s.scenario_spawn_now(Team::Blue, "Cannon", n((11500, 9500)), Some(100_000)).expect("the Cannon");
    // A Red Knight beside the Tesla keeps it up: it rises for him and shoots him (hitpoints the Tesla cannot take).
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n((7500, 11200)), Some(100_000)).expect("the Knight");
    let up = run_until(&mut s, 200, |s| s.entity(tesla).is_some_and(|e| e.hide_state != HideState::Hidden && e.target == Some(knight)));
    assert!(up < 200, "the scene drifted: the Tesla never took the Knight");
    let (t, c, buffed) = drops(&read(s, "Earthquake", (9500, 9500), &[tesla, cannon], tesla, Some(buff), 90));
    assert!(c.len() == 3 && c.iter().all(|x| x.1 == pulse), "the scene drifted: the Cannon took {c:?}, not {pulse} three times");
    let want: Vec<(u32, i32, bool)> = c.iter().map(|x| (x.0 + 2, hit, false)).collect();
    assert_eq!(t, want, "the up Tesla: (tick, loss, hidden before it), against the Cannon's pulse ticks + 2");
    assert!(!buffed, "the Earthquake's own area hung its buff on the Tesla");
}
