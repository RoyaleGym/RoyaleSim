//! combat.LOAD_FIRST_HIT_KILL_WAIT: whether a LoadFirstHit unit (the Sparky) serves combat.POST_KILL_RETARGET_WAIT's wait
//! when its target dies (state.rs `phase_target`, the wait's clause (d)).
//!
//! THE READING (client 15.535.29, every Sparky whose target died mid-swing, 4 of 4: sp-il-8b9b t880 and t959, sp-il-04cb
//! t1761 and t1870): it took its next target on the tick after the loss and stepped on the next; under the shipped wait
//! (client16402_attack_finish: progress not 0, no override, the victim not doomed by its own shot) the engine's stood 6
//! ticks. sp-il-8b9b t959: the Sparky's Cannon struck down by others mid-windup; the engine's Sparky reached its next
//! target 5 ticks late and its shot killed the Musketeer late (the scene's first divergence, t992).
//!
//! WHAT IS PINNED: the shipped value. The scene that pinned the arms (a blue Sparky locking red Knight A, A set to 0
//! hitpoints five ticks into the windup) ran at match.TICK_ORDER = client_sequential_strike, as a 15.535.29 capture
//! was; under the shipped order that debug fall starts no wait under either arm, so it went with that order (removed in
//! RoyaleSim 0.1.62). The plant load_first_hit_kill_waits awaits a scene with a real kill under the shipped order.
use royalesim::state::{Calib, LoadFirstHitKillWait};

#[test]
fn the_shipped_arm_client15535_skipped() {
    assert_eq!(Calib::shipped().load_first_hit_kill_wait, LoadFirstHitKillWait::Client15535Skipped);
}
