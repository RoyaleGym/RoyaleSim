//! combat.LOAD_FIRST_HIT_KILL_WAIT: whether a LoadFirstHit unit (the Sparky) serves combat.POST_KILL_RETARGET_WAIT's wait
//! when its target dies (state.rs `phase_target`, the wait's clause (d)).
//!
//! THE READING (client 15.535.29, every Sparky whose target died mid-swing, 4 of 4: sp-il-8b9b t880 and t959, sp-il-04cb
//! t1761 and t1870): it took its next target on the tick after the loss and stepped on the next; under the shipped wait
//! (client16402_attack_finish: progress not 0, no override, the victim not doomed by its own shot) the engine's stood 6
//! ticks. sp-il-8b9b t959: the Sparky's Cannon struck down by others mid-windup; the engine's Sparky reached its next
//! target 5 ticks late and its shot killed the Musketeer late (the scene's first divergence, t992).
//!
//! THE SCENE: a blue Sparky at (9000, 10400) locks red Knight A at (9000, 14300), Knight B held at (8300, 14500) a little
//! farther, both in its reach and out of every crown tower's (no shot of any kind flies at A, so the wait's clause (c), a
//! victim doomed by shots in flight, frees nothing). Four ticks into the Sparky's windup A, its hitpoints set to 1, is
//! zapped: a real kill, landing in Resolve after every unit's turn (a debug fall to 0 starts no wait under either arm).
//!
//! WHAT IS PINNED:
//!   1. client15535_skipped: on the tick after the kill (the Target phase that finds A dead) the Sparky targets B;
//!   2. the shipped value.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test load_first_hit_kill_wait`):
//!   * `load_first_hit_kill_waits` -- the Sparky serves the wait (no target through the kill + 5): (1) goes red.
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, LoadFirstHitKillWait};
use royalesim::{EntityId, Team};

const SPARKY: (i32, i32) = (9000, 10400);
const KNIGHT_A: (i32, i32) = (9000, 14300);
const KNIGHT_B: (i32, i32) = (8300, 14500);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The scene: (Knight B, the Sparky's progress on the kill tick, its target on the tick after).
fn kill_mid_windup() -> (EntityId, i32, Option<EntityId>) {
    let mut s = BattleState::new(3, config());
    past_deploy_lockout(&mut s);
    let sparky = s.scenario_spawn_now(Team::Blue, "ZapMachine", at(SPARKY), None).expect("the Sparky");
    let a = s.scenario_spawn_now(Team::Red, "Knight", at(KNIGHT_A), Some(100_000)).expect("Knight A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", at(KNIGHT_B), Some(100_000)).expect("Knight B");
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(b, at(KNIGHT_B)));
        if s.entity(a).is_some() {
            assert!(s.debug_set_pos(a, at(KNIGHT_A)));
        }
    };
    let mut ticks_in = 0;
    for _ in 0..200 {
        hold(&mut s);
        s.tick();
        if s.entity(sparky).expect("the Sparky").attack_ms > 0 {
            ticks_in += 1;
            if ticks_in == 4 {
                break;
            }
        }
    }
    assert_eq!(ticks_in, 4, "the scene drifted: the Sparky never wound up");
    let v = s.entity(sparky).expect("the Sparky");
    assert_eq!(v.target, Some(a), "the scene drifted: the Sparky winds up on {:?}, not Knight A", v.target);
    assert!(
        !s.projectiles().iter().any(|q| q.target == a),
        "the scene drifted: a shot flies at Knight A as it dies (a doomed victim frees the wait under either arm)"
    );
    // The kill tick: A at 1 hp is zapped.
    hold(&mut s);
    assert!(s.debug_set_hp(a, 1));
    s.spawn_unit(Team::Blue, "Zap", at(KNIGHT_A), None).expect("the Zap");
    s.tick();
    assert!(s.entity(a).is_none(), "the scene drifted: Knight A outlived the Zap");
    assert!(s.entity(b).is_some(), "the scene drifted: the Zap killed Knight B");
    let p = s.entity(sparky).expect("the Sparky").attack_ms;
    // The tick after: its Target phase finds A dead.
    hold(&mut s);
    s.tick();
    (b, p, s.entity(sparky).expect("the Sparky").target)
}

/// combat.LOAD_FIRST_HIT_KILL_WAIT = client15535_skipped (client 15.535.29, 4 of 4 Sparky losses mid-swing): the Sparky whose
/// Knight A is killed mid-windup serves no post-kill wait: on the tick after the kill it targets Knight B. Plant:
/// load_first_hit_kill_waits (it stands the wait with no target).
#[test]
fn under_client15535_skipped_a_sparky_whose_target_dies_mid_windup_takes_the_next_on_the_tick_after() {
    let (b, p, target) = kill_mid_windup();
    assert!(p > 0, "the scene drifted: the Sparky was not in its windup as Knight A died ({p})");
    assert_eq!(target, Some(b), "client15535_skipped: the Sparky's target on the tick after the kill");
}

#[test]
fn the_shipped_arm_client15535_skipped() {
    assert_eq!(Calib::shipped().load_first_hit_kill_wait, LoadFirstHitKillWait::Client15535Skipped);
    assert_eq!(config().calib.load_first_hit_kill_wait, LoadFirstHitKillWait::Client15535Skipped);
}
