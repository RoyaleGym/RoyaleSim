//! THE ARMS RoyaleSim NO LONGER RUNS: the older clients' mechanics, removed when the engine came to model the newest
//! client (16.635) alone, and the arms removed with later releases (`REMOVALS`: the release and the reason of each
//! group). Each row names its ledger key, the removed arm, the `Calib` field and enum variant that carried it, and the
//! value that remains (the shipped one). A battle that names a removed arm is refused, never run on another value in its
//! place, on both ways in:
//!   1. a calibration override, or a ledger, whose `section.KEY` names the arm (state.rs `pick`);
//!   2. a saved battle (`BattleState::save`) whose calibration carries the arm's variant (state.rs `load_with`,
//!      `saved_card_table`).
//!
//! The error names the key, the arm, the release that removed it and the value that remains (`refusal`); a save's ends
//! with the remedy a save has (`SAVE_ADVICE`), not an override's.

/// The release that removed the arms of `REMOVED_ARMS`.
pub const ARMS_REMOVED_IN: &str = "RoyaleSim 0.1.62";

/// The release that removed the arms of `REMOVED_ARMS_0_1_65`, `REFUTED_ARMS_0_1_65` and `REMOVED_CARD_TABLES`.
pub const ARMS_REMOVED_IN_0_1_65: &str = "RoyaleSim 0.1.65";

/// Why an older client's arm went, as its refusal says it.
const OLDER_CLIENT: &str = "it ran an older client's mechanics; the engine models client 16.635 only";

/// One removed arm.
#[derive(Clone, Copy, Debug)]
pub struct RemovedArm {
    /// The ledger key, `section.KEY`.
    pub key: &'static str,
    /// The removed arm's ledger name.
    pub arm: &'static str,
    /// The `Calib` field the key filled.
    pub field: &'static str,
    /// The removed enum variant's name, as a saved battle spells it.
    pub variant: &'static str,
    /// The value that remains (the shipped one).
    pub remaining: &'static str,
}

