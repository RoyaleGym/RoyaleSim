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
//!   * `ring_stops_load_at_once` -- the new arm's victim still stands its load timer on the landing tick:
//!     `under_client16635_load_runs_on_landing_the_load_timer_runs_on_the_rings_tick` goes red.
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
}

/// client16635_stun since parity r102 for clients 16.402 and 16.635; client16635_load_runs_on_landing since RoyaleSim 0.1.73,
/// which plays as client16635_stun on the tables before 16.635.
#[test]
fn the_shipped_arm_is_client16635_load_runs_on_landing() {
    assert_eq!(royalesim::state::Calib::shipped().ring_stop_landing, RingStopLanding::Client16635LoadRunsOnLanding);
    assert_eq!(config().calib.ring_stop_landing, RingStopLanding::Client16635LoadRunsOnLanding);
}

/// Per tick of `run`'s scene on the calibration `cfg` carries: whether the red Knight holds a target, and its load timer.
fn loads(cfg: BattleConfig) -> Vec<(bool, i32)> {
    let mut cfg = cfg;
    cfg.decks = [vec!["Tesla".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Tesla_EV1", n(9000, 11000), None).expect("the Tesla");
    s.tick();
    let t = find_live(&s, Team::Blue, "Tesla_EV1")[0].id;
    for _ in 0..40 {
        s.tick();
    }
    let p = s.entity(t).expect("the Tesla").pos;
    let (x, y) = (p.x / K, p.y / K);
    let (rp, bp) = (n(x, y + 2500), n(x + 1400, y + 2500));
    let red = s.scenario_spawn_now(Team::Red, "Knight", rp, None).expect("a red Knight");
    let blue = s.scenario_spawn_now(Team::Blue, "Knight", bp, None).expect("a blue Knight");
    let (rtop, btop) = (s.entity(red).unwrap().max_hp, s.entity(blue).unwrap().max_hp);
    let mut out = Vec::new();
    for _ in 0..120 {
        assert!(s.debug_set_pos(red, rp));
        assert!(s.debug_set_pos(blue, bp));
        assert!(s.debug_set_hp(red, rtop));
        assert!(s.debug_set_hp(blue, btop));
        s.tick();
        let e = s.entity(red).expect("the red Knight held alive");
        out.push((e.target.is_some(), e.attack_load_ms));
    }
    out
}

/// status.RING_STOP_LANDING = client16635_load_runs_on_landing (recorded battles of client 16.635: 44 of 44 ring victims): on
/// the 16.635 table the red Knight's load timer runs a tick's 50 on the ring's tick H (the tick its target goes) and stands
/// from H + 1 through the stop; under client16635_stun (the 15.535.29 table, where the arm plays as it) it stands from H.
/// Plant: ring_stops_load_at_once.
#[test]
fn under_client16635_load_runs_on_landing_the_load_timer_runs_on_the_rings_tick() {
    let mut cfg = config();
    common::under_16635(&mut cfg);
    for (cfg, runs) in [(cfg, true), (config(), false)] {
        let f = loads(cfg);
        let h = (1..f.len()).find(|&k| f[k - 1].0 && !f[k].0).expect("the ring clears the red Knight's target");
        assert!(f[h - 1].1 >= 50, "the scene drifted: the load timer before the ring is {} (frames {:?})", f[h - 1].1, &f[h - 3..h + 3]);
        let want = if runs { f[h - 1].1 - 50 } else { f[h - 1].1 };
        assert_eq!(f[h].1, want, "runs {runs}: the load timer on the ring's tick (frames {:?})", &f[h - 3..h + 3]);
        assert!(f[h..h + 9].iter().all(|r| r.1 == want), "runs {runs}: it stands through the stop: {:?}", &f[h..h + 10]);
    }
}
