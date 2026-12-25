//! THE VALUES THE LEDGER SHIPS FROM CLIENT 16.635'S BATTLES (RoyaleSim 0.1.73), and the tables they act on. Thirty-nine keys
//! whose new arm 450 recorded 16.635 battles read; each key's own test file pins what its arm does. Two more ship a later arm
//! of that release (spawner.FIRST_STEP_DYING_CONTACT and targeting.NEWBORN_FIRST_TARGET: tests/births_in_hit_order.rs).
//!
//! WHAT IS PINNED:
//!   1. the ledger's value of each key is its new arm, and the arm before it stays a candidate;
//!   2. a battle on the 16.635 table or on a 17.456 one runs the new arm of every key;
//!   3. a battle on the 15.535.29 or the 16.402 table plays every key's arm of before, with the new one forced there by an
//!      override too: the keys of `KEYS` whose last column is false by `Calib::older_tables_keep_their_arms` as the battle is
//!      built, the eight others by their methods (`methods`), which ask `CardTable::shares_17456_arms`;
//!   4. a save of a battle on an older table, loaded, plays on as the battle does.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! shipped_on_16635`):
//!   * `gate_still_17456` (state.rs `CardTable::shares_17456_arms`) -- the eight methods stay shut on the 16.635 table: (2)
//!     goes red;
//!   * `older_tables_take_the_16635_arms` (state.rs `CardTable::follows_client_16635`) -- the older tables take the new arms:
//!     (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DashStandKnock};
use royalesim::Team;
use std::collections::BTreeMap;