// BEGIN REMOVED_ARMS (tools/r104_removed_table.py)
pub const REMOVED_ARMS: &[RemovedArm] = &[
    RemovedArm { key: "charge.CHARGED_HIT_TIMING", arm: "first_attack_pass_no_windup", field: "charged_hit_timing", variant: "FirstAttackPassNoWindup", remaining: "client16402_after_a_charged_step" },
    RemovedArm { key: "collision.ATTRACT_CONTACT_MEAN", arm: "client15535_in_mean", field: "attract_contact_mean", variant: "Client15535InMean", remaining: "client16402_in_mean_uncapped" },
    RemovedArm { key: "collision.GUARD_PRESS_CONTACT", arm: "pushed", field: "guard_press_contact", variant: "Pushed", remaining: "client16402_unpushed_attacking" },
    RemovedArm { key: "collision.REROLL_RIDE_BODY", arm: "held_body", field: "reroll_ride_body", variant: "HeldBody", remaining: "client16402_no_body_ride_to_land_plus_1" },
    RemovedArm { key: "combat.AREA_EFFECT_ON_HIT", arm: "not_read", field: "area_effect_on_hit", variant: "NotRead", remaining: "client16402_cast_at_attacker" },
    RemovedArm { key: "combat.BUILDING_DEPLOY_LAST_TICK", arm: "after_countdown", field: "building_deploy_last_tick", variant: "AfterCountdown", remaining: "client16402_hiders_only" },
    RemovedArm { key: "combat.CAGE_DEPLOY_TAKE", arm: "on_deploy_end", field: "cage_deploy_take", variant: "OnDeployEnd", remaining: "client16402_after_deploy_tick" },
    RemovedArm { key: "combat.CAGE_HOLD_START", arm: "at_grab", field: "cage_hold_start", variant: "AtGrab", remaining: "client16402_take_plus_2" },
    RemovedArm { key: "combat.CHAIN_HOP_DEAD_TARGET", arm: "ends", field: "chain_hop_dead_target", variant: "Ends", remaining: "client16635_fired_shot_too" },
    RemovedArm { key: "combat.CUBE_LOSS_WAIT", arm: "doomed_frees", field: "cube_loss_wait", variant: "DoomedFrees", remaining: "client16635_cube_waits" },
    RemovedArm { key: "combat.DART_POISON_PULSE", arm: "client15535_pulses_singleton", field: "dart_poison_pulse", variant: "Client15535PulsesSingleton", remaining: "client16635_pulses_tick_later" },
    RemovedArm { key: "combat.DASH_CHAIN_TARGETS", arm: "troops", field: "dash_chain_targets", variant: "Troops", remaining: "client16402_ground_targetable" },
    RemovedArm { key: "combat.DASH_END_CONTACT", arm: "end_tick_body", field: "dash_end_contact", variant: "EndTickBody", remaining: "client16402_next_tick" },
    RemovedArm { key: "combat.DASH_IMMUNE_HITS", arm: "discarded", field: "dash_immune_hits", variant: "Discarded", remaining: "client16402_last_tick_lands_if_flying_at_guard_charge_start" },
    RemovedArm { key: "combat.DASH_KILL_RETARGET", arm: "at_once", field: "dash_kill_retarget", variant: "AtOnce", remaining: "client16402_after_the_dash" },
    RemovedArm { key: "combat.DASH_PUSHBACK", arm: "client_ladder_from_landing", field: "dash_pushback", variant: "ClientLadderFromLanding", remaining: "client16402_ladder_in_pass" },
    RemovedArm { key: "combat.DASH_STAND_ATTACK", arm: "attack_ends_stand", field: "dash_stand_attack", variant: "AttackEndsStand", remaining: "client16635_stand_holds_attack" },
    RemovedArm { key: "combat.DASH_STAND_CLOCK", arm: "ticks", field: "dash_stand_clock", variant: "Ticks", remaining: "client16635_hit_speed_scaled" },
    RemovedArm { key: "combat.DASH_STAND_CONTACT", arm: "pushed", field: "dash_stand_contact", variant: "Pushed", remaining: "client16402_unpushed" },
    RemovedArm { key: "combat.DASH_STAND_RETARGET", arm: "cancelled", field: "dash_stand_retarget", variant: "Cancelled", remaining: "client16402_kept_to_mark" },
    RemovedArm { key: "combat.DASH_STAND_STUN_HOLD", arm: "ends", field: "dash_stand_stun_hold", variant: "Ends", remaining: "client16635_stand_kept_while_held" },
    RemovedArm { key: "combat.DASH_START_CONTACT", arm: "start_tick_body", field: "dash_start_contact", variant: "StartTickBody", remaining: "client16402_out_from_start" },
    RemovedArm { key: "combat.DASH_STUN", arm: "ends_where_it_stands", field: "dash_stun", variant: "EndsWhereItStands", remaining: "client16635_flies_to_goal" },
    RemovedArm { key: "combat.DASH_TARGET_DEATH", arm: "ends", field: "dash_target_death", variant: "Ends", remaining: "client16635_half_step_end" },
    RemovedArm { key: "combat.DASH_TRIGGER_BUILDING", arm: "centre_plus_radius", field: "dash_trigger_building", variant: "CentrePlusRadius", remaining: "client16402_square" },
    RemovedArm { key: "combat.DEATH_BLOW_VICTIM_POINT", arm: "death_tick_reap", field: "death_blow_victim_point", variant: "DeathTickReap", remaining: "client16402_landing_tick" },
    RemovedArm { key: "combat.DEATH_DAMAGE_TICK", arm: "client15535_death_tick", field: "death_damage_tick", variant: "Client15535DeathTick", remaining: "next_tick" },
    RemovedArm { key: "combat.DEFLECT_CATCH", arm: "flat_edge", field: "deflect_catch", variant: "FlatEdge", remaining: "client16635_flight_height" },
    RemovedArm { key: "combat.DIRECT_NON_HOMING_SHOT", arm: "follows_target", field: "direct_non_homing_shot", variant: "FollowsTarget", remaining: "client16635_fixed_past_target" },
    RemovedArm { key: "combat.EVO_CHAIN_HOP_FIRST_STEP", arm: "client15535_shot_plus_two", field: "evo_chain_hop_first_step", variant: "Client15535ShotPlusTwo", remaining: "client15535_creation_tick" },
    RemovedArm { key: "combat.EVO_CHAIN_HOP_REACH", arm: "client15535_strict", field: "evo_chain_hop_reach", variant: "Client15535Strict", remaining: "inclusive" },
    RemovedArm { key: "combat.EVO_CHAIN_HOP_WAIT", arm: "client15535_two_ticks", field: "evo_chain_hop_wait", variant: "Client15535TwoTicks", remaining: "client16402_every_hop" },
    RemovedArm { key: "combat.EVO_KILL_HEAL", arm: "buff_at_kill", field: "evo_kill_heal", variant: "BuffAtKill", remaining: "client16402_flight_overheal" },
    RemovedArm { key: "combat.FAN_AIM_TURN", arm: "exact_turn", field: "fan_aim_turn", variant: "ExactTurn", remaining: "client16635_table_turn" },
    RemovedArm { key: "combat.FLAG_PRESS_WINDOW", arm: "window_only", field: "flag_press_window", variant: "WindowOnly", remaining: "client16402_through_fade_with_tomb" },
    RemovedArm { key: "combat.GOBLIN_MACHINE_ROCKET", arm: "unbuilt", field: "goblin_machine_rocket", variant: "Unbuilt", remaining: "client16402_indicator_attack" },
    RemovedArm { key: "combat.GUARD_BIRTH_GOAL", arm: "lane_tower", field: "guard_birth_goal", variant: "LaneTower", remaining: "client16402_nearest_in_sight" },
    RemovedArm { key: "combat.GUARD_BIRTH_PASS_THROUGH", arm: "hit", field: "guard_birth_pass_through", variant: "Hit", remaining: "client16402_passed_over" },
    RemovedArm { key: "combat.GUARD_BIRTH_POINT", arm: "client15535_fixed_offset", field: "guard_birth_point", variant: "Client15535FixedOffset", remaining: "client16402_behind_2000_first_step" },
    RemovedArm { key: "combat.GUARD_CHARGE_BUILDINGS", arm: "troops", field: "guard_charge_buildings", variant: "Troops", remaining: "client16402_buildings_hit" },
    RemovedArm { key: "combat.GUARD_CHARGE_IMMUNITY", arm: "none", field: "guard_charge_immunity", variant: "None", remaining: "client16402_through_last_dash_plus_1" },
    RemovedArm { key: "combat.GUARD_CHARGE_LEAP", arm: "hit", field: "guard_charge_leap", variant: "Hit", remaining: "client16402_passes_over_leap" },
    RemovedArm { key: "combat.GUARD_CHARGE_STEP", arm: "client15535_substeps_to_aim", field: "guard_charge_step", variant: "Client15535SubstepsToAim", remaining: "client16402_cell_aim" },
    RemovedArm { key: "combat.GUARD_FREE_TICK", arm: "free_on_arrival_plus_1", field: "guard_free_tick", variant: "FreeOnArrivalPlus1", remaining: "client16402_held_through_arrival_plus_1" },
    RemovedArm { key: "combat.GUARD_KNOCKED_CHARGE", arm: "charges", field: "guard_knocked_charge", variant: "Charges", remaining: "client16635_lands_after_ladder" },
    RemovedArm { key: "combat.GUARD_LANDING_AREA", arm: "hit", field: "guard_landing_area", variant: "Hit", remaining: "client16402_bodiless_passed_over" },
    RemovedArm { key: "combat.GUARD_LANDING_AVOIDANCE", arm: "scanned", field: "guard_landing_avoidance", variant: "Scanned", remaining: "client16402_unscanned_bodiless" },
    RemovedArm { key: "combat.GUARD_LANDING_HITS", arm: "charge_steps_only", field: "guard_landing_hits", variant: "ChargeStepsOnly", remaining: "client16402_through_landing_ticks" },
    RemovedArm { key: "combat.GUARD_LANDING_PUSH", arm: "stops_at_arrival", field: "guard_landing_push", variant: "StopsAtArrival", remaining: "client16402_through_landing_ticks" },
    RemovedArm { key: "combat.GUARD_LANDING_STRAIGHT_SHOT", arm: "met", field: "guard_landing_straight_shot", variant: "Met", remaining: "client16635_bodiless_passed_over" },
    RemovedArm { key: "combat.GUARD_PRESS_HOLD", arm: "table_time", field: "guard_press_hold", variant: "TableTime", remaining: "client16402_three_ticks_longer" },
    RemovedArm { key: "combat.GUARD_PUSH_REARM", arm: "keep_faster", field: "guard_push_rearm", variant: "KeepFaster", remaining: "client16635_latest_replaces" },
    RemovedArm { key: "combat.GUARD_WATER_LANDING", arm: "in_water", field: "guard_water_landing", variant: "InWater", remaining: "client16402_nearest_land_lattice" },
    RemovedArm { key: "combat.HOOK_DRAG_SPEED", arm: "constant_510", field: "hook_drag_speed", variant: "Constant510", remaining: "client16402_victim_speed_floor_60" },
    RemovedArm { key: "combat.HOOK_WATER_LANDING", arm: "in_water", field: "hook_water_landing", variant: "InWater", remaining: "client16402_nearest_land_lattice" },
    RemovedArm { key: "combat.KILL_HEAL_SIZE_LEVEL", arm: "own_ladder_or_maximum", field: "kill_heal_size_level", variant: "OwnLadderOrMaximum", remaining: "client16635_common_ladder" },
    RemovedArm { key: "combat.LOAD_FIRST_HIT_CORPSE_SWITCH", arm: "kept_in_reach", field: "load_first_hit_corpse_switch", variant: "KeptInReach", remaining: "client16635_refund_and_reenter" },
    RemovedArm { key: "combat.LOAD_FIRST_HIT_HOLD", arm: "held", field: "load_first_hit_hold", variant: "Held", remaining: "client16402_hold_recharges" },
    RemovedArm { key: "combat.LOAD_TIMER_TARGET_LOSS", arm: "client15535_stands_while_held", field: "load_timer_target_loss", variant: "Client15535StandsWhileHeld", remaining: "client16402_hit_hold_lag" },
    RemovedArm { key: "combat.LOST_TARGET_SHOT", arm: "cancel", field: "lost_target_shot", variant: "Cancel", remaining: "client172612006_kept_point" },
    RemovedArm { key: "combat.PINGPONG_CLOCK", arm: "ticks", field: "pingpong_clock", variant: "Ticks", remaining: "client16635_thrower_hit_speed" },
    RemovedArm { key: "combat.PRESS_LOAD_TIMER", arm: "zeroed", field: "press_load_timer", variant: "Zeroed", remaining: "client16402_runs_every_cast" },
    RemovedArm { key: "combat.RAMP_HOOK_RESET", arm: "kept", field: "ramp_hook_reset", variant: "Kept", remaining: "client16402_hook_disables" },
    RemovedArm { key: "combat.RAMP_KNOCK_RESET", arm: "kept", field: "ramp_knock_reset", variant: "Kept", remaining: "client16402_knock_disables" },
    RemovedArm { key: "combat.RAMP_LEVEL_DROP", arm: "with_the_count", field: "ramp_level_drop", variant: "WithTheCount", remaining: "client16402_after_the_attack" },
    RemovedArm { key: "combat.REFLECT_WHILE_HELD", arm: "answers", field: "reflect_while_held", variant: "Answers", remaining: "client16402_held_no_reflect" },
    RemovedArm { key: "combat.RETARGET_WAIT_WHILE_HELD", arm: "client_paused", field: "retarget_wait_while_held", variant: "ClientPaused", remaining: "client172612006_hold_first_at_loss" },
    RemovedArm { key: "combat.SHIELD_BREAK_RESETS_ATTACK", arm: "kept", field: "shield_break_resets_attack", variant: "Kept", remaining: "client16402_inferno_rows_restart" },
    RemovedArm { key: "combat.SHIELD_TICK_SUM", arm: "tick_sum", field: "shield_tick_sum", variant: "TickSum", remaining: "client16402_each_hit" },
    RemovedArm { key: "combat.SIEGE_END_TICK", arm: "buff_end", field: "siege_end_tick", variant: "BuffEnd", remaining: "client16635_after_attack" },
    RemovedArm { key: "combat.SPIN_BLOWS", arm: "after_move", field: "spin_blows", variant: "AfterMove", remaining: "client16635_before_move" },
    RemovedArm { key: "combat.SPIN_CHAIN_END", arm: "ends", field: "spin_chain_end", variant: "Ends", remaining: "client16635_waits_again" },
    RemovedArm { key: "combat.SPIN_REACH_STEP", arm: "stands", field: "spin_reach_step", variant: "Stands", remaining: "client16635_one_more_chase_step" },
    RemovedArm { key: "combat.SPIN_TARGETS", arm: "troops", field: "spin_targets", variant: "Troops", remaining: "client16635_ground_characters" },
    RemovedArm { key: "combat.STRAIGHT_SHOT_BUILDING_REACH", arm: "client15535_rounded_square", field: "straight_shot_building_reach", variant: "Client15535RoundedSquare", remaining: "client16635_sparks_too" },
    RemovedArm { key: "combat.STRAIGHT_SHOT_RANGE_END", arm: "gone_before_aim", field: "straight_shot_range_end", variant: "GoneBeforeAim", remaining: "client172612006_spark_aim_tested" },
    RemovedArm { key: "combat.SURGE_SECOND_BOLT", arm: "nearest_each_hit", field: "surge_second_bolt", variant: "NearestEachHit", remaining: "client16635_remembered" },
    RemovedArm { key: "combat.TETHER_MONSTER_GONE", arm: "run_ends", field: "tether_monster_gone", variant: "RunEnds", remaining: "client16402_death_point_anchor" },
    RemovedArm { key: "combat.THROW_LANDING_BLOW", arm: "landing_tick", field: "throw_landing_blow", variant: "LandingTick", remaining: "client16635_landing_plus_2_where_it_stands" },
    RemovedArm { key: "combat.TOWER_TROOP_COOKING", arm: "not_cooked", field: "tower_troop_cooking", variant: "NotCooked", remaining: "client16402_pancakes" },
    RemovedArm { key: "combat.TROOP_SPLASH_CROWN_REACH", arm: "disc", field: "troop_splash_crown_reach", variant: "Disc", remaining: "client16635_crown_square_strict" },
    RemovedArm { key: "combat.UPPERCUT_COUNT", arm: "hits_and_dash_blows", field: "uppercut_count", variant: "HitsAndDashBlows", remaining: "client16402_deploy_blow_not_dash" },
    RemovedArm { key: "combat.UPPERCUT_STAND", arm: "client15535_until_load_100", field: "uppercut_stand", variant: "Client15535UntilLoad100", remaining: "client16402_after_a_throw" },
    RemovedArm { key: "combat.UPPERCUT_STAND_DASH", arm: "runs", field: "uppercut_stand_dash", variant: "Runs", remaining: "client16402_trigger_held_by_the_stand" },
    RemovedArm { key: "combat.WARP_BACK_DASH_SIGHT", arm: "kept", field: "warp_back_dash_sight", variant: "Kept", remaining: "client16635_fresh_sight" },
    RemovedArm { key: "combat.WARP_HIDING", arm: "client15535_first_step", field: "warp_hiding", variant: "Client15535FirstStep", remaining: "client16402_first_step_both_ways" },
    RemovedArm { key: "combat.WARP_LAW", arm: "client15535_ladder", field: "warp_law", variant: "Client15535Ladder", remaining: "client16402_brake_and_return" },
    RemovedArm { key: "combat.WARP_PICK", arm: "at_press", field: "warp_pick", variant: "AtPress", remaining: "client16402_held_mark" },
    RemovedArm { key: "combat.WARP_STRIKE_REVEAL", arm: "with_the_shot", field: "warp_strike_reveal", variant: "WithTheShot", remaining: "client16402_shot_plus_1" },
    RemovedArm { key: "combat.WARP_WALK_STEP", arm: "warp_only", field: "warp_walk_step", variant: "WarpOnly", remaining: "client172612006_ordinary_walk" },
    RemovedArm { key: "enchant.LAUNCH_TARGETS", arm: "picked_at_look", field: "enchant_launch_targets", variant: "PickedAtLook", remaining: "client16635_regathered_at_claim" },
    RemovedArm { key: "enchant.ON_BUFF_HOLD_ATTRACT", arm: "pulled", field: "on_buff_hold_attract", variant: "Pulled", remaining: "client16635_unpulled_while_standing" },
    RemovedArm { key: "enchant.ON_BUFF_HOLD_CONTACT", arm: "pushed", field: "on_buff_hold_contact", variant: "Pushed", remaining: "client16402_unpushed" },
    RemovedArm { key: "enchant.ON_BUFF_HOLD_WALK", arm: "stands_in_reach", field: "enchant_on_buff_hold_walk", variant: "StandsInReach", remaining: "client16402_walks_on_to_goal_cell" },
    RemovedArm { key: "enchant.PICK_REACH", arm: "centre_start_of_tick_7550", field: "enchant_pick_reach", variant: "Centre7550", remaining: "client16635_after_move_7000_plus_friend_radius" },
    RemovedArm { key: "formation.ARMY_GENERAL_CLAMP", arm: "unclamped", field: "army_general_clamp", variant: "Unclamped", remaining: "client16402_ring_clamps" },
    RemovedArm { key: "formation.GROUND_Y_CLAMP", arm: "client16402_deploy_column_range", field: "formation_ground_y_clamp", variant: "Client16402DeployColumnRange", remaining: "client16635_deploy_column_range_own_buildings" },
    RemovedArm { key: "formation.LINE_KING_BACK_ROW", arm: "client16402_open", field: "line_king_back_row", variant: "Client16402Open", remaining: "client16635_second_row_members" },
    RemovedArm { key: "formation.LINE_TERRITORY", arm: "own_half", field: "line_territory", variant: "OwnHalf", remaining: "client16402_troop_territory" },
    RemovedArm { key: "formation.MEMBER_WATER_POINT", arm: "nearest_passable_ground", field: "member_water_point", variant: "NearestPassableGround", remaining: "client16402_kept_on_water" },
    RemovedArm { key: "formation.STAGGER_WAIT", arm: "client16402_untargetable_immovable", field: "formation_stagger_wait", variant: "Client16402", remaining: "client16402_untargetable_immovable_unhittable" },
    RemovedArm { key: "hide.DRILL_DIG_POINT", arm: "stays", field: "drill_dig_point", variant: "Stays", remaining: "client16635_princess_ring" },
    RemovedArm { key: "hide.DRILL_LINE_TEST", arm: "post_hit_hitpoints", field: "drill_line_test", variant: "PostHitHitpoints", remaining: "client16635_after_drain_before_hits" },
    RemovedArm { key: "hide.DRILL_UNDER_HELD", arm: "kept", field: "drill_under_held", variant: "Kept", remaining: "client16635_dropped" },
    RemovedArm { key: "hide.HELD_THROUGH_HIDE", arm: "dropped", field: "hide_held_through", variant: "Dropped", remaining: "client16635_buildings_only_kept" },
    RemovedArm { key: "hide.HIDING_DAMAGE_WINDOW", arm: "shut_at_hide", field: "hide_hiding_damage_window", variant: "ShutAtHide", remaining: "client16402_hide_time" },
    RemovedArm { key: "hide.LANE_SWITCH_UNDER_TICK", arm: "first_step", field: "lane_switch_under_tick", variant: "FirstStep", remaining: "client16635_trigger_tick" },
    RemovedArm { key: "hide.TUNNEL_SHOT", arm: "lands", field: "tunnel_shot", variant: "Lands", remaining: "client16635_dropped" },
    RemovedArm { key: "knockback.COMBO_PUSHBACK", arm: "client15535_ladder_armed_at_hit", field: "combo_pushback", variant: "Client15535LadderArmedAtHit", remaining: "client15535_ladder_from_attacker_hit_tick" },
    RemovedArm { key: "knockback.COMBO_STEP_OFFSET", arm: "client15535_held_offset", field: "combo_step_offset", variant: "Client15535HeldOffset", remaining: "unrotated" },
    RemovedArm { key: "knockback.CREATION_HIT_KNOCK", arm: "next_tick", field: "creation_hit_knock", variant: "NextTick", remaining: "client16635_at_once_any_age" },
    RemovedArm { key: "knockback.CREATION_STEP_OFFSET", arm: "unrotated", field: "creation_step_offset", variant: "Unrotated", remaining: "client16635_start_offset" },
    RemovedArm { key: "knockback.DASH_IMMUNE_PUSH", arm: "pushed", field: "dash_immune_push", variant: "Pushed", remaining: "client16402_unpushed_while_immune" },
    RemovedArm { key: "knockback.GUARD_PUSH_ATTACK_RESET", arm: "frozen", field: "guard_push_attack_reset", variant: "Frozen", remaining: "client16402_reset" },
    RemovedArm { key: "knockback.LADDER_END_ROUTE", arm: "client15535_kept", field: "ladder_end_route", variant: "Client15535Kept", remaining: "client16402_dropped" },
    RemovedArm { key: "knockback.LADDER_PATH_REQUEST", arm: "client15535_on_ladder_goal_held", field: "ladder_path_request", variant: "Client15535OnLadderGoalHeld", remaining: "ladder_end" },
    RemovedArm { key: "knockback.PINGPONG_WAIT_RESET", arm: "reset", field: "pingpong_wait_reset", variant: "Reset", remaining: "client16402_wait_kept" },
    RemovedArm { key: "knockback.RECOIL_ROUTE", arm: "client15535_replanned", field: "recoil_route", variant: "Client15535Replanned", remaining: "kept" },
    RemovedArm { key: "knockback.TROOP_DEATH_PUSHBACK", arm: "client15535_ladder", field: "troop_death_pushback", variant: "Client15535Ladder", remaining: "client16402_with_blow" },
    RemovedArm { key: "knockback.UPPERCUT_FLIGHT_CONTACT", arm: "client15535_out_of_pass", field: "uppercut_flight_contact", variant: "Client15535OutOfPass", remaining: "client16402_out_of_pass_from_hit_plus_1" },
    RemovedArm { key: "knockback.UPPERCUT_ROOT_WINDOW", arm: "on_delay", field: "uppercut_root_window", variant: "OnDelay", remaining: "client16402_after_a_free_step" },
    RemovedArm { key: "knockback.UPPERCUT_THROW_AIM", arm: "own_king", field: "uppercut_throw_aim", variant: "OwnKing", remaining: "client16402_nearest_own_tower" },
    RemovedArm { key: "match.TICK_ORDER", arm: "client_sequential_strike", field: "tick_order", variant: "ClientSequentialStrike", remaining: "client16402" },
    RemovedArm { key: "movement.CAST_HOLD_HEADING", arm: "client15535_not_counted", field: "cast_hold_heading", variant: "Client15535NotCounted", remaining: "client16402_through_stand" },
    RemovedArm { key: "movement.CHAIN_LANDED_BODY", arm: "client15535_no_body_to_end", field: "chain_landed_body", variant: "Client15535NoBodyToEnd", remaining: "client16402_no_body_in_poise" },
    RemovedArm { key: "movement.DASH_STAND_HEADING", arm: "counted", field: "dash_stand_heading", variant: "Counted", remaining: "client16402_attack_stand_uncounted" },
    RemovedArm { key: "movement.DEPLOY_WATER_EDGE", arm: "every_deploying_unit", field: "deploy_water_edge", variant: "EveryDeployingUnit", remaining: "client16402_ground_only" },
    RemovedArm { key: "movement.DYING_UNIT_VISIBILITY", arm: "client_doomed_static", field: "dying_unit_visibility", variant: "ClientDoomedStatic", remaining: "whole_tick" },
    RemovedArm { key: "movement.FLY_DIRECT_PATHS", arm: "read", field: "fly_direct_paths", variant: "Read", remaining: "client16635_reach_point" },
    RemovedArm { key: "movement.GROUNDED_FLIER_BODY", arm: "air_layer", field: "grounded_flier_body", variant: "AirLayer", remaining: "client16635_ground_body" },
    RemovedArm { key: "movement.JUMP_LANDING_CONTACT", arm: "client_next_tick", field: "jump_landing_contact", variant: "NextTick", remaining: "client16635_air_body_on_landing_tick" },
    RemovedArm { key: "movement.LANE_SWITCH_FIRST_STEP_CONTACT", arm: "tunnel", field: "lane_switch_first_step_contact", variant: "Tunnel", remaining: "client16635_first_step_pushes" },
    RemovedArm { key: "movement.SPAWN_PATHFIND_MORPH_AREA", arm: "at_surface", field: "spawn_pathfind_morph_area", variant: "AtSurface", remaining: "client16402_two_ticks_late" },
    RemovedArm { key: "movement.SPAWN_PATHFIND_SURFACE_CONTACT", arm: "body_on_surface", field: "spawn_pathfind_surface_contact", variant: "BodyOnSurface", remaining: "client16402_from_surface_plus_2" },
    RemovedArm { key: "pathfinding.HELD_PRESS_ROUTE", arm: "client15535_replanned", field: "held_press_route", variant: "Client15535Replanned", remaining: "client16402_replanned_after_stand" },
    RemovedArm { key: "pathfinding.HERO_TOMB_DUMMY_OBSTACLE", arm: "client15535_dummy_box", field: "hero_tomb_dummy_obstacle", variant: "Client15535DummyBox", remaining: "none" },
    RemovedArm { key: "pathfinding.ICE_CUBE_REPLAN", arm: "unarmed", field: "ice_cube_replan", variant: "Unarmed", remaining: "client16635_occluder_box" },
    RemovedArm { key: "pathfinding.LADDER_PLAN_SEGMENT", arm: "client15535_plan_tick", field: "ladder_plan_segment", variant: "Client15535PlanTick", remaining: "walk_tick" },
    RemovedArm { key: "placement.ILLEGAL_TROOP_TAP", arm: "client15535_clamp_to_legal_edge", field: "illegal_troop_tap", variant: "Client15535ClampToLegalEdge", remaining: "refuse" },
    RemovedArm { key: "rider.MOUNT_BUFFS_ON_CLOCK", arm: "own_buffs", field: "mount_buffs_on_clock", variant: "OwnBuffs", remaining: "client16635_mount_buffs" },
    RemovedArm { key: "rider.OFFSET_DEGREE", arm: "rounded", field: "rider_offset_degree", variant: "Rounded", remaining: "client16635_heading_octant128" },
    RemovedArm { key: "rider.OWN_AREA_BUFFS_WHILE_ATTACHED", arm: "immune", field: "own_area_buffs_while_attached", variant: "Immune", remaining: "client16402_buffed" },
    RemovedArm { key: "spawner.AREA_SPAWN_FACING", arm: "side_forward", field: "area_spawn_facing", variant: "SideForward", remaining: "client16635_unit_forward" },
    RemovedArm { key: "spawner.CONTAINER_BURST_PUSH", arm: "client15535_contact_push", field: "container_burst_push", variant: "Client15535ContactPush", remaining: "client16635_member_body" },
    RemovedArm { key: "spawner.CONTAINER_SLIDE_END", arm: "ring_point", field: "container_slide_end", variant: "RingPoint", remaining: "client16635_arena_inset_250" },
    RemovedArm { key: "spawner.DEATH_BOMB_SPAWN_TIMING", arm: "at_fuse_end", field: "death_bomb_spawn_timing", variant: "AtFuseEnd", remaining: "units_at_fuse_end" },
    RemovedArm { key: "spawner.DEATH_PROJECTILE_WATER_POINT", arm: "half_cell_centre", field: "death_projectile_water_point", variant: "HalfCellCentre", remaining: "client16635_nearest_land" },
    RemovedArm { key: "spawner.DEATH_RING_AXIS", arm: "client15535_unit_heading", field: "death_ring_axis", variant: "Client15535UnitHeading", remaining: "client16402_heading_octant128" },
    RemovedArm { key: "spawner.DEATH_SLIDE_TARGET", arm: "held_to_slide_end", field: "death_slide_target", variant: "HeldToSlideEnd", remaining: "client16635_decides_while_sliding" },
    RemovedArm { key: "spawner.DEATH_SPAWN_BIRTH_TARGET", arm: "none", field: "death_spawn_birth_target", variant: "None", remaining: "client16635_birth_scan" },
    RemovedArm { key: "spawner.DESTROY_AT_LIMIT", arm: "stays", field: "destroy_at_limit", variant: "Stays", remaining: "client16635_leaves_after_last_firing" },
    RemovedArm { key: "spawner.EVO_BARREL_DROP_TICK", arm: "client15535_fuse", field: "evo_barrel_drop_tick", variant: "Client15535Fuse", remaining: "client16402_tick_later" },
    RemovedArm { key: "spawner.EVO_BARREL_EXTRA_AT_DEATH", arm: "line_only", field: "evo_barrel_extra_at_death", variant: "LineOnly", remaining: "client16635_with_death_drop" },
    RemovedArm { key: "spawner.EVO_COPY_TICK", arm: "hit_tick", field: "evo_copy_tick", variant: "HitTick", remaining: "client16402_next_tick" },
    RemovedArm { key: "spawner.EVO_WITCH_WAVE_SPAWN_SPEED", arm: "tick_ms", field: "evo_witch_wave_spawn_speed", variant: "TickMs", remaining: "client16635_buffed" },
    RemovedArm { key: "spawner.FIXED_RING_FACING", arm: "forward", field: "fixed_ring_facing", variant: "Forward", remaining: "client16635_building_target" },
    RemovedArm { key: "spawner.ICE_CUBE_HERO_DEATH", arm: "cube_comes", field: "ice_cube_hero_death", variant: "CubeComes", remaining: "client16635_death_window" },
    RemovedArm { key: "spawner.ICE_KILL_CUBE_TICK", arm: "kill_plus_3", field: "ice_kill_cube_tick", variant: "KillPlus3", remaining: "client16635_kill_plus_2" },
    RemovedArm { key: "spawner.ICE_KILL_LAUNCH", arm: "counted", field: "ice_kill_launch", variant: "Counted", remaining: "client16635_launch_not_a_kill" },
    RemovedArm { key: "spawner.RELEASE_WATER_POINT", arm: "nearest_passable_ground", field: "release_water_point", variant: "NearestPassableGround", remaining: "client16635_x_plus_1" },
    RemovedArm { key: "spawner.SPAWN_CHARACTER_WITH_DEPLOY", arm: "spawned_deploy_time", field: "spawn_character_with_deploy", variant: "SpawnedDeployTime", remaining: "client16635_own_deploy_time" },
    RemovedArm { key: "spawner.SPAWN_POINT", arm: "client_rounded_facing_degree", field: "spawner_spawn_point", variant: "ClientRoundedFacingDegree", remaining: "client16402_octant_facing_degree" },
    RemovedArm { key: "spawner.SPAWN_SPEED_READ", arm: "move_phase", field: "spawn_speed_read", variant: "MovePhase", remaining: "client16635_interval_start_of_tick" },
    RemovedArm { key: "spawner.THROWN_UNIT_FIRST_UPDATE", arm: "next_tick", field: "thrown_unit_first_update", variant: "NextTick", remaining: "client16635_landing_tick" },
    RemovedArm { key: "spawner.TROOP_SLIDE_END", arm: "ring_point", field: "troop_slide_end", variant: "RingPoint", remaining: "client16635_arena_inset_250" },
    RemovedArm { key: "spells.ATTACHED_AREA_TIMING", arm: "first_ms_offset", field: "attached_area_timing", variant: "FirstMsOffset", remaining: "client172612006_every_tick_too" },
    RemovedArm { key: "spells.BARRAGE_LANDING_PHASE", arm: "after_attack_before_move", field: "barrage_landing_phase", variant: "AfterAttackBeforeMove", remaining: "client172612006_newborn_unseen" },
    RemovedArm { key: "spells.CAPTURE_ROLL_STRIKES", arm: "capture_tick_only", field: "capture_roll_strikes", variant: "CaptureTickOnly", remaining: "client172612006_buffs_then_strikes" },
    RemovedArm { key: "spells.CAPTURE_TARGETABILITY", arm: "targetable", field: "capture_targetability", variant: "Targetable", remaining: "client16635_hidden_after_join" },
    RemovedArm { key: "spells.CLONE_SLIDE_WATER", arm: "settled", field: "clone_slide_water", variant: "Settled", remaining: "client16402_through_water" },
    RemovedArm { key: "spells.CROWN_SQUARE_HALF_SIDE", arm: "fixed_1000", field: "crown_square_half_side", variant: "Fixed1000", remaining: "client16635_collision_radius" },
    RemovedArm { key: "spells.DEPLOY_AREA_BIRTH_CONTACT", arm: "pushed", field: "deploy_area_birth_contact", variant: "Pushed", remaining: "client16635_waiting_static" },
    RemovedArm { key: "spells.DEPLOY_AREA_CHARACTER_FIRST_FRAME", arm: "seen_on_creation_tick", field: "deploy_area_character_first_frame", variant: "SeenOnCreationTick", remaining: "client16635_unseen_on_creation_tick" },
    RemovedArm { key: "spells.EVO_BARREL_DECOY_POINTS", arm: "mirrored_cast_own_formation", field: "evo_barrel_decoy_points", variant: "MirroredCastOwnFormation", remaining: "client16402_mirrored_members" },
    RemovedArm { key: "spells.FIREWORKS_SCHEDULE", arm: "one_hit_speed", field: "fireworks_schedule", variant: "OneHitSpeed", remaining: "client16635_a_tick_later" },
    RemovedArm { key: "spells.LIVE_SPAWN_AREA_BIRTH", arm: "seen_on_birth_tick", field: "live_spawn_area_birth", variant: "SeenOnBirthTick", remaining: "client16402_unseen_on_birth_tick" },
    RemovedArm { key: "spells.LIVE_SPAWN_ROLL_BIRTH", arm: "hit_on_birth_tick", field: "live_spawn_roll_birth", variant: "HitOnBirthTick", remaining: "client16402_unseen_on_birth_tick" },
    RemovedArm { key: "spells.PULSE_EDGE", arm: "inclusive", field: "pulse_edge", variant: "Inclusive", remaining: "client16402_exclusive" },
    RemovedArm { key: "spells.PULSING_AREA_EFFECT", arm: "hit_speed_offset", field: "pulsing_area_effect", variant: "HitSpeedOffset", remaining: "hit_speed_offset_full_wait" },
    RemovedArm { key: "spells.PULSING_AREA_LIFE", arm: "life_exclusive", field: "pulsing_area_life", variant: "LifeExclusive", remaining: "client16402_last_update_inclusive" },
    RemovedArm { key: "spells.REROLL_HIDE_WINDOW", arm: "at_trigger", field: "reroll_hide_window", variant: "AtTrigger", remaining: "client16635_holders_let_go_next_tick" },
    RemovedArm { key: "spells.REROLL_LOG_FIRST_HIT", arm: "next_tick", field: "reroll_log_first_hit", variant: "NextTick", remaining: "client16635_log_tick" },
    RemovedArm { key: "spells.RING_BUILDING_REACH", arm: "radius_plus_target_radius", field: "ring_building_reach", variant: "RadiusPlusTargetRadius", remaining: "client16635_building_square_strict" },
    RemovedArm { key: "spells.ROLLING_HIT_SHAPE", arm: "client15535_max_y_edge_open", field: "rolling_hit_shape", variant: "ClientMaxYEdgeOpen", remaining: "client16635_troop_strict_building_square" },
    RemovedArm { key: "spells.ROLLING_HIT_SWEEP", arm: "swept_prev_to_cur", field: "rolling_hit_sweep", variant: "SweptPrevToCur", remaining: "client16402_current_box" },
    RemovedArm { key: "spells.ROLLING_SPARES_LEAPERS", arm: "hits", field: "rolling_spares_leapers", variant: "Hits", remaining: "client16402_spared_mid_leap" },
    RemovedArm { key: "spells.ROLL_RELEASE_WATER_POINT", arm: "nearest_passable_ground", field: "roll_release_water_point", variant: "NearestPassableGround", remaining: "client16635_end_point_first_push" },
    RemovedArm { key: "spells.SELECTOR_REACH", arm: "radius_plus_target_radius", field: "selector_reach", variant: "RadiusPlusTargetRadius", remaining: "client16635_crown_square_strict" },
    RemovedArm { key: "spells.STRIKE_DASH_IMMUNE", arm: "picked", field: "strike_dash_immune", variant: "Picked", remaining: "client16402_charge_skipped" },
    RemovedArm { key: "spells.STRIKE_DUE", arm: "clock_at_or_below_zero", field: "strike_due", variant: "ClockAtOrBelowZero", remaining: "clock_below_zero" },
    RemovedArm { key: "spells.STRIKE_REACH", arm: "edge_within_radius_plus_170_now_and_next", field: "strike_reach", variant: "EdgeNowAndNext", remaining: "client16635_building_square_strict" },
    RemovedArm { key: "spells.STRIKE_TIE_BREAK", arm: "earliest_created", field: "strike_tie_break", variant: "EarliestCreated", remaining: "client16402_nearest_centre_then_earliest" },
    RemovedArm { key: "status.AFTER_HITS_HEAL_PULSE", arm: "frequency_less_tick", field: "after_hits_heal_pulse", variant: "FrequencyLessTick", remaining: "client16402_a_period_out" },
    RemovedArm { key: "status.ATTRACT_ONSET", arm: "client_next_tick", field: "attract_onset", variant: "ClientNextTick", remaining: "client16402_area_plus_1" },
    RemovedArm { key: "status.ATTRACT_VICTIM_ONSET", arm: "same_tick", field: "attract_victim_onset", variant: "SameTick", remaining: "client16635_seen_last_update" },
    RemovedArm { key: "status.BUFF_DEATH_SPAWN_FACING", arm: "own_side_forward", field: "buff_death_spawn_facing", variant: "OwnSideForward", remaining: "client16402_victim_facing" },
    RemovedArm { key: "status.BUFF_DEATH_SPAWN_FIRST_UPDATE", arm: "client15535_doomed_parent", field: "buff_death_spawn_first_update", variant: "Client15535DoomedParent", remaining: "client16635_parent_blocker_always" },
    RemovedArm { key: "status.CROWN_PULSE_SHARE", arm: "pulse_percent", field: "crown_pulse_share", variant: "PulsePercent", remaining: "client16635_per_second_percent" },
    RemovedArm { key: "status.DASH_IMMUNE_BUFFS", arm: "landed", field: "dash_immune_buffs", variant: "Landed", remaining: "client16635_every_dasher_unbuffed" },
    RemovedArm { key: "status.GUARD_PRESS_ATTRACT", arm: "pulled", field: "guard_press_attract", variant: "Pulled", remaining: "client16402_unpulled_through_hold" },
    RemovedArm { key: "status.HIT_STUN_SPAN", arm: "from_landing_tick", field: "hit_stun_span", variant: "FromLandingTick", remaining: "client16402_full_span_landed_reflect" },
    RemovedArm { key: "status.ICE_CUBE_ATTRACT", arm: "unpulled", field: "ice_cube_attract", variant: "Unpulled", remaining: "client16635_row_speed" },
    RemovedArm { key: "status.ICE_FIND_MARKS", arm: "either_mark", field: "ice_find_marks", variant: "EitherMark", remaining: "client16635_shot_slow_only" },
    RemovedArm { key: "status.ICE_FIND_OWN_MARK", arm: "any_hero", field: "ice_find_own_mark", variant: "AnyHero", remaining: "client16635_own_shot" },
    RemovedArm { key: "status.ICE_RELEASE_ATTACK", arm: "with_the_walk", field: "ice_release_attack", variant: "WithTheWalk", remaining: "client16635_attack_next_tick" },
    RemovedArm { key: "status.ICE_RELEASE_PRESS", arm: "with_the_walk", field: "ice_release_press", variant: "WithTheWalk", remaining: "client16635_press_next_tick" },
    RemovedArm { key: "status.ICE_RELEASE_TARGET", arm: "with_the_walk", field: "ice_release_target", variant: "WithTheWalk", remaining: "client16635_target_next_tick" },
    RemovedArm { key: "status.ICE_RELEASE_WALK", arm: "replans", field: "ice_release_walk", variant: "Replans", remaining: "client16635_route_kept_fliers_too" },
    RemovedArm { key: "status.IDLE_BUFF", arm: "off_after_hit_while_attacking", field: "idle_buff", variant: "OffAfterHitWhileAttacking", remaining: "client16635_off_with_the_hit" },
    RemovedArm { key: "status.LIFT_CAST_END_SHOT", arm: "dropped", field: "lift_cast_end_shot", variant: "Dropped", remaining: "client16635_primed_shot_survives_retarget" },
    RemovedArm { key: "status.LIFT_DESCENT_STEP", arm: "stands", field: "lift_descent_step", variant: "Stands", remaining: "client16635_goal_cell_step" },
    RemovedArm { key: "status.RING_STOP_LANDING", arm: "buff_only", field: "ring_stop_landing", variant: "BuffOnly", remaining: "client16635_load_runs_on_landing" },
    RemovedArm { key: "status.SHOT_AREA_ATTRACT_ONSET", arm: "as_cast_area", field: "shot_area_attract_onset", variant: "AsCastArea", remaining: "client16635_first_update" },
    RemovedArm { key: "status.STUN_CLEARS_TARGET", arm: "client_cleared", field: "stun_clears_target", variant: "ClientCleared", remaining: "client16635_troop_kill_before_late_clear" },
    RemovedArm { key: "status.WARP_BACK_CLOAK", arm: "with_the_trigger", field: "warp_back_cloak", variant: "WithTheTrigger", remaining: "client16402_holders_drop_plus_1" },
    RemovedArm { key: "targeting.BUILDING_KEEP_REACH", arm: "range_plus_extension", field: "building_keep_reach", variant: "RangePlusExtension", remaining: "client16402_range_only" },
    RemovedArm { key: "targeting.CHASE_HOLD_BACKWARDS", arm: "chase_limit", field: "chase_hold_backwards", variant: "ChaseLimit", remaining: "client16635_every_walker" },
    RemovedArm { key: "targeting.CHASE_HOLD_PAST_LIMIT", arm: "client15535_troops_kept", field: "chase_hold_past_limit", variant: "Client15535TroopsKept", remaining: "inside_only" },
    RemovedArm { key: "targeting.CHASE_RESCAN_PASS_OVER", arm: "client15535_receding_or_behind", field: "chase_rescan_pass_over", variant: "Client15535RecedingOrBehind", remaining: "client16402_receding_or_behind_every_rescan" },
    RemovedArm { key: "targeting.CONTAINER_RING_RANK", arm: "none", field: "container_ring_rank", variant: "None", remaining: "client16635_ring_index_80" },
    RemovedArm { key: "targeting.DASH_TARGET_SCAN", arm: "scans", field: "dash_target_scan", variant: "Scans", remaining: "client16402_held_mid_dash" },
    RemovedArm { key: "targeting.DOOMED_ENCHANT_BONUS", arm: "counted", field: "doomed_enchant_bonus", variant: "Counted", remaining: "client16402_base_damage_only" },
    RemovedArm { key: "targeting.DOOMED_ETA", arm: "steps", field: "doomed_eta", variant: "Steps", remaining: "client16635_launch_floor" },
    RemovedArm { key: "targeting.DOOMED_HEAL_BUFF", arm: "ignored", field: "doomed_heal_buff", variant: "Ignored", remaining: "client16402_max_hp_while_healing" },
    RemovedArm { key: "targeting.DOOMED_LIFETIME_TARGET", arm: "doomed", field: "doomed_lifetime_target", variant: "Doomed", remaining: "client16635_lifetime_kept" },
    RemovedArm { key: "targeting.FALLEN_LANE_TOWER_PICK", arm: "client16402_spawn_lane_king", field: "fallen_lane_tower_pick", variant: "Client16402SpawnLaneKing", remaining: "client16635_king_distance" },
    RemovedArm { key: "targeting.GHOST_PAIR_HIDDEN", arm: "hit_window", field: "ghost_pair_hidden", variant: "HitWindow", remaining: "client16635_swing_start" },
    RemovedArm { key: "targeting.INVISIBILITY", arm: "client_until_hit", field: "invisibility", variant: "ClientUntilHit", remaining: "client16402_hit_reveal_idle_after_attack" },
    RemovedArm { key: "targeting.KNOCKED_TARGET_HOLD", arm: "client15535_sight_keep", field: "knocked_target_hold", variant: "Client15535SightKeep", remaining: "client16402_decides_on_ladder" },
    RemovedArm { key: "targeting.LANE_SWITCH_TARGET", arm: "rescans", field: "lane_switch_target", variant: "Rescans", remaining: "client16635_held_through_tunnel" },
    RemovedArm { key: "targeting.LAUNCH_BEYOND_POSITION", arm: "client15535_after_move", field: "launch_beyond_position", variant: "Client15535AfterMove", remaining: "client16402_after_move_buildings_and_towers" },
    RemovedArm { key: "targeting.LEAP_TARGET_SCAN", arm: "scans", field: "leap_target_scan", variant: "Scans", remaining: "client16402_held_mid_leap" },
    RemovedArm { key: "targeting.SNIPE_TOWER_FILTER", arm: "filter_towers_column", field: "snipe_tower_filter", variant: "FilterTowersColumn", remaining: "client16402_no_towers_filter" },
    RemovedArm { key: "targeting.SPAWNED_UNIT_ACQUIRE_DELAY", arm: "client_8th_frame_action_buildings", field: "spawned_unit_acquire_delay", variant: "Client8thFrameActionBuildings", remaining: "client16402_8th_frame_death_shots" },
    RemovedArm { key: "targeting.SUMMON_LANE_FLIP_SCOPE", arm: "every_summon", field: "summon_lane_flip_scope", variant: "EverySummon", remaining: "client16402_rings_only" },
    RemovedArm { key: "targeting.TAUNT_ENDS_WAIT", arm: "waits", field: "taunt_ends_wait", variant: "Waits", remaining: "client16402_taunt_ends_wait" },
    RemovedArm { key: "targeting.THROW_PICK", arm: "ground_troops_centre_in_radius", field: "throw_pick", variant: "GroundTroopsCentreInRadius", remaining: "client16402_ground_targets_edge_in_radius" },
    RemovedArm { key: "targeting.TOWER_HOLD_HIT_STARTED", arm: "every_tick", field: "tower_hold_hit_started", variant: "EveryTick", remaining: "client16635_king_too" },
    RemovedArm { key: "targeting.UPPERCUT_FLIGHT_TARGETABILITY", arm: "client15535_airborne", field: "uppercut_flight_targetability", variant: "Client15535Airborne", remaining: "client16402_from_hit_plus_2" },
    RemovedArm { key: "targeting.VARIABLE_DAMAGE_IMMUNE_TARGET", arm: "taken", field: "variable_damage_immune_target", variant: "Taken", remaining: "client16402_not_while_immune_plus_1" },
    RemovedArm { key: "targeting.VARIABLE_DAMAGE_LADDER_WALK", arm: "stands_after_ladder", field: "variable_damage_ladder_walk", variant: "StandsAfterLadder", remaining: "client16402_walks_after_ladder" },
    RemovedArm { key: "targeting.VARIABLE_DAMAGE_WALK_REACH", arm: "client15535_no_own_radius_walking_every_row", field: "variable_damage_walk_reach", variant: "Client15535NoOwnRadiusWalkingEveryRow", remaining: "client16402_entry_walks_ground_and_flyer" },
    RemovedArm { key: "transform.BECAME_BUILDING_TARGET", arm: "at_once", field: "became_building_target", variant: "AtOnce", remaining: "client16635_next_tick" },
    RemovedArm { key: "transform.SWITCH_TICK_WALK", arm: "walks", field: "switch_tick_walk", variant: "Walks", remaining: "client16635_cart_steps" },
    RemovedArm { key: "transform.TOMB_MONSTER_STEP_SCOPE", arm: "client15535_tomb_standing", field: "tomb_monster_step_scope", variant: "Client15535TombStanding", remaining: "client16402_until_kill" },
];
// END REMOVED_ARMS

