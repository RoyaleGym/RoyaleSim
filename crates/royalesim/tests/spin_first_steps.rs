//! A Hero Valkyrie's spin on client 16.635's table: what it sees, and how she walks in it (state.rs `spin_seek`, `spin_pass`, the move
//! pass's `spin_chase`).
//!
//! WHAT IS PINNED:
//!   1. combat.SPIN_PICK_NEWBORN = client16635_second_frame: a spin that waits begins on a Knight two ticks after the one he appears on;
//!   2. combat.SPIN_PRESS_STEP = client16635_chase_step: pressed as she strikes a Giant at the edge of her reach, she steps on the
//!      spin's first tick;
//!   3. combat.SPIN_DEAD_TARGET_STEP = client16635_walks_on: on the tick after her target dies she steps on the way she went, and
//!      turns to the next target after it.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test spin_first_steps`): `spin_sees_newborn`
//! (1), `spin_press_stands` (2), `spin_pick_before_move` (3).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, SpinDeadTargetStep, SpinPickNewborn, SpinPressStep};
use royalesim::{EntityId, Team};

const AT: (i32, i32) = (9000, 9000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A blue Hero Valkyrie deployed and held on AT, with `reds` held on their points for 40 ticks.
fn scene(edit: impl FnOnce(&mut BattleConfig), reds: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    let mut cfg = config_16635();
    edit(&mut cfg);
    let deck: Vec<String> = ["Valkyrie", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Valkyrie_hero", n(AT), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Valkyrie_hero")[0].id;
    let reds: Vec<(EntityId, Vec2)> = reds.iter().map(|(c, p)| (s.scenario_spawn_now(Team::Red, c, n(*p), None).expect("a red unit"), n(*p))).collect();
    for _ in 0..40 {
        hold(&mut s, &reds);
        assert!(s.debug_set_pos(hero, n(AT)));
        s.tick();
    }
    hold(&mut s, &reds);
    assert!(s.debug_set_pos(hero, n(AT)));
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    (s, hero, reds)
}

fn hold(s: &mut BattleState, reds: &[(EntityId, Vec2)]) {
    for (id, p) in reds {
        if let Some(full) = s.entity(*id).map(|e| e.max_hp) {
            assert!(s.debug_set_pos(*id, *p) && s.debug_set_hp(*id, full));
        }
    }
}

/// The tick the spin began, if it has.
fn began(s: &BattleState) -> Option<u64> {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    v["spins"][0]["began"].as_u64()
}

/// (1) Plant: spin_sees_newborn.
#[test]
fn a_spin_takes_a_unit_after_the_moves_of_its_second_frame() {
    for (arm, late) in [(SpinPickNewborn::Client16635SecondFrame, 2), (SpinPickNewborn::FirstFrame, 0)] {
        let (mut s, hero, _) = scene(|c| c.calib.spin_pick_newborn = arm, &[]);
        for _ in 0..10 {
            s.tick();
        }
        assert_eq!(began(&s), None, "the scene drifted: nobody to take");
        let at = s.entity(hero).expect("the hero").pos.add(n((0, 3500)));
        let first = u64::from(s.tick_count());
        s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("a red Knight");
        for _ in 0..4 {
            s.tick();
        }
        assert_eq!(began(&s), Some(first + late), "{arm:?}");
    }
}

/// (2) Plant: spin_press_stands.
#[test]
fn pressed_in_her_attack_she_steps_on_the_spins_first_tick() {
    for (arm, steps) in [(SpinPressStep::Client16635ChaseStep, true), (SpinPressStep::Stands, false)] {
        let giant = (9000, 11350);
        let (mut s, hero, reds) = scene(|c| c.calib.spin_press_step = arm, &[("Giant", giant)]);
        for _ in 0..5 {
            hold(&mut s, &reds);
            let p = s.entity(hero).expect("the hero").pos;
            let t = u64::from(s.tick_count());
            s.tick();
            if began(&s) == Some(t) {
                let moved = s.entity(hero).expect("the hero").pos.dist(p) / K;
                assert_eq!(moved > 60, steps, "{arm:?}: she moved {moved} on the spin's first tick");
                break;
            }
            assert!(s.debug_set_pos(hero, n(AT)));
        }
        assert!(began(&s).is_some(), "{arm:?}: the scene drifted: no spin");
    }
}

/// (3) Plant: spin_pick_before_move.
#[test]
fn after_her_targets_death_she_steps_on_before_she_turns() {
    let reds = [("Knight", (6500, 11500)), ("Giant", (12500, 12500))];
    for (arm, on) in [(SpinDeadTargetStep::Client16635WalksOn, true), (SpinDeadTargetStep::NextTarget, false)] {
        let (mut s, hero, reds) = scene(|c| c.calib.spin_dead_target_step = arm, &reds);
        let step = |s: &mut BattleState| {
            let p = s.entity(hero).expect("the hero").pos;
            s.tick();
            let q = s.entity(hero).expect("the hero").pos;
            ((q.x - p.x) / K, (q.y - p.y) / K)
        };
        let mut before = (0, 0);
        for _ in 0..8 {
            hold(&mut s, &reds);
            before = step(&mut s);
            if before.0 < -60 {
                break;
            }
        }
        assert!(before.0 < -60, "{arm:?}: the scene drifted: she does not run at the Knight: {before:?}");
        hold(&mut s, &reds);
        assert!(s.debug_set_hp(reds[0].0, 0));
        step(&mut s); // the tick he dies on
        let next = step(&mut s);
        assert_eq!(next.0 < 0, on, "{arm:?}: the step after his death: {next:?}");
        let turned = step(&mut s);
        assert!(turned.0 > 0, "{arm:?}: then she runs at the Giant: {turned:?}");
    }
}

#[test]
fn the_arms_ship_for_client_16635_and_newer() {
    let mut c = Calib::shipped();
    assert!(c.spin_skips_newborns() && c.spin_chases_in_reach() && c.spin_walks_on());
    c.card_table = CardTable::Client15535;
    assert!(!c.spin_skips_newborns() && !c.spin_chases_in_reach() && !c.spin_walks_on());
}
