//! AN EVO TESLA RING'S STOP -- calibration status.RING_STOP_LANDING, state.rs `ring_pass`, `land_stun`.
//!
//! THE READING (client 16.635, parity r102, the oracle's il-mg-16635 set): every enemy an Evo Tesla's ring took that held a
//! target lost it on the ring's tick (69 of 69), held none through the stop's 500 ms (65 of 65) and held one again 10 ticks
//! after the ring (63 of 64), a new one where a nearer enemy stood; its attack clock was paused, not reset. The old arm,
//! buff_only, lands the stop as a buff alone: the unit stands and its clock pauses, but it keeps its target.
//!
//! THE SCENE: a blue Evo Tesla gone under; a red Knight held 2500 north of it, swinging at a blue Knight held 1400 east of
//! it; both topped up every tick. The Tesla comes up for the red Knight, and its ring takes it.
//!
//! PLANTS:
//!   * `ring_stop_buff_only` -- the new arm still lands the stop as a buff alone:
//!     `under_client16635_stun_the_ring_clears_the_target_for_its_stop` goes red.
//!     RUSTFLAGS='--cfg clash_plant="ring_stop_buff_only"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test ring_stop_landing
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, RingStopLanding};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A blue Evo Tesla put down at (9000, 11000) at level 11 under `arm` and left 40 ticks to deploy and go under; its id
/// and point (native).
fn tesla(arm: RingStopLanding) -> (BattleState, EntityId, (i32, i32)) {
    let mut cfg: BattleConfig = config();
    cfg.calib.ring_stop_landing = arm;
    cfg.decks = [vec!["Tesla".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Tesla_EV1", n(9000, 11000), None).expect("the Tesla");
    s.tick();
    let id = find_live(&s, Team::Blue, "Tesla_EV1")[0].id;
    for _ in 0..40 {
        s.tick();
    }
    let p = s.entity(id).expect("the Tesla").pos;
    (s, id, (p.x / K, p.y / K))
}

/// Per tick of the scene: whether the Tesla holds a target, whether the red Knight holds one, and the hitpoints the red
/// Knight lost on that tick.
fn run(arm: RingStopLanding) -> Vec<(bool, bool, i32)> {
    let (mut s, t, (x, y)) = tesla(arm);
    let (rp, bp) = (n(x, y + 2500), n(x + 1400, y + 2500));
    let red = s.scenario_spawn_now(Team::Red, "Knight", rp, None).expect("a red Knight");
    let blue = s.scenario_spawn_now(Team::Blue, "Knight", bp, None).expect("a blue Knight");
    let rtop = s.entity(red).expect("the red Knight").max_hp;
    let btop = s.entity(blue).expect("the blue Knight").max_hp;
    let mut out = Vec::new();
    for _ in 0..120 {
        assert!(s.debug_set_pos(red, rp));
        assert!(s.debug_set_pos(blue, bp));
        assert!(s.debug_set_hp(red, rtop));
        assert!(s.debug_set_hp(blue, btop));
        s.tick();
        let e = s.entity(red).expect("the red Knight held alive");
        out.push((s.entity(t).expect("the Tesla").target.is_some(), e.target.is_some(), rtop - e.hp));
    }
    out
}

/// Plant: ring_stop_buff_only.
#[test]
fn under_client16635_stun_the_ring_clears_the_target_for_its_stop() {
    let f = run(RingStopLanding::Client16635Stun);
    let up = f.iter().position(|r| r.0).expect("the Tesla comes up");
    let h = (up..f.len()).find(|&k| !f[k].1).expect("client16635_stun: the ring clears the red Knight's target");
    assert!(h > up && f[h - 1].1, "the red Knight held a target the tick before the ring: {:?}", &f[up..]);
    assert!(h <= up + 20, "the ring takes the red Knight 2500 out within 20 ticks of the pop-up: {:?}", &f[up..]);
    assert!(f[h].2 >= 148, "the target goes on the ring's own tick, its 148 landing then: {:?}", &f[up..]);
    assert!(f[h..h + 10].iter().all(|r| !r.1), "no target through the stop's 500 ms: {:?}", &f[h..]);
    assert!(f[h + 10].1, "a target again on the 11th tick, the stop over: {:?}", &f[h..]);
    // Vacuity: the old arm holds the red Knight through the same ring and leaves it its target.
    let old = run(RingStopLanding::BuffOnly);
    let up = old.iter().position(|r| r.0).expect("the Tesla comes up");
    assert!(old[up..up + 40].iter().all(|r| r.1), "buff_only: the red Knight keeps its target: {:?}", &old[up..]);
}

/// Since parity r102 for clients 16.402 and 16.635 (buff_only before it; client 15.535.29 keeps buff_only).
#[test]
fn the_shipped_arm_is_client16635_stun() {
    assert_eq!(
        royalesim::state::Calib::shipped().ring_stop_landing,
        royalesim::state::RingStopLanding::Client16635Stun
    );
    assert_eq!(config().calib.ring_stop_landing, royalesim::state::RingStopLanding::Client16635Stun);
}
