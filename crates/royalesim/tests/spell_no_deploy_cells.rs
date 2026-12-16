//! placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS: whether a spell placed as a deploy that may stand on buildings (the Barbarian
//! Barrel, the Log, the Royal Delivery) is refused on its own half's tilemap NO_DEPLOY cells (state.rs `no_deploy_cells_open`,
//! `Calib::spell_no_deploy_cells_open`).
//!
//! THE LAW, measured on client 16.635: 52 of 52 Barbarian Barrels tapped on cells touching an own NO_DEPLOY cell (the king
//! block, the back-row edge strips, the river corners) were cast, each Barbarian released 4500 ahead of the tap; recorded
//! 17.456 battles show the same, 7 of 7 Barbarian Barrels and the one Log. Shipped since RoyaleSim 0.1.72 (scored on the
//! play path by outcome, with combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested, on recorded 16.635
//! battles), on the tables of client 16.635 and newer (`CardTable::follows_client_16635`).
//!
//! WHAT IS PINNED:
//!   1. on the 16.635 table under the ledger as shipped, and on both 17.456 tables under their client's arms, a Barbarian
//!      Barrel, a Log and a Royal Delivery tapped on their own NO_DEPLOY cells are taken on both seats; under refuse (the
//!      vacuity check) each is refused NO_DEPLOY; the Heal (CanPlaceOnBuildings false), water and the enemy half still
//!      refuse;
//!   2. on those three tables the barrel played from the king block rolls, and its Barbarian first stands 4500 ahead of the
//!      tap, for both seats: (8500, 4500) to (8500, 9000) and (8500, 30500) to (8500, 26000), as both clients show;
//!   3. the two older tables (15.535.29, the 16.402 install table) refuse every one of those taps NO_DEPLOY under the
//!      shipped arm, as under refuse;
//!   4. the ledger ships client16635_can_place_on_buildings and both arms read by their ledger names.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! spell_no_deploy_cells`):
//!   * `spell_no_deploy_cells_closed` -- the new arm still refuses those cells: (1) and (2) go red, (3) and (4) stay green.
//!   * `older_tables_take_the_16635_arms` (state.rs `CardTable::follows_client_16635`) -- the older tables open those cells
//!     under the shipped arm: (3) goes red, the rest stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, DeployError, SpellAsDeployNoDeployCells as A};
use royalesim::Team;

/// The hand is the first four: the three rolling spells and the Heal.
const DECK: [&str; 8] = ["BarbLog", "Log", "RoyalDelivery", "Heal", "Knight", "Archers", "Giant", "Musketeer"];
const ROLLING: [&str; 3] = ["BarbLog", "Log", "RoyalDelivery"];
/// The tables of client 16.635 and newer, and the two older ones.
const NEW: [CardTable; 3] = [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07];
const OLD: [CardTable; 2] = [CardTable::Client15535, CardTable::Client160402017Install];

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A battle on `table` past the opening lockout, both sides on 10 elixir, under the arm `arm` (`None`: the ledger's own
/// value). The 16.635 and 17.456 tables run their own client's calibration (`calib_for_table`); an older table runs the
/// shipped calibration on its own table (`BattleConfig::with_cards` names it), so the gate reads it.
fn battle(table: CardTable, arm: Option<A>) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let calib = if OLD.contains(&table) { BattleConfig::with_cards(db.clone()).calib } else { calib_for_table(&db) };
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    assert_eq!(cfg.calib.card_table, table, "the battle names its own table");
    if let Some(arm) = arm {
        cfg.calib.spell_as_deploy_no_deploy_cells = arm;
    }
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load on {table:?}: {e}"));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s
}

/// Blue's taps on own NO_DEPLOY cells (the king block's row, a river corner, the back edge strip) and Red's rotated twins.
const TAPS: [(Team, (i32, i32)); 6] =
    [(Team::Blue, (8500, 4500)), (Team::Blue, (500, 14500)), (Team::Blue, (2500, 500)), (Team::Red, (9500, 27500)), (Team::Red, (17500, 17500)), (Team::Red, (15500, 31500))];

