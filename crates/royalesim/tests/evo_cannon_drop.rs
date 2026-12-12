//! THE EVO CANNON'S BOMBS DROP THROUGH A FLIGHT AREA ON THE 17.456.261210 TABLES (card.rs `BarrageDrop`, state.rs
//! `barrage_spells`; calibration spells.BARRAGE_DROP_LAG: `one_update`, the 17.456 client's, measured, shipped since
//! RoyaleSim 0.1.71; `none` the rows' reading, shipped through 0.1.70).
//!
//! THE ROWS (characters/cannon_ev1.toml of the client's 2026-12-10 content): each bomb's area (Cannon_EV1_barrage_aeo_slow,
//! _fast, _JULIO) lives 2050, 1850 or 1950 ms (1300, 1100 and 1200 before) and starts an ActionGroup (SubActionsDelay
//! [0, 750]) that puts its crosshair down at once and, 750 ms in, spawns a flight area of its own (ParentGOAsSource) that
//! lives 1300, 1100 or 1200 ms and whose start runs the ActionCannonProjectileSpawn the bomb area ran as it started
//! before. The offsets, the areas' order and the damage buff (102 at level 1, 261 at level 11) do not move. A bomb that
//! drops as its area starts lands LifeDuration / 50 + 3 ticks after the cannon's first frame (state.rs
//! `BARRAGE_LAND_EXTRA_TICKS`, measured on client 15.535.29); a dropped one lands the drop's 15 ticks later, and under
//! `one_update` one tick more, for its flight area's own start.
//!
//! THE CLIENT (recorded 17.456.261210 battles): the 38 Evo Cannons whose bombs struck a unit, in 26 battles, all struck
//! one tick after `none`'s tick, the same damage and the same push; a scripted barrage's fast and JULIO bombs struck on
//! the cannon's first frame + 41 and + 43. So the ledger ships `one_update` (only that content has a bomb that reads
//! it), and the client's arms (`client_arms`) leave the key to it.
//!
//! WHAT IS PINNED, a blue Evo Cannon put down at (9000, 9500) on the play's tick I, both sides at level 11, five red
//! Golems standing (deploying) under its far row's bombs, a slow, a fast and a JULIO bomb among them; the cannon's first
//! frame is f = I + 1:
//!   1. on both 17.456 tables under their own client's arms (spells.BARRAGE_DROP_LAG = one_update) the nine bombs land on
//!      f + 45 (the slow areas: x 1500, 16500 ahead 1500; 1000, 17000 ahead 8500), f + 41 (fast: 6500, 11500; 9000) and
//!      f + 43 (JULIO: 5000, 13000), I + 46, 42 and 44, each Golem losing 261 once, on its bomb's tick; the bombs' drops
//!      are 750 ms and their flights 1300, 1100 and 1200 ms, on the Season 90 table as on the 17.456 one;
//!   2. on both 17.456 tables under the same arms with spells.BARRAGE_DROP_LAG = none, f + 44, 40 and 42 (I + 45, 41
//!      and 43), each Golem losing 261 once, on its bomb's tick;
//!   3. on the 16.635, 16.402 and 15.535.29 tables no bomb drops, and the battle plays byte-identically under either
//!      arm (the state hash after every tick, the bombs and the Golems' losses): the bombs land on f + 29, 25 and 27 as
//!      before the update, each Golem losing 261 (16.635) or 281 (16.402, 15.535.29) once, on its bomb's tick;
//!   4. a table whose bomb's drop and flight do not end with its area refuses the Evo Cannon;
//!   5. on both 17.456 tables a battle that names only the table and the pulse arm its per-hit buffs need
//!      (cards.CARD_TABLE, status.BUFF_PULSE_AMOUNT = per_pulse), with none of the client's arms, lands them as (1):
//!      the shipped ledger runs one_update.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_cannon_drop`):
//!   * `barrage_drop_delay_unread` -- the drop's delay is not read: the shot falls over its flight area from the barrage
//!     on, so the 17.456 bombs land 15 ticks early: (1), (2) and (5) go red, (3) stays green.
//!   * `barrage_drop_lag_ignored` -- `one_update` lands a dropped bomb as `none` does: (1) and (5) go red, (2) and (3)
//!     stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{BarrageDrop, CardDb, CardSource, FORM_EVOLUTION};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BarrageDropLag, BattleConfig, BattleState, Calib, CardTable, TapSnap};
use royalesim::Team;
use std::collections::BTreeMap;

const TABLES_17456: [CardTable; 2] = [CardTable::Client172612006, CardTable::Client172612006Dec07];
/// The tables whose bombs drop as their areas start, and the bomb's damage at level 11 on each.
const OLDER: [(CardTable, i32); 3] = [(CardTable::Client160635007Nov03, 261), (CardTable::Client160402017Install, 281), (CardTable::Client15535, 281)];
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

/// How a bomb's area drops its shot: as it starts (the tables before the update), or through a flight area under one
/// arm of spells.BARRAGE_DROP_LAG.
#[derive(Clone, Copy, Debug)]
enum Fall {
    AsItStarts,
    Through(BarrageDropLag),
}

