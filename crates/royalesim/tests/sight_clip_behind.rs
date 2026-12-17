//! targeting.SIGHT_CLIP_BEHIND = client172612006_buildings_too: on the 17.456 tables a troop's scan passes over an ordinary
//! building that stands behind it, toward its own side, by more than SightRange + both radii - 1000 along y (target.rs
//! `building_clipped_behind`), as it does a troop (targeting.CHASE_RESCAN_PASS_OVER).
//!
//! THE MEASUREMENTS, client 17.456: a red Knight on (4201, 17457) walked on past the blue Evo Goblin Drill's building on
//! (3000, 23000), 5,543 behind it (the clip 5,500, both inside its round sight of 6,500); a blue Valkyrie with the other
//! side's building 5,374 behind her turned back for it. A building as far AHEAD was taken on 166 ticks.
//!
//! WHAT IS PINNED, one tick of each unit put down on its point with nothing else in sight:
//!   1. the Knight: no building under the new arm, the building under troops_only;
//!   2. the Valkyrie: the building under both; the Knight with the building 5,543 ahead of it: the same;
//!   3. on the 16.635 table the arm plays as troops_only, which the ledger ships.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! sight_clip_behind`): sight_clip_takes_buildings -> (1) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, SightClipBehind};
use royalesim::Team;

const NEW: SightClipBehind = SightClipBehind::Client172612006BuildingsToo;
const OLD: SightClipBehind = SightClipBehind::TroopsOnly;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Does `card` of `team` on `at` take the other side's Evo Goblin Drill building on `drill`, one tick after both are put down?
fn takes(table: CardTable, arm: SightClipBehind, team: Team, card: &str, at: (i32, i32), drill: (i32, i32)) -> bool {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.sight_clip_behind = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let b = s.scenario_spawn_now(team.other(), "units.GoblinDrill_EV1", n(drill), None).expect("the drill's building");
    let u = s.scenario_spawn_now(team, card, n(at), None).expect("the unit");
    s.tick();
    let e = s.entity(u).expect("the unit");
    assert!(e.target.is_none() || e.target == Some(b), "the scene drifted: {card} took {:?}", e.target);
    e.target == Some(b)
}

const KNIGHT: (i32, i32) = (4201, 17457);
const BEHIND: (i32, i32) = (3000, 23000);

/// (1) Plant: sight_clip_takes_buildings.
#[test]
fn a_knight_walks_on_past_a_building_5543_behind_it() {
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07] {
        assert!(!takes(table, NEW, Team::Red, "Knight", KNIGHT, BEHIND), "{table:?}");
        assert!(takes(table, OLD, Team::Red, "Knight", KNIGHT, BEHIND), "troops_only: the engine's Knight turns back");
    }
}

/// (2)
#[test]
fn a_building_nearer_behind_or_as_far_ahead_is_taken() {
    for arm in [NEW, OLD] {
        assert!(takes(CardTable::Client172612006, arm, Team::Blue, "Valkyrie", (4201, 14374), (3000, 9000)), "{arm:?}: 5,374 behind her");
        assert!(takes(CardTable::Client172612006, arm, Team::Red, "Knight", (4201, 17457), (3000, 17457 - 5543)), "{arm:?}: 5,543 ahead");
    }
}

/// (3)
#[test]
fn the_ledger_ships_the_arm_and_the_older_tables_play_it_as_troops_only() {
    let mut c = Calib::shipped();
    assert_eq!(c.sight_clip_behind, NEW);
    assert!(c.sight_clips_buildings());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.sight_clips_buildings(), "{older:?}");
    }
    assert_eq!(SightClipBehind::from_calibration_name("client172612006_buildings_too"), Some(NEW));
}
