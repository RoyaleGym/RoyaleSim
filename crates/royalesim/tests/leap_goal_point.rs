//! movement.LEAP_GOAL_POINT = client16635_moved_after_first: when in the tick a Hero Dark Prince's hops off his mount move him (state.rs
//! `dismount_hops`).
//!
//! THE LAW (client 16.635): the first hop comes at the tick's end, every later one before the tick's targets and walks, so the units
//! that chase him plan to the point he has reached.
//!
//! THE SCENE: a red Bat made after him flies at him from the side as he hops back, 200 a tick; it heads for the cell from which it
//! reaches him. Pinned: his own points are the same under both arms, and the Bat's part.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test leap_goal_point`): `leap_goal_old_point`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, LeapGoalPoint};
use royalesim::Team;

const NEW: LeapGoalPoint = LeapGoalPoint::Client16635MovedAfterFirst;
const OLD: LeapGoalPoint = LeapGoalPoint::AfterTheWalks;

/// Per tick from the press, the hero's point and the Minion's.
fn hops(arm: LeapGoalPoint) -> Vec<(Vec2, Vec2)> {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = config_16635();
    cfg.calib.leap_goal_point = arm;
    let deck: Vec<String> = ["DarkPrince", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    let at = n(9000, 13000);
    s.spawn_unit(Team::Blue, "DarkPrince_hero", at, None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "DarkPrince_hero")[0].id;
    for _ in 0..40 {
        assert!(s.debug_set_pos(hero, at));
        s.tick();
    }
    let bat_at = n(4800, 13400);
    let bat = s.scenario_spawn_now(Team::Red, "MegaMinion", bat_at, None).expect("a red Mega Minion");
    for _ in 0..6 {
        assert!(s.debug_set_pos(hero, at) && s.debug_set_pos(bat, bat_at));
        s.tick();
    }
    assert!(s.debug_set_pos(hero, at) && s.debug_set_pos(bat, bat_at));
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    (0..12)
        .map(|_| {
            s.tick();
            (s.entity(hero).expect("the hero").pos, s.entity(bat).expect("the Mega Minion").pos)
        })
        .collect()
}

/// Plant: leap_goal_old_point.
#[test]
fn who_chases_a_hopping_prince_heads_for_the_point_he_has_reached() {
    let (new, old) = (hops(NEW), hops(OLD));
    assert_eq!(new.iter().map(|r| r.0).collect::<Vec<_>>(), old.iter().map(|r| r.0).collect::<Vec<_>>(), "his own hops");
    assert!((new[0].0.y - new[9].0.y) / K > 1500, "the scene drifted: he did not hop back");
    assert_eq!((new[0].1, new[1].1), (old[0].1, old[1].1), "as far as his first hop");
    assert!(new.iter().zip(&old).any(|(a, b)| a.1 != b.1), "the chaser: {new:?}");
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(LeapGoalPoint::from_calibration_name("client16635_moved_after_first"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.leap_goal_point == NEW && c.hops_before_the_tick());
    c.card_table = CardTable::Client15535;
    assert!(!c.hops_before_the_tick());
}
