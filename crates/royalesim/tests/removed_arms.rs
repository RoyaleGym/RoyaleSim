//! THE ARMS THE ENGINE NO LONGER RUNS ARE REFUSED, BY NAME, ON BOTH WAYS IN (removed_arms.rs; state.rs `pick`,
//! `load_with`'s `snapshot_error`). The engine models client 16.635 alone: the older clients' arms are gone, and a battle
//! that names one is refused with an error that names the key, the arm, the release that removed it and the value that
//! remains, never run on another value in its place.
//!
//! WHAT IS PINNED, on charge.CHARGED_HIT_TIMING = first_attack_pass_no_windup (removed; client16402_after_a_charged_step
//! remains):
//!   1. a calibration override naming the arm is refused, the error naming all four;
//!   2. a saved battle whose calibration carries the arm's variant is refused at load, the error naming all four; and
//!      (2b) one saved before a removed arm's key was saved (its field missing, the old default) likewise;
//!   3. the table: every row's key is a ledger key, its remaining value is the ledger's shipped value, its arm is not one of
//!      the key's remaining candidates once its variant is gone, and no (key, arm) is listed twice.
//!
//! PLANTS: none. (1) and (2) fail as serde's or the loader's plain error without the table.
mod common;

use common::*;
use royalesim::removed_arms::{refusal, ARMS_REMOVED_IN, REMOVED_ARMS};
use royalesim::state::{BattleState, Calib};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "charge.CHARGED_HIT_TIMING";
const ARM: &str = "first_attack_pass_no_windup";
const VARIANT: &str = "FirstAttackPassNoWindup";
const REMAINING: &str = "client16402_after_a_charged_step";

fn names_all_four(e: &str) {
    for want in [KEY, ARM, ARMS_REMOVED_IN, REMAINING] {
        assert!(e.contains(want), "the refusal does not name {want:?}: {e}");
    }
}

/// (1)
#[test]
fn an_override_naming_a_removed_arm_is_refused_by_name() {
    let o: BTreeMap<String, String> = [(KEY.to_string(), format!("\"{ARM}\""))].into_iter().collect();
    let e = Calib::shipped_with_overrides(&o).expect_err("an override naming a removed arm loaded");
    names_all_four(&e);
    assert_eq!(refusal(KEY, ARM).as_deref().map(|r| e.contains(r)), Some(true), "the override's error is not the table's: {e}");
    // the value that remains loads
    let o: BTreeMap<String, String> = [(KEY.to_string(), format!("\"{REMAINING}\""))].into_iter().collect();
    Calib::shipped_with_overrides(&o).unwrap_or_else(|e| panic!("the remaining value does not load: {e}"));
}

/// (2)
#[test]
fn a_saved_battle_carrying_a_removed_arm_is_refused_by_name() {
    let mut s = BattleState::try_new(7, config()).expect("the battle");
    for _ in 0..5 {
        s.tick();
    }
    let blob = s.save();
    BattleState::load(&blob).unwrap_or_else(|e| panic!("the battle's own save does not load: {e}"));
    let mut v: serde_json::Value = serde_json::from_slice(&blob).expect("a save is JSON");
    let field = v["calib"].get_mut("charged_hit_timing").expect("the save carries charge.CHARGED_HIT_TIMING's field");
    assert!(field.is_string(), "the field is not a variant name: {field}");
    *field = serde_json::Value::String(VARIANT.to_string());
    let e = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect_err("a save carrying a removed arm loaded");
    names_all_four(&e);
}

/// (2b) a save made before collision.GUARD_PRESS_CONTACT was saved (the field missing: such a battle ran `pushed`, the
/// field's old default, since removed) is refused naming the key, that arm and the release.
#[test]
fn a_save_made_before_a_removed_arms_key_was_saved_is_refused_by_name() {
    let mut s = BattleState::try_new(7, config()).expect("the battle");
    s.tick();
    let mut v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a save is JSON");
    assert!(v["calib"].as_object_mut().expect("the calib").remove("guard_press_contact").is_some(), "the save has no guard_press_contact");
    let e = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect_err("a save missing a removed arm's field loaded");
    for want in ["collision.GUARD_PRESS_CONTACT", "pushed", ARMS_REMOVED_IN, "client16402_unpushed_attacking"] {
        assert!(e.contains(want), "the refusal does not name {want:?}: {e}");
    }
}

