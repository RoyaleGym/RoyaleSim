//! combat.SPIN_GUARD_START: the tick a Hero Valkyrie's guard buff lands (state.rs `spin_pass`, `spin_seek`, `SpinRun::picked`).
//!
//! THE EVIDENCE, client 17.456 (content 17.456.261210), B the spin's first tick: a Bat's hit on B - 1 is cut by the guard's 10 %
//! in a scene pressed with her target in the circle, in one pressed before any came, and in a live battle; a Minion's on
//! B - 2 is whole; the last blow's tick is whole, as before.
//!
//! THE SCENES: the blue hero held on her point and a red Mega Minion (a flier, which her spin does not take) held beside her,
//! hitting her; a red Giant in her circle when she is pressed, or one that walks into it after (nobody held then: the two arms
//! read the points a tick ends on, which the next tick starts from). The press is tried on each
//! tick of the Mega Minion's cycle, so in one of the runs its hit falls on B - 1.
//!
//! WHAT IS PINNED, and the plant that turns it red (spin_guard_with_spin):
//!   1. client172612006_on_pick: the hit on B - 1 is cut, in both scenes; with_spin: it is whole; under both every hit from B
//!      to the last blow's tick (not on it) is cut and every hit before B - 1 is whole;
//!   2. the arms begin the spin on the same tick and strike the same blows;
//!   3. a target that dies on the tick she finds it: she has begun, guarded, and takes the next that comes;
//!   4. the pick is saved, loaded and hashed; both arms by their ledger names.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, SpinGuardStart};
use royalesim::{EntityId, Team};

const NEW: SpinGuardStart = SpinGuardStart::Client172612006OnPick;
const OLD: SpinGuardStart = SpinGuardStart::WithSpin;
const HERO_AT: (i32, i32) = (9000, 8800);
const FLIER_AT: (i32, i32) = (7600, 8800);
/// Inside her 5000 circle, out of her attack's reach; and outside the circle, on his way in.
const GIANT_NEAR: (i32, i32) = (9000, 12800);
const GIANT_FAR: (i32, i32) = (9000, 14400);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

struct Scene {
    s: BattleState,
    hero: EntityId,
    flier: EntityId,
    giant: EntityId,
}

/// The spins under way, as the save writes them.
fn spins(s: &BattleState) -> serde_json::Value {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    v["spins"].clone()
}

impl Scene {
    fn new(arm: SpinGuardStart, giant_at: (i32, i32), wait: u32) -> Scene {
        let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
        cfg.set_calib(calib_17456());
        cfg.calib.spin_guard_start = arm;
        let deck: Vec<String> = ["Valkyrie", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|n| n.to_string()).collect();
        cfg.decks = [deck.clone(), deck];
        cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
        let lockout = s.config().calib.deploy_lockout_ticks as u32;
        s.scenario_set_tick(lockout);
        s.spawn_unit(Team::Blue, "Valkyrie_hero", n(HERO_AT), None).expect("the hero");
        s.tick();
        let hero = find_live(&s, Team::Blue, "Valkyrie_hero")[0].id;
        for _ in 0..40 {
            assert!(s.debug_set_pos(hero, n(HERO_AT)));
            s.tick();
        }
        let flier = s.scenario_spawn_now(Team::Red, "MegaMinion", n(FLIER_AT), None).expect("a red Mega Minion");
        let giant = s.scenario_spawn_now(Team::Red, "Giant", n(GIANT_FAR), None).expect("a red Giant");
        let mut x = Scene { s, hero, flier, giant };
        for _ in 0..40 + wait {
            x.hold(Some(GIANT_FAR), true);
            x.s.tick();
        }
        x.hold(Some(giant_at), true);
        x
    }

    /// All three topped up; the hero and the flier on their points when `still`; the Giant on `giant` if given.
    fn hold(&mut self, giant: Option<(i32, i32)>, still: bool) {
        for (id, p) in [(self.hero, still.then_some(HERO_AT)), (self.flier, still.then_some(FLIER_AT)), (self.giant, giant)] {
            let Some(top) = self.s.entity(id).map(|e| e.max_hp) else { continue };
            assert!(self.s.debug_set_hp(id, top));
            if let Some(p) = p {
                assert!(self.s.debug_set_pos(id, n(p)));
            }
        }
        self.s.scenario_set_elixir_milli(Team::Blue, 10_000);
    }
}

/// One run: the spin's first tick B, and per tick from the press on what she lost and what the Giant lost.
struct Run {
    began: u32,
    first: u32,
    lost: Vec<(i32, i32)>,
}

impl Run {
    /// What she lost on B + `d`.
    fn at(&self, d: i32) -> Option<i32> {
        let k = self.began as i32 + d - self.first as i32;
        (k >= 0).then(|| self.lost.get(k as usize).map(|l| l.0)).flatten()
    }
}

fn run(arm: SpinGuardStart, giant_at: (i32, i32), wait: u32) -> Run {
    let mut x = Scene::new(arm, giant_at, wait);
    x.s.press_ability_button(Team::Blue, 0).expect("the press");
    let walks = giant_at == GIANT_FAR;
    let (mut began, mut lost) = (None, Vec::new());
    let first = x.s.tick_count();
    for k in 0..140 {
        if k > 0 {
            x.hold((!walks).then_some(giant_at), !walks);
        }
        let top = |s: &BattleState, id| s.entity(id).map_or(0, |e| e.max_hp);
        let (h, g) = (top(&x.s, x.hero), top(&x.s, x.giant));
        x.s.tick();
        began = began.or_else(|| spins(&x.s)[0]["began"].as_u64().map(|b| b as u32));
        lost.push((h - x.s.entity(x.hero).expect("the hero").hp, g - x.s.entity(x.giant).map_or(0, |e| e.hp)));
    }
    Run { began: began.expect("the scene drifted: no spin"), first, lost }
}

