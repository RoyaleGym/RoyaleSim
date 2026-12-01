//! targeting.DOOMED_LIFETIME_TARGET: whether a troop with a LifeTime (a Hero Ice Wizard's ice cube, the Goblin
//! Demolisher's kamikaze form) is in the doomed set that targeting.DOOMED_TARGET_DROP reads (state.rs
//! `lifetime_troops_undoomed`).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): an attacker
//! whose card fires a projectile, holding a live ice cube that the shots in flight at it doom and that it has not shot at
//! since taking it, keeps it on the next tick (29 of 29, 0 let go), while such attackers let go of 43% of the other
//! troops so doomed.
//!
//! THE SCENES (tests/hero_ice_wizard.rs's `cube_loss`): a red Knight held on (9000, 13000) is frozen by the Hero Ice
//! Wizard's press (the hero killed after the find) and the cube stands its deploy; or, the control, a blue Knight is held
//! on the same point. Then a red Musketeer A is held 5000 north of the victim and, from 2 ticks later, a second one, B,
//! 4000 west of it. On the tick A's shot first flies at the victim, with B holding it and not having shot at it, the
//! victim (topped up until then) is set to 1 hitpoint, so the shot in flight dooms it. WHAT IS PINNED:
//!   1. client16635_lifetime_kept: B still holds the cube on the next tick;
//!   2. doomed (the old arm, the vacuity check): B lets go of the cube on the next tick;
//!   3. the Knight in the cube's place is let go of under both arms (the doomed drop itself still works);
//!   4. the shipped arm is doomed.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test doomed_lifetime_target`):
//!   * `lifetime_target_doomed` -- the new arm leaves the cube in the doomed set: (1) goes red.
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, DoomedLifetimeTarget};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["IceWizard", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
const HERO: &str = "IceWizard_hero";
const CUBE: &str = "IceWizardHero_IceCube";
/// The hero's point, on blue's side, out of every red tower's reach; the victim stands 4000 north of it.
const AT: (i32, i32) = (9000, 9000);

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A battle on the current client's table under `arm` (tests/hero_ice_wizard.rs's `battle_with`): blue's deck holds the
/// Hero Ice Wizard, both sides at level 11, blue's princess towers down.
fn battle(arm: DoomedLifetimeTarget) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160402017).expect("the 160402017 table"));
    cfg.calib.card_table = CardTable::Client160402017;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.doomed_lifetime_target = arm;
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s
}

/// The hero put down at AT, deployed, held on AT past the match's opening lockout (tests/hero_ice_wizard.rs's `hero_in`).
fn hero_in(s: &mut BattleState) -> EntityId {
    s.spawn_unit(Team::Blue, HERO, n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let hero = find_live(s, Team::Blue, HERO)[0].id;
    while s.tick_count() < 95 {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        s.tick();
    }
    hero
}

/// Tick until `id`'s hitpoints first drop (its first hit), holding it on `at` (tests/hero_ice_wizard.rs's `first_hit`).
fn first_hit(s: &mut BattleState, id: EntityId, at: Vec2, ticks: u32) {
    let hp0 = s.entity(id).expect("the unit").hp;
    for _ in 0..ticks {
        assert!(s.debug_set_pos(id, at));
        s.tick();
        if s.entity(id).expect("the unit").hp < hp0 {
            return;
        }
    }
    panic!("the scene drifted: no hit on the unit in {ticks} ticks");
}

fn cube_of(s: &BattleState) -> Option<EntityId> {
    find_live(s, Team::Blue, CUBE).first().map(|e| e.id)
}

/// Hold every live unit of `held` on its point.
fn hold(s: &mut BattleState, held: &[(EntityId, Vec2)]) {
    for &(id, p) in held {
        if s.entity(id).is_some() {
            assert!(s.debug_set_pos(id, p));
        }
    }
}

/// Whether a shot fired by `by` flies at `at`.
fn shot_at(s: &BattleState, by: EntityId, at: EntityId) -> bool {
    s.projectiles().iter().any(|p| p.target == at && p.firer == Some(by))
}

/// A live ice cube on `kat`: a red Knight held there, frozen by the hero's press (the hero killed after the find), the
/// cube past its 20-tick deploy (tests/hero_ice_wizard.rs's `cube_loss`): (the cube, the Knight).
fn live_cube(s: &mut BattleState, kat: Vec2) -> (EntityId, EntityId) {
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kat, None).expect("the Knight");
    let hero = hero_in(s);
    first_hit(s, knight, kat, 120);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    s.tick();
    assert!(s.debug_set_hp(hero, 0), "the hero killed after the find");
    for _ in 0..40 {
        assert!(s.debug_set_pos(knight, kat));
        s.tick();
        if let Some(cube) = cube_of(s) {
            for _ in 0..21 {
                assert!(s.debug_set_pos(knight, kat));
                s.tick();
            }
            assert!(s.entity(cube).is_some(), "the scene drifted: the cube went inside its deploy");
            return (cube, knight);
        }
    }
    panic!("the scene drifted: no cube");
}

