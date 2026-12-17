//! A CHASER'S SIGHT (targeting.CHASE_DROP_RANGE = client16635_behind_only, target.rs `clipped_behind`) and what keeps a target it
//! no longer finds (targeting.CHASE_HOLD_BACKWARDS = client16635_every_walker, target.rs `held_by_route`), on the 16.635 table.
//!
//! THE LAW, read on recorded 16.635 battles: a unit whose target is out of its attack's reach selects afresh on every tick among
//! the enemies in its round sight, SightRange + both radii between the centres, the one it holds like any other. One that
//! stands behind it, toward its own side, by more than that less 1000 along y is no candidate; one ahead is kept to the full
//! round sight however it moves (runners kept at dy 5779, 5880 and 8149, past their chasers' 5750, 5850 and 8000). With nobody
//! left the old target is kept only while the route stored for it led away from it, for shooters as for melee units; else the
//! unit turns to its tower on that tick (27 of 27).
//!
//! WHAT IS PINNED:
//!   1. a blue Knight keeps a Bowler that walks off ahead of him to dy 6750, his sight 5500 and both radii, and lets him go one
//!      unit on; client_sight_minus_1000 lets him go past 5750;
//!   2. the Bowler behind him is kept at 5750 and let go one unit on;
//!   3. a Bomber whose Knight stands past his round sight, no node of his route having led away, lets him go on that tick;
//!      client16402_backwards_path_stored_all holds him by the chase limit;
//!   4. a Bomber whose route went round by a bridge keeps his Knight on the first tick past his round sight and lets him go once
//!      a straight route is stored;
//!   5. the ledger ships both arms, and the two older tables play them as the arms before.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! chase_behind_only`): chase_drop_ahead_too -> (1) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, ChaseDropRange, ChaseHoldBackwards};
use royalesim::{EntityId, Team};

type P = (i32, i32);

fn n(p: P) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

const RANGE: ChaseDropRange = ChaseDropRange::Client16635BehindOnly;
const HOLD: ChaseHoldBackwards = ChaseHoldBackwards::Client16635EveryWalker;
const OLD_RANGE: ChaseDropRange = ChaseDropRange::ClientSightMinus1000;
const OLD_HOLD: ChaseHoldBackwards = ChaseHoldBackwards::Client16402BackwardsPathStoredAll;

/// Blue's `chaser`, held on `me`, and a red `runner` put on each of `spots` before a tick: for each, whether it holds it after.
/// The first spot is kept until it does.
fn held(range: ChaseDropRange, hold: ChaseHoldBackwards, chaser: &str, me: P, runner: &str, spots: &[P]) -> Vec<bool> {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.chase_drop_range = range;
    cfg.calib.chase_hold_backwards = hold;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for team in [Team::Blue, Team::Red] {
        for k in [1, 2] {
            s.scenario_set_tower_hp(team, k, 0).expect("a princess tower down");
        }
    }
    s.tick();
    let a = s.scenario_spawn_now(Team::Blue, chaser, n(me), None).expect("the chaser");
    let b = s.scenario_spawn_now(Team::Red, runner, n(spots[0]), None).expect("the runner");
    let step = |s: &mut BattleState, p: P| -> bool {
        for (id, at) in [(a, me), (b, p)] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_pos(id, n(at)) && s.debug_set_hp(id, top));
        }
        s.tick();
        s.entity(a).expect("the chaser").target == Some::<EntityId>(b)
    };
    // Taken, and walked after for a few ticks so a route to it stands.
    assert!((0..60).any(|_| step(&mut s, spots[0])), "the scene drifted: the {chaser} never took the {runner}");
    for _ in 0..4 {
        assert!(step(&mut s, spots[0]), "the scene drifted: the {chaser} lost the {runner} where it took it");
    }
    spots.iter().map(|p| step(&mut s, *p)).collect()
}

const ME: P = (9000, 8000);

/// (1) Plant: chase_drop_ahead_too.
#[test]
fn a_runner_ahead_is_kept_to_the_full_round_sight() {
    let spots: Vec<P> = [5600, 5760, 5900, 6750, 6751].iter().map(|dy| (ME.0, ME.1 + dy)).collect();
    assert_eq!(held(RANGE, HOLD, "Knight", ME, "Bowler", &spots), [true, true, true, true, false], "client16635_behind_only");
    assert!(!held(OLD_RANGE, OLD_HOLD, "Knight", ME, "Bowler", &spots)[1], "client_sight_minus_1000 lets a runner go past 5750");
}

/// (2)
#[test]
fn a_target_behind_is_let_go_past_sight_less_1000() {
    let me = (9000, 13500);
    let spots: Vec<P> = [5600, 5750, 5751].iter().map(|dy| (me.0, me.1 - dy)).collect();
    assert_eq!(held(RANGE, HOLD, "Knight", me, "Bowler", &spots), [true, true, false], "client16635_behind_only");
}

/// (3)
#[test]
fn a_shooter_lets_go_past_his_round_sight_on_a_straight_route() {
    // First 5,745 off, past his keep reach of 5,525, so he walks; then 6,507, past his round sight of 6,500, its dy 5,420 inside the
    // chase limit of 5,500.
    let spots = [(ME.0 + 3000, ME.1 + 4900), (ME.0 + 3600, ME.1 + 5420)];
    assert_eq!(held(RANGE, HOLD, "Bomber", ME, "Knight", &spots), [true, false], "client16635_every_walker");
    assert_eq!(held(OLD_RANGE, OLD_HOLD, "Bomber", ME, "Knight", &spots), [true, true], "client16402_backwards_path_stored_all: the chase limit");
}

/// (4)
#[test]
fn a_shooter_whose_route_went_round_by_the_bridge_keeps_its_target_past_round_sight() {
    let me = (9000, 14800);
    // 6,400 away straight across the river: no point of his bank is in reach of it, so his way goes by a bridge, whose near end is
    // some 7,700 from it. Then 6,685 away, past his round sight of 6,500, and the way to its reach runs along his bank.
    let far = (2800, 17300);
    let h = held(RANGE, HOLD, "Bomber", me, "Knight", &[(9000, 21200), far, far, far, far]);
    assert!(h[1], "client16635_every_walker: the route to it went backwards: {h:?}");
    assert!(!h[4], "client16635_every_walker: the straight route stored since does not: {h:?}");
}

/// (5)
#[test]
fn the_ledger_ships_both_arms_and_the_older_tables_play_the_ones_before() {
    assert_eq!(ChaseDropRange::from_calibration_name("client16635_behind_only"), Some(RANGE));
    assert_eq!(ChaseHoldBackwards::from_calibration_name("client16635_every_walker"), Some(HOLD));
    let c = Calib::shipped();
    assert_eq!((c.chase_drop_range, c.chase_hold_backwards), (RANGE, HOLD));
    for (table, want) in [(CardTable::Client160635007Nov03, (RANGE, HOLD)), (CardTable::Client15535, (OLD_RANGE, OLD_HOLD))] {
        let s = BattleState::new(0, BattleConfig::with_cards(CardDb::load_table(table).expect("the table")));
        let c = &s.config().calib;
        assert_eq!((c.chase_drop_range, c.chase_hold_backwards), want, "{table:?}");
    }
}
