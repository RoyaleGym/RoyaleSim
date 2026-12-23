//! THE SPAWNER, AREA AND EVOLUTION ARMS SHIPPED FROM CLIENT 16.635'S BATTLES (RoyaleSim 0.1.73), and the tables they act on
//! (state.rs `Calib::older_tables_keep_their_area_arms`), beside tests/shipped_on_16635.rs's forty-one. Each key's own test file
//! pins what its arm does.
//!
//! WHAT IS PINNED: the ledger ships each key's new arm and keeps the one before it a candidate; a battle on the 16.635 table or
//! on a 17.456 one runs the new arm, or on a 17.456 table the arm its setup names for that key (client_arms.rs
//! `CLIENT_17456_MEASURED`: spawner.HIT_HOLD_START and spells.CAPTURE_DRAG since RoyaleSim 0.1.74); one on the 15.535.29 or
//! the 16.402 table plays the arm of before.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! area_arms_16635`): `older_tables_take_the_16635_arms` (state.rs `CardTable::follows_client_16635`) -- the older tables take
//! the new arms: `an_older_table_plays_the_arms_of_before` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable};
use std::collections::BTreeMap;

/// Each key, the value it ships, the one it shipped to RoyaleSim 0.1.72, and its `Calib` field.
const KEYS: [(&str, &str, &str, &str); 31] = [
    ("spawner.RELEASE_WATER_POINT", "client16635_x_plus_1", "client16635_kept_on_water", "release_water_point"),
    ("spawner.SPAWN_POINT_INSET", "client16635_250", "each_paths_own", "spawn_point_inset"),
    ("spawner.EVO_FURNACE_LAUNCH_POINT", "client16635_start_of_tick", "after_the_move", "evo_furnace_launch_point"),
    ("spawner.SPAWN_SPEED_READ", "client16635_interval_start_of_tick", "client16635_end_of_tick", "spawn_speed_read"),
    ("spawner.HIT_HOLD_START", "client16635_one_more_step", "holds_at_once", "spawner_hit_hold_start"),
    ("spawner.ICE_RELEASE_SPAWNER", "client16635_rows_held", "runs", "ice_release_spawner"),
    ("spawner.EVO_BARREL_BLOW_TICK", "client16635_with_the_units", "tick_after_the_units", "evo_barrel_blow_tick"),
    ("spawner.DEPLOYING_CHILD_FACING", "client16635_parents", "own_forward", "deploying_child_facing"),
    ("spells.WIND_END", "client16635_last_update_too", "span_alone", "wind_end"),
    ("spells.WIND_BOX", "client16635_strict_round", "inclusive_square", "wind_box"),
    ("spells.EVO_RAGE_PULSES", "client16635_after_the_moves", "a_tick_short", "evo_rage_pulses"),
    ("spells.EVO_RAGE_CLOCK", "client16635_free_tick_plus_2", "stands_while_held", "evo_rage_clock"),
    ("spells.AREA_NEWBORN", "client16635_unseen_until_next", "live_spawns_passed_by_pulses", "area_newborn"),
    ("spells.CIRCLE_REACH", "client16635_strict", "edge_taken", "circle_reach"),
    ("combat.CAGE_STRIKE_CLOCK", "client16635_hit_speed", "fixed_ticks", "cage_strike_clock"),
    ("combat.CAGE_CAPTIVE_SHOTS", "client16635_hidden_two_after_snap", "client15535_before_shots_hidden_after_snap", "cage_captive_shots"),
    ("combat.DEATH_BLAST_CROWN_REACH", "client16635_square_strict", "disc", "death_blast_crown_reach"),
    ("combat.THROW_LANDING_BLOW", "client16635_landing_plus_2_where_it_stands", "client16635_landing_plus_2", "throw_landing_blow"),
    ("spells.CAPTURE_DRAG", "client16635_eased_share", "fitted_shares", "capture_drag"),
    ("spells.CAPTURE_ON_STRIKE", "client16635_every_victim", "second_tick_alone", "capture_on_strike"),
    ("status.RAGE_GHOST_LAPSE", "client16635_six_ticks", "five_ticks", "rage_ghost_lapse"),
    ("targeting.GHOST_PAIR_HIDE", "client16635_idle_plus_one", "idle_from_birth", "ghost_pair_hide"),
    ("formation.MIRROR_STAGGER", "client16635_none", "as_played", "mirror_stagger"),
    ("spells.SOUL_REDRAWS", "client16635_five", "one", "soul_redraws"),
    ("status.QUEST_BAR", "client16635_keeps_overflow", "reset_at_fill", "quest_bar"),
    ("spells.SELECTOR_TIE_BREAK", "client16635_nearest_centre", "earliest_created", "selector_tie_break"),
    ("status.RING_STOP_LANDING", "client16635_load_runs_on_landing", "client16635_stun", "ring_stop_landing"),
    ("knockback.RAM_PUSH_FOOT", "client16635_from_push_centre", "ram_line", "ram_push_foot"),
    ("combat.WARP_DROPS_SHOTS", "client16635_first_step", "kept", "warp_drops_shots"),
    ("status.DAMAGE_REDUCTION_PASSES", "client16635_twice_for_areas_and_buffs", "once", "damage_reduction_passes"),
    ("status.DELEVEL_PULSE_AGE", "client16635_after_the_moves", "start_of_tick", "delevel_pulse_age"),
];