/// Each key, the value it ships, the one it shipped to RoyaleSim 0.1.72, its `Calib` field, and whether a method gates it.
const KEYS: [(&str, &str, &str, &str, bool); 39] = [
    ("pathfinding.REPLAN_DROP_SEGMENT", "client172612006_frozen_at_plan", "frozen_at_step", "replan_drop_segment", false),
    ("spawner.SCHEDULED_UNIT_FIRST_UPDATE", "client172612006_start_of_tick", "client_creation_tick", "scheduled_unit_first_update", false),
    ("spawner.SPAWNED_FIRST_STEP", "client172612006_births_unseen", "client16402_same_tick", "spawned_first_step", true),
    ("spawner.LIFE_STATE_AIM_FILTER", "client172612006_acquirable", "every_enemy", "life_state_aim_filter", true),
    ("spawner.LIFE_STATE_AIM_ON_HOLD", "client172612006_lost", "kept", "life_state_aim_on_hold", false),
    ("spawner.DEATH_RING_DIRECTION", "client172612006_start_of_tick", "client15535_facing", "death_ring_direction", true),
    ("status.ICE_RELEASE_LOAD_TIMER", "client16635_held_next_tick", "runs", "ice_release_load_timer", false),
    ("status.ICE_RELEASE_WALK", "client16635_route_kept_fliers_too", "client16635_route_kept", "ice_release_walk", false),
    ("status.LEVEL_SET_PHASE", "client16635_after_hits", "status_phase", "level_set_phase", false),
    ("status.DAMAGE_MULTIPLIER_LAST_TICK", "client172612006_off", "counts", "damage_multiplier_last_tick", false),
    ("status.HIT_STUN_PRESS_START", "client172612006_before_the_hold", "waits_for_the_hold", "hit_stun_press_start", false),
    ("status.DEFLECT_TRIGGER_TICK", "client16635_last_partial_tick", "whole_ticks", "deflect_trigger_tick", false),
    ("targeting.PROJECTILE_HOLD_SCOPE", "client172612006_hit_started_buildings_too", "client_troop_in_attack", "projectile_hold_scope", true),
    ("targeting.SIGHT_CLIP_BEHIND", "client172612006_buildings_too", "troops_only", "sight_clip_behind", true),
    ("targeting.KEEP_TARGET_CAST_SEARCH", "client172612006_no_search", "searches", "keep_target_cast_search", false),
    ("combat.WARP_WALK_STEP", "client172612006_ordinary_walk", "client16402_walk_to_scanned_target", "warp_walk_step", false),
    ("combat.WARP_RETURN_FREE", "client172612006_ordinary_walk", "held", "warp_return_free", false),
    ("combat.TROOP_SPLASH_BUILDING_REACH", "client172612006_square_strict", "disc", "troop_splash_building_reach", true),
    ("combat.HIT_STARTED_FLAG", "client172612006_cleared_by_hit", "progress_alone", "hit_started_flag", true),
    ("combat.CHAIN_HOP_REACH", "client16635_strict", "inclusive", "chain_hop_reach", false),
    ("combat.RETARGET_WAIT_WHILE_HELD", "client172612006_hold_first_at_loss", "client16402_first_held_counts", "retarget_wait_while_held", false),
    ("combat.CAGE_CAPTIVE_DRAG", "client172612006_pull_centre", "pinned_fitted_shares", "cage_captive_drag", false),
    ("combat.COLLISION_HITS", "client16635_first_unit", "every_unit_in_reach", "collision_hits", false),
    ("combat.DEFLECT_RETURN_TOWER_SHARE", "client16635_tower_quarter", "whole", "deflect_return_tower_share", false),
    ("combat.SIEGE_ENTRY_PICK", "client172612006_again_on_new_target", "at_swing_start", "siege_entry_pick", false),
    ("combat.DASH_STAND_KNOCK", "client172612006_count_runs", "stand_ends", "dash_stand_knock", false),
    ("combat.SPIN_REACH_STEP", "client16635_one_more_chase_step", "client16635_one_more_step", "spin_reach_step", false),
    ("combat.LOST_TARGET_SHOT", "client172612006_kept_point", "client16402_point_first_attack_fires", "lost_target_shot", false),
    ("combat.GUARD_CHARGE_ATTRACT", "client16635_unpulled_in_charge", "pulled", "guard_charge_attract", false),
    ("spells.CAPTURE_ROLL_STRIKES", "client172612006_buffs_then_strikes", "client16402_rolling_strikes", "capture_roll_strikes", false),
    ("spells.REROLL_HOLD_END", "client16635_cast_end_clock", "held_to_landing", "reroll_hold_end", false),
    ("spells.AREA_SPAWNED_AREA_START", "client172612006_life_from_next_tick", "on_parent_first_update", "area_spawned_area_start", false),
    ("spells.ATTACHED_AREA_TIMING", "client172612006_every_tick_too", "client16402_offsetless_first_update", "attached_area_timing", false),
    ("spells.SPAWN_AREA_FIRST_PULSE", "client16402_two_ticks_later", "frequency_less_tick", "spawn_area_first_pulse", false),
    ("spells.BARRAGE_LANDING_PHASE", "client172612006_newborn_unseen", "client16635_before_attack", "barrage_landing_phase", false),
    ("rider.OFFSET_FACING", "client16635_after_attack", "tick_start", "rider_offset_facing", false),
    ("rider.DISMOUNT_POINT", "rider_position", "mount_position_plus_offset", "rider_dismount_point", false),
    ("hide.DRILL_PENDING_LINE", "client172612006_pending_damage_too", "hitpoints_alone", "drill_pending_line", true),
    ("formation.LINE_SIDE_MARGIN", "client172612006_row_margin", "half_tile_off", "line_side_margin", false),
];

/// The arms gated by a method, as the engine asks for them (targeting.PROJECTILE_HOLD_SCOPE's two).
fn methods(c: &Calib) -> [bool; 9] {
    [
        c.first_update_hides_births(),
        c.troop_hold_needs_hit_started(),
        c.building_hold_needs_hit_started(),
        c.life_aim_acquirable_only(),
        c.splash_building_square(),
        c.drill_reads_pending(),
        c.sight_clips_buildings(),
        c.hit_clears_started(),
        c.ring_keeps_attack_heading(),
    ]
}