/// THE OLDER CLIENTS' ARMS REMOVED IN RoyaleSim 0.1.65. The first five acted only under match.TICK_ORDER =
/// client_sequential_strike or movement.DYING_UNIT_VISIBILITY = client_doomed_static, both removed in RoyaleSim 0.1.62, and
/// were inert since; their keys stay, read at their shipped values. spawner.ABILITY_BOMB_FUSE's is client 15.535.29's
/// fuse, a tick shorter than the one 16.402 and 16.635 measured.
pub const REMOVED_ARMS_0_1_65: &[RemovedArm] = &[
    RemovedArm { key: "combat.PASS_KILL_CHASE", arm: "client15535_chaser_reads_pass", field: "pass_kill_chase", variant: "Client15535ChaserReadsPass", remaining: "client15535_chaser_past_keep_reads_pass" },
    RemovedArm { key: "combat.KAMIKAZE_LAUNCH_PASS", arm: "client15535_gone_at_launch", field: "kamikaze_launch_pass", variant: "Client15535GoneAtLaunch", remaining: "client15535_launcher_reads_start_undoomed" },
    RemovedArm { key: "combat.KAMIKAZE_LAUNCH_PASS", arm: "client15535_launcher_reads_start", field: "kamikaze_launch_pass", variant: "Client15535LauncherReadsStart", remaining: "client15535_launcher_reads_start_undoomed" },
    RemovedArm { key: "movement.STRUCK_CONTACT_ORDER", arm: "client15535_after_striker", field: "struck_contact_order", variant: "Client15535AfterStriker", remaining: "client15535_before_pass" },
    RemovedArm { key: "movement.DOOMED_OWN_UPDATE", arm: "client15535_kamikaze_stays", field: "doomed_own_update", variant: "Client15535KamikazeStays", remaining: "client15535_struck_stays" },
    RemovedArm { key: "spawner.ABILITY_BOMB_FUSE", arm: "client15535_tick_after_fuse", field: "ability_bomb_fuse", variant: "Client15535TickAfterFuse", remaining: "client16402_two_ticks_after_fuse" },
];