/// The fields of `KEYS` in a calibration, as a saved one spells them.
fn fields(c: &Calib) -> BTreeMap<&'static str, serde_json::Value> {
    let v = serde_json::to_value(c).expect("a calibration is JSON");
    KEYS.iter().map(|k| (k.3, v[k.3].clone())).collect()
}

/// The calibration with every key of `KEYS` at its new or its old arm.
fn at(new: bool) -> Calib {
    let o: BTreeMap<String, String> = KEYS.iter().map(|k| (k.0.to_string(), format!("{:?}", if new { k.1 } else { k.2 }))).collect();
    Calib::shipped_with_overrides(&o).expect("the arms load").0
}

/// `at(true)`, with the arm `client`'s setup names in place of the new one for any key of `KEYS` it names (client_arms.rs
/// `CLIENT_17456_MEASURED`).
fn at_new_under(client: &str) -> Calib {
    let mut o: BTreeMap<String, String> = KEYS.iter().map(|k| (k.0.to_string(), format!("{:?}", k.1))).collect();
    let arms = royalesim::client_arms::client_overrides(client).expect("the client");
    for k in KEYS {
        if let Some(v) = arms.get(k.0) {
            o.insert(k.0.to_string(), v.clone());
        }
    }
    Calib::shipped_with_overrides(&o).expect("the arms load").0
}

/// The fields a battle on `table` runs, built with every key at its new arm; None when the table is not in this checkout.
fn run_on(table: CardTable) -> Option<BTreeMap<&'static str, serde_json::Value>> {
    let db = match CardDb::load_table(table) {
        Ok(db) => db,
        Err(_) if table == CardTable::Client160402017Install => return None,
        Err(e) => panic!("{table:?}: {e}"),
    };
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = match table {
        CardTable::Client172612006 => calib_17456(),
        CardTable::Client172612006Dec07 => calib_17456_20261207(),
        _ => at(true),
    };
    cfg.calib.card_table = table;
    Some(fields(&BattleState::new(0, cfg).config().calib))
}

#[test]
fn the_ledger_ships_the_new_arms_and_keeps_the_old_ones() {
    let v: serde_json::Value = serde_json::from_str(royalesim::py::EMBEDDED_CALIBRATION_JSON).expect("the ledger is JSON");
    for (key, new, old, _) in KEYS {
        let (section, name) = key.split_once('.').expect("section.KEY");
        let e = &v[section][name];
        assert_eq!(e["value"], new, "{key}");
        assert!([new, old].iter().all(|a| e["candidates"].as_array().expect("its candidates").iter().any(|c| c == a)), "{key}: both are candidates");
    }
}

#[test]
fn a_battle_on_the_16635_table_or_a_newer_one_runs_the_new_arms() {
    let new = fields(&at(true));
    for (table, client) in [(CardTable::Client160635007Nov03, None), (CardTable::Client172612006, Some("17.456")), (CardTable::Client172612006Dec07, Some("17.456-20261207"))] {
        let want = client.map_or_else(|| new.clone(), |c| fields(&at_new_under(c)));
        assert_eq!(run_on(table).expect("the table"), want, "{table:?}");
    }
}

/// Plant: older_tables_take_the_16635_arms.
#[test]
fn an_older_table_plays_the_arms_of_before() {
    let old = fields(&at(false));
    for table in [CardTable::Client15535, CardTable::Client160402017Install] {
        if let Some(got) = run_on(table) {
            assert_eq!(got, old, "{table:?}");
        }
    }
}
