//! movement.PUSHED_JUMP_GOAL = client172612006_landing_cell: where a unit pushed in its river jump flies on to (state.rs
//! `phase_path16402_for`, the end of the knockback's ladder).
//!
//! THE LAW (client 17.456): on to the landing cell the jump named. On client 16.635's table, and under `target`, the push's end has
//! dropped it and the unit aims at its target.
//!
//! THE SCENE: a blue Hog Rider leaping the river off the bridges, a Fireball's push landing on him in mid-jump from his left. Pinned:
//! the route he holds after the push, one cell on the far bank, and that it is gone under target.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test pushed_jump_goal`): `pushed_jumper_seeks_target`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, PushedJumpGoal};
use royalesim::Team;

const NEW: PushedJumpGoal = PushedJumpGoal::Client172612006LandingCell;
const OLD: PushedJumpGoal = PushedJumpGoal::Target;

/// After the push's last tick, still in the air: the length of his route, and the landing cell as he held it before and holds it now.
fn after_the_push(arm: PushedJumpGoal) -> (usize, Option<Vec2>, Option<Vec2>) {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib_17456());
    cfg.calib.pushed_jump_goal = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let hog = s.scenario_spawn_now(Team::Blue, "HogRider", n(9000, 13800), None).expect("the Hog Rider");
    for _ in 0..60 {
        if s.entity(hog).expect("the Hog Rider").jumping {
            break;
        }
        s.tick();
    }
    let e = s.entity(hog).expect("the Hog Rider");
    assert!(e.jumping, "the scene drifted: he never leapt");
    let (landing, from) = (e.route.last().copied(), e.pos.add(n(-700, 700)));
    s.scenario_spell_in_flight(Team::Red, "Snowball", None, from, from, 0).expect("the Snowball");
    let mut pushed = false;
    for _ in 0..40 {
        s.tick();
        let e = s.entity(hog).expect("the Hog Rider");
        if pushed && !e.push_active {
            assert!(e.jumping, "the scene drifted: he came down in the push");
            return (e.route.len(), landing, e.route.last().copied());
        }
        pushed |= e.push_active;
    }
    panic!("the scene drifted: no push");
}

/// Plant: pushed_jumper_seeks_target.
#[test]
fn a_hog_rider_pushed_in_his_leap_still_lands_where_it_was_to() {
    let (len, before, after) = after_the_push(NEW);
    assert_eq!((len, after), (1, before));
    assert_eq!(after_the_push(OLD).0, 0, "target: his route is gone");
}

#[test]
fn the_arm_is_the_17456_clients_alone() {
    assert_eq!(PushedJumpGoal::from_calibration_name("client172612006_landing_cell"), Some(NEW));
    assert_eq!(Calib::shipped().pushed_jump_goal, OLD);
    let mut c = calib_17456();
    assert!(c.pushed_jump_goal == NEW && c.pushed_jumper_keeps_landing());
    c.card_table = CardTable::Client160635007Nov03;
    assert!(!c.pushed_jumper_keeps_landing());
}