/// THE ARMS CLIENT 16.635'S OWN BATTLES REFUTED, removed in RoyaleSim 0.1.65: the cube that only re-arms the replan, which
/// the cube that also stamps its box replaced (parity r106).
pub const REFUTED_ARMS_0_1_65: &[RemovedArm] = &[
    RemovedArm { key: "pathfinding.ICE_CUBE_REPLAN", arm: "client16635_ground_replan", field: "ice_cube_replan", variant: "Client16635GroundReplan", remaining: "client16635_occluder_box" },
];

/// THE CARD TABLES REMOVED IN RoyaleSim 0.1.65 (cards.CARD_TABLE): the 16.402 client's tables with its 2026-10-06 and
/// 2026-10-19 content updates. Card ids never moved with them. What remains is the current client's table, the ledger's.
/// The 160402017 client's install-time table (client160402017) stays; tools/extract_cards.py still makes both removed
/// ones.
pub const REMOVED_CARD_TABLES: &[RemovedArm] = &[
    RemovedArm { key: "cards.CARD_TABLE", arm: "client160402017_20261006", field: "card_table", variant: "Client160402017", remaining: "client160635007_20261103" },
    RemovedArm { key: "cards.CARD_TABLE", arm: "client160402017_20261019", field: "card_table", variant: "Client160402017Oct19", remaining: "client160635007_20261103" },
];

