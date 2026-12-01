//! spells.CAPTURE_TARGETABILITY: whether an Evo Giant Snowball's captive that joined the ball is a target (state.rs
//! `phase_projectile`, after the SpellOut drain; target.rs `can_target` reads `acquirable_from`).
//!
//! THE MEASUREMENT (client 16.635, parity r102, the oracle's il-mg-16635 set; J the tick a captive is set on the ball's
//! point): every holder that held a captive on J - 1 and kept it in reach let it go on J + 2 (37 in 29 captures), none
//! later, and no target pointed at a captive from J + 2 to the ride's end. The engine's (targetable) holds it while in reach.
//!
//! THE SCENE: Blue's evolved Snowball on (4500, 9500), red Knight held 1,000 below the tap until the ball takes it, inside
//! Blue's left princess tower's reach through the whole ride (the ball rolls 4,000 up to (4500, 13500), 7,071 from the
//! tower). The frames read, after each tick: the ball's captive list (whether the Knight joined) and the tower's target.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! capture_targetability`):
//!   - capture_hide_unread -> `under_client16635_hidden_after_join_the_tower_lets_the_captive_go_on_the_join_plus_2` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, CaptureTargetability};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const TAP: (i32, i32) = (4500, 9500);

/// Under spells.CAPTURE_TARGETABILITY = `arm`: the frame index of the Knight's join (J) and, per frame from the play,
/// whether Blue's left princess tower targets the Knight and whether the ball still stands.
fn scene(arm: CaptureTargetability) -> (usize, Vec<(bool, bool)>) {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.capture_targetability = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let home = n(TAP.0, TAP.1 - 1000);
    let k: EntityId = s.scenario_spawn_now(Team::Red, "Knight", home, None).expect("a red Knight");
    let tower = s.tower_ids(Team::Blue)[1].expect("Blue's left princess tower");
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("a basic play");
        for _ in 0..30 {
            assert!(s.debug_set_pos(k, home));
            s.tick();
        }
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Snowball", n(TAP.0, TAP.1)).expect("the evolved play");
    let (mut join, mut frames, mut taken) = (None, Vec::new(), false);
    for f in 0..80 {
        if !taken {
            assert!(s.debug_set_pos(k, home));
        }
        s.tick();
        let ball = s.spells().iter().find_map(|sp| match &sp.motion {
            SpellMotion::CaptureRoll { age, captives, .. } => Some((*age, captives.iter().any(|c| c.id == k && c.joined))),
            _ => None,
        });
        taken |= ball.is_some_and(|b| b.0 >= 1);
        if join.is_none() && ball.is_some_and(|b| b.1) {
            join = Some(f);
        }
        let held = s.entity(tower).and_then(|e| e.target) == Some(k);
        frames.push((held, ball.is_some()));
    }
    (join.expect("the scene drifted: the Knight never joined the ball"), frames)
}

/// Plant: capture_hide_unread.
#[test]
fn under_client16635_hidden_after_join_the_tower_lets_the_captive_go_on_the_join_plus_2() {
    let (j, f) = scene(CaptureTargetability::Client16635HiddenAfterJoin);
    assert!(f[j].0 && f[j + 1].0, "client16635_hidden_after_join: the tower let the Knight go before the join + 2: {:?}", &f[j..j + 3]);
    let ride: Vec<bool> = f[j + 2..].iter().take_while(|x| x.1).map(|x| x.0).collect();
    assert!(ride.len() >= 3, "the scene drifted: the ride after the join + 2 is {} frames", ride.len());
    assert!(ride.iter().all(|h| !h), "client16635_hidden_after_join: the tower held the captive on its ride: {ride:?}");
    // NOT VACUOUS: the engine's arm keeps it on the join + 2 and later, in reach.
    let (j0, f0) = scene(CaptureTargetability::Targetable);
    assert!(f0[j0 + 2].0 && f0[j0 + 4].0, "targetable: the tower let the captive go: {:?}", &f0[j0..j0 + 5]);
}

/// Since parity r102 for clients 16.402 and 16.635 (targetable before it; client 15.535.29 keeps targetable).
#[test]
fn the_shipped_arm_is_client16635_hidden_after_join() {
    assert_eq!(
        royalesim::state::Calib::shipped().capture_targetability,
        royalesim::state::CaptureTargetability::Client16635HiddenAfterJoin
    );
    assert_eq!(config().calib.capture_targetability, royalesim::state::CaptureTargetability::Client16635HiddenAfterJoin);
}