/// The calibration with every key of `KEYS` at `value`, as a saved one spells it: field -> variant name.
fn fields(value: impl Fn(&(&'static str, &'static str, &'static str, &'static str, bool)) -> &'static str) -> BTreeMap<&'static str, serde_json::Value> {
    let o: BTreeMap<String, String> = KEYS.iter().map(|k| (k.0.to_string(), format!("{:?}", value(k)))).collect();
    let c = Calib::shipped_with_overrides(&o).expect("the arms load").0;
    let v = serde_json::to_value(&c).expect("a calibration is JSON");
    KEYS.iter().map(|k| (k.3, v[k.3].clone())).collect()
}

/// The calibration a battle on `table` runs, built from the ledger with every key of `KEYS` forced to its new arm.
fn run_on(table: CardTable) -> Option<BattleState> {
    let db = match CardDb::load_table(table) {
        Ok(db) => db,
        // The install-time 16.402 table is read from a checkout alone.
        Err(_) if table == CardTable::Client160402017Install => return None,
        Err(e) => panic!("{table:?}: {e}"),
    };
    let mut cfg = BattleConfig::with_cards(db);
    if table.is_client_17456() {
        cfg.calib = if table == CardTable::Client172612006 { calib_17456() } else { calib_17456_20261207() };
    } else {
        let o: BTreeMap<String, String> = KEYS.iter().map(|k| (k.0.to_string(), format!("{:?}", k.1))).collect();
        cfg.calib = Calib::shipped_with_overrides(&o).expect("the arms load").0;
        cfg.calib.card_table = table;
    }
    Some(BattleState::new(0, cfg))
}

/// (1)
#[test]
fn the_ledger_ships_the_new_arm_of_each_key_and_keeps_the_old_one_as_a_candidate() {
    let v: serde_json::Value = serde_json::from_str(royalesim::py::EMBEDDED_CALIBRATION_JSON).expect("the ledger is JSON");
    for (key, new, old, _, _) in KEYS {
        let (section, name) = key.split_once('.').expect("section.KEY");
        let e = &v[section][name];
        assert_eq!(e["value"], new, "{key}");
        for arm in [new, old] {
            assert!(e["candidates"].as_array().expect("its candidates").iter().any(|c| c == arm), "{key}: {arm} is a candidate");
        }
    }
}

/// (2) Plant: gate_still_17456.
#[test]
fn a_battle_on_the_16635_table_or_a_newer_one_runs_every_new_arm() {
    let new = fields(|k| k.1);
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let s = run_on(table).expect("the table");
        let c = &s.config().calib;
        let v = serde_json::to_value(c).expect("a calibration is JSON");
        for (key, _, _, field, _) in KEYS {
            // combat.DASH_STAND_KNOCK: the 17.456 setups name client172612006_count_runs_homes (RoyaleSim 0.1.75), the shipped arm
            // with the homing of an overdue dash on top (tests/dash_stand_knock.rs). A saved calibration spells it by its variant,
            // as `fields` reads every other key.
            let want = if table.is_client_17456() && key == "combat.DASH_STAND_KNOCK" {
                serde_json::to_value(DashStandKnock::from_calibration_name("client172612006_count_runs_homes").expect("the arm"))
                    .expect("an arm is JSON")
            } else {
                new[field].clone()
            };
            assert_eq!(v[field], want, "{table:?}: {key}");
        }
        assert_eq!(methods(c), [true; 9], "{table:?}: the arms gated by a method");
    }
}

/// (3) Plant: older_tables_take_the_16635_arms.
#[test]
fn a_battle_on_an_older_table_plays_every_key_as_before() {
    let (new, old) = (fields(|k| k.1), fields(|k| k.2));
    for (key, _, _, field, _) in KEYS {
        assert_ne!(new[field], old[field], "{key}: the two arms are one");
    }
    for table in [CardTable::Client15535, CardTable::Client160402017Install] {
        let Some(s) = run_on(table) else { continue };
        let c = &s.config().calib;
        let v = serde_json::to_value(c).expect("a calibration is JSON");
        for (key, _, _, field, by_method) in KEYS {
            assert!(by_method || v[field] == old[field], "{table:?}: {key} runs {} and not {}", v[field], old[field]);
        }
        assert_eq!(methods(c), [false; 9], "{table:?}: the arms gated by a method");
    }
}

/// (4)
#[test]
fn a_saved_battle_on_the_older_table_plays_on_as_it_did() {
    let mut s = run_on(CardTable::Client15535).expect("the 15.535.29 table");
    past_deploy_lockout(&mut s);
    for (team, card, x, y) in [(Team::Blue, "Knight", 350, 1200), (Team::Red, "Goblins", 350, 2000), (Team::Red, "Musketeer", 1450, 2100)] {
        s.spawn_unit(team, card, t(x, y), None).unwrap_or_else(|e| panic!("{card}: {e:?}"));
    }
    for _ in 0..60 {
        s.tick();
    }
    let mut l = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("the save does not load: {e}"));
    for k in 0..200 {
        assert_eq!(l.state_hash(), s.state_hash(), "apart {k} ticks after the load");
        s.tick();
        l.tick();
    }
}
