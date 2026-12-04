//! THE MONK'S DEFLECT BUFF REFUSES A PUSH (tools/extract_cards.py `norm_buff_row`, IgnorePushBack; status.rs
//! `BuffDef::ignore_pushback`; spell.rs `ignores_pushback`, `pushable`; state.rs `ram_pass`).
//!
//! THE CLIENT'S ROWS (16.635 and 17.456 alike; no capture of a push on a deflecting Monk exists): the Deflect's
//! ActionSpawn hangs ShieldBoostMonk on him for 4000 ms, and the buff sets IgnorePushBack beside DamageReduction 65. The
//! client asks a carried buff's IgnorePushBack where it asks the row's IgnorePushback, and PushbackAll lifts both.
//!
//! THE SCENE, on each table, both sides at level 11: Blue's Monk put down at (3500, 9000) and held there through his
//! deploy, then pressed, and from the tick his deflect buff is on, a red spell aimed 500 above him. WHAT IS PINNED:
//!   1. the table: his deflect's buff is ShieldBoostMonk with DamageReduction 65 and ignore_pushback;
//!   2. a red Fireball (Pushback 1000, no PushbackAll) lands on him for 35 % of what it deals an unpressed Monk (the
//!      reduction, so the hit is his) and arms no ladder: he stands on his point to the end of the window. The same
//!      Fireball on an unpressed Monk arms one (the vacuity check);
//!   3. a red Log (PushbackAll) still arms the ladder on the deflecting Monk and moves him.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="buff_ignore_pushback_unread"' CARGO_TARGET_DIR=target/plant cargo test
//! --profile gate --test deflect_pushback`):
//!   * `buff_ignore_pushback_unread` -- no buff is asked: `a_deflecting_monk_takes_a_fireball_without_its_push` goes red
//!     (the Fireball arms his ladder and moves him).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const LEVEL: i32 = 11;
const BLUE: [&str; 8] = ["Monk", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap", "Arrows"];
const RED: [&str; 8] = ["Fireball", "Log", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap"];
const AT: (i32, i32) = (3500, 9000);
const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn table(t: CardTable) -> CardDb {
    CardDb::load_table(t).unwrap_or_else(|e| panic!("{t:?}: the table does not load: {e}"))
}

/// A battle on `t` under its own client's arms, both sides at level 11, Blue's Monk put at AT and held there for 30
/// ticks (past his deploy).
fn battle(t: CardTable) -> (BattleState, EntityId) {
    let db = table(t);
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.decks = [BLUE.iter().map(|s| s.to_string()).collect(), RED.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    let mut s = BattleState::try_new(5, cfg).unwrap_or_else(|e| panic!("{t:?}: the decks do not load: {e}"));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let monk = s.scenario_spawn_now(Team::Blue, "Monk", n(AT), None).expect("the Monk");
    for _ in 0..30 {
        assert!(s.debug_set_pos(monk, n(AT)));
        s.tick();
    }
    assert!(!s.entity(monk).expect("the Monk").deploying, "{t:?}: the scene drifted: the Monk still deploys");
    (s, monk)
}

/// Does `monk` carry a buff whose IgnorePushBack is set?
fn shielded(s: &BattleState, monk: EntityId) -> bool {
    let e = s.entity(monk).expect("the Monk");
    e.buffs.iter().filter(|b| !b.is_empty()).any(|b| s.cards().buffs[(b.id - 1) as usize].ignore_pushback)
}

/// Press his button and run until his deflect buff is on.
fn deflect(t: CardTable, s: &mut BattleState, monk: EntityId) {
    s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{t:?}: the press: {e:?}"));
    let mut k = 0;
    while !shielded(s, monk) {
        s.tick();
        k += 1;
        assert!(k < 60, "{t:?}: the scene drifted: the deflect buff never came");
    }
}

/// What red `spell`, aimed 500 above `monk`, does to him over 60 ticks: (his first loss, whether his ladder was ever
/// armed, his point before the cast, his point at the end). `hold`: he is put back on his point every tick until the
/// hit lands (an unpressed Monk walks). While pressed, the window ends before his deflect buff does.
fn cast_at(t: CardTable, s: &mut BattleState, monk: EntityId, spell: &str, hold: bool) -> (i32, bool, Vec2, Vec2) {
    let at = s.entity(monk).expect("the Monk").pos;
    let hp = s.entity(monk).expect("the Monk").hp;
    s.spawn_unit(Team::Red, spell, Vec2::new(at.x, at.y + 500 * K), Some(LEVEL)).unwrap_or_else(|e| panic!("{t:?}: {spell}: {e:?}"));
    let (mut loss, mut armed) = (0, false);
    for _ in 0..60 {
        if hold && loss == 0 {
            assert!(s.debug_set_pos(monk, at));
        }
        s.tick();
        let e = s.entity(monk).expect("the Monk");
        if loss == 0 && e.hp < hp {
            loss = hp - e.hp;
        }
        armed |= e.push_active;
    }
    assert!(loss > 0, "{t:?}: the scene drifted: {spell} never hit the Monk");
    (loss, armed, at, s.entity(monk).expect("the Monk").pos)
}

#[test]
fn the_deflects_buff_carries_ignore_pushback() {
    for t in TABLES {
        let db = table(t);
        let i = db.buff_names.iter().position(|n| n.split('|').any(|n| n == "ShieldBoostMonk")).unwrap_or_else(|| panic!("{t:?}: ShieldBoostMonk"));
        let b = db.buffs[i];
        assert!(b.ignore_pushback && b.damage_reduction == 65, "{t:?}: {b:?}");
    }
}

/// Plant: buff_ignore_pushback_unread.
#[test]
fn a_deflecting_monk_takes_a_fireball_without_its_push() {
    for t in TABLES {
        let (mut s, monk) = battle(t);
        let (bare, armed, _, _) = cast_at(t, &mut s, monk, "Fireball", true);
        assert!(armed, "{t:?}: an unpressed Monk under a Fireball is pushed (the vacuity check)");
        let (mut s, monk) = battle(t);
        deflect(t, &mut s, monk);
        let (loss, armed, before, after) = cast_at(t, &mut s, monk, "Fireball", false);
        assert!(shielded(&s, monk), "{t:?}: the scene drifted: the window outlasted the deflect buff");
        assert_eq!(loss, bare * 35 / 100, "{t:?}: the Fireball's {bare} lands on the deflecting Monk at 35 %");
        assert!(!armed, "{t:?}: a Fireball (no PushbackAll) arms no ladder on a deflecting Monk");
        assert_eq!(after, before, "{t:?}: the deflecting Monk stands on his point");
    }
}

#[test]
fn the_log_still_rolls_a_deflecting_monk_back() {
    for t in TABLES {
        let (mut s, monk) = battle(t);
        deflect(t, &mut s, monk);
        let (_, armed, before, after) = cast_at(t, &mut s, monk, "Log", false);
        assert!(armed && after != before, "{t:?}: the Log (PushbackAll) lifts the buff's IgnorePushBack ({before:?} -> {after:?})");
    }
}
