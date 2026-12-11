//! THE EVO CANNON'S BOMBS DROP THROUGH A FLIGHT AREA ON THE 17.456.261210 TABLES (card.rs `BarrageDrop`, state.rs
//! `barrage_spells`; calibration spells.BARRAGE_DROP_LAG = none, read off the rows, not measured).
//!
//! THE ROWS (characters/cannon_ev1.toml of the client's 2026-12-10 content): each bomb's area (Cannon_EV1_barrage_aeo_slow,
//! _fast, _JULIO) lives 2050, 1850 or 1950 ms (1300, 1100 and 1200 before) and starts an ActionGroup (SubActionsDelay
//! [0, 750]) that puts its crosshair down at once and, 750 ms in, spawns a flight area of its own (ParentGOAsSource) that
//! lives 1300, 1100 or 1200 ms and whose start runs the ActionCannonProjectileSpawn the bomb area ran as it started
//! before. The offsets, the areas' order and the damage buff (102 at level 1, 261 at level 11) do not move. A bomb that
//! drops as its area starts lands LifeDuration / 50 + 3 ticks after the cannon's first frame (state.rs
//! `BARRAGE_LAND_EXTRA_TICKS`, measured on client 15.535.29); a dropped one lands the drop's 15 ticks later.
//!
//! WHAT IS PINNED, a blue Evo Cannon put down at (9000, 9500) on the play's tick I, both sides at level 11, five red
//! Golems standing (deploying) under its far row's bombs:
//!   1. on both 17.456 tables the nine bombs land on I + 45 (the slow areas: x 1500, 16500 ahead 1500; 1000, 17000
//!      ahead 8500), I + 41 (fast: 6500, 11500; 9000) and I + 43 (JULIO: 5000, 13000), 44, 40 and 42 ticks after the
//!      cannon's first frame I + 1, each Golem losing 261 once, on its bomb's tick; the bombs' drops are 750 ms and
//!      their flights 1300, 1100 and 1200 ms;
//!   2. on the 16.635 table the same bombs land on I + 30, I + 26 and I + 28, as before the update, and carry no drop;
//!   3. a table whose bomb's drop and flight do not end with its area refuses the Evo Cannon.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_cannon_drop`):
//!   * `barrage_drop_delay_unread` -- the drop's delay is not read: the shot falls over its flight area from the barrage
//!     on, so the 17.456 bombs land on I + 30, 26 and 28: (1) goes red, (2) stays green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{BarrageDrop, CardDb, CardSource, FORM_EVOLUTION};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, CardTable, TapSnap};
use royalesim::Team;

const TABLES_17456: [CardTable; 2] = [CardTable::Client172612006, CardTable::Client172612006Dec07];
/// The cannon's point; its bombs stand 1500 and 8500 ahead of it.
const CANNON: (i32, i32) = (9000, 9500);
/// The far row's bombs (x, its area), each with a red Golem under it.
const FAR: [(i32, &str); 5] = [(1000, "slow"), (5000, "JULIO"), (9000, "fast"), (13000, "JULIO"), (17000, "slow")];

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn table(t: CardTable) -> CardDb {
    CardDb::load_table(t).unwrap_or_else(|e| panic!("{t:?} does not load: {e}"))
}

/// The tick after the play I on which a bomb of each area lands: the cannon's first frame I + 1, then the area's clock
/// (the drop's ticks and the flight's, or the area's own) + 3.
fn lands(area: &str, dropped: bool) -> u32 {
    let (life, flight) = match area {
        "slow" => (2050, 1300),
        "fast" => (1850, 1100),
        "JULIO" => (1950, 1200),
        other => panic!("no area {other}"),
    };
    let clock = if dropped { 750 / 50 + flight / 50 } else { (life - 750) / 50 };
    1 + clock + 3
}

