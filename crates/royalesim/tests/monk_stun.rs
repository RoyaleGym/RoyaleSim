//! A STUNNED MONK'S SWING (combat.COMBO_STUN_RESTART = client16635_with_the_target; state.rs `combo_swing_lost`), on the 16.635
//! table.
//!
//! THE LAW, read on a frozen Monk of a recorded 16.635 battle and in the reference engine that replays it: as the hold takes his
//! target from him his swing is over, progress 0; he enters afresh after the hold, with the blow his combo had come to.
//!
//! WHAT IS PINNED: a Monk in the middle of his second swing at a Giant, struck by a Zappy's shot. Under the new arm his progress is
//! what it was on the shot's tick, 0 from the next to the stun's end, and starts again below LoadTime + 50 after it; under paused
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

/// The Monk's progress on the tick the shot stuns him and on every tick to the third after the stun.
fn through_the_stun(arm: ComboStunRestart) -> Vec<i32> {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.combo_stun_restart = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    let (mp, gp, zp) = (n(9000, 10000), n(9000, 11500), n(17000, 31000));
    let monk = s.scenario_spawn_now(Team::Blue, "Monk", mp, None).expect("the Monk");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", gp, None).expect("the Giant");
    let zappy = s.scenario_spawn_now(Team::Red, "MiniSparkys", zp, None).expect("a Zappy");
    let hold = |s: &mut BattleState| assert!(s.debug_set_pos(monk, mp) && s.debug_set_pos(giant, gp) && s.debug_set_pos(zappy, zp));
    for _ in 0..80 {
        hold(&mut s);
        s.tick();
        if s.entity(monk).expect("the Monk").attack_ms == 1100 {
            s.scenario_projectile_in_flight(zappy, Some(monk), mp, mp).expect("its shot");
            let (mut out, mut stunned) = (Vec::new(), false);
            for _ in 0..30 {
                hold(&mut s);
                s.tick();
                let e = s.entity(monk).expect("the Monk");
                if e.stun_ms > 0 {
                    stunned = true;
                }
                if stunned {
                    out.push(e.attack_ms);
                }
                if stunned && e.stun_ms <= 0 && out.len() > 3 {
                    for _ in 0..3 {
                        hold(&mut s);
                        s.tick();
                        out.push(s.entity(monk).expect("the Monk").attack_ms);
                    }
                    return out;
                }
            }
        }
    }
    panic!("the scene drifted: the Monk was never stunned in his swing");
}

/// Plant: combo_stun_paused.
#[test]
fn a_stunned_monk_starts_his_swing_again() {
    let new = through_the_stun(NEW);
    let k = new.len();
    assert!(new[0] >= 1100, "the shot's tick: {new:?}");
    assert!(new[1..k - 3].iter().all(|ms| *ms == 0), "client16635_with_the_target: {new:?}");
    assert!(new[k - 1] > 0 && new[k - 1] < 1100, "a fresh swing after the stun: {new:?}");
    let old = through_the_stun(OLD);
    assert!(old[1..].iter().all(|ms| *ms >= 1100), "paused: {old:?}");
}

#[test]
fn the_ledger_ships_client16635_with_the_target_and_the_older_table_pauses() {
    assert_eq!(Calib::shipped().combo_stun_restart, NEW);
    assert!(!BattleState::new(0, config()).config().calib.combo_restarts());
}
