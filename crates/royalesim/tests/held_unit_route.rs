//! What a unit does under a stun: movement.HELD_FIRST_TICK_ROUTE = client16635_plans and collision.HELD_UNIT_AVOIDANCE =
//! client16635_walkers_scan (state.rs `held_moves`), on client 16.635's table.
//!
//! WHAT IS PINNED:
//!   1. a Knight an Electro Wizard's bolt stuns on his walk, with no route yet of his own choosing dropped, holds one from the stun's
//!      first tick on, and one a bolt stuns whose target has just left his reach plans there: his route is there through the hold
//!      and his first free step heads for its node. Under plans_on_release he holds none;
//!   2. an Inferno Dragon a Zap stuns in its attack starts no offset beside an ally in its look circle, though the stun restarted
//!      its swing; under client16635_cube_scanned it does;
//!   3. the memory of the hold is saved, loaded and hashed.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test held_unit_route`): `held_walker_plans_on_release` (1).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, HeldFirstTickRoute, HeldUnitAvoidance};
use royalesim::{EntityId, Team};

const NEW: HeldFirstTickRoute = HeldFirstTickRoute::Client16635Plans;
const OLD: HeldFirstTickRoute = HeldFirstTickRoute::PlansOnRelease;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A blue Knight who has swung at a red Giant, the Giant then put 4000 off as a shot's stun lands on him: the battle, stunned, and the
/// Knight. The Electro Wizard is kept out of reach for `delay` ticks of the Knight's fight, `delay` swept until his bolt lands as a
/// swing of the Knight's ends (no hit under way).
fn caught(edit: impl Fn(&mut BattleConfig)) -> (BattleState, EntityId, EntityId) {
    let (at, near, far, wiz, aside) = (n(9000, 10000), n(9000, 11600), n(9000, 14000), n(9000, 14900), n(16000, 30000));
    for delay in 0..60 {
        let mut cfg = config_16635();
        edit(&mut cfg);
        let mut s = BattleState::new(3, cfg);
        past_deploy_lockout(&mut s);
        let knight = s.scenario_spawn_now(Team::Blue, "Knight", at, None).expect("the Knight");
        let giant = s.scenario_spawn_now(Team::Red, "Giant", near, None).expect("the Giant");
        let wizard = s.scenario_spawn_now(Team::Red, "ElectroWizard", aside, None).expect("the Electro Wizard");
        for k in 0..160 {
            assert!(s.debug_set_hp(knight, 1700) && s.debug_set_hp(giant, 3000) && s.debug_set_hp(wizard, 700));
            let e = s.entity(knight).expect("the Knight");
            if e.stun_ms > 0 && e.attack_phase != AttackPhase::Idle && e.target == Some(giant) && e.attack_ms % 1200 <= 50 {
                assert!(s.debug_set_pos(giant, far));
                return (s, knight, giant);
            }
            if e.stun_ms > 0 {
                break; // a bolt fell in mid-swing: the next delay
            }
            s.tick();
            assert!(s.debug_set_pos(giant, near) && s.debug_set_pos(knight, at) && s.debug_set_pos(wizard, if k >= 20 + delay { wiz } else { aside }));
        }
    }
    panic!("the scene drifted: no bolt fell on his swing's end");
}

/// (1) Plant: held_walker_plans_on_release.
#[test]
fn a_unit_whose_attack_ends_on_a_stuns_first_tick_holds_a_route_through_it() {
    for (arm, held_route) in [(NEW, true), (OLD, false)] {
        let (mut s, knight, _) = caught(|c| c.calib.held_first_tick_route = arm);
        let mut held = 0;
        for _ in 0..30 {
            s.tick();
            let e = s.entity(knight).expect("the Knight");
            if e.stun_ms == 0 {
                break;
            }
            held += 1;
            assert_eq!(!e.route.is_empty(), held_route, "{arm:?}, held tick {held}");
        }
        assert!(held > 3, "{arm:?}: the scene drifted: held for {held} ticks");
    }
}

/// (3)
#[test]
fn the_memory_of_the_hold_is_saved_loaded_and_hashed() {
    let (mut s, _, _) = caught(|_| {});
    s.tick();
    assert!(edit_is_hashed(&s, |v| v["warps"]["held_moves"][0][2] = serde_json::json!(0)));
    let mut twin = BattleState::load(&s.save()).expect("the save loads");
    for _ in 0..40 {
        s.tick();
        twin.tick();
        assert_eq!(s.state_hash(), twin.state_hash());
    }
}

/// The offsets of a red Inferno Dragon held in its attack by a Zap, a red Baby Dragon beside its look point.
fn dragons_offsets(arm: HeldUnitAvoidance) -> Vec<i32> {
    let mut cfg = config_16635();
    cfg.calib.held_unit_avoidance = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    let (at, prey) = (n(9000, 13000), n(9000, 10500));
    let dragon = s.scenario_spawn_now(Team::Red, "InfernoDragon", at, None).expect("the Inferno Dragon");
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", prey, None).expect("the Giant");
    for _ in 0..30 {
        assert!(s.debug_set_pos(giant, prey) && s.debug_set_hp(giant, 3000));
        s.tick();
    }
    assert!(s.entity(dragon).expect("the Dragon").attack_phase != AttackPhase::Idle, "the scene drifted: it does not attack");
    s.spawn_unit(Team::Blue, "Zap", s.entity(dragon).expect("the Dragon").pos, None).expect("the Zap");
    let mut out = Vec::new();
    for k in 0..24 {
        assert!(s.debug_set_hp(giant, 3000) && s.debug_set_hp(dragon, 1000));
        if k == 3 {
            let p = s.entity(dragon).expect("the Dragon").pos;
            s.scenario_spawn_now(Team::Blue, "BabyDragon", p.add(n(300, -600)), None).expect("the Baby Dragon");
        }
        s.tick();
        let e = s.entity(dragon).expect("the Dragon");
        if e.stun_ms > 0 {
            out.push(e.avoid_offset);
        }
    }
    out
}

/// (2)
#[test]
fn a_unit_held_in_its_attack_turns_round_nobody_whatever_its_swing_reads() {
    let new = dragons_offsets(HeldUnitAvoidance::Client16635WalkersScan);
    assert!(new.len() > 5 && new.iter().all(|&o| o == 0), "client16635_walkers_scan: {new:?}");
    let old = dragons_offsets(HeldUnitAvoidance::Client16635CubeScanned);
    assert!(old.iter().any(|&o| o != 0), "client16635_cube_scanned: the scene drifted: {old:?}");
}

#[test]
fn the_arms_ship_for_client_16635_and_newer() {
    let mut c = Calib::shipped();
    assert!(c.held_first_tick_route == NEW && c.held_first_tick_plans() && c.held_unit_avoidance == HeldUnitAvoidance::Client16635WalkersScan);
    c.card_table = CardTable::Client15535;
    c.older_tables_keep_their_arms();
    assert!(!c.held_first_tick_plans() && c.held_unit_avoidance == HeldUnitAvoidance::Client16635CubeScanned);
}

/// Plant: held_plans_on_17456. The 17.456 client's recorded battles play plans_on_release: under client16635_plans its tables
/// plan nothing in the hold.
#[test]
fn the_17456_tables_plan_nothing_in_the_hold() {
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let mut c = Calib::shipped();
        c.card_table = table;
        assert!(c.held_first_tick_route == NEW && !c.held_first_tick_plans(), "{table:?}");
    }
    let c = calib_17456();
    assert!(!c.held_first_tick_plans(), "the 17.456 setups");
}
