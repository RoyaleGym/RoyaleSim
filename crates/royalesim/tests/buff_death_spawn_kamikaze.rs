//! status.BUFF_DEATH_SPAWN_KAMIKAZE = client16635_deleted_at_hit: a Kamikaze unit that ends by its own hit while cursed leaves
//! none of its curses' units (state.rs `phase_attack_for`'s kamikaze, `phase_reap`'s buff death spawn loop).
//!
//! THE EVIDENCE (the ledger has it): the reference engine for client 16.635; 2 of 2 cursed Electro Spirits on client 17.456.
//!
//! THE SCENE, on the 17.456 table: a Red spirit, held at its hitpoints, walks to a Blue Giant under a Blue Goblin Curse.
//!
//! WHAT IS PINNED:
//!   1. ending by its own hit it leaves no goblin under client16635_deleted_at_hit, one under spawns;
//!   2. killed on the same road under the curse it leaves one under both arms;
//!   3. the arms read by their ledger names; the shipped value is spawns;
//!   4. both 17.456 setups run client16635_deleted_at_hit (RoyaleSim 0.1.74: 5 of 5 recorded cursed spirits), and under the
//!      17.456 setup's own calibration, untouched, a cursed spirit that ends by its own hit leaves no goblin.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="kamikaze_keeps_curse"' CARGO_TARGET_DIR=target/plant cargo test --test
//! buff_death_spawn_kamikaze`): the new arm leaves the curse on it: (1) and (4) go red. client17456_measured_arms_dropped
//! (client_arms.rs `client_overrides`): the 17.456 setups run the ledger's spawns: (4) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, BuffDeathSpawnKamikaze, Calib, CardTable};
use royalesim::Team;

const NEW: BuffDeathSpawnKamikaze = BuffDeathSpawnKamikaze::Client16635DeletedAtHit;
const OLD: BuffDeathSpawnKamikaze = BuffDeathSpawnKamikaze::Spawns;

/// How many curse goblins `who` leaves, killed on tick `kill` or by its own hit.
fn goblins(arm: BuffDeathSpawnKamikaze, who: &str, kill: Option<u32>) -> usize {
    let mut calib = calib_17456();
    calib.buff_death_spawn_kamikaze = arm;
    goblins_under(calib, who, kill)
}

/// As `goblins`, under `calib` as given, on its own table.
fn goblins_under(calib: Calib, who: &str, kill: Option<u32>) -> usize {
    assert!(matches!(calib.card_table, CardTable::Client172612006 | CardTable::Client172612006Dec07), "{:?}", calib.card_table);
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(calib.card_table).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    let at = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let ids = s
        .scenario_spawn_batch(&[(Team::Blue, "Giant", at(9000, 20500), None), (Team::Red, who, at(9000, 25000), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (giant, spirit) = (ids[0], ids[1]);
    let (gmax, smax) = (s.entity(giant).expect("the Giant").max_hp, s.entity(spirit).expect("the spirit").max_hp);
    s.spawn_unit(Team::Blue, "GoblinCurse", at(9000, 23000), None).expect("cast the curse");
    for t in 0..110u32 {
        assert!(s.debug_set_pos(giant, at(9000, 20500)) && s.debug_set_hp(giant, gmax));
        if s.entity(spirit).is_some() {
            let hp = if kill == Some(t) { 1 } else { smax };
            assert!(s.debug_set_hp(spirit, hp));
            if kill == Some(t) {
                let p = s.entity(spirit).expect("the spirit").pos;
                s.spawn_unit(Team::Blue, "Zap", p, None).expect("the Zap");
            }
        }
        s.tick();
        if s.entity(spirit).is_none() {
            assert!(!kill.is_some_and(|k| t > k + 3), "{who}: the Zap missed");
            return s.entities().filter(|v| v.team == Team::Blue && v.card == "GoblinCurseGoblin").count();
        }
    }
    panic!("{who}: the scene drifted: it never ended");
}

/// (1) Plant: kamikaze_keeps_curse.
#[test]
fn a_cursed_spirit_that_ends_by_its_own_hit_leaves_no_goblin() {
    for who in ["FireSpirits", "IceSpirits"] {
        assert_eq!(goblins(OLD, who, None), 1, "{who}: the scene drifted: the spirit is not cursed as it ends");
        assert_eq!(goblins(NEW, who, None), 0, "{who}");
    }
}

/// (2)
#[test]
fn a_cursed_spirit_killed_on_its_way_leaves_one() {
    for arm in [OLD, NEW] {
        assert_eq!(goblins(arm, "FireSpirits", Some(8)), 1, "{arm:?}");
    }
}

/// (3)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(BuffDeathSpawnKamikaze::from_calibration_name("client16635_deleted_at_hit"), Some(NEW));
    assert_eq!(BuffDeathSpawnKamikaze::from_calibration_name("spawns"), Some(OLD));
    assert_eq!(Calib::shipped().buff_death_spawn_kamikaze, OLD);
}

/// (4) Plants: kamikaze_keeps_curse, client17456_measured_arms_dropped.
#[test]
fn both_17456_setups_take_the_curse_off_a_spirit_that_ends_by_its_own_hit() {
    for (name, c) in [("17.456", calib_17456()), ("17.456-20261207", calib_17456_20261207())] {
        assert_eq!(c.buff_death_spawn_kamikaze, NEW, "{name}");
        assert_eq!(goblins_under(c.clone(), "FireSpirits", None), 0, "{name}: ending by its own hit");
        assert_eq!(goblins_under(c, "FireSpirits", Some(8)), 1, "{name}: killed on its way");
    }
}
