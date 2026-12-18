//! formation.LINE_SIDE_MARGIN = client172612006_row_margin: the centre of a line (the Royal Hogs, the Royal Recruits) keeps off
//! its card's DeployWTileMargin outermost tile columns (formation.rs `off_sides`, `line_side_margin`).
//!
//! MEASURED on client 17.456 (parity r123): Royal Hogs tapped on x 1500, 16500 or 17500 are laid around 2500 or 15500, 7 of 7;
//! half_tile_off leaves them around the tap. Royal Recruits' margin is the one half_tile_off gives them.
//!
//! WHAT IS PINNED, on the 17.456 table, both seats:
//!   1. the Royal Hogs' inner end for taps on each of the four outermost columns and the next ones in;
//!   2. the Royal Recruits' is the same under both arms;
//!   3. the margin is keyed by the line's width, so no other line of the 17.456 tables may have the width of one of these;
//!   4. the arms read by their ledger names; the shipped value is half_tile_off.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="line_side_margin_unread"' CARGO_TARGET_DIR=target/plant cargo test --test
//! line_side_margin`): the new arm still lets the ends stand half a tile off: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, LineSideMargin};
use royalesim::Team;

const NEW: LineSideMargin = LineSideMargin::Client172612006RowMargin;
const OLD: LineSideMargin = LineSideMargin::HalfTileOff;

/// The members' x on their first frame, sorted, native.
fn line(card: &str, arm: LineSideMargin, team: Team, x: i32) -> Vec<i32> {
    let mut calib = calib_17456();
    calib.line_side_margin = arm;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let y = if team == Team::Blue { 13500 } else { 18500 };
    s.spawn_unit(team, card, Vec2::new(x * K, y * K), None).expect("the line");
    for _ in 0..40 {
        s.tick();
        let m = find_live(&s, team, card);
        if !m.is_empty() {
            let mut xs: Vec<i32> = m.iter().map(|e| e.pos.x / K).collect();
            xs.sort_unstable();
            return xs;
        }
    }
    panic!("{card}: no line");
}

/// (1) Plant: line_side_margin_unread. The line's inner end, which no neighbour's contact moves on its first frame.
#[test]
fn royal_hogs_keep_two_tile_columns_off_each_side() {
    for team in [Team::Blue, Team::Red] {
        for x in [14500, 15500, 16500, 17500] {
            let inner = |arm| line("RoyalHogs", arm, team, x)[0];
            let want = x.min(15500) - 1750;
            assert!((inner(NEW) - want).abs() <= 1, "{team:?} x {x}: {} for {want}", inner(NEW));
            // NOT VACUOUS: the old arm stays on the tap's own column at 16500
            if x == 16500 {
                assert!((inner(OLD) - 14750).abs() <= 1, "{team:?} x {x}: the old arm moved: {}", inner(OLD));
            }
        }
        for x in [500, 1500, 2500, 3500] {
            let inner = |arm| *line("RoyalHogs", arm, team, x).last().unwrap();
            let want = x.max(2500) + 1750;
            assert!((inner(NEW) - want).abs() <= 1, "{team:?} x {x}: {} for {want}", inner(NEW));
        }
    }
}

/// (2)
#[test]
fn the_royal_recruits_stand_where_they_stood() {
    for team in [Team::Blue, Team::Red] {
        for x in [2500, 5500, 6500, 8500, 9500, 11500, 12500, 15500] {
            assert_eq!(line("RoyalRecruits", NEW, team, x), line("RoyalRecruits", OLD, team, x), "{team:?} x {x}");
        }
    }
}

/// (3) Every card, evolution and hero form of both 17.456 tables with a SummonWidth: the cards of a width with a margin are the
/// ones whose rows set DeployWTileMargin to it, and no other width has one. A new line fails here until its row is read.
#[test]
fn no_other_line_shares_a_width_that_has_a_margin() {
    use royalesim::card::{EMBEDDED_CARDS_172612006_20261207_JSON, EMBEDDED_CARDS_172612006_JSON};
    use royalesim::formation::line_side_margin;
    let known = [(14000, 6, "RoyalRecruits"), (3500, 2, "RoyalHogs"), (17000, 4, "RoyalRecruits_Chess"), (17000, 4, "SkeletonWarriors_SpookyChess")];
    for text in [EMBEDDED_CARDS_172612006_JSON, EMBEDDED_CARDS_172612006_20261207_JSON] {
        let v: serde_json::Value = serde_json::from_str(text).expect("the table");
        let mut seen = 0;
        for part in ["cards", "evolutions", "hero_forms"] {
            for c in v[part].as_array().expect("a list of cards") {
                let Some(w) = c["summon_width_milli"].as_i64().filter(|w| *w != 0) else { continue };
                let name = c["name"].as_str().expect("a name");
                let base = name.strip_suffix("_EV1").or_else(|| name.strip_suffix("_hero")).unwrap_or(name);
                let want = known.iter().find(|k| k.2 == base).map(|k| {
                    assert_eq!(w, k.0, "{name}: its width moved");
                    k.1
                });
                assert_eq!(line_side_margin(w as i32), want, "{part} {name}: {w} wide");
                seen += 1;
            }
        }
        assert!(seen >= 6, "the tables' lines: {seen}");
    }
}

/// (4)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(LineSideMargin::from_calibration_name("client172612006_row_margin"), Some(NEW));
    assert_eq!(LineSideMargin::from_calibration_name("half_tile_off"), Some(OLD));
    assert_eq!(Calib::shipped().line_side_margin, NEW);
}
