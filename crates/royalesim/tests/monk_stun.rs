//! A STUNNED MONK'S SWING (combat.COMBO_STUN_RESTART = client16635_with_the_target; state.rs `combo_swing_lost`), on the 16.635
//! table.
//!
//! THE LAW, read on a frozen Monk of a recorded 16.635 battle and in the reference engine that replays it: as the hold takes his
//! target from him his swing is over, progress 0; he enters afresh after the hold, with the blow his combo had come to.
//!
//! WHAT IS PINNED: a Monk in the middle of his second swing at a Giant, struck by a Zappy. Under the new arm his progress is
//! what it was on the blow's tick, 0 from the next to the stun's end, and starts again below LoadTime + 50 after it; under paused
//! it stands and runs on. What ships, and the older table on the arm before.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="combo_stun_paused"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! monk_stun`): his swing runs on under the new arm too: the first test goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, ComboStunRestart};
use royalesim::Team;

const NEW: ComboStunRestart = ComboStunRestart::Client16635WithTheTarget;
const OLD: ComboStunRestart = ComboStunRestart::Paused;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The Monk's progress on the tick a Zappy's blow stuns him and on every tick to the third after the stun, the Zappy put down on tick
/// `wait` of the scene.
fn through_a_stun(arm: ComboStunRestart, wait: usize) -> Vec<i32> {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.combo_stun_restart = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    let (mp, gp, zp) = (n(9000, 10000), n(9000, 11500), n(9000, 14000));
    let monk = s.scenario_spawn_now(Team::Blue, "Monk", mp, None).expect("the Monk");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", gp, None).expect("the Giant");
    let mut zappy = None;
    for k in 0..200 {
        if k == wait {
            zappy = Some(s.scenario_spawn_now(Team::Red, "MiniSparkys", zp, None).expect("a Zappy"));
        }
        let hold = |s: &mut BattleState| {
            assert!(s.debug_set_pos(monk, mp) && s.debug_set_pos(giant, gp));
            if let Some(z) = zappy {
                assert!(s.debug_set_pos(z, zp));
            }
        };
        hold(&mut s);
        s.tick();
        if s.entity(monk).expect("the Monk").stun_ms > 0 {
            let mut out = vec![s.entity(monk).expect("the Monk").attack_ms];
            let mut after = 0;
            while after < 3 {
                hold(&mut s);
                s.tick();
                let e = s.entity(monk).expect("the Monk");
                after += usize::from(e.stun_ms <= 0);
                out.push(e.attack_ms);
            }
            return out;
        }
    }
    panic!("the scene drifted: the Monk was never stunned");
}

/// `through_a_stun` with the blow landing as late in a swing as any of the first 60 waits gives (under paused, which keeps the
/// progress the blow found), and that progress.
fn through_the_stun(arm: ComboStunRestart) -> (Vec<i32>, i32) {
    let found: Vec<i32> = (0..60).map(|w| through_a_stun(OLD, w)[0]).collect();
    let (wait, v) = found.iter().copied().enumerate().max_by_key(|(_, v)| *v).expect("waits");
    assert!(v >= 300, "the scene drifted: no blow lands late in a swing: {found:?}");
    (through_a_stun(arm, wait), v)
}

/// Plant: combo_stun_paused.
#[test]
fn a_stunned_monk_starts_his_swing_again() {
    let (new, v) = through_the_stun(NEW);
    let k = new.len();
    assert_eq!(new[0], v, "the blow's tick: {new:?}");
    assert!(new[1..k - 3].iter().all(|ms| *ms == 0), "client16635_with_the_target: {new:?}");
    assert!(new[k - 1] > 0 && new[k - 1] < v, "a fresh swing after the stun: {new:?}");
    let (old, _) = through_the_stun(OLD);
    assert!(old[1..old.len() - 3].iter().all(|ms| *ms == v), "paused: his progress stands through the hold: {old:?}");
}

#[test]
fn the_ledger_ships_client16635_with_the_target_and_the_older_table_pauses() {
    assert_eq!(Calib::shipped().combo_stun_restart, NEW);
    assert!(!BattleState::new(0, config()).config().calib.combo_restarts());
}
