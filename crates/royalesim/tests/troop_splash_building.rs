//! combat.TROOP_SPLASH_BUILDING_REACH = client172612006_square_strict: on the tables of client 16.635 and newer a unit's splash reaches an ordinary
//! building by its square, half-side its collision radius, strictly inside the splash's radius (combat.rs
//! `splash_passing_sq`), as a spell's area does (spells.BUILDING_SPELL_REACH).
//!
//! THE MEASUREMENTS, client 17.456: a Skeleton Dragon's splash of 1,500 landing at (11465, 8503) beside a Cannon at
//! (10500, 6500), radius 600, took its damage off it: 2,223 from its centre, past 2,100, and 1,450 from its square. A
//! Wizard's at (4318, 10306) beside a Cannon at (6500, 9500), 1,595 from its square, took nothing.
//!
//! THE SCENE: a blue Cannon on the recorded point, a blue Knight held where the recorded splash landed, a red Ice Wizard
//! (splash 1,500) held 4,000 to his right or above him, all topped up; what the Cannon loses on the tick the Knight takes the shot. WHAT IS
//! PINNED:
//!   1. at (11465, 8503) the Cannon loses the shot's damage under the new arm and only its own drain under disc;
//!   2. at (4318, 10306) it loses nothing but its drain under either;
//!   3. a blue Giant past the disc, and inside the square he would be were he a building, is spared: a troop keeps the disc;
//!   4. the ledger ships the new arm (RoyaleSim 0.1.73), and the older tables play it as disc.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! troop_splash_building`): troop_splash_building_disc -> (1) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, TroopSplashBuildingReach};
use royalesim::Team;

const NEW: TroopSplashBuildingReach = TroopSplashBuildingReach::Client172612006SquareStrict;
const OLD: TroopSplashBuildingReach = TroopSplashBuildingReach::Disc;
/// The most a Cannon drains in a tick at level 11 is well under this, and the Ice Wizard's shot well over it.
const DRAIN: i32 = 10;
/// Where the Ice Wizard stands from the Knight, who takes one step that way before the shot lands.
const RIGHT: (i32, i32) = (4000, 0);
const ABOVE: (i32, i32) = (0, 4000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The Knight on `at` takes the shot of an Ice Wizard held `from` him, a `beside` standing on `by`: (what the Knight lost, what it
/// lost) on the first such tick.
fn splash(table: CardTable, arm: TroopSplashBuildingReach, at: (i32, i32), from: (i32, i32), beside: &str, by: (i32, i32)) -> (i32, i32) {
    let wizard_at = (at.0 + from.0, at.1 + from.1);
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.troop_splash_building_reach = arm;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    let other = s.scenario_spawn_now(Team::Blue, beside, n(by), None).expect("the unit beside");
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", n(at), None).expect("the Knight");
    let wizard = s.scenario_spawn_now(Team::Red, "IceWizard", n(wizard_at), None).expect("the Ice Wizard");
    for _ in 0..150 {
        for (id, p) in [(other, by), (knight, at), (wizard, wizard_at)] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_hp(id, top) && s.debug_set_pos(id, n(p)));
        }
        let was = [knight, other].map(|id| s.entity(id).expect("held alive").hp);
        s.tick();
        let now = [knight, other].map(|id| s.entity(id).map_or(0, |e| e.hp));
        if now[0] < was[0] {
            return (was[0] - now[0], was[1] - now[1]);
        }
    }
    panic!("the scene drifted: no shot landed on the Knight");
}

/// (1) Plant: troop_splash_building_disc.
#[test]
fn a_splash_inside_a_buildings_square_takes_it_under_client172612006_square_strict() {
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let (hit, cannon) = splash(table, NEW, (11465, 8503), RIGHT, "Cannon", (10500, 6500));
        assert!(hit > 4 * DRAIN && (hit..=hit + DRAIN).contains(&cannon), "{table:?}: the Knight lost {hit}, the Cannon {cannon}");
        let (hit, cannon) = splash(table, OLD, (11465, 8503), RIGHT, "Cannon", (10500, 6500));
        assert!(hit > 4 * DRAIN && cannon <= DRAIN, "disc: the Knight lost {hit}, the Cannon {cannon}");
    }
}

/// (2)
#[test]
fn a_splash_outside_the_square_misses_it_under_both() {
    for arm in [NEW, OLD] {
        let (hit, cannon) = splash(CardTable::Client172612006, arm, (4318, 10306), ABOVE, "Cannon", (6500, 9500));
        assert!(hit > 4 * DRAIN && cannon <= DRAIN, "{arm:?}: the Knight lost {hit}, the Cannon {cannon}");
    }
}

/// (3)
#[test]
fn a_troop_keeps_the_disc() {
    // 2,546 off: past 1,500 + his 750, and 1,485 from the square he would be if he were a building.
    let (hit, other) = splash(CardTable::Client172612006, NEW, (11465, 8503), RIGHT, "Giant", (11465 - 1800, 8503 - 1800));
    assert!(hit > 4 * DRAIN && other == 0, "the Knight lost {hit}, the Giant {other}");
}

/// (4)
#[test]
fn the_ledger_ships_the_arm_and_the_older_tables_play_it_as_disc() {
    let mut c = Calib::shipped();
    assert_eq!(c.troop_splash_building_reach, NEW);
    assert!(c.splash_building_square());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.splash_building_square(), "{older:?}");
    }
    assert_eq!(TroopSplashBuildingReach::from_calibration_name("client172612006_square_strict"), Some(NEW));
}