/// One release's removed arms, and why they went, as the refusal says it.
#[derive(Clone, Copy, Debug)]
pub struct Removal {
    /// The release that removed them.
    pub release: &'static str,
    /// Why, in the refusal's parentheses.
    pub why: &'static str,
    /// What an override's or a ledger's refusal adds after the value that remains (empty, or text starting with a
    /// separator): advice for a caller who can name another value.
    pub instead: &'static str,
    /// What a saved battle's refusal adds there in its place (empty, or text starting with a separator), before
    /// `SAVE_ADVICE`: a save cannot name another value.
    pub instead_save: &'static str,
    /// The rows.
    pub arms: &'static [RemovedArm],
}

/// EVERY REMOVAL, oldest release first. A (key, arm) is in one row of one of them.
pub const REMOVALS: &[Removal] = &[
    Removal { release: ARMS_REMOVED_IN, why: OLDER_CLIENT, instead: "", instead_save: "", arms: REMOVED_ARMS },
    Removal { release: ARMS_REMOVED_IN_0_1_65, why: OLDER_CLIENT, instead: "", instead_save: "", arms: REMOVED_ARMS_0_1_65 },
    Removal {
        release: ARMS_REMOVED_IN_0_1_65,
        why: "client 16.635's own battles refuted it",
        instead: "",
        instead_save: "",
        arms: REFUTED_ARMS_0_1_65,
    },
    Removal {
        release: ARMS_REMOVED_IN_0_1_65,
        why: "it was the 16.402 client's card table; the engine models client 16.635 only",
        instead: ", the current client's table (name it instead, or leave cards.CARD_TABLE out)",
        instead_save: ", the current client's table",
        arms: REMOVED_CARD_TABLES,
    },
];