/// The doom, on a blue `victim` held on `vp` with its hitpoints topped up each tick (and every unit of `held` on its
/// point): a red Musketeer A held 5000 north of the victim and, from 2 ticks later, a second one, B, held 4000 west of
/// it. On the tick A's shot first flies at the victim, with B holding it and not having shot at it, the victim is set to
/// 1 hitpoint, so the shot in flight dooms it: whether B still holds the victim on the next tick.
fn second_holds(s: &mut BattleState, victim: EntityId, vp: Vec2, held: &[(EntityId, Vec2)]) -> bool {
    let (ap, bp) = (Vec2::new(vp.x, vp.y + 5000 * K), Vec2::new(vp.x - 4000 * K, vp.y));
    let a = s.scenario_spawn_now(Team::Red, "Musketeer", ap, None).expect("the first Musketeer");
    let mut second: Option<EntityId> = None;
    for k in 0..120 {
        let max_hp = s.entity(victim).expect("the scene drifted: the victim went before its doom").max_hp;
        assert!(s.debug_set_hp(victim, max_hp));
        let mut pins = vec![(victim, vp), (a, ap)];
        pins.extend_from_slice(held);
        pins.extend(second.map(|b| (b, bp)));
        hold(s, &pins);
        s.tick();
        if k == 1 {
            second = Some(s.scenario_spawn_now(Team::Red, "Musketeer", bp, None).expect("the second Musketeer"));
            continue;
        }
        let Some(b) = second else { continue };
        assert!(!shot_at(s, b, victim), "the scene drifted: B shot at the victim before A did");
        if !shot_at(s, a, victim) {
            continue;
        }
        assert_eq!(s.entity(b).and_then(|e| e.target), Some(victim), "the scene drifted: B does not hold the victim as A's shot flies");
        // Doomed by the shot in flight (its damage at least the hitpoints left) and alive through the next tick, a decaying
        // cube's lifetime loss included: the hitpoints are set to the shot's damage, not to 1.
        let dmg = s.projectiles().iter().find(|p| p.target == victim && p.firer == Some(a)).map(|p| p.damage).expect("A's shot");
        assert!(s.debug_set_hp(victim, dmg.min(max_hp)));
        hold(s, &pins);
        s.tick();
        assert!(s.entity(victim).is_some(), "the scene drifted: the victim went on the tick after its doom");
        return s.entity(b).and_then(|e| e.target) == Some(victim);
    }
    panic!("the scene drifted: A never shot at the victim");
}

/// The cube scene under `arm`: whether B holds the doomed cube on the next tick.
fn cube_held(arm: DoomedLifetimeTarget) -> bool {
    let mut s = battle(arm);
    let kat = n(AT.0, AT.1 + 4000);
    let (cube, knight) = live_cube(&mut s, kat);
    let cp = s.entity(cube).expect("the cube").pos;
    second_holds(&mut s, cube, cp, &[(knight, kat)])
}

/// The control under `arm`: whether B holds a doomed blue Knight held on the cube's point.
fn knight_held(arm: DoomedLifetimeTarget) -> bool {
    let mut s = battle(arm);
    let kat = n(AT.0, AT.1 + 4000);
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", kat, None).expect("the Knight");
    second_holds(&mut s, knight, kat, &[])
}

/// targeting.DOOMED_LIFETIME_TARGET = client16635_lifetime_kept: B keeps the doomed cube. Plant: lifetime_target_doomed.
#[test]
fn under_client16635_lifetime_kept_a_musketeer_keeps_a_doomed_ice_cube() {
    assert!(cube_held(DoomedLifetimeTarget::Client16635LifetimeKept), "client16635_lifetime_kept: B let go of the doomed cube");
}

/// doomed (the old arm, the vacuity check): B lets go of the doomed cube on the next tick.
#[test]
fn under_doomed_a_musketeer_lets_go_of_a_doomed_ice_cube() {
    assert!(!cube_held(DoomedLifetimeTarget::Doomed), "doomed: B kept the doomed cube");
}

/// A Knight, which has no LifeTime, is let go of under both arms.
#[test]
fn a_doomed_knight_is_let_go_of_under_both_arms() {
    assert!(!knight_held(DoomedLifetimeTarget::Client16635LifetimeKept), "client16635_lifetime_kept: B kept the doomed Knight");
    assert!(!knight_held(DoomedLifetimeTarget::Doomed), "doomed: B kept the doomed Knight");
}

/// Since parity r102 for clients 16.402 and 16.635 (doomed before it; client 15.535.29 keeps doomed).
#[test]
fn the_shipped_arm_is_client16635_lifetime_kept() {
    assert_eq!(
        royalesim::state::Calib::shipped().doomed_lifetime_target,
        royalesim::state::DoomedLifetimeTarget::Client16635LifetimeKept
    );
    assert_eq!(config().calib.doomed_lifetime_target, royalesim::state::DoomedLifetimeTarget::Client16635LifetimeKept);
}
