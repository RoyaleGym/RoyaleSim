//! A PULSING AREA'S FIRST APPLICATION COMES FROM ITS ROW'S OWN HitSpeedOffset, and a row that names none applies on its
//! landing tick (spells.PULSING_AREA_EFFECT = hit_speed_offset_full_wait; card.rs
//! `SpellShape::PulsingAreaEffect::hit_speed_offset_ms`, spell.rs `objects_for`). The Evo Giant's rage areas, whose rows
//! name none, apply on their first update (card.rs `RageAreasDef`, spell.rs `attached_area`; tests/evo_giant.rs's scene).
//!
//! THE CLIENT ROWS (tools/extract_cards.py `norm_aeo`; the 16.635 and the 17.456 table carry them, the 15.535.29 and 2018
//! tables no HitSpeedOffset column at all):
//!   - WarmAOE (the Warm Spell's area): HitSpeed 500, HitSpeedOffset 500, LifeDuration 1000, Buff WarmUp, BuffTime
//!     1000, OnlyOwnTroops. A pulsing area's first application waits its offset in full (the Poison's 250 on L + 5,
//!     measured on the 16.402 corpus and pinned by tests/status.rs), so the Warm Spell's falls on its landing + 10 and
//!     its next on + 20 -- where the engine, which looked its pulse wait up by CARD NAME in the ledger and found no
//!     entry for the Warm Spell, applied on the landing tick.
//!   - GiantEvoRage1..4 (the Evo Giant's rage areas): HitSpeed 300, NO HitSpeedOffset (they inherit AEO.Rage, which sets
//!     none on any table), LifeDuration 1500, Buff Rage. An area whose row names no offset applies on its first update,
//!     as the Rage spell's own area does on its landing tick (measured on client 16.402: a raged unit's first raged step
//!     is the step into C + 11, the Rage's area first acting on C + 10).
//!
//! WHAT IS PINNED:
//!   1. the offset travels from the row onto the shape on both tables, and every other loadable pulsing area reads what
//!      it read before (the Poison 250, the Tornado 50, the Earthquake 0, the Rage 0, the Warm Spell 500);
//!   2. the Warm Spell's WarmUp first lands on its area's landing + 10 and is not carried before it, on the 16.635 table
//!      and on the 17.456 one, each under its own client's arms;
//!   3. a table whose rows carry no HitSpeedOffset column (the 15.535.29 one) reads 0 from the row and takes the
//!      ledger's per-card value instead, so its Poison still waits its 250 and its Warm Spell, listed nowhere, applies
//!      on its landing tick as it always did.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! pulse_first_hit`):
//!   * `pulsing_offset_row_unread` (spell.rs) -- the row's own column is not read, so only a card the ledger lists
//!     waits its offset: (2) goes red and (3) stays green;
//!   * `evo_rage_area_one_hit_speed_late` (card.rs) -- each rage area first applies one HitSpeed after it is made:
//!     tests/evo_giant.rs `the_first_area_on_c_plus_2_then_every_30` goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, SpellShape};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The pulsing area a spell card's shape is: (its HitSpeed, its LifeDuration, its row's HitSpeedOffset). A card whose
/// spell is a bottle (`SpellShape::Fuse`: the Rage) is read through to the area it releases.
fn pulsing(db: &CardDb, card: &str) -> (i32, i32, i32) {
    let def = db.get(db.index(card).unwrap_or_else(|| panic!("{card} is not simulable on this table")));
    let mut shape = &def.spell.as_ref().unwrap_or_else(|| panic!("{card} is not a spell")).shape;
    while let SpellShape::Fuse { then, .. } = shape {
        shape = then;
    }
    let SpellShape::PulsingAreaEffect { hit_speed_ms, life_ms, hit_speed_offset_ms, .. } = shape else {
        panic!("{card} is not one pulsing area: {shape:?}")
    };
    (*hit_speed_ms, *life_ms, *hit_speed_offset_ms)
}

#[test]
fn the_offset_travels_from_the_row_onto_the_shape() {
    // (1) The client's rows on both tables, and the areas whose timing the engine already pins (the Poison and the
    // Tornado by tests/status.rs, the Earthquake by tests/earthquake_17456.rs) reading what they read before.
    for t in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let db = CardDb::load_table(t).expect("the table");
        assert_eq!(pulsing(&db, "WarmSpell"), (500, 1000, 500), "{t:?}: WarmAOE's HitSpeed, LifeDuration, HitSpeedOffset");
        assert_eq!(pulsing(&db, "Poison"), (250, 8000, 250), "{t:?}: the Poison's own HitSpeedOffset 250");
        assert_eq!(pulsing(&db, "Tornado"), (50, 1050, 50), "{t:?}: the Tornado's 50");
        assert_eq!(pulsing(&db, "Earthquake"), (100, 3000, 0), "{t:?}: the Earthquake names no offset");
        assert_eq!(pulsing(&db, "Rage"), (300, 4500, 0), "{t:?}: the Rage's area names none either");
    }
    // (3) A table before 16.402 carries no HitSpeedOffset column: the shape reads 0 and the ledger stands in.
    let old = CardDb::load_repo().expect("the 15.535.29 table");
    assert_eq!(pulsing(&old, "WarmSpell"), (500, 1000, 0), "the 15.535.29 WarmAOE row sets no offset");
    assert_eq!(pulsing(&old, "Poison"), (250, 8000, 0), "the 15.535.29 Poison row sets none either");
}