/// The scene on `t` under its own client's arms: ((x, y, the tick after I it is gone) of each bomb sorted, (x, the
/// Golem's losses as (tick after I, hit points)) for each far-row Golem).
#[allow(clippy::type_complexity)]
fn barrage(t: CardTable) -> (Vec<(i32, i32, u32)>, Vec<(i32, Vec<(u32, i32)>)>) {
    let db = table(t);
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    // The Golems stand on the exact points (the shipped tile-centre snap would move each to its tile's centre).
    cfg.calib.placement_tap_snap = TapSnap::None;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let form = s.cards().index("Cannon_EV1").unwrap_or_else(|| panic!("{t:?}: the Evo Cannon loads"));
    let play = s.tick_count();
    s.spawn_unit(Team::Blue, "Cannon_EV1", n(CANNON.0, CANNON.1), None).expect("the Evo Cannon");
    for (x, _) in FAR {
        s.spawn_unit(Team::Red, "Golem", n(x, 18000), None).expect("a Golem");
    }
    // The units come on the cannon's first frame I + 1: the Golems are found then.
    let mut golems = Vec::new();
    let mut last: Vec<i32> = Vec::new();
    let mut lost: Vec<Vec<(u32, i32)>> = vec![Vec::new(); FAR.len()];
    let bombs_now = |s: &BattleState| -> Vec<(i32, i32)> {
        s.spells()
            .iter()
            .filter(|sp| sp.card == form)
            .map(|sp| match sp.motion {
                SpellMotion::Flight { pos, .. } => (pos.x / K, pos.y / K),
                ref m => panic!("a bomb in motion {m:?}"),
            })
            .collect()
    };
    let mut up: Vec<(i32, i32)> = Vec::new();
    let mut gone: Vec<(i32, i32, u32)> = Vec::new();
    while s.tick_count() < play + 60 {
        s.tick();
        let now = bombs_now(&s);
        let at = s.tick_count() - play;
        if at == 1 {
            assert_eq!(now.len(), 9, "{t:?}: the nine bombs on the cannon's first frame");
            golems = FAR.iter().map(|(x, _)| s.entities().filter(|e| e.card == "Golem").min_by_key(|e| e.pos.dist2(n(*x, 18000))).expect("a Golem").id).collect();
            last = golems.iter().map(|id| s.entity(*id).expect("the Golem").hp).collect();
        }
        gone.extend(up.iter().filter(|b| !now.contains(b)).map(|b| (b.0, b.1, at)));
        up = now;
        for (k, id) in golems.iter().enumerate() {
            let e = s.entity(*id).expect("the Golem lives");
            if at == 45 {
                assert!(e.deploying, "{t:?}: the scene needs the Golems standing through the barrage");
            }
            if e.hp != last[k] {
                lost[k].push((at, last[k] - e.hp));
                last[k] = e.hp;
            }
        }
    }
    assert!(up.is_empty(), "{t:?}: bombs left on I + 60: {up:?}");
    gone.sort_unstable();
    (gone, FAR.iter().map(|(x, _)| *x).zip(lost).collect())
}

/// Every bomb of the barrage: (x, y, the tick after I it lands), sorted, for bombs that drop (`dropped`) or not.
fn want_bombs(dropped: bool) -> Vec<(i32, i32, u32)> {
    let near = [(1500, "slow"), (6500, "fast"), (11500, "fast"), (16500, "slow")].map(|(x, a)| (x, CANNON.1 + 1500, lands(a, dropped)));
    let far = FAR.map(|(x, a)| (x, CANNON.1 + 8500, lands(a, dropped)));
    let mut v: Vec<_> = near.into_iter().chain(far).collect();
    v.sort_unstable();
    v
}