/// (1) Plant: spell_no_deploy_cells_closed. placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS = client16635_can_place_on_buildings,
/// the ledger's value since RoyaleSim 0.1.72.
#[test]
fn as_shipped_a_rolling_spell_is_taken_on_its_own_no_deploy_cells() {
    for table in NEW {
        let old = battle(table, Some(A::Refuse));
        let new = battle(table, None);
        assert_eq!(new.config().calib.spell_as_deploy_no_deploy_cells, A::Client16635CanPlaceOnBuildings, "{table:?}: the ledger's own value");
        for (team, (x, y)) in TAPS {
            for card in ROLLING {
                assert_eq!(old.check_deploy(team, card, n(x, y)), Err(DeployError::NoDeploy), "{table:?}, refuse (the vacuity check): {team:?} {card} at ({x}, {y})");
                assert_eq!(new.check_deploy(team, card, n(x, y)), Ok(()), "{table:?} as shipped: {team:?} {card} at ({x}, {y})");
            }
            assert_eq!(new.check_deploy(team, "Heal", n(x, y)), Err(DeployError::NoDeploy), "{table:?}: the Heal keeps the NO_DEPLOY test: {team:?} at ({x}, {y})");
        }
        assert_eq!(new.check_deploy(Team::Blue, "BarbLog", n(8500, 16000)), Err(DeployError::Water), "{table:?}: water still refuses");
        assert_eq!(new.check_deploy(Team::Red, "BarbLog", n(9500, 16000)), Err(DeployError::Water), "{table:?}: water still refuses Red");
        assert_eq!(new.check_deploy(Team::Blue, "BarbLog", n(8500, 20500)), Err(DeployError::OutOfTerritory), "{table:?}: the enemy half still refuses");
    }
}

/// The play's result and the side's Barbarians on the first tick one stands, at most 80 ticks after a Barbarian Barrel
/// tapped on `at` on `table`, under `arm` (`None`: the ledger's own value).
fn rolled(table: CardTable, team: Team, at: (i32, i32), arm: Option<A>) -> (Result<Vec2, DeployError>, Vec<(i32, i32)>) {
    let mut s = battle(table, arm);
    let got = s.deploy(team, "BarbLog", n(at.0, at.1));
    let mut seen = Vec::new();
    for _ in 0..80 {
        s.tick();
        seen = s.entities().filter(|e| e.team == team && e.card.contains("Barbarian")).map(|e| (e.pos.x / K, e.pos.y / K)).collect();
        if !seen.is_empty() {
            break;
        }
    }
    (got, seen)
}

/// (2) Plant: spell_no_deploy_cells_closed. The barrel is played from the king block and its Barbarian stands 4500 ahead;
/// under refuse (the vacuity check) the play is refused and no Barbarian comes.
#[test]
fn as_shipped_the_barrel_rolls_from_the_king_block() {
    for table in NEW {
        for (team, tap, stands) in [(Team::Blue, (8500, 4500), (8500, 9000)), (Team::Red, (8500, 30500), (8500, 26000))] {
            let (got, seen) = rolled(table, team, tap, Some(A::Refuse));
            assert_eq!(got, Err(DeployError::NoDeploy), "{table:?} {team:?}, refuse (the vacuity check): the play");
            assert!(seen.is_empty(), "{table:?} {team:?}, refuse (the vacuity check): a Barbarian came {seen:?}");
            let (got, seen) = rolled(table, team, tap, None);
            assert!(got.is_ok(), "{table:?} {team:?} as shipped: the play was refused {got:?}");
            assert_eq!(seen, vec![stands], "{table:?} {team:?} as shipped: the Barbarian stands 4500 ahead of the tap");
        }
    }
}

/// (3) Plant: older_tables_take_the_16635_arms. The 15.535.29 and 16.402 tables refuse every one of those taps NO_DEPLOY
/// under the shipped arm, as under refuse.
#[test]
fn the_older_tables_keep_refusing_those_cells_under_the_shipped_arm() {
    for table in OLD {
        let shipped = battle(table, None);
        let old = battle(table, Some(A::Refuse));
        assert_eq!(shipped.config().calib.spell_as_deploy_no_deploy_cells, A::Client16635CanPlaceOnBuildings, "{table:?}: the ledger's value");
        for (team, (x, y)) in TAPS {
            for card in ROLLING {
                assert_eq!(shipped.check_deploy(team, card, n(x, y)), Err(DeployError::NoDeploy), "{table:?}, the shipped arm: {team:?} {card} at ({x}, {y})");
                assert_eq!(old.check_deploy(team, card, n(x, y)), Err(DeployError::NoDeploy), "{table:?}, refuse: {team:?} {card} at ({x}, {y})");
            }
        }
    }
}

/// (4) The ledger's own names, and the value it ships since RoyaleSim 0.1.72.
#[test]
fn the_ledger_ships_client16635_can_place_on_buildings() {
    assert_eq!(royalesim::state::Calib::shipped().spell_as_deploy_no_deploy_cells, A::Client16635CanPlaceOnBuildings);
    assert_eq!(A::from_calibration_name("client16635_can_place_on_buildings"), Some(A::Client16635CanPlaceOnBuildings));
    assert_eq!(A::from_calibration_name("refuse"), Some(A::Refuse));
}