/// Every removed arm with its removal, in `REMOVALS`' order.
pub fn all() -> impl Iterator<Item = (&'static Removal, &'static RemovedArm)> {
    REMOVALS.iter().flat_map(|g| g.arms.iter().map(move |r| (g, r)))
}

/// What every saved battle's refusal ends with: the remedy a save has (its battle cannot be run on the value that
/// remains in its place).
pub const SAVE_ADVICE: &str = "this release cannot restore a battle that ran it, so make the save again with this release";

fn message(g: &Removal, r: &RemovedArm) -> String {
    format!(
        "{} = {} was removed in {} ({}): the value that remains is {}{}",
        r.key, r.arm, g.release, g.why, r.remaining, g.instead
    )
}

/// `message` for a saved battle: `instead_save` in place of `instead`, then `SAVE_ADVICE`.
fn save_message(g: &Removal, r: &RemovedArm) -> String {
    format!(
        "{} = {} was removed in {} ({}): the value that remains is {}{}; {SAVE_ADVICE}",
        r.key, r.arm, g.release, g.why, r.remaining, g.instead_save
    )
}

/// The refusal for a ledger value `arm` of `key` (`section.KEY`), if that arm was removed.
pub fn refusal(key: &str, arm: &str) -> Option<String> {
    all().find(|(_, r)| r.key == key && r.arm == arm).map(|(g, r)| message(g, r))
}

/// The refusal for a saved battle whose calibration (`calib`, the snapshot's `calib` object) carries a removed arm's
/// variant: the first such field, in the tables' order.
pub fn snapshot_refusal(calib: &serde_json::Value) -> Option<String> {
    let c = calib.as_object()?;
    all()
        .find(|(_, r)| c.get(r.field).and_then(|v| v.as_str()) == Some(r.variant))
        .map(|(g, r)| format!("snapshot: {}", save_message(g, r)))
}

/// The refusal for a saved battle made before one of these keys was saved (serde's `missing field` error `err` names its
/// field, absent from `calib`): such a battle ran the arm that was the key's then, the removed one, which a field missing
/// once defaulted to (the first row of that field, the oldest removal's).
pub fn missing_field_refusal(calib: &serde_json::Value, err: &str) -> Option<String> {
    let field = err.strip_prefix("missing field `")?.split('`').next()?;
    let (g, r) = all().find(|(_, r)| r.field == field && calib.get(field).is_none())?;
    Some(format!("snapshot: saved before {} was saved, when it ran {}: {}", r.key, r.arm, save_message(g, r)))
}