/// (3)
#[test]
fn every_removed_arm_names_a_ledger_key_and_its_shipped_value() {
    let ledger: serde_json::Value = serde_json::from_str(royalesim::py::EMBEDDED_CALIBRATION_JSON).expect("the ledger");
    let mut seen = BTreeSet::new();
    for r in REMOVED_ARMS {
        assert!(seen.insert((r.key, r.arm)), "{} = {} is listed twice", r.key, r.arm);
        let (sec, key) = r.key.split_once('.').expect("section.KEY");
        let entry = ledger.get(sec).and_then(|s| s.get(key)).unwrap_or_else(|| panic!("{} is not a ledger key", r.key));
        assert_eq!(entry["value"].as_str(), Some(r.remaining), "{}: the remaining value is not the shipped one", r.key);
        assert_ne!(r.arm, r.remaining, "{}: the shipped value is listed as removed", r.key);
    }
    // the collapsed ones: their arm has left the key's candidates
    let collapsed = [
        (KEY, ARM),
        ("pathfinding.LADDER_PLAN_SEGMENT", "client15535_plan_tick"),
        ("collision.ATTRACT_CONTACT_MEAN", "client15535_in_mean"),
        ("collision.GUARD_PRESS_CONTACT", "pushed"),
        ("collision.REROLL_RIDE_BODY", "held_body"),
        ("rider.OWN_AREA_BUFFS_WHILE_ATTACHED", "immune"),
        ("rider.MOUNT_BUFFS_ON_CLOCK", "own_buffs"),
        ("rider.OFFSET_DEGREE", "rounded"),
        ("transform.TOMB_MONSTER_STEP_SCOPE", "client15535_tomb_standing"),
        ("transform.SWITCH_TICK_WALK", "walks"),
        ("transform.BECAME_BUILDING_TARGET", "at_once"),
        ("pathfinding.HELD_PRESS_ROUTE", "client15535_replanned"),
        ("pathfinding.ICE_CUBE_REPLAN", "unarmed"),
        ("placement.ILLEGAL_TROOP_TAP", "client15535_clamp_to_legal_edge"),
        ("formation.STAGGER_WAIT", "client16402_untargetable_immovable"),
        ("hide.HELD_THROUGH_HIDE", "dropped"),
        ("formation.LINE_TERRITORY", "own_half"),
        ("formation.MEMBER_WATER_POINT", "nearest_passable_ground"),
        ("enchant.ON_BUFF_HOLD_CONTACT", "pushed"),
        ("hide.HIDING_DAMAGE_WINDOW", "shut_at_hide"),
        ("enchant.ON_BUFF_HOLD_WALK", "stands_in_reach"),
        ("formation.ARMY_GENERAL_CLAMP", "unclamped"),
        ("enchant.ON_BUFF_HOLD_ATTRACT", "pulled"),
        ("formation.GROUND_Y_CLAMP", "client16402_deploy_column_range"),
        ("enchant.PICK_REACH", "centre_start_of_tick_7550"),
        ("hide.TUNNEL_SHOT", "lands"),
        ("hide.DRILL_LINE_TEST", "post_hit_hitpoints"),
        ("hide.DRILL_DIG_POINT", "stays"),
        ("hide.LANE_SWITCH_UNDER_TICK", "first_step"),
        ("hide.DRILL_UNDER_HELD", "kept"),
        ("enchant.LAUNCH_TARGETS", "picked_at_look"),
        ("formation.LINE_KING_BACK_ROW", "client16402_open"),
        ("knockback.LADDER_END_ROUTE", "client15535_kept"),
        ("knockback.TROOP_DEATH_PUSHBACK", "client15535_ladder"),
        ("movement.CAST_HOLD_HEADING", "client15535_not_counted"),
        ("knockback.COMBO_STEP_OFFSET", "client15535_held_offset"),
        ("knockback.COMBO_PUSHBACK", "client15535_ladder_armed_at_hit"),
        ("movement.CHAIN_LANDED_BODY", "client15535_no_body_to_end"),
        ("movement.SPAWN_PATHFIND_MORPH_AREA", "at_surface"),
        ("knockback.GUARD_PUSH_ATTACK_RESET", "frozen"),
        ("movement.DEPLOY_WATER_EDGE", "every_deploying_unit"),
        ("movement.SPAWN_PATHFIND_SURFACE_CONTACT", "body_on_surface"),
        ("knockback.UPPERCUT_THROW_AIM", "own_king"),
        ("knockback.DASH_IMMUNE_PUSH", "pushed"),
        ("knockback.UPPERCUT_ROOT_WINDOW", "on_delay"),
        ("movement.DASH_STAND_HEADING", "counted"),
        ("knockback.PINGPONG_WAIT_RESET", "reset"),
        ("movement.JUMP_LANDING_CONTACT", "client_next_tick"),
        ("movement.FLY_DIRECT_PATHS", "read"),
        ("movement.LANE_SWITCH_FIRST_STEP_CONTACT", "tunnel"),
        ("knockback.CREATION_HIT_KNOCK", "next_tick"),
        ("movement.GROUNDED_FLIER_BODY", "air_layer"),
        ("knockback.CREATION_STEP_OFFSET", "unrotated"),
        ("spawner.CONTAINER_BURST_PUSH", "client15535_contact_push"),
        ("spawner.DEATH_RING_AXIS", "client15535_unit_heading"),
        ("spawner.EVO_COPY_TICK", "hit_tick"),
        ("spawner.EVO_BARREL_DROP_TICK", "client15535_fuse"),
        ("spawner.DEATH_BOMB_SPAWN_TIMING", "at_fuse_end"),
        ("spawner.SPAWN_POINT", "client_rounded_facing_degree"),
        ("spawner.AREA_SPAWN_FACING", "side_forward"),
        ("spawner.EVO_BARREL_EXTRA_AT_DEATH", "line_only"),
        ("spawner.EVO_WITCH_WAVE_SPAWN_SPEED", "tick_ms"),
        ("spawner.RELEASE_WATER_POINT", "nearest_passable_ground"),
        ("spawner.DEATH_SPAWN_BIRTH_TARGET", "none"),
        ("spawner.DESTROY_AT_LIMIT", "stays"),
        ("spawner.SPAWN_CHARACTER_WITH_DEPLOY", "spawned_deploy_time"),
        ("spawner.ICE_KILL_CUBE_TICK", "kill_plus_3"),
        ("spawner.ICE_CUBE_HERO_DEATH", "cube_comes"),
        ("spawner.DEATH_SLIDE_TARGET", "held_to_slide_end"),
        ("spawner.CONTAINER_SLIDE_END", "ring_point"),
        ("spawner.THROWN_UNIT_FIRST_UPDATE", "next_tick"),
        ("spawner.FIXED_RING_FACING", "forward"),
        ("spawner.SPAWN_SPEED_READ", "move_phase"),
        ("spawner.DEATH_PROJECTILE_WATER_POINT", "half_cell_centre"),
        ("spawner.ICE_KILL_LAUNCH", "counted"),
        ("spawner.TROOP_SLIDE_END", "ring_point"),
        ("status.ATTRACT_ONSET", "client_next_tick"),
        ("status.BUFF_DEATH_SPAWN_FIRST_UPDATE", "client15535_doomed_parent"),
        ("status.WARP_BACK_CLOAK", "with_the_trigger"),
        ("status.HIT_STUN_SPAN", "from_landing_tick"),
        ("status.AFTER_HITS_HEAL_PULSE", "frequency_less_tick"),
        ("status.IDLE_BUFF", "off_after_hit_while_attacking"),
        ("status.BUFF_DEATH_SPAWN_FACING", "own_side_forward"),
        ("status.DASH_IMMUNE_BUFFS", "landed"),
        ("status.STUN_CLEARS_TARGET", "client_cleared"),
        ("status.ICE_FIND_MARKS", "either_mark"),
        ("status.ICE_RELEASE_ATTACK", "with_the_walk"),
        ("status.ICE_RELEASE_TARGET", "with_the_walk"),
        ("status.ICE_FIND_OWN_MARK", "any_hero"),
        ("status.SHOT_AREA_ATTRACT_ONSET", "as_cast_area"),
        ("status.ICE_CUBE_ATTRACT", "unpulled"),
        ("status.ICE_RELEASE_WALK", "replans"),
        ("status.ICE_RELEASE_PRESS", "with_the_walk"),
        ("status.ATTRACT_VICTIM_ONSET", "same_tick"),
        ("status.CROWN_PULSE_SHARE", "pulse_percent"),
        ("status.RING_STOP_LANDING", "buff_only"),
        ("status.LIFT_DESCENT_STEP", "stands"),
        ("status.GUARD_PRESS_ATTRACT", "pulled"),
        ("status.LIFT_CAST_END_SHOT", "dropped"),
        ("targeting.KNOCKED_TARGET_HOLD", "client15535_sight_keep"),
        ("targeting.UPPERCUT_FLIGHT_TARGETABILITY", "client15535_airborne"),
        ("targeting.CHASE_RESCAN_PASS_OVER", "client15535_receding_or_behind"),
        ("targeting.LAUNCH_BEYOND_POSITION", "client15535_after_move"),
        ("targeting.SUMMON_LANE_FLIP_SCOPE", "every_summon"),
        ("targeting.THROW_PICK", "ground_troops_centre_in_radius"),
        ("targeting.DOOMED_ENCHANT_BONUS", "counted"),
        ("targeting.SNIPE_TOWER_FILTER", "filter_towers_column"),
        ("targeting.TOWER_HOLD_HIT_STARTED", "every_tick"),
        ("targeting.INVISIBILITY", "client_until_hit"),
        ("targeting.VARIABLE_DAMAGE_WALK_REACH", "client15535_no_own_radius_walking_every_row"),
        ("targeting.LEAP_TARGET_SCAN", "scans"),
        ("targeting.VARIABLE_DAMAGE_LADDER_WALK", "stands_after_ladder"),
        ("targeting.BUILDING_KEEP_REACH", "range_plus_extension"),
        ("targeting.VARIABLE_DAMAGE_IMMUNE_TARGET", "taken"),
        ("targeting.DASH_TARGET_SCAN", "scans"),
        ("targeting.DOOMED_HEAL_BUFF", "ignored"),
        ("targeting.CHASE_HOLD_BACKWARDS", "chase_limit"),
        ("targeting.SPAWNED_UNIT_ACQUIRE_DELAY", "client_8th_frame_action_buildings"),
        ("targeting.TAUNT_ENDS_WAIT", "waits"),
        ("targeting.LANE_SWITCH_TARGET", "rescans"),
        ("targeting.CONTAINER_RING_RANK", "none"),
        ("targeting.FALLEN_LANE_TOWER_PICK", "client16402_spawn_lane_king"),
        ("targeting.GHOST_PAIR_HIDDEN", "hit_window"),
        ("targeting.DOOMED_LIFETIME_TARGET", "doomed"),
        ("targeting.DOOMED_ETA", "steps"),
        ("spells.ATTACHED_AREA_TIMING", "first_ms_offset"),
        ("spells.PULSING_AREA_EFFECT", "hit_speed_offset"),
        ("spells.PULSING_AREA_LIFE", "life_exclusive"),
        ("spells.LIVE_SPAWN_AREA_BIRTH", "seen_on_birth_tick"),
        ("spells.STRIKE_TIE_BREAK", "earliest_created"),
        ("spells.STRIKE_REACH", "edge_within_radius_plus_170_now_and_next"),
        ("spells.ROLLING_HIT_SWEEP", "swept_prev_to_cur"),
        ("spells.ROLLING_SPARES_LEAPERS", "hits"),
        ("spells.ROLLING_HIT_SHAPE", "client15535_max_y_edge_open"),
        ("spells.ROLL_RELEASE_WATER_POINT", "nearest_passable_ground"),
        ("spells.LIVE_SPAWN_ROLL_BIRTH", "hit_on_birth_tick"),
        ("spells.EVO_BARREL_DECOY_POINTS", "mirrored_cast_own_formation"),
        ("spells.STRIKE_DUE", "clock_at_or_below_zero"),
        ("spells.DEPLOY_AREA_BIRTH_CONTACT", "pushed"),
        ("spells.CAPTURE_ROLL_STRIKES", "capture_tick_only"),
        ("spells.STRIKE_DASH_IMMUNE", "picked"),
        ("spells.CLONE_SLIDE_WATER", "settled"),
        ("spells.PULSE_EDGE", "inclusive"),
        ("spells.REROLL_HIDE_WINDOW", "at_trigger"),
        ("spells.DEPLOY_AREA_CHARACTER_FIRST_FRAME", "seen_on_creation_tick"),
        ("spells.SELECTOR_REACH", "radius_plus_target_radius"),
        ("spells.BARRAGE_LANDING_PHASE", "after_attack_before_move"),
        ("spells.CROWN_SQUARE_HALF_SIDE", "fixed_1000"),
        ("spells.REROLL_LOG_FIRST_HIT", "next_tick"),
        ("spells.FIREWORKS_SCHEDULE", "one_hit_speed"),
        ("spells.CAPTURE_TARGETABILITY", "targetable"),
        ("spells.RING_BUILDING_REACH", "radius_plus_target_radius"),
        ("combat.DEATH_DAMAGE_TICK", "client15535_death_tick"),
        ("combat.EVO_CHAIN_HOP_WAIT", "client15535_two_ticks"),
        ("combat.GUARD_CHARGE_STEP", "client15535_substeps_to_aim"),
        ("combat.DART_POISON_PULSE", "client15535_pulses_singleton"),
        ("combat.UPPERCUT_STAND", "client15535_until_load_100"),
        ("combat.WARP_HIDING", "client15535_first_step"),
        ("combat.EVO_CHAIN_HOP_FIRST_STEP", "client15535_shot_plus_two"),
        ("combat.LOAD_TIMER_TARGET_LOSS", "client15535_stands_while_held"),
        ("combat.WARP_LAW", "client15535_ladder"),
        ("combat.RETARGET_WAIT_WHILE_HELD", "client_paused"),
        ("combat.GUARD_CHARGE_IMMUNITY", "none"),
        ("combat.DASH_CHAIN_TARGETS", "troops"),
        ("combat.DASH_TRIGGER_BUILDING", "centre_plus_radius"),
        ("combat.CHAIN_HOP_DEAD_TARGET", "ends"),
        ("combat.GUARD_LANDING_HITS", "charge_steps_only"),
        ("combat.GUARD_PRESS_HOLD", "table_time"),
        ("combat.BUILDING_DEPLOY_LAST_TICK", "after_countdown"),
        ("combat.GUARD_BIRTH_POINT", "client15535_fixed_offset"),
        ("combat.GUARD_FREE_TICK", "free_on_arrival_plus_1"),
        ("combat.DASH_IMMUNE_HITS", "discarded"),
        ("combat.DASH_END_CONTACT", "end_tick_body"),
        ("combat.TETHER_MONSTER_GONE", "run_ends"),
        ("combat.FLAG_PRESS_WINDOW", "window_only"),
        ("combat.DASH_STAND_CONTACT", "pushed"),
        ("combat.DASH_STAND_RETARGET", "cancelled"),
        ("combat.SHIELD_TICK_SUM", "tick_sum"),
        ("combat.GUARD_LANDING_PUSH", "stops_at_arrival"),
        ("combat.CAGE_DEPLOY_TAKE", "on_deploy_end"),
        ("combat.CAGE_HOLD_START", "at_grab"),
        ("combat.EVO_KILL_HEAL", "buff_at_kill"),
        ("combat.LOST_TARGET_SHOT", "cancel"),
        ("combat.TOWER_TROOP_COOKING", "not_cooked"),
        ("combat.AREA_EFFECT_ON_HIT", "not_read"),
        ("combat.GUARD_WATER_LANDING", "in_water"),
        ("combat.RAMP_HOOK_RESET", "kept"),
        ("combat.RAMP_LEVEL_DROP", "with_the_count"),
        ("combat.DEATH_BLOW_VICTIM_POINT", "death_tick_reap"),
        ("combat.GUARD_BIRTH_PASS_THROUGH", "hit"),
        ("combat.DASH_KILL_RETARGET", "at_once"),
        ("combat.STRAIGHT_SHOT_RANGE_END", "gone_before_aim"),
        ("combat.GUARD_BIRTH_GOAL", "lane_tower"),
        ("combat.WARP_WALK_STEP", "warp_only"),
        ("combat.STRAIGHT_SHOT_BUILDING_REACH", "client15535_rounded_square"),
        ("combat.UPPERCUT_COUNT", "hits_and_dash_blows"),
        ("combat.GUARD_LANDING_AVOIDANCE", "scanned"),
        ("combat.LOAD_FIRST_HIT_HOLD", "held"),
        ("combat.PRESS_LOAD_TIMER", "zeroed"),
        ("combat.RAMP_KNOCK_RESET", "kept"),
        ("combat.WARP_STRIKE_REVEAL", "with_the_shot"),
        ("combat.WARP_PICK", "at_press"),
        ("combat.GUARD_LANDING_AREA", "hit"),
        ("combat.UPPERCUT_STAND_DASH", "runs"),
        ("combat.GUARD_CHARGE_BUILDINGS", "troops"),
        ("combat.DASH_START_CONTACT", "start_tick_body"),
        ("combat.HOOK_WATER_LANDING", "in_water"),
        ("combat.DASH_PUSHBACK", "client_ladder_from_landing"),
        ("combat.GUARD_CHARGE_LEAP", "hit"),
        ("combat.GOBLIN_MACHINE_ROCKET", "unbuilt"),
        ("combat.REFLECT_WHILE_HELD", "answers"),
        ("combat.HOOK_DRAG_SPEED", "constant_510"),
        ("combat.SHIELD_BREAK_RESETS_ATTACK", "kept"),
        ("combat.LOAD_FIRST_HIT_CORPSE_SWITCH", "kept_in_reach"),
        ("combat.GUARD_PUSH_REARM", "keep_faster"),
        ("combat.DASH_STAND_ATTACK", "attack_ends_stand"),
        ("combat.DASH_TARGET_DEATH", "ends"),
        ("combat.GUARD_KNOCKED_CHARGE", "charges"),
        ("combat.TROOP_SPLASH_CROWN_REACH", "disc"),
        ("combat.CUBE_LOSS_WAIT", "doomed_frees"),
        ("combat.PINGPONG_CLOCK", "ticks"),
        ("combat.DASH_STAND_CLOCK", "ticks"),
        ("combat.DASH_STAND_STUN_HOLD", "ends"),
        ("combat.DASH_STUN", "ends_where_it_stands"),
        ("combat.SURGE_SECOND_BOLT", "nearest_each_hit"),
        ("combat.SPIN_TARGETS", "troops"),
        ("combat.SPIN_CHAIN_END", "ends"),
        ("combat.SPIN_BLOWS", "after_move"),
        ("combat.SPIN_REACH_STEP", "stands"),
        ("combat.THROW_LANDING_BLOW", "landing_tick"),
        ("combat.SIEGE_END_TICK", "buff_end"),
        ("combat.DIRECT_NON_HOMING_SHOT", "follows_target"),
        ("combat.DEFLECT_CATCH", "flat_edge"),
        ("combat.GUARD_LANDING_STRAIGHT_SHOT", "met"),
        ("combat.KILL_HEAL_SIZE_LEVEL", "own_ladder_or_maximum"),
        ("combat.WARP_BACK_DASH_SIGHT", "kept"),
        ("combat.FAN_AIM_TURN", "exact_turn"),
        ("targeting.CHASE_HOLD_PAST_LIMIT", "client15535_troops_kept"),
        ("pathfinding.HERO_TOMB_DUMMY_OBSTACLE", "client15535_dummy_box"),
        ("knockback.UPPERCUT_FLIGHT_CONTACT", "client15535_out_of_pass"),
        ("knockback.RECOIL_ROUTE", "client15535_replanned"),
        ("knockback.LADDER_PATH_REQUEST", "client15535_on_ladder_goal_held"),
        ("combat.EVO_CHAIN_HOP_REACH", "client15535_strict"),
        ("match.TICK_ORDER", "client_sequential_strike"),
        ("movement.DYING_UNIT_VISIBILITY", "client_doomed_static"),
    ];
    for (k, a) in collapsed {
        let (sec, key) = k.split_once('.').unwrap();
        let cands = ledger[sec][key]["candidates"].as_array().expect("candidates");
        assert!(cands.iter().all(|c| c.as_str() != Some(a)), "{k}: the removed arm {a} is still a candidate");
    }
}
