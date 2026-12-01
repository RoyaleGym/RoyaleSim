//! targeting.DOOMED_ETA: the ETA of a shot in flight that the doomed set reads (targeting.DOOMED_TARGET_DROP; combat.rs
//! `shots_in_flight_at`, `doom_eta_ms`, `launch_eta_ms`; state.rs `doom_eta_pass`).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): a homing shot
//! registers its ETA on its target once, from where it stands after its launch tick: its distance over its step, in whole
//! ms rounded down, then up to a whole tick. The registered ETA counts down a tick each tick after, whatever the target
//! does, and the target is doomed while the latest of its shots' ETAs is at most 600 ms.
//!
//! THE SCENES: a blue Knight V held on (9000, 10000) and a red Musketeer A held on (9000, 21000); A's shot (a step of 1000)
//! is put down 12010 north of V, flying at it: 600 ms by the launch reading (12010 * 50 / 1000, rounded down), 13 steps
//! (650 ms) by the step count. WHAT IS PINNED:
//!   1. client16635_launch_floor: a red Musketeer B held 4000 north of V, holding V and not having shot at it, lets go of
//!      V (put on 1 hitpoint) on the shot's first tick;
//!   2. steps (the old arm, the vacuity check): B keeps V on that tick;
//!   3. client16635_launch_floor: V put back 12010 from the shot after each of the shot's first two ticks, the doomed
//!      set's ETA reads the registered 600 and then 550; under steps it follows the distance (650 both times);
//!   4. the shipped arm is steps.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test doomed_eta`):
//!   * `doomed_eta_steps` -- the new arm registers no ETA, so the step count stays: (1) and (3) go red.
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, DoomedEta};
use royalesim::{EntityId, Team};

const V_AT: (i32, i32) = (9000, 10000);
const B_AT: (i32, i32) = (9000, 14000);
const A_AT: (i32, i32) = (9000, 21000);
/// The shot's distance from V when it is put down (native): 12 steps of 1000 and 10 more.
const SHOT_FROM_V: i32 = 12010;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A battle under `arm`, past the opening deploy lockout (tests/scenario_copy.rs's `battle`).
fn battle(arm: DoomedEta) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Knight".into(), "Musketeer".into()], vec!["Knight".into(), "Musketeer".into()]];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.doomed_eta = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// Hold every live unit of `held` on its point.
fn hold(s: &mut BattleState, held: &[(EntityId, Vec2)]) {
    for &(id, p) in held {
        if s.entity(id).is_some() {
            assert!(s.debug_set_pos(id, p));
        }
    }
}

/// A's shot put down SHOT_FROM_V north of V, flying at it; its step checked.
fn shoot(s: &mut BattleState, a: EntityId, v: EntityId) {
    s.scenario_projectile_in_flight(a, Some(v), n(V_AT.0, V_AT.1 + SHOT_FROM_V), n(V_AT.0, V_AT.1)).expect("A's shot");
    let p = s.projectiles().iter().find(|p| p.target == v).expect("A's shot flies at V");
    assert_eq!(p.speed / K, 1000, "the scene drifted: the Musketeer's shot steps {} a tick", p.speed / K);
}

/// Scene 1 under `arm`: whether B, holding V and not having shot at it, still holds V on the shot's first tick.
fn b_keeps(arm: DoomedEta) -> bool {
    let mut s = battle(arm);
    let (vp, bp, ap) = (n(V_AT.0, V_AT.1), n(B_AT.0, B_AT.1), n(A_AT.0, A_AT.1));
    let ids = s
        .scenario_spawn_copy(&[(Team::Blue, "Knight", vp, None, None), (Team::Red, "Musketeer", ap, None, None), (Team::Red, "Musketeer", bp, None, None)])
        .expect("the Knight and the two Musketeers");
    let (v, a, b) = (ids[0], ids[1], ids[2]);
    let pins = [(v, vp), (a, ap), (b, bp)];
    for _ in 0..40 {
        hold(&mut s, &pins);
        s.tick();
        assert!(!s.projectiles().iter().any(|p| p.target == v), "the scene drifted: a shot flies at V before A's");
        if s.entity(b).and_then(|e| e.target) != Some(v) {
            continue;
        }
        assert!(s.debug_set_hp(v, 1));
        hold(&mut s, &pins);
        shoot(&mut s, a, v);
        s.tick();
        assert!(s.entity(v).is_some(), "the scene drifted: V went on the shot's first tick");
        assert!(!s.projectiles().iter().any(|p| p.target == v && p.firer == Some(b)), "the scene drifted: B shot at V");
        return s.entity(b).and_then(|e| e.target) == Some(v);
    }
    panic!("the scene drifted: B never took V");
}

/// Scene 3 under `arm`: the doomed set's ETA of V after each of the shot's first two ticks, V put back SHOT_FROM_V south
/// of the shot (straight below it) before each read.
fn readings(arm: DoomedEta) -> [i32; 2] {
    let mut s = battle(arm);
    let (vp, ap) = (n(V_AT.0, V_AT.1), n(A_AT.0, A_AT.1));
    let ids = s.scenario_spawn_copy(&[(Team::Blue, "Knight", vp, None, None), (Team::Red, "Musketeer", ap, None, None)]).expect("the Knight and the Musketeer");
    let (v, a) = (ids[0], ids[1]);
    hold(&mut s, &[(v, vp), (a, ap)]);
    shoot(&mut s, a, v);
    let mut out = [0; 2];
    for slot in out.iter_mut() {
        s.tick();
        let at = s.projectiles().iter().find(|p| p.target == v).map(|p| p.pos).expect("the scene drifted: the shot landed");
        assert!(s.debug_set_pos(v, Vec2::new(at.x, at.y - SHOT_FROM_V * K)));
        assert!(s.debug_set_pos(a, ap));
        *slot = s.doom_reading(v).expect("V stands").last_ms;
    }
    out
}

/// targeting.DOOMED_ETA = client16635_launch_floor: B lets go of V on the shot's first tick. Plant: doomed_eta_steps.
#[test]
fn under_client16635_launch_floor_a_musketeer_lets_go_on_the_shots_first_tick() {
    assert!(!b_keeps(DoomedEta::Client16635LaunchFloor), "client16635_launch_floor: B kept V, doomed at 600 ms");
}

/// steps (the old arm, the vacuity check): B keeps V on that tick, its shot 13 steps out.
#[test]
fn under_steps_a_musketeer_keeps_it_on_that_tick() {
    assert!(b_keeps(DoomedEta::Steps), "steps: B let go of V with the shot 650 ms out");
}

/// The registered ETA counts down whatever the target does (client16635_launch_floor); the step count follows the
/// distance (steps). Plant: doomed_eta_steps.
#[test]
fn the_registered_eta_counts_down_where_the_step_count_follows_the_distance() {
    assert_eq!(readings(DoomedEta::Client16635LaunchFloor), [600, 550], "client16635_launch_floor");
    assert_eq!(readings(DoomedEta::Steps), [650, 650], "steps");
}

/// Since parity r102 for clients 16.402 and 16.635 (steps before it; client 15.535.29 keeps steps).
#[test]
fn the_shipped_arm_is_client16635_launch_floor() {
    assert_eq!(royalesim::state::Calib::shipped().doomed_eta, royalesim::state::DoomedEta::Client16635LaunchFloor);
    assert_eq!(config().calib.doomed_eta, royalesim::state::DoomedEta::Client16635LaunchFloor);
}
