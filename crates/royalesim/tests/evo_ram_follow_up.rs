//! THE EVO BATTLE RAM'S FOLLOW-UP BUMP ON THE 17.456.261210 TABLES (card.rs `RamDef::follow_up_special`; state.rs
//! `phase_attack`, combat.rs `fire`; calibration charge.RAM_FOLLOW_UP_MOMENT = client17456_first_landed_hit, read off the
//! rows, not measured).
//!
//! THE ROWS (characters/battleram_ev1.toml of the client's 2026-12-10 content): AttackSequence [0, 1] under
//! AttackSequenceMode None over two AttackSequenceList entries. Entry 0 runs BattleRam_EV1_UseFollowUp (an
//! ActionSetAttackSequenceIndex, AttackIndex 1) on its normal and on its special (charged) hit alike
//! (AdditionalOnNormalAttackAction, AdditionalOnSpecialAttackAction); entry 1 sets DamageSpecialOverride 112 and nothing
//! else. The base row (CHARACTER.BattleRam) gives Damage 112 and DamageSpecial 224; the form keeps its charge after
//! each hit (KeepChargingAfterAttack). So the ram's first hit, either kind, moves it to entry 1 for good, and every
//! charged hit after it deals 112 in place of 224. Level 11 is 256 % (the floor of base x 256 / 100): 224 is 573 and
//! 112 is 286. The 16.635 table's row has no sequence.
//!
//! WHAT IS PINNED, both sides at level 11, the ram (BattleRam_EV1) put down on Blue's side with spawn_unit:
//!   1. at (3500, 12500) it charges up the left lane into the red princess tower and bumps it three times before the
//!      towers kill it, each a charged hit. On both 17.456 tables the first bump takes 573 off the tower and the two later
//!      ones 286; the ram's saved attack entry is 0 until the first bump's frame and 1 from it. A battle saved on the
//!      first bump's frame and loaded plays every later bump as the unsaved one, and the entry is hashed;
//!   2. on the 16.635 table each of the three bumps takes 573 and the entry stays 0;
//!   3. put down 2000 in front of that tower, at 1 hitpoint, the ram's first hit is not charged and fells the tower; the
//!      ram then charges at the red king and bumps it three times. On both 17.456 tables each of those takes 286 off the
//!      king (the normal hit moved the entry), on the 16.635 table 573;
//!   4. the loader refuses a follow-up of 0 or none, and the 16.635 ram carries none.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_ram_follow_up`):
//!   * `ram_follow_up_unread` -- the ram's hits never move its entry: every charged hit deals 573. (1) and (3) go red,
//!     (2) stays green.
//!   * `ram_follow_up_special_only` -- only a charged hit moves the entry: (3)'s king takes 573. (3) goes red, (1) and
//!     (2) stay green.
//!   * `ram_follow_up_damage_unread` -- entry 1's charged hit deals the row's DamageSpecial: (1) and (3) go red, (2)
//!     stays green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource, FORM_EVOLUTION};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const TABLES_17456: [CardTable; 2] = [CardTable::Client172612006, CardTable::Client172612006Dec07];
/// DamageSpecial (224) and DamageSpecialOverride (112) at level 11: the floor of base x 256 / 100.
const SPECIAL_11: i32 = 573;
const FOLLOW_UP_11: i32 = 286;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn table(t: CardTable) -> CardDb {
    CardDb::load_table(t).unwrap_or_else(|e| panic!("{t:?} does not load: {e}"))
}

/// A battle on `t` under its own client's arms, both sides at level 11, past the opening lockout.
fn battle(t: CardTable) -> BattleState {
    let db = table(t);
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The ram's attack entry as the battle saves it (entities `attack_seq`).
fn entry(s: &BattleState, ram: EntityId) -> u8 {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    v["ents"]["attack_seq"][ram.index as usize].as_u64().expect("the entry column") as u8
}

/// One of the ram's bumps: the red tower it struck (engine order, 0 the king), the tick after the spawn tick it landed on,
/// the hitpoints the tower lost, whether the ram read charged on the frame before, and its saved entry on the frame
/// before and on the bump's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bump {
    slot: usize,
    at: u32,
    lost: i32,
    charged: bool,
    entry: (u8, u8),
}

/// The ram put down at `at` and run while it lives (at most 600 ticks): every frame on which a red crown tower loses
/// hitpoints. With `reload`, the battle is saved on the first bump's frame and played on from its load.
fn bumps(mut s: BattleState, at: Vec2, reload: bool) -> Vec<Bump> {
    let start = s.tick_count();
    s.spawn_unit(Team::Blue, "BattleRam_EV1", at, None).expect("the form");
    s.tick();
    let ram = find_live(&s, Team::Blue, "BattleRam_EV1")[0].id;
    let mut out = Vec::new();
    let mut hp = s.tower_hp(Team::Red);
    let mut was = (s.entity(ram).expect("the ram").charged, entry(&s, ram));
    while s.tick_count() < start + 600 {
        s.tick();
        let now = s.tower_hp(Team::Red);
        let alive = s.entity(ram).is_some();
        let seq = if alive { entry(&s, ram) } else { was.1 };
        for (slot, (a, b)) in hp.iter().zip(now).enumerate() {
            if b < *a {
                out.push(Bump { slot, at: s.tick_count() - start, lost: a - b, charged: was.0, entry: (was.1, seq) });
            }
        }
        if reload && out.len() == 1 && now != hp {
            s = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("the save on the first bump does not load: {e}"));
        }
        hp = now;
        let Some(e) = s.entity(ram) else { break };
        was = (e.charged, seq);
    }
    assert!(s.entity(ram).is_none(), "the ram outlived the scene: {out:?}");
    out
}