/// The tick after the play I on which a bomb of each area lands: the cannon's first frame I + 1, then the area's clock
/// (the drop's ticks and the flight's, or the area's own) + 3, and under one_update one update more.
fn lands(area: &str, drop: Fall) -> u32 {
    let (life, flight) = match area {
        "slow" => (2050, 1300),
        "fast" => (1850, 1100),
        "JULIO" => (1950, 1200),
        other => panic!("no area {other}"),
    };
    let clock = match drop {
        Fall::AsItStarts => (life - 750) / 50,
        Fall::Through(BarrageDropLag::None) => 750 / 50 + flight / 50,
        Fall::Through(BarrageDropLag::OneUpdate) => 750 / 50 + flight / 50 + 1,
    };
    1 + clock + 3
}

/// One barrage: (x, y, the tick after I it is gone) of each bomb sorted, (x, the Golem's losses as (tick after I, hit
/// points)) for each far-row Golem, and the state hash after every tick.
#[derive(Debug, PartialEq)]
struct Barrage {
    gone: Vec<(i32, i32, u32)>,
    lost: Vec<(i32, Vec<(u32, i32)>)>,
    hashes: Vec<u64>,
}

/// How the scene's calibration is chosen.
#[derive(Clone, Copy, Debug)]
enum Setup {
    /// The 17.456 tables under their own client's arms (`client_arms`), the older ones under the shipped ledger
    /// (`BattleConfig::with_cards`).
    ClientArms,
    /// The shipped ledger with only a 17.456 table and the pulse arm its per-hit buffs need named, no client arms:
    /// what a battle that names only the table runs.
    TableOnly,
}

/// The shipped ledger under cards.CARD_TABLE = the 17.456 table `t` and status.BUFF_PULSE_AMOUNT = per_pulse alone.
fn table_only(t: CardTable) -> Calib {
    let name = match t {
        CardTable::Client172612006 => "client172612006",
        CardTable::Client172612006Dec07 => "client172612006_20261207",
        other => panic!("{other:?} is not a 17.456 table"),
    };
    let o = BTreeMap::from([
        ("cards.CARD_TABLE".to_string(), format!("\"{name}\"")),
        ("status.BUFF_PULSE_AMOUNT".to_string(), "\"per_pulse\"".to_string()),
    ]);
    let calib = Calib::shipped_with_overrides(&o).unwrap_or_else(|e| panic!("{t:?}: {e}")).0;
    assert_eq!(calib.card_table, t, "the overrides name the table");
    calib
}

/// The scene on `t` under the client's arms (`Setup::ClientArms`).
fn barrage(t: CardTable, lag: Option<BarrageDropLag>) -> Barrage {
    scene(t, Setup::ClientArms, lag)
}

