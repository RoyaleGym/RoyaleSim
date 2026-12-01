//! formation.LINE_KING_BACK_ROW = client16635_second_row_members: a line (the Royal Recruits'; formation.rs `line_centre`,
//! `line_centre_client`) whose centre stands beside the king on the second row stays there, two of its members in the
//! king's columns (the members' king rule starts at LINE_KING_MEMBER_FLOOR_Y, the third row).
//!
//! THE EVIDENCE (the ledger has the rows): client 16.635, the oracle's il-mg-16635 set, side 1's Royal Recruits on
//! (11500, 30500): the six stood on y 30249 / 30749 (x 4500 to 17750), where client16402_open moves the line onto the back
//! row (y 31000). Recorded 16.635 ladder battles: 12 plays placed on own (6500 | 11500, 1500).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! line_second_row`):
//!   - line_second_row_closed -> `under_client16635_second_row_members_a_line_beside_the_king_stands_on_the_second_row`
//!     red (the new arm still keeps the members off the second row).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, LineKingBackRow};
use royalesim::Team;

/// A native point.
type Point = (i32, i32);

/// The members (x, y), native and sorted, of `team`'s Royal Recruits tapped on `tap` under `arm` (formation_preview).
fn members(arm: LineKingBackRow, team: Team, tap: Point) -> Vec<Point> {
    let mut cfg: BattleConfig = config();
    cfg.calib.line_king_back_row = arm;
    let s = BattleState::new(7, cfg);
    let ms = s.formation_preview(team, "RoyalRecruits", Vec2::new(tap.0 * K, tap.1 * K)).expect("the line");
    assert_eq!(ms.len(), 6, "six recruits");
    let mut out: Vec<Point> = ms.iter().map(|m| (m.1.x / K, m.1.y / K)).collect();
    out.sort();
    out
}

/// The line's centre as the measurements read it: the mean of its two middle members' x, of all six y.
fn centre(ms: &[Point]) -> Point {
    let mut xs: Vec<i32> = ms.iter().map(|m| m.0).collect();
    xs.sort();
    ((xs[2] + xs[3]) / 2, ms.iter().map(|m| m.1).sum::<i32>() / 6)
}

/// Plant: line_second_row_closed.
#[test]
fn under_client16635_second_row_members_a_line_beside_the_king_stands_on_the_second_row() {
    // side 0, the two second-row tiles the centre's king zone and the line's ends leave open
    for (tap, want) in [((6500, 1500), (6499, 1500)), ((11500, 1500), (11500, 1500))] {
        let new = members(LineKingBackRow::Client16635SecondRowMembers, Team::Blue, tap);
        assert_eq!(centre(&new), want, "client16635_second_row_members: the line stands on the tap {tap:?}: {new:?}");
        assert!(new.iter().all(|m| m.1 == 1250 || m.1 == 1750), "client16635_second_row_members: the six on y 1250 / 1750: {new:?}");
        // NOT VACUOUS: client16402_open moves the line off the second row (onto the back row)
        let old = members(LineKingBackRow::Client16402Open, Team::Blue, tap);
        assert!(centre(&old).1 < 1000, "client16402_open (the vacuity check): the line is moved onto the back row {tap:?}: {old:?}");
    }
    // side 1, the measured play: the six as the client laid them
    let want: [Point; 6] = [(4500, 30749), (7300, 30249), (10100, 30749), (12900, 30249), (15700, 30749), (17750, 30249)];
    let new = members(LineKingBackRow::Client16635SecondRowMembers, Team::Red, (11500, 30500));
    assert_eq!(new, want, "client16635_second_row_members: side 1 on (11500, 30500)");
    let old = members(LineKingBackRow::Client16402Open, Team::Red, (11500, 30500));
    assert!(old.iter().all(|m| m.1 == 31000), "client16402_open (the vacuity check): side 1 moved onto its back row: {old:?}");
}

/// The arm opens the second row alone: a line on the back row, above the king, or moved off a princess tower's rows
/// stands where client16402_open lays it.
#[test]
fn under_client16635_second_row_members_other_rows_stand_as_under_client16402_open() {
    for tap in [(9500, 500), (8500, 500), (2500, 3500), (4500, 3500), (13500, 3500), (17000, 3500), (9000, 4500), (6500, 4500), (9500, 8500), (9000, 7000)] {
        let new = members(LineKingBackRow::Client16635SecondRowMembers, Team::Blue, tap);
        let old = members(LineKingBackRow::Client16402Open, Team::Blue, tap);
        assert_eq!(new, old, "tap {tap:?}: the arms part off the second row");
    }
}

/// Since parity r102 for clients 16.402 and 16.635 (client16402_open before it; client 15.535.29 keeps
/// client16402_open).
#[test]
fn the_shipped_arm_is_client16635_second_row_members() {
    assert_eq!(
        royalesim::state::Calib::shipped().line_king_back_row,
        royalesim::state::LineKingBackRow::Client16635SecondRowMembers
    );
    assert_eq!(config().calib.line_king_back_row, royalesim::state::LineKingBackRow::Client16635SecondRowMembers);
}