/// (1) Plants: ram_follow_up_unread, ram_follow_up_damage_unread (red); ram_follow_up_special_only (green).
#[test]
fn on_the_17456_tables_the_rams_first_bump_deals_573_and_every_later_one_286() {
    for t in TABLES_17456 {
        let got = bumps(battle(t), n(3500, 12500), false);
        let seen: Vec<(usize, i32, bool, (u8, u8))> = got.iter().map(|b| (b.slot, b.lost, b.charged, b.entry)).collect();
        let want = [(1, SPECIAL_11, true, (0, 1)), (1, FOLLOW_UP_11, true, (1, 1)), (1, FOLLOW_UP_11, true, (1, 1))];
        assert_eq!(seen, want, "{t:?}: each bump (the tower, hp lost, charged, the entry before and on its frame): {got:?}");
        // A save on the first bump's frame plays every later bump as the unsaved battle, and the entry is hashed.
        assert_eq!(bumps(battle(t), n(3500, 12500), true), got, "{t:?}: the battle loaded on the first bump");
        let mut s = battle(t);
        let start = s.tick_count();
        s.spawn_unit(Team::Blue, "BattleRam_EV1", n(3500, 12500), None).expect("the form");
        s.tick();
        let ram = find_live(&s, Team::Blue, "BattleRam_EV1")[0].id;
        while s.tick_count() < start + got[0].at {
            s.tick();
        }
        assert_eq!(entry(&s, ram), 1, "{t:?}: the entry on the first bump's frame");
        assert!(edit_is_hashed(&s, |v| v["ents"]["attack_seq"][ram.index as usize] = 0.into()), "{t:?}: the ram's entry is not hashed");
    }
}

/// (2) The 16.635 table's ram bumps for its DamageSpecial every time.
#[test]
fn on_the_16635_table_every_bump_deals_573() {
    let got = bumps(battle(CardTable::Client160635007Nov03), n(3500, 12500), false);
    let seen: Vec<(usize, i32, bool, (u8, u8))> = got.iter().map(|b| (b.slot, b.lost, b.charged, b.entry)).collect();
    assert_eq!(seen, [(1, SPECIAL_11, true, (0, 0)); 3], "16.635: each bump (the tower, hp lost, charged, the entry): {got:?}");
}

/// The scene of (3) on `t`: the red left princess tower at 1 hitpoint and the ram put down 2000 in front of it. Its bumps.
fn normal_first(t: CardTable) -> Vec<Bump> {
    let mut s = battle(t);
    s.scenario_set_tower_hp(Team::Red, 1, 1).expect("the tower at 1");
    let tower = s.tower_ids(Team::Red)[1].expect("the red left princess tower");
    let p = s.entity(tower).expect("it stands").pos;
    bumps(s, Vec2::new(p.x, p.y - 2000 * K), false)
}

/// (3) Plants: ram_follow_up_unread, ram_follow_up_special_only, ram_follow_up_damage_unread (red).
#[test]
fn a_first_hit_that_is_not_charged_moves_the_entry_too() {
    for t in TABLES_17456.into_iter().chain([CardTable::Client160635007Nov03]) {
        let follow = t != CardTable::Client160635007Nov03;
        let got = normal_first(t);
        let seen: Vec<(usize, i32, bool, (u8, u8))> = got.iter().map(|b| (b.slot, b.lost, b.charged, b.entry)).collect();
        let (e, king) = if follow { (1, FOLLOW_UP_11) } else { (0, SPECIAL_11) };
        // The first hit, not charged, fells the princess at 1; then three charged bumps on the king.
        let want = [(1, 1, false, (0, e)), (0, king, true, (e, e)), (0, king, true, (e, e)), (0, king, true, (e, e))];
        assert_eq!(seen, want, "{t:?}: each hit (the tower, hp lost, charged, the entry before and on its frame): {got:?}");
    }
}

/// (4) The loaded follow-up, and the loader's refusal of a follow-up of 0 or none.
#[test]
fn the_17456_ram_carries_its_follow_up_and_a_follow_up_of_0_or_none_is_refused() {
    let follow = |db: &CardDb| {
        let form = db.form_card(db.index("BattleRam").expect("the Battle Ram"), FORM_EVOLUTION).unwrap_or_else(|| panic!("the Evo Battle Ram loads: {:?}", db.rejected_evolutions));
        db.get(form).evo.as_ref().and_then(|v| v.ram).expect("its ram").follow_up_special
    };
    for t in TABLES_17456 {
        assert_eq!(follow(&table(t)), Some(112), "{t:?}: DamageSpecialOverride");
    }
    assert_eq!(follow(&table(CardTable::Client160635007Nov03)), None, "16.635: no follow-up");
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/derived/cards-172612006.json")).expect("the 17.456 table");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("it parses");
    for value in [serde_json::Value::from(0), serde_json::Value::Null] {
        let mut d = doc.clone();
        let evo = d["evolutions"].as_array_mut().expect("evolutions").iter_mut().find(|e| e["name"] == "BattleRam_EV1").expect("BattleRam_EV1");
        evo["evo_ram"]["follow_up"]["damage_special"] = value.clone();
        let db = CardDb::from_json_str(&d.to_string(), CardSource::DerivedJson).expect("the edited table loads");
        let why = db.rejected_evolutions.iter().find(|(name, _)| name == "BattleRam_EV1").map(|(_, w)| w.clone());
        assert!(why.as_deref().is_some_and(|w| w.contains("DamageSpecialOverride above 0")), "damage_special = {value}: {why:?}");
    }
    let db = CardDb::from_json_str(&text, CardSource::DerivedJson).expect("the table loads");
    assert!(db.rejected_evolutions.iter().all(|(name, _)| name != "BattleRam_EV1"), "the table as written: {:?}", db.rejected_evolutions);
}