/// The scene on `t` under `setup`; spells.BARRAGE_DROP_LAG = `lag` when given, else the setup's own.
fn scene(t: CardTable, setup: Setup, lag: Option<BarrageDropLag>) -> Barrage {
    let db = table(t);
    let mut cfg = BattleConfig::with_cards(db);
    assert_eq!(cfg.calib.card_table, t, "the config names its table");
    match setup {
        Setup::ClientArms if t.is_client_17456() => cfg.calib = calib_for_table(&cfg.cards),
        Setup::ClientArms => {}
        Setup::TableOnly => cfg.calib = table_only(t),
    }
    if let Some(lag) = lag {
        cfg.calib.barrage_drop_lag = lag;
    }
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
    let mut hashes = Vec::new();
    while s.tick_count() < play + 60 {
        s.tick();
        hashes.push(s.state_hash());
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
            if at == 46 {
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
    Barrage { gone, lost: FAR.iter().map(|(x, _)| *x).zip(lost).collect(), hashes }
}

/// Every bomb of the barrage: (x, y, the tick after I it lands), sorted.
fn want_bombs(drop: Fall) -> Vec<(i32, i32, u32)> {
    let near = [(1500, "slow"), (6500, "fast"), (11500, "fast"), (16500, "slow")].map(|(x, a)| (x, CANNON.1 + 1500, lands(a, drop)));
    let far = FAR.map(|(x, a)| (x, CANNON.1 + 8500, lands(a, drop)));
    let mut v: Vec<_> = near.into_iter().chain(far).collect();
    v.sort_unstable();
    v
}

/// Each far-row Golem's one loss: `damage` on its bomb's tick.
fn want_lost(drop: Fall, damage: i32) -> Vec<(i32, Vec<(u32, i32)>)> {
    FAR.iter().map(|(x, a)| (*x, vec![(lands(a, drop), damage)])).collect()
}

/// The 17.456 table `t`'s barrage: the nine bombs and their drops, 750 ms through a flight of 1300, 1100 or 1200 ms.
fn assert_drops(t: CardTable) {
    let db = table(t);
    let cannon = db.form_card(db.index("Cannon").expect("the Cannon"), FORM_EVOLUTION).unwrap_or_else(|| panic!("{t:?}: the Evo Cannon: {:?}", db.rejected_evolutions));
    let b = db.get(cannon).evo.as_ref().and_then(|e| e.barrage.as_ref()).unwrap_or_else(|| panic!("{t:?}: its barrage"));
    let drops: Vec<_> = b.bombs.iter().map(|k| (k.life_ms, k.drop)).collect();
    let d = |life: i32, flight: i32| (life, Some(BarrageDrop { drop_ms: 750, flight_ms: flight }));
    let (slow, fast, julio) = (d(2050, 1300), d(1850, 1100), d(1950, 1200));
    assert_eq!(drops, [slow, fast, fast, slow, slow, julio, fast, julio, slow], "{t:?}: the bombs' drops");
}

/// (1) Plants: barrage_drop_delay_unread, barrage_drop_lag_ignored.
#[test]
fn under_the_17456_arms_the_bombs_land_45_41_and_43_ticks_after_the_cannons_first_frame() {
    let one = Fall::Through(BarrageDropLag::OneUpdate);
    assert_eq!((lands("slow", one), lands("fast", one), lands("JULIO", one)), (46, 42, 44), "f + 45, 41 and 43");
    for t in TABLES_17456 {
        assert_drops(t);
        assert_eq!(calib_for_table(&table(t)).barrage_drop_lag, BarrageDropLag::OneUpdate, "{t:?}: the 17.456 setups run one_update");
        let b = barrage(t, None);
        assert_eq!(b.gone, want_bombs(one), "{t:?}: the bombs (x, y, the tick after the play they land)");
        assert_eq!(b.lost, want_lost(one, 261), "{t:?}: the far row's Golems, a slow, a fast and a JULIO bomb's");
    }
}

/// (2) Plant: barrage_drop_delay_unread.
#[test]
fn under_none_the_17456_bombs_land_44_40_and_42_ticks_after_the_cannons_first_frame() {
    let none = Fall::Through(BarrageDropLag::None);
    assert_eq!((lands("slow", none), lands("fast", none), lands("JULIO", none)), (45, 41, 43), "f + 44, 40 and 42");
    for t in TABLES_17456 {
        let b = barrage(t, Some(BarrageDropLag::None));
        assert_eq!(b.gone, want_bombs(none), "{t:?}: the bombs (x, y, the tick after the play they land)");
        assert_eq!(b.lost, want_lost(none, 261), "{t:?}: the far row's Golems, a slow, a fast and a JULIO bomb's");
    }
}

/// (3) The tables whose bombs drop as their areas start play byte-identically under either arm.
#[test]
fn on_the_older_tables_the_bombs_land_29_25_and_27_ticks_after_the_cannons_first_frame_under_either_arm() {
    let old = Fall::AsItStarts;
    assert_eq!((lands("slow", old), lands("fast", old), lands("JULIO", old)), (30, 26, 28), "f + 29, 25 and 27");
    for (t, damage) in OLDER {
        let db = table(t);
        let cannon = db.form_card(db.index("Cannon").expect("the Cannon"), FORM_EVOLUTION).unwrap_or_else(|| panic!("{t:?}: the Evo Cannon"));
        let b = db.get(cannon).evo.as_ref().and_then(|e| e.barrage.as_ref()).expect("its barrage");
        assert!(b.bombs.iter().all(|k| k.drop.is_none()), "{t:?}: no bomb drops through a flight area: {:?}", b.bombs);
        let none = barrage(t, Some(BarrageDropLag::None));
        let one = barrage(t, Some(BarrageDropLag::OneUpdate));
        assert_eq!(none.gone, want_bombs(old), "{t:?}: the bombs (x, y, the tick after the play they land)");
        assert_eq!(none.lost, want_lost(old, damage), "{t:?}: the far row's Golems");
        assert_eq!(none.hashes.len(), 60, "{t:?}: a hash after every tick");
        assert_eq!(one, none, "{t:?}: one_update plays the battle exactly as none, tick by tick");
    }
}

/// (4) A drop whose flight does not end with its area, or half a drop, refuses the Evo Cannon.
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

/// (5) A battle that names only a 17.456 table (and the pulse arm its per-hit buffs need), with none of the client's
/// arms, runs the shipped spells.BARRAGE_DROP_LAG = one_update: its nine bombs land on f + 45, 41 and 43, each Golem
/// losing 261 once, on its bomb's tick, as under the client's arms. Plants: barrage_drop_delay_unread, barrage_drop_lag_ignored.
#[test]
fn naming_only_a_17456_table_the_shipped_ledger_lands_the_bombs_45_41_and_43_ticks_after_the_cannons_first_frame() {
    let one = Fall::Through(BarrageDropLag::OneUpdate);
    for t in TABLES_17456 {
        let b = scene(t, Setup::TableOnly, None);
        assert_eq!(b.gone, want_bombs(one), "{t:?}: the bombs (x, y, the tick after the play they land)");
        assert_eq!(b.lost, want_lost(one, 261), "{t:?}: the far row's Golems, a slow, a fast and a JULIO bomb's");
        assert_eq!(table_only(t).barrage_drop_lag, BarrageDropLag::OneUpdate, "{t:?}: the table alone runs one_update");
    }
    assert_eq!(Calib::shipped().barrage_drop_lag, BarrageDropLag::OneUpdate, "the ledger ships one_update");
}
