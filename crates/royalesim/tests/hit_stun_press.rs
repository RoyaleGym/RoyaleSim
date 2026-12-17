//! status.HIT_STUN_PRESS_START: a hero's press on the tick after a hit's stun landed on him (state.rs `fire_scheduled`,
//! `hero_free`, `WarpBoard::hit_held`).
//!
//! THE EVIDENCE, client 17.456 (content 17.456.261210): a Hero Mini PEKKA pressed on the very tick a Zappies' shot stunned him
//! cast on the next tick and took his level 3 ticks later, in a scene and in a recorded battle; pressed a tick later he
//! waited for the stun's end, and so he did when pressed on a Zap's own tick.
//!
//! THE SCENE: the blue hero held in the reach of one red Zappy (or under a red Zap), both deployed; he is pressed on the tick
//! his stun lands, or `late` ticks after it. A level set lands on the press + 4 when the press starts at once.
//!
//! WHAT IS PINNED, and the plant that turns it red (hit_stun_press_waits):
//!   1. client172612006_before_the_hold: pressed on the shot's tick he takes his level on the press + 4; waits_for_the_hold
//!      (the vacuity check): not before the stun is over;
//!   2. pressed a tick later, or on a Zap's own tick, or on the tick a shot hits him while a Zap holds him, he waits under
//!      both arms;
//!   3. the note of the hit is saved, loaded and hashed, and gone two ticks later;
//!   4. both arms by their ledger names.
//!
//! status.HELD_PRESS_START = client16635_a_tick_later (recorded battles of clients 16.635 and 17.456): a press that waited through a
//! hit's stun starts on the hero's second free tick, one that waited through a Zap's on his first. Plant: held_press_on_release ->
//! `a_press_that_waited_through_a_hits_stun_starts_a_tick_later` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, HeldPressStart, HitStunPressStart};
use royalesim::{EntityId, Team};

const NEW: HitStunPressStart = HitStunPressStart::Client172612006BeforeTheHold;
const OLD: HitStunPressStart = HitStunPressStart::WaitsForTheHold;
const HERO_AT: (i32, i32) = (9000, 11000);
const ZAPPY_AT: (i32, i32) = (9000, 14500);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

struct Scene {
    s: BattleState,
    hero: EntityId,
    zappy: Option<EntityId>,
}

impl Scene {
    /// The hero deployed and held on his point; the Zappy on its own when `shots`.
    fn new(arm: HitStunPressStart, shots: bool) -> Scene {
        Scene::under(arm, HeldPressStart::Client16635ATickLater, shots)
    }

    /// `new` with status.HELD_PRESS_START = `held`.
    fn under(arm: HitStunPressStart, held: HeldPressStart, shots: bool) -> Scene {
        let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
        cfg.set_calib(calib_17456());
        cfg.calib.hit_stun_press_start = arm;
        cfg.calib.held_press_start = held;
        let deck: Vec<String> = ["MiniPekka", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|n| n.to_string()).collect();
        cfg.decks = [deck.clone(), deck];
        cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
        let lockout = s.config().calib.deploy_lockout_ticks as u32;
        s.scenario_set_tick(lockout);
        s.spawn_unit(Team::Blue, "MiniPekka_hero", n(HERO_AT), None).expect("the hero");
        s.tick();
        let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
        let mut x = Scene { s, hero, zappy: None };
        for _ in 0..40 {
            x.step();
        }
        assert!(!x.s.entity(hero).expect("the hero").deploying, "the scene drifted: the hero still deploys");
        if shots {
            x.zappy = Some(x.s.scenario_spawn_now(Team::Red, "MiniSparkys", n(ZAPPY_AT), None).expect("a red Zappy"));
        }
        x
    }

    /// One tick, the hero and the Zappy held where they stand, the Zappy's hitpoints full. Returns his stun's ms after it.
    fn step(&mut self) -> i32 {
        assert!(self.s.debug_set_pos(self.hero, n(HERO_AT)));
        if let Some(z) = self.zappy {
            let top = self.s.entity(z).expect("the Zappy").max_hp;
            assert!(self.s.debug_set_pos(z, n(ZAPPY_AT)) && self.s.debug_set_hp(z, top));
        }
        self.s.scenario_set_elixir_milli(Team::Blue, 10_000);
        self.s.tick();
        self.s.entity(self.hero).expect("the hero").stun_ms
    }

    /// Ticks until a stun lands on him while none holds him.
    fn until_stunned(&mut self) -> u32 {
        let mut was = self.s.entity(self.hero).expect("the hero").stun_ms;
        for k in 1..200 {
            let now = self.step();
            if was <= 0 && now > 0 {
                return k;
            }
            was = now;
        }
        panic!("the scene drifted: no stun in 200 ticks");
    }

    /// His button pressed now: the ticks to his next level.
    fn press(&mut self) -> u32 {
        let level = self.s.entity(self.hero).expect("the hero").level;
        self.s.press_ability_button(Team::Blue, 0).expect("the press");
        for k in 1..60 {
            self.step();
            if self.s.entity(self.hero).expect("the hero").level > level {
                return k;
            }
        }
        panic!("the scene drifted: no level in 60 ticks");
    }
}

