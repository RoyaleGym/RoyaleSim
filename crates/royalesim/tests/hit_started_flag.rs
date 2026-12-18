//! combat.HIT_STARTED_FLAG = client172612006_cleared_by_hit: on the 17.456 tables the hit that ends a swing leaves none under
//! way, however far its step ran past it (combat.rs `attack_step_progress`).
//!
//! THE LAW, measured on client 17.456 (8 of 8 raged Berserkers whose target had left their reach as such a hit landed, 0 of 8
//! under progress_alone): a swing whose target stands past Range + both radii on the tick's start runs on only if its hit has
//! started, progress mod HitSpeed past one tick and the last step no hit. At 50 a step a hit leaves at most 50, so it tells
//! only under a hit-speed buff: the Hero Berserker's rage steps 150 against a HitSpeed of 600. The client's case: a hit at
//! progress 4,900 (100 past a swing), her target 2,056 off against a reach of 2,000 on the next tick: progress 0, she walks.
//! Later in the swing (mod 250 on) 18 of 18 ran on.
//!
//! THE SCENE (the 17.456 table under its client's arms): a blue Hero Berserker pressed beside a red Giant held in front of her,
//! both topped up; on the tick after one of her raged hits that left 100 of the next swing the Giant is put 56 past her reach.
//! WHAT IS PINNED (she after that tick):
//!   1. under the new arm her progress reads 0 and she steps after him; under progress_alone it runs on, 150 more, and she
//!      stands;
//!   2. put past her reach a tick later (mod 250) her swing runs on under both;
//!   3. on the 16.635 table the arm plays as progress_alone, which the ledger ships.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hit_started_flag`): hit_overshoot_starts_swing -> (1) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, HitStartedFlag};
use royalesim::Team;

const NEW: HitStartedFlag = HitStartedFlag::Client172612006ClearedByHit;
const OLD: HitStartedFlag = HitStartedFlag::ProgressAlone;
const HERO: (i32, i32) = (9000, 12500);
const HIT_SPEED: i32 = 600;
/// A raged tick's step.
const STEP: i32 = 150;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Her progress at the tick the Giant was put past her reach and after it, and whether she stood. `later`: ticks after the hit
/// he was put there.
fn walked_out(table: CardTable, arm: HitStartedFlag, later: u32) -> (i32, i32, bool) {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.hit_started_flag = arm;
    cfg.decks = [vec!["Berserker".into(), "Knight".into()], vec!["Giant".into(), "Knight".into()]];
    cfg.forms = [vec![FORM_HERO, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    s.spawn_unit(Team::Blue, "Berserker_hero", n(HERO), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Berserker_hero")[0].id;
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n((HERO.0, HERO.1 + 1800)), None).expect("the Giant");
    let cards = s.cards().clone();
    let radius = |c: &str| cards.get(cards.index(c).expect("the card")).collision_radius / K;
    let reach = cards.get(cards.index("Berserker_hero").expect("her form")).range / K + radius("Berserker_hero") + radius("Giant");
    assert_eq!(reach, 2000, "her reach on a Giant");
    let hold = |s: &mut BattleState, d: i32| {
        for (id, p) in [(hero, HERO), (giant, (HERO.0, HERO.1 + d))] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_hp(id, top) && s.debug_set_pos(id, n(p)));
        }
    };
    let mut pressed = false;
    for _ in 0..200 {
        hold(&mut s, 1800);
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        pressed = pressed || s.press_ability_button(Team::Blue, 0).is_ok();
        let before = s.entity(hero).expect("the hero").attack_ms;
        s.tick();
        let e = s.entity(hero).expect("the hero");
        let (now, hit) = (e.attack_ms, e.attack_phase == AttackPhase::Cooldown);
        // A raged hit that left 100 of the next swing.
        if !(pressed && hit && now - before == STEP && now % HIT_SPEED == 100) {
            continue;
        }
        for _ in 0..later {
            hold(&mut s, 1800);
            s.tick();
        }
        hold(&mut s, reach + 56);
        let was = s.entity(hero).expect("the hero").attack_ms;
        s.tick();
        let e = s.entity(hero).expect("the hero");
        return (was, e.attack_ms, e.pos == n(HERO));
    }
    panic!("the scene drifted: no raged hit past its swing");
}

/// (1) Plant: hit_overshoot_starts_swing.
#[test]
fn a_raged_hits_overshoot_is_no_swing_under_way_under_client172612006_cleared_by_hit() {
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let (was, now, stood) = walked_out(table, NEW, 0);
        assert_eq!((was % HIT_SPEED, now, stood), (100, 0, false), "{table:?}: from {was}");
        let (was, now, stood) = walked_out(table, OLD, 0);
        assert_eq!((was % HIT_SPEED, now, stood), (100, was + STEP, true), "progress_alone: from {was}");
    }
}

/// (2)
#[test]
fn later_in_the_swing_it_runs_on_under_both() {
    for arm in [NEW, OLD] {
        let (was, now, stood) = walked_out(CardTable::Client172612006, arm, 1);
        assert_eq!((was % HIT_SPEED, now, stood), (250, was + STEP, true), "{arm:?}: from {was}");
    }
}

/// (3)
#[test]
fn the_ledger_ships_the_arm_and_the_older_tables_play_it_as_progress_alone() {
    let t16 = CardTable::Client160635007Nov03;
    assert_ne!(walked_out(t16, NEW, 0), walked_out(t16, OLD, 0), "the 16.635 table");
    let mut c = Calib::shipped();
    assert_eq!(c.hit_started_flag, NEW);
    assert!(c.hit_clears_started());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.hit_clears_started(), "{older:?}");
    }
    assert_eq!(HitStartedFlag::from_calibration_name("client172612006_cleared_by_hit"), Some(NEW));
}
