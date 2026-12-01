//! THE EVO FIRECRACKER'S FIREWORKS SCHEDULE -- calibration spells.FIREWORKS_SCHEDULE, spell.rs `attached_area`,
//! `fireworks_a_tick_later`.
//!
//! THE READING (client 16.635, parity r102, the oracle's il-mg-16635 set): the fireworks, the area the rocket leaves
//! where it lands and the one each spark leaves where its flight ends, first hang their buff (a slow and a damage over
//! time pulsing every 250 ms) on their sixth update, HitSpeed + a tick after they are made, so the first pulse falls on
//! the landing + 11 (39 of 42 damage runs a tick later than the engine's). The old arm, one_hit_speed, is client
//! 15.535.29's (sp-form-Firecracker-evo-s0): the first application one HitSpeed after, the first pulse on the landing + 10.
//!
//! THE SCENE: tests/evo_firecracker.rs's, at level 11 (12 a pulse): the form held at (9000, 12500) and a red Knight held
//! 5500 ahead of it, the rocket's target, standing in the rocket's fireworks.
//!
//! PLANTS:
//!   * `fireworks_a_tick_later_unread` -- the new arm's fireworks still first apply one HitSpeed after they are made:
//!     `under_client16635_a_tick_later_the_rockets_fireworks_first_pulse_on_the_landing_plus_eleven` and
//!     `under_one_hit_speed_the_rockets_fireworks_first_pulse_on_the_landing_plus_ten` (its arms-differ check) go red.
//!
//!     RUSTFLAGS='--cfg clash_plant="fireworks_a_tick_later_unread"' CARGO_TARGET_DIR=target/plant cargo test --profile
//!     gate --test fireworks_schedule
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, FireworksSchedule};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The scene under `arm`: (the landing frame, the Knight's first loss, the sparks'; the Knight's hitpoints frame by frame).
fn scene(arm: FireworksSchedule) -> (usize, Vec<i32>) {
    let mut cfg: BattleConfig = config();
    cfg.calib.fireworks_schedule = arm;
    cfg.decks = [vec!["Firecracker".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let (at, knight_at) = (n(9000, 12500), n(9000, 18000));
    s.spawn_unit(Team::Blue, "Firecracker_EV1", at, None).expect("the Firecracker");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("a red Knight");
    s.tick();
    let fc = find_live(&s, Team::Blue, "Firecracker_EV1").first().expect("the Firecracker").id;
    let top = s.entity(knight).expect("the Knight").max_hp;
    let (mut landed, mut h) = (None, Vec::new());
    for k in 0..400 {
        assert!(s.debug_set_pos(fc, at));
        assert!(s.debug_set_pos(knight, knight_at));
        s.tick();
        h.push(s.entity(knight).expect("the Knight").hp);
        if landed.is_none() && h[k] < top {
            landed = Some(k);
        }
        if landed.is_some_and(|l| k >= l + 100) {
            break;
        }
    }
    (landed.expect("the rocket landed by the Knight"), h)
}

/// The Knight's hitpoints through the landing + 50 (its next rocket comes 3000 ms on, so the only damage is the
/// fireworks'), checked against 12 a pulse from the landing + `first` and every 5 frames after.
fn pulses_from(l: usize, h: &[i32], first: usize, arm: &str) {
    let at_landing = h[l];
    for k in l..=l + 50 {
        let pulses = if k < l + first { 0 } else { ((k - l - first) / 5 + 1) as i32 };
        assert_eq!(h[k], at_landing - 12 * pulses, "{arm}: frame {k} (landed on {l}): {:?}", &h[l..=l + 50]);
    }
}

/// Plant: fireworks_a_tick_later_unread.
#[test]
fn under_client16635_a_tick_later_the_rockets_fireworks_first_pulse_on_the_landing_plus_eleven() {
    let (l, h) = scene(FireworksSchedule::Client16635ATickLater);
    pulses_from(l, &h, 11, "client16635_a_tick_later");
}

#[test]
fn under_one_hit_speed_the_rockets_fireworks_first_pulse_on_the_landing_plus_ten() {
    // Vacuity: the old arm, client 15.535.29's measured timing, a tick earlier on the same landing.
    let (l, h) = scene(FireworksSchedule::OneHitSpeed);
    pulses_from(l, &h, 10, "one_hit_speed");
    let (l_new, h_new) = scene(FireworksSchedule::Client16635ATickLater);
    assert_eq!(l_new, l, "the arm moves the fireworks, not the rocket's landing");
    assert_ne!(h_new[l + 10], h[l + 10], "the arms differ on the landing + 10");
}

/// Since parity r102 for clients 16.402 and 16.635 (one_hit_speed before it; client 15.535.29 keeps one_hit_speed).
#[test]
fn the_shipped_arm_is_client16635_a_tick_later() {
    assert_eq!(
        royalesim::state::Calib::shipped().fireworks_schedule,
        royalesim::state::FireworksSchedule::Client16635ATickLater
    );
    assert_eq!(config().calib.fireworks_schedule, royalesim::state::FireworksSchedule::Client16635ATickLater);
}