/// The Mega Minion's hit on her, whole and cut by 10 %, truncated.
fn hits() -> (i32, i32) {
    let mut x = Scene::new(OLD, GIANT_FAR, 0);
    for _ in 0..80 {
        x.hold(Some(GIANT_FAR), true);
        let top = x.s.entity(x.hero).expect("the hero").max_hp;
        x.s.tick();
        let d = top - x.s.entity(x.hero).expect("the hero").hp;
        if d > 0 {
            return (d, d * 90 / 100);
        }
    }
    panic!("the scene drifted: the Mega Minion never hit her");
}

/// Plant: spin_guard_with_spin.
#[test]
fn the_guard_lands_on_the_tick_she_finds_her_target() {
    let (whole, cut) = hits();
    assert!(whole > cut);
    for giant_at in [GIANT_NEAR, GIANT_FAR] {
        let mut seen = 0;
        for wait in 0..40 {
            let (old, new) = (run(OLD, giant_at, wait), run(NEW, giant_at, wait));
            assert_eq!(old.began, new.began, "the spin begins on the same tick under both arms ({giant_at:?}, {wait})");
            let blows = |r: &Run| r.lost.iter().map(|l| l.1).collect::<Vec<_>>();
            assert_eq!(blows(&old), blows(&new), "the same blows ({giant_at:?}, {wait})");
            // Her last blow falls on B + 65 and takes the guard off.
            for d in (-12..75).filter(|d| *d != -1) {
                let want = if (0..65).contains(&d) { cut } else { whole };
                for (name, r) in [("with_spin", &old), ("client172612006_on_pick", &new)] {
                    if let Some(l) = r.at(d).filter(|l| *l > 0) {
                        assert_eq!(l, want, "{name}: the hit on B + {d} ({giant_at:?}, {wait})");
                    }
                }
            }
            if let (Some(a), Some(b)) = (old.at(-1).filter(|l| *l > 0), new.at(-1).filter(|l| *l > 0)) {
                assert_eq!((a, b), (whole, cut), "the hit on B - 1: whole under with_spin, cut under client172612006_on_pick ({giant_at:?}, {wait})");
                seen += 1;
            }
        }
        assert!(seen > 0, "vacuous: no run's hit falls on B - 1 ({giant_at:?})");
    }
}

#[test]
fn a_target_that_dies_as_she_finds_it_leaves_her_spinning() {
    let mut x = Scene::new(NEW, GIANT_NEAR, 0);
    x.s.press_ability_button(Team::Blue, 0).expect("the press");
    x.s.tick();
    let at = spins(&x.s);
    assert!(!at[0]["picked"].is_null() && at[0]["began"].is_null(), "the scene drifted: she has found the Giant and not begun: {at}");
    // The Giant gone before the next tick's spins.
    assert!(x.s.debug_set_hp(x.giant, 0));
    let t = x.s.tick_count();
    x.s.tick();
    let on = spins(&x.s);
    assert_eq!(on[0]["began"].as_u64(), Some(u64::from(t)), "she has begun all the same: {on}");
    assert_eq!(on[0]["chaining"].as_bool(), Some(false), "with nobody to walk to: {on}");
    assert!(on[0]["picked"].is_null());
    x.giant = x.s.scenario_spawn_now(Team::Red, "Giant", n(GIANT_NEAR), None).expect("a second red Giant");
    let mut again = false;
    for _ in 0..20 {
        x.hold(Some(GIANT_NEAR), true);
        x.s.tick();
        again |= spins(&x.s)[0]["chaining"].as_bool() == Some(true);
    }
    assert!(again, "she takes the next that comes");
}

#[test]
fn the_pick_is_saved_loaded_and_hashed() {
    let mut x = Scene::new(NEW, GIANT_NEAR, 0);
    x.s.press_ability_button(Team::Blue, 0).expect("the press");
    x.s.tick();
    assert!(!spins(&x.s)[0]["picked"].is_null(), "vacuous: no pick on the press's tick");
    assert!(edit_is_hashed(&x.s, |v| {
        v["spins"][0]["picked"] = serde_json::Value::Null;
    }));
    let mut twin = BattleState::load(&x.s.save()).expect("the save loads");
    for _ in 0..80 {
        x.s.tick();
        twin.tick();
        assert_eq!(x.s.state_hash(), twin.state_hash());
    }
}

#[test]
fn the_arms_are_read_by_their_ledger_names() {
    assert_eq!(SpinGuardStart::from_calibration_name("client172612006_on_pick"), Some(NEW));
    assert_eq!(SpinGuardStart::from_calibration_name("with_spin"), Some(OLD));
    let mut c = royalesim::state::Calib::shipped();
    assert_eq!(c.spin_guard_start, NEW, "shipped since RoyaleSim 0.1.73");
    c.card_table = CardTable::Client15535;
    c.older_tables_keep_their_arms();
    assert_eq!(c.spin_guard_start, OLD);
}