/// The press `late` ticks after a Zappy's shot stuns him: the ticks to his level.
fn after_a_shot(arm: HitStunPressStart, late: u32) -> u32 {
    let mut x = Scene::new(arm, true);
    x.until_stunned();
    for _ in 0..late {
        x.step();
    }
    x.press()
}

/// Plant: hit_stun_press_waits.
#[test]
fn a_press_on_the_shots_own_tick_starts_before_the_hold() {
    let old = after_a_shot(OLD, 0);
    assert!(old >= 10, "waits_for_the_hold: the level {old} ticks after the press, not after the stun");
    assert_eq!(after_a_shot(NEW, 0), 4, "client172612006_before_the_hold: the level on the press + 4");
}

#[test]
fn a_press_a_tick_later_waits_for_the_stuns_end() {
    let (old, new) = (after_a_shot(OLD, 1), after_a_shot(NEW, 1));
    assert!(new >= 9, "a tick after the shot: the level {new} ticks after the press");
    assert_eq!(new, old, "the arms part only on the tick after the shot");
}

#[test]
fn a_press_on_a_zaps_own_tick_waits_for_the_stuns_end() {
    let zapped = |arm| {
        let mut x = Scene::new(arm, false);
        x.s.spawn_unit(Team::Red, "Zap", n(HERO_AT), None).expect("a red Zap");
        x.until_stunned();
        x.press()
    };
    let (old, new) = (zapped(OLD), zapped(NEW));
    assert!(new >= 9, "a Zap's own tick: the level {new} ticks after the press");
    assert_eq!(new, old, "an area's stun holds him at once under both arms");
}

#[test]
fn a_shot_on_a_hero_already_held_does_not_free_him() {
    // The shot's tick and the Zap's delay, each read off a run of its own.
    let shot = Scene::new(NEW, true).until_stunned();
    let zap = {
        let mut x = Scene::new(NEW, false);
        x.s.spawn_unit(Team::Red, "Zap", n(HERO_AT), None).expect("a red Zap");
        x.until_stunned()
    };
    assert!(shot > zap + 4, "the scene drifted: the shot lands {shot} ticks on, a Zap {zap}");
    let mut x = Scene::new(NEW, true);
    for _ in 0..shot - zap - 3 {
        assert_eq!(x.step(), 0, "the scene drifted: he is held before the Zap");
    }
    x.s.spawn_unit(Team::Red, "Zap", n(HERO_AT), None).expect("a red Zap");
    for _ in 0..zap + 2 {
        x.step();
    }
    let before = x.s.entity(x.hero).expect("the hero").stun_ms;
    assert!(before > 0, "vacuous: the Zap does not hold him on the tick before the shot");
    let after = x.step();
    assert!(after > before, "vacuous: the shot did not land on its tick: {before} ms, then {after}");
    let k = x.press();
    assert!(k >= 9, "held before the shot: the level {k} ticks after the press");
}

#[test]
fn the_note_of_the_hit_is_saved_loaded_hashed_and_short_lived() {
    let mut x = Scene::new(NEW, true);
    x.until_stunned();
    let held = |s: &BattleState| {
        let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
        v["warps"]["hit_held"].as_array().map_or(0, |a| a.len())
    };
    assert_eq!(held(&x.s), 1, "the shot's tick notes the hero");
    assert!(edit_is_hashed(&x.s, |v| {
        v["warps"]["hit_held"] = serde_json::json!([]);
    }));
    let mut twin = Scene { s: BattleState::load(&x.s.save()).expect("the save loads"), hero: x.hero, zappy: x.zappy };
    assert_eq!((x.press(), twin.press()), (4, 4), "the loaded battle's press starts before the hold too");
    assert_eq!(x.s.state_hash(), twin.s.state_hash());
    let mut y = Scene::new(NEW, true);
    y.until_stunned();
    y.step();
    y.step();
    assert_eq!(held(&y.s), 0, "gone two ticks after the shot");
}

#[test]
fn the_arms_are_read_by_their_ledger_names() {
    assert_eq!(HitStunPressStart::from_calibration_name("client172612006_before_the_hold"), Some(NEW));
    assert_eq!(HitStunPressStart::from_calibration_name("waits_for_the_hold"), Some(OLD));
    assert_eq!(royalesim::state::Calib::shipped().hit_stun_press_start, NEW);
}

/// Ticks from a press made two ticks after the stun lands to his level, under status.HELD_PRESS_START = `arm`, the stun a Zappy's
/// shot's or (`zap`) a Zap's.
fn waited(arm: HeldPressStart, zap: bool) -> u32 {
    let mut x = Scene::under(NEW, arm, !zap);
    if zap {
        x.s.spawn_unit(Team::Red, "Zap", n(HERO_AT), None).expect("a red Zap");
    }
    x.until_stunned();
    x.step();
    x.step();
    x.press()
}

/// Plant: held_press_on_release.
#[test]
fn a_press_that_waited_through_a_hits_stun_starts_a_tick_later() {
    let (new, old) = (HeldPressStart::Client16635ATickLater, HeldPressStart::FirstFreeTick);
    assert_eq!(waited(new, false), waited(old, false) + 1, "a hit's stun");
    assert_eq!(waited(new, true), waited(old, true), "an area's stun");
    assert_eq!(royalesim::state::Calib::shipped().held_press_start, new);
}