/// A battle on `t` under its own client's arms (tests/common `calib_for_table`), both sides at level 11, blue's deck
/// entries as `forms` (0 the card, 1 its evolution).
fn battle(t: CardTable, blue: &[&str], red: &[&str], forms: [Vec<u8>; 2]) -> BattleState {
    let db = CardDb::load_table(t).expect("the table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.decks = [blue.iter().map(|s| s.to_string()).collect(), red.iter().map(|s| s.to_string()).collect()];
    cfg.forms = forms;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The CardDb index of the buff `card`'s own pulsing area hangs.
fn area_buff(s: &BattleState, card: &str) -> u16 {
    let def = card_stat(s, card);
    let SpellShape::PulsingAreaEffect { hit, .. } = &def.spell.as_ref().unwrap_or_else(|| panic!("{card} is not a spell")).shape else {
        panic!("{card} is not one pulsing area")
    };
    hit.buff.unwrap_or_else(|| panic!("{card}'s area hangs no buff")).buff
}

/// Cast `card` for `team` at `at` on tick L, the first tick its pulsing area stands on the board, with unit `id` held on
/// `at`: per tick after L, the buff's milliseconds left (None where `id` does not carry it), and the tick the area landed
/// on.
fn buff_track(s: &mut BattleState, team: Team, card: &str, at: Vec2, id: royalesim::EntityId, b: u16, ticks: u32) -> (Vec<Option<i32>>, u32) {
    s.spawn_unit(team, card, at, None).unwrap_or_else(|e| panic!("the {card} is cast: {e:?}"));
    let mut landed = None;
    let mut out = Vec::new();
    for _ in 0..ticks {
        assert!(s.debug_set_pos(id, at), "the scene drifted: the victim moved off the point");
        s.tick();
        if landed.is_none() && s.spells().iter().any(|sp| matches!(sp.motion, SpellMotion::Pulsing(_))) {
            landed = Some(s.tick_count());
        }
        if landed.is_some() {
            out.push(s.entity(id).and_then(|e| e.buffs.iter().find(|x| x.id == b + 1 && x.ms > 0).map(|x| x.ms)));
        }
    }
    let landed = landed.expect("the scene drifted: the area never landed");
    assert_eq!(s.tick_count() - landed + 1, ticks, "the scene drifted: the area landed late");
    (out, landed)
}

/// The ticks after L on which the buff is APPLIED or REFRESHED: the first one carried, and every later one whose
/// milliseconds left did not simply fall by a tick.
fn applications(track: &[Option<i32>]) -> Vec<u32> {
    let mut out = Vec::new();
    let mut prev: Option<i32> = None;
    for (k, ms) in track.iter().enumerate() {
        if let Some(now) = ms {
            // A refresh puts the milliseconds back up; an ordinary tick takes a tick off them.
            let refreshed = match prev {
                None => true,
                Some(p) => *now > p - 50,
            };
            if refreshed {
                out.push(k as u32);
            }
        }
        prev = *ms;
    }
    out
}

#[test]
fn the_warm_spells_warmup_lands_ten_ticks_after_its_area() {
    // (2) WarmAOE: HitSpeedOffset 500 on a 500 ms HitSpeed and a 1000 ms life, waited in full: the first application on
    // the area's landing + 10 (500 / 50), the second on + 20, and nothing before + 10 -- where the engine applied on the
    // landing tick, the ledger carrying no offset for the Warm Spell.
    for t in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let mut s = battle(t, &["WarmSpell", "Knight"], &["Knight"], [vec![0, 0], Vec::new()]);
        let at = n(9000, 12500);
        let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("an own Knight on the point");
        let b = area_buff(&s, "WarmSpell");
        let (track, landed) = buff_track(&mut s, Team::Blue, "WarmSpell", at, knight, b, 60);
        assert_eq!(applications(&track), vec![10, 20], "{t:?}: the WarmUp applications after the landing tick {landed}");
        assert!(track[..10].iter().all(Option::is_none), "{t:?}: nothing before the offset is waited: {track:?}");
    }
}

#[test]
fn the_ledger_still_stands_in_where_a_table_has_no_offset_column() {
    // (3) The 15.535.29 rows carry no HitSpeedOffset (tools/extract_cards.py reads the column from 16.402 on), so the
    // shape reads 0 and the ledger's per-card values (Calib::pulsing_area_offsets, client 16.402's column) stand in: the
    // Poison's 250 applies on L + 5. The Warm Spell is listed nowhere and its row carries no offset, so it applies on L.
    let mut s = battle(CardTable::Client15535, &["Poison", "WarmSpell", "Knight"], &["Knight"], [vec![0, 0, 0], Vec::new()]);
    let at = n(9000, 12500);
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("a Knight");
    let b = area_buff(&s, "Poison");
    let (track, _) = buff_track(&mut s, Team::Red, "Poison", at, knight, b, 40);
    assert_eq!(applications(&track).first(), Some(&5), "the 15.535.29 Poison waits the ledger's 250 in full: {:?}", applications(&track));
    let mut s = battle(CardTable::Client15535, &["WarmSpell", "Knight"], &["Knight"], [vec![0, 0], Vec::new()]);
    let at = n(9000, 12500);
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("a Knight");
    let b = area_buff(&s, "WarmSpell");
    let (track, _) = buff_track(&mut s, Team::Blue, "WarmSpell", at, knight, b, 40);
    assert_eq!(applications(&track).first(), Some(&0), "the 15.535.29 Warm Spell names no offset and the ledger lists none: {:?}", applications(&track));
}
