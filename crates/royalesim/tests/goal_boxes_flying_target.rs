//! pathfinding.GOAL_BOXES_FLYING_TARGET = client16635_still_avoided: where a ground unit walks to whose target flies over a
//! building (state.rs `Calib::goal_avoids_boxes`, path16402.rs `choose_goal_cell`).
//!
//! THE LAW (clients 16.635 and 17.456): a ground unit's goal cell keeps out of the building boxes whatever its target is.
//!
//! THE SCENE: a blue Hunter above his own princess tower, a red Mega Minion held beyond it, so that the nearest cell the
//! Hunter reaches it from lies in the tower's box.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="boxes_open_under_flier"' CARGO_TARGET_DIR=target/plant cargo test --test
//! goal_boxes_flying_target`): `boxes_open_under_flier`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, GoalBoxesFlyingTarget};
use royalesim::Team;

const NEW: GoalBoxesFlyingTarget = GoalBoxesFlyingTarget::Client16635StillAvoided;
const OLD: GoalBoxesFlyingTarget = GoalBoxesFlyingTarget::TargetFlyingOpen;

/// Does the goal cell of the Hunter's first route to a red `target` lie in the princess tower's box?
fn goal_in_the_box(arm: GoalBoxesFlyingTarget, target: &str) -> bool {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = config_16635();
    cfg.calib.goal_boxes_flying_target = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let (from, at) = (n(14500, 8300), n(14500, 3000));
    let hunter = s.scenario_spawn_now(Team::Blue, "Hunter", from, None).expect("the Hunter");
    let prey = s.scenario_spawn_now(Team::Red, target, at, None).expect("his target");
    for _ in 0..10 {
        assert!(s.debug_set_pos(hunter, from) && s.debug_set_pos(prey, at) && s.debug_set_hp(prey, 500));
        s.tick();
        let e = s.entity(hunter).expect("the Hunter");
        if e.target == Some(prey) && !e.route.is_empty() {
            let goal = (e.route[0].x / K, e.route[0].y / K);
            return (13500..15500).contains(&goal.0) && (5500..7500).contains(&goal.1);
        }
    }
    panic!("{target}: the scene drifted: the Hunter never walked to it");
}

/// Plant: boxes_open_under_flier.
#[test]
fn a_ground_units_goal_keeps_out_of_a_building_its_target_hovers_past() {
    assert!(goal_in_the_box(OLD, "MegaMinion"), "target_flying_open: the scene drifted");
    assert!(!goal_in_the_box(NEW, "MegaMinion"));
    assert_eq!((goal_in_the_box(OLD, "Knight"), goal_in_the_box(NEW, "Knight")), (false, false), "a target on the ground");
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(GoalBoxesFlyingTarget::from_calibration_name("client16635_still_avoided"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.goal_boxes_flying_target == NEW && c.goal_avoids_boxes_always());
    c.card_table = CardTable::Client15535;
    assert!(!c.goal_avoids_boxes_always() && c.goal_avoids_boxes(false) && !c.goal_avoids_boxes(true));
}
