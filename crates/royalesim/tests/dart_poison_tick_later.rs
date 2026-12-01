//! combat.DART_POISON_PULSE = client16635_pulses_tick_later: an Evo Dart Goblin's poison area pulses a tick later than
//! under client15535_pulses_singleton (state.rs `poison_pass_for`, `poison_pulses`; card.rs `DartPoisonDef`).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set and Live's 16.635 battles; the ledger has
//! the rows): every poison loss lands a tick after client15535_pulses_singleton's, the first 26 ticks after the first
//! dart, and a unit held in reach still loses every 20 ticks.
//!
//! THE SCENES (tests/evo_dart_goblin.rs's, level 11): the form at (4000, 12500), blue's princess towers down, a red Golem
//! held 5000 ahead (his target, topped up); (a) a red Ice Golem held 1000 beside the Golem; (b) a red Knight held far off
//! and set 1,700 beside the Golem from the first dart + 7. WHAT IS PINNED:
//!   1. client16635_pulses_tick_later: the Ice Golem's first loss 26 ticks after the first dart, then every 20, where
//!      client15535_pulses_singleton (the old arm, the vacuity check) has 25;
//!   2. client16635_pulses_tick_later: the Knight entering on the first dart + 7 is taken on the area's pulse of + 11 and
//!      loses on + 31, where client15535_pulses_singleton takes it on + 10 and has + 30;
//!   3. the shipped arm is client15535_pulses_singleton.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! dart_poison_tick_later`):
//!   * `dart_pulse_on_time` -- the new arm's pulses stay on M + 5: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, DartPoisonPulse};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The form against a held Golem, blue's princess towers down, under `arm`.
fn scene(arm: DartPoisonPulse) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["BlowdartGoblin".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.dart_poison_pulse = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s
}

/// Scene (a): the Ice Golem's losses, as ticks from the first dart on the Golem.
fn neighbour_losses(arm: DartPoisonPulse) -> Vec<usize> {
    let mut s = scene(arm);
    let at = n(4000, 12500);
    s.spawn_unit(Team::Blue, "BlowdartGoblin_EV1", at, None).expect("the Dart Goblin");
    s.tick();
    let dg = find_live(&s, Team::Blue, "BlowdartGoblin_EV1").first().expect("the Dart Goblin").id;
    let (gat, iat) = (n(4000, 17500), n(5000, 17500));
    let g = s.scenario_spawn_now(Team::Red, "Golem", gat, None).expect("a red Golem");
    let ig = s.scenario_spawn_now(Team::Red, "IceGolemite", iat, None).expect("a red Ice Golem");
    let (mut first_dart, mut losses) = (None, Vec::new());
    for k in 0..300usize {
        assert!(s.debug_set_pos(dg, at) && s.debug_set_pos(g, gat) && s.debug_set_pos(ig, iat));
        let (gt, it) = (s.entity(g).expect("the Golem").max_hp, s.entity(ig).expect("the Ice Golem").max_hp);
        assert!(s.debug_set_hp(g, gt) && s.debug_set_hp(ig, it));
        s.tick();
        if first_dart.is_none() && s.entity(g).expect("the Golem").hp < gt {
            first_dart = Some(k);
        }
        if s.entity(ig).expect("the Ice Golem").hp < it {
            losses.push(k - first_dart.expect("a dart before the poison"));
        }
    }
    losses
}

/// Scene (b): the Knight's first loss, as ticks from the first dart, the Knight set beside the Golem from the first dart +
/// `enter` on.
fn knight_first_loss(arm: DartPoisonPulse, enter: usize) -> Option<usize> {
    let mut s = scene(arm);
    let at = n(4000, 12500);
    s.spawn_unit(Team::Blue, "BlowdartGoblin_EV1", at, None).expect("the Dart Goblin");
    s.tick();
    let dg = find_live(&s, Team::Blue, "BlowdartGoblin_EV1").first().expect("the Dart Goblin").id;
    let (gat, far, near) = (n(4000, 17500), n(14000, 27000), n(4000, 19200));
    let g = s.scenario_spawn_now(Team::Red, "Golem", gat, None).expect("a red Golem");
    let kn = s.scenario_spawn_now(Team::Red, "Knight", far, None).expect("a red Knight");
    let mut first_dart = None;
    for k in 0..300usize {
        let inside = first_dart.is_some_and(|d0| k >= d0 + enter);
        assert!(s.debug_set_pos(dg, at) && s.debug_set_pos(g, gat) && s.debug_set_pos(kn, if inside { near } else { far }));
        let gt = s.entity(g).expect("the Golem").max_hp;
        assert!(s.debug_set_hp(g, gt));
        let khp = s.entity(kn).expect("the Knight").hp;
        s.tick();
        if first_dart.is_none() && s.entity(g).expect("the Golem").hp < gt {
            first_dart = Some(k);
        }
        if inside && s.entity(kn).expect("the Knight").hp < khp {
            return Some(k - first_dart.expect("a dart"));
        }
    }
    None
}

/// (1) Plant: dart_pulse_on_time.
#[test]
fn under_client16635_pulses_tick_later_the_poison_lands_26_ticks_after_the_first_dart_then_every_20() {
    let new = neighbour_losses(DartPoisonPulse::Client16635PulsesTickLater);
    assert!(new.len() >= 8, "client16635_pulses_tick_later: poison on the neighbour: {new:?}");
    assert_eq!(new[0], 26, "client16635_pulses_tick_later: the first loss from the first dart: {new:?}");
    assert!(new.windows(2).all(|w| w[1] - w[0] == 20), "client16635_pulses_tick_later: every 20 ticks: {new:?}");
    let old = neighbour_losses(DartPoisonPulse::Client15535PulsesSingleton);
    assert_eq!(old.first(), Some(&25), "client15535_pulses_singleton: the first loss from the first dart: {old:?}");
}

/// (2) Plant: dart_pulse_on_time.
#[test]
fn under_client16635_pulses_tick_later_a_unit_entering_on_the_first_dart_plus_7_is_taken_a_tick_later() {
    assert_eq!(knight_first_loss(DartPoisonPulse::Client16635PulsesTickLater, 7), Some(31), "client16635_pulses_tick_later");
    assert_eq!(knight_first_loss(DartPoisonPulse::Client15535PulsesSingleton, 7), Some(30), "client15535_pulses_singleton");
}

/// Since parity r102 for clients 16.402 and 16.635 (client15535_pulses_singleton before it; client 15.535.29 keeps
/// client15535_pulses_singleton).
#[test]
fn the_shipped_arm_is_client16635_pulses_tick_later() {
    assert_eq!(
        royalesim::state::Calib::shipped().dart_poison_pulse,
        royalesim::state::DartPoisonPulse::Client16635PulsesTickLater
    );
    assert_eq!(config().calib.dart_poison_pulse, royalesim::state::DartPoisonPulse::Client16635PulsesTickLater);
}
