//! A UNIT ON THE ARENA'S CENTRE LINE (targeting.CENTRE_LANE_FRAME = client16635_least_dx_first_created; target.rs `default_tower`,
//! state.rs `creation_lane`), on the 16.635 table.
//!
//! THE LAW, read on recorded 16.635 battles and in the reference engine that replays them: with no enemy in sight a unit walks
//! for the enemy princess tower with the least distance in x, the one at x 3500 when it stands exactly between them, whichever
//! side it fights for. In its first 500 ms only the tower of the lane it was made in counts, and a unit made on x 9000 has the
//! right lane, for both sides too.
//!
//! WHAT IS PINNED, under the new arm and, for each, the old one's (own_frame_tie_left):
//!   1. a Knight of either side held on x 9000 past that window walks for the tower at x 3500; a red one went for x 14500;
//!   2. a Knight of either side made on x 9000 walks for x 14500 at once; a red one went for x 3500;
//!   3. beside targeting.FIRST_TOWER_PICK = client_spawn_lane_own_frame the new arm plays as the old one, so the seat-symmetric
//!      board stays one; what ships, and the older table on the old arm.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="centre_tie_own_left"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! centre_line`): the new arm still reads the line in the unit's own frame: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, CentreLaneFrame, FirstTowerPick};
use royalesim::Team;

const NEW: CentreLaneFrame = CentreLaneFrame::Client16635LeastDxFirstCreated;
const OLD: CentreLaneFrame = CentreLaneFrame::OwnFrameTieLeft;

/// The sign of the x a Knight of `team` takes from the centre line: made there at its side's back and held there for `held`
/// ticks, then let go for 12.
fn way(arm: CentreLaneFrame, first: FirstTowerPick, team: Team, held: usize) -> i32 {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.centre_lane_frame = arm;
    cfg.calib.first_tower_pick = first;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    let y = if team == Team::Blue { 9500 } else { 22500 };
    let at = Vec2::new(9000 * K, y * K);
    let knight = s.scenario_spawn_now(team, "Knight", at, None).expect("the Knight");
    for _ in 0..held {
        assert!(s.debug_set_pos(knight, at));
        s.tick();
    }
    if held > 0 {
        assert!(s.debug_set_pos(knight, at));
    }
    for _ in 0..12 {
        s.tick();
    }
    let x = s.entity(knight).expect("the Knight").pos.x / K;
    assert_ne!(x, 9000, "the scene drifted: the Knight never left the line");
    (x - 9000).signum()
}

/// Plant: centre_tie_own_left.
#[test]
fn a_unit_on_the_line_walks_for_the_tower_created_first() {
    let first = FirstTowerPick::ClientSpawnLane;
    for team in [Team::Blue, Team::Red] {
        assert_eq!(way(NEW, first, team, 14), -1, "{team:?}: x 3500 on a tie");
    }
    assert_eq!((way(OLD, first, Team::Blue, 14), way(OLD, first, Team::Red, 14)), (-1, 1), "own_frame_tie_left: each side's own left");
}

/// Plant: centre_tie_own_left.
#[test]
fn a_unit_made_on_the_line_has_the_right_lane() {
    let first = FirstTowerPick::ClientSpawnLane;
    for team in [Team::Blue, Team::Red] {
        assert_eq!(way(NEW, first, team, 0), 1, "{team:?}: the right lane's tower at once");
    }
    assert_eq!((way(OLD, first, Team::Blue, 0), way(OLD, first, Team::Red, 0)), (1, -1), "own_frame_tie_left: each side's own right");
}

#[test]
fn the_symmetric_setting_and_the_older_tables_keep_the_own_frame() {
    let own = FirstTowerPick::ClientSpawnLaneOwnFrame;
    for held in [0, 14] {
        for team in [Team::Blue, Team::Red] {
            assert_eq!(way(NEW, own, team, held), way(OLD, own, team, held), "{team:?}, held {held}");
        }
    }
    assert_eq!(Calib::shipped().centre_lane_frame, NEW);
    assert_eq!(BattleState::new(0, config()).config().calib.centre_lane_frame, OLD);
}