/// (1) Plant: barrage_drop_delay_unread.
#[test]
fn on_the_17456_tables_the_bombs_land_44_40_and_42_ticks_after_the_cannons_first_frame() {
    assert_eq!((lands("slow", true), lands("fast", true), lands("JULIO", true)), (45, 41, 43));
    for t in TABLES_17456 {
        let db = table(t);
        let cannon = db.form_card(db.index("Cannon").expect("the Cannon"), FORM_EVOLUTION).unwrap_or_else(|| panic!("{t:?}: the Evo Cannon: {:?}", db.rejected_evolutions));
        let b = db.get(cannon).evo.as_ref().and_then(|e| e.barrage.as_ref()).unwrap_or_else(|| panic!("{t:?}: its barrage"));
        let drops: Vec<_> = b.bombs.iter().map(|k| (k.life_ms, k.drop)).collect();
        let d = |life: i32, flight: i32| (life, Some(BarrageDrop { drop_ms: 750, flight_ms: flight }));
        let (slow, fast, julio) = (d(2050, 1300), d(1850, 1100), d(1950, 1200));
        assert_eq!(drops, [slow, fast, fast, slow, slow, julio, fast, julio, slow], "{t:?}: the bombs' drops");
        let (gone, lost) = barrage(t);
        assert_eq!(gone, want_bombs(true), "{t:?}: the bombs (x, y, the tick after the play they land)");
        for ((x, hits), (_, area)) in lost.iter().zip(FAR) {
            assert_eq!(hits, &vec![(lands(area, true), 261)], "{t:?}: the Golem under the {area} bomb at x {x}");
        }
    }
}

/// (2) The 16.635 table's bombs drop as their areas start, as before the update.
#[test]
fn on_the_16635_table_the_bombs_land_29_25_and_27_ticks_after_the_cannons_first_frame() {
    assert_eq!((lands("slow", false), lands("fast", false), lands("JULIO", false)), (30, 26, 28));
    let t = CardTable::Client160635007Nov03;
    let db = table(t);
    let cannon = db.form_card(db.index("Cannon").expect("the Cannon"), FORM_EVOLUTION).expect("16.635: the Evo Cannon");
    let b = db.get(cannon).evo.as_ref().and_then(|e| e.barrage.as_ref()).expect("its barrage");
    assert!(b.bombs.iter().all(|k| k.drop.is_none()), "16.635: no bomb drops through a flight area: {:?}", b.bombs);
    let (gone, lost) = barrage(t);
    assert_eq!(gone, want_bombs(false), "16.635: the bombs (x, y, the tick after the play they land)");
    for ((x, hits), (_, area)) in lost.iter().zip(FAR) {
        assert_eq!(hits, &vec![(lands(area, false), 261)], "16.635: the Golem under the {area} bomb at x {x}");
    }
}

/// (3) A drop whose flight does not end with its area, or half a drop, refuses the Evo Cannon.
#[test]
fn a_drop_that_does_not_end_with_its_area_refuses_the_evo_cannon() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/derived/cards-172612006.json")).expect("the 17.456 table");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("it parses");
    let edits: [(&str, serde_json::Value); 3] = [("flight_life_ms", 1250.into()), ("drop_ms", serde_json::Value::Null), ("drop_ms", 0.into())];
    for (key, value) in edits {
        let mut d = doc.clone();
        let evo = d["evolutions"].as_array_mut().expect("evolutions").iter_mut().find(|e| e["name"] == "Cannon_EV1").expect("Cannon_EV1");
        evo["evo_barrage"]["bombs"][0][key] = value.clone();
        let db = CardDb::from_json_str(&d.to_string(), CardSource::DerivedJson).expect("the edited table loads");
        let why = db.rejected_evolutions.iter().find(|(name, _)| name == "Cannon_EV1").map(|(_, w)| w.clone());
        assert!(why.as_deref().is_some_and(|w| w.contains("its drop and its flight end with its area")), "{key} = {value}: {why:?}");
    }
    let db = CardDb::from_json_str(&text, CardSource::DerivedJson).expect("the table loads");
    assert!(db.rejected_evolutions.iter().all(|(name, _)| name != "Cannon_EV1"), "the table as written: {:?}", db.rejected_evolutions);
}
