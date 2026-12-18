//! movement.HELD_FIRST_TICK_ROUTE = client172612006_plans_kept, the 17.456 setups' arm (client_arms.rs): the route a unit plans on
//! the first tick of a hit's stun keeps its nodes through the hold (state.rs `held_moves`, `HeldMove::planned`, and the move
//! pass's `held_runs`).
//!
//! MEASURED on client 17.456 (recorded battles): a Mini Pekka a hit's stun held 19 ticks on its walk kept the first node of the
//! route planned on the hold's first tick, 678 ahead, and walked at it, twice. The 16.635 client's arm, client16635_plans, drops
//! such a node in the hold (the reached test of movement.HELD_WAYPOINT_TEST).
//!
//! THE SCENE: the 17.456 table under its client's arms; a blue Knight who has swung at a red Giant, the Giant then put off to one
//! side of 4000 up as an Electro Wizard's bolt lands on him, so the Knight plans a route on the hold's first tick.
//!
//! WHAT IS PINNED: under client172612006_plans_kept no held tick drops a node of that route; under client16635_plans some of
//! these holds do.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="held_plan_route_tested"' CARGO_TARGET_DIR=target/plant cargo test --test held_plan_kept`):
//! the 17.456 arm still runs the hold's reached test on it: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, HeldFirstTickRoute};
use royalesim::Team;

const NEW: HeldFirstTickRoute = HeldFirstTickRoute::Client172612006PlansKept;
const OLD: HeldFirstTickRoute = HeldFirstTickRoute::Client16635Plans;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The Knight's route lengths on each tick the bolt holds him (None: no bolt fell on a swing's end), the Giant put on (9000 + `dx`,
/// 14000) as it lands. The Electro Wizard is kept out of reach for `delay` ticks of the fight, `delay` swept until his bolt lands
/// as a swing of the Knight's ends.
fn held_routes(arm: HeldFirstTickRoute, dx: i32) -> Option<Vec<usize>> {
    let (at, near, far, wiz, aside) = (n(9000, 10000), n(9000, 11600), n(9000 + dx, 14000), n(9000, 14900), n(16000, 30000));
    for delay in 0..60 {
        let mut calib = calib_17456();
        calib.held_first_tick_route = arm;
        let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
        cfg.set_calib(calib);
        let mut s = BattleState::new(3, cfg);
        past_deploy_lockout(&mut s);
        let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("the Knight");
        let giant = s.scenario_spawn_now(Team::Red, "Giant", near, None).expect("the Giant");
        let wizard = s.scenario_spawn_now(Team::Red, "ElectroWizard", aside, None).expect("the Electro Wizard");
        for k in 0..160 {
            assert!(s.debug_set_hp(knight, 1700) && s.debug_set_hp(giant, 3000) && s.debug_set_hp(wizard, 700));
            let e = s.entity(knight).expect("the Knight");
            if e.stun_ms > 0 && e.attack_phase != AttackPhase::Idle && e.target == Some(giant) && e.attack_ms % 1200 <= 50 {
                assert!(s.debug_set_pos(giant, far) && s.debug_set_pos(wizard, aside));
                let mut out = Vec::new();
                for _ in 0..30 {
                    s.tick();
                    assert!(s.debug_set_pos(wizard, aside));
                    let e = s.entity(knight).expect("the Knight");
                    if e.stun_ms == 0 {
                        break;
                    }
                    out.push(e.route.len());
                }
                return Some(out);
            }
            if e.stun_ms > 0 {
                break;
            }
            s.tick();
            assert!(s.debug_set_pos(giant, near) && s.debug_set_pos(knight, at) && s.debug_set_pos(wizard, if k >= 20 + delay { wiz } else { aside }));
        }
    }
    None
}

/// Does the route drop a node on a held tick after the first?
fn drops(routes: &[usize]) -> bool {
    routes.windows(2).any(|w| w[0] > 0 && w[1] < w[0])
}

/// (1) Plant: held_plan_route_tested.
#[test]
fn the_route_planned_in_a_hold_keeps_its_nodes_to_the_holds_end() {
    let (mut seen, mut dropped) = (0, 0);
    for dx in [-3000, -2000, -1000, 0, 1000, 2000, 3000] {
        let (Some(new), Some(old)) = (held_routes(NEW, dx), held_routes(OLD, dx)) else { continue };
        assert!(new.len() > 3 && new[0] > 0, "{dx}: the scene drifted: held {new:?}");
        seen += 1;
        assert!(!drops(&new), "{dx}: client172612006_plans_kept dropped a node in the hold: {new:?}");
        dropped += drops(&old) as i32;
    }
    assert!(seen >= 3 && dropped > 0, "the scene drifted: {seen} holds, {dropped} with a drop under client16635_plans");
}

#[test]
fn the_arm_is_the_17456_clients_alone() {
    assert_eq!(HeldFirstTickRoute::from_calibration_name("client172612006_plans_kept"), Some(NEW));
    let c = calib_17456();
    assert!(c.held_first_tick_route == NEW && c.held_plan_route_kept() && c.held_first_tick_plans());
    let mut c = royalesim::state::Calib::shipped();
    assert_eq!(c.held_first_tick_route, OLD);
    c.held_first_tick_route = NEW;
    assert!(!c.held_plan_route_kept() && c.held_first_tick_plans(), "on the 16.635 table it plans as client16635_plans does");
}
