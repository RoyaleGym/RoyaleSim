//! THE CLIENT THE ENGINE MODELS (src/client_arms.rs `client_overrides`; Python `royalesim.client_arms`).
//!
//! WHAT IS PINNED:
//!   1. "16.635" and any 16.635 build need no override: the ledger is that client's;
//!   2. the older clients (15.535, 16.402, any build of either) are refused, the error naming the release that removed
//!      their mechanics and the client the engine models;
//!   3. any other name is refused, the error naming the known client;
//!   4. "17.456" and any 17.456 build select that client's table, the pulse arm its per-hit buffs need and the arms
//!      measured on that client (`MEASURED` and the heroes', `HEROES`);
//!   5. "17.456-20261207", exactly, selects the table of that client's Season 90 content (2026-12-07), per_pulse and the
//!      same arms, ahead of the "17.456" branch, which keeps its own table for "17.456" and every
//!      "17.456.<digits>" build; every error that lists the known clients names it;
//!   6. THE ARMS MEASURED ON CLIENT 17.456 (RoyaleSim 0.1.69 to 0.1.76): a battle built from either 17.456
//!      client's overrides runs every one (combat.LOST_TARGET_SHOT = client172612006_kept_point,
//!      combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested, spells.BARRAGE_LANDING_PHASE =
//!      client172612006_newborn_unseen, spawner.SCHEDULED_UNIT_FIRST_UPDATE = client172612006_start_of_tick,
//!      combat.RETARGET_WAIT_WHILE_HELD = client172612006_hold_first_at_loss, actions.SUB_TICK_DELAY_ROUNDING =
//!      client172612006_made_next_tick, status.LEVEL_SET_HEAL_ORDER = client172612006_rescale_then_heal,
//!      targeting.PROJECTILE_HOLD_SCOPE = client172612006_hit_started_buildings_too, spawner.SPAWNED_FIRST_STEP =
//!      client172612006_births_unseen, and those of 0.1.72 after them in `MEASURED`) and the heroes' (RoyaleSim 0.1.72:
//!      `HEROES`, client_arms.rs `CLIENT_17456_HEROES`). The shipped ledger (the 16.635 client's, "16.635"'s empty overrides)
//!      ships most of them itself since RoyaleSim 0.1.73 (combat.STRAIGHT_SHOT_RANGE_END's since 0.1.72), as recorded 16.635
//!      battles read them; `LEDGER_KEEPS` lists the forty it keeps at another value;
//!      spells.BARRAGE_DROP_LAG, measured on the same client but read by the 17.456.261210 content alone, is no arm:
//!      the ledger ships the client's one_update (RoyaleSim 0.1.71), so every setup runs it and no client's overrides
//!      name it; so it is with placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS = client16635_can_place_on_buildings, the 16.635
//!      client's (RoyaleSim 0.1.72), which both 17.456 setups take from the ledger;
//!   7. the arms that read the table act under both 17.456 setups. Two of them act under neither the 16.635 setup nor the
//!      16.635 table with the arms forced on: a made object's lag of one tick (Calib::made_clock_lag) and the level set's
//!      order (level_set_rescales_first). The others act on the 16.635 table too (RoyaleSim 0.1.73): the hold's cycle test
//!      (troop_hold_needs_hit_started), the hidden births (first_update_hides_births) and the eight of `gated_0172`.
//!
//! PLANTS: client17456_heroes_arms_dropped (client_arms.rs `client_overrides`: they leave the heroes' keys out) turns 4, 5 and 6
//! red; client17456_measured_arms_dropped (client_arms.rs `client_overrides`: the 17.456 overrides leave the
//! measured keys out) turns 4, 5, 6 and 7 red; client17456_season90_table_left_out (state.rs
//! `CardTable::is_client_17456` leaves the Season 90 table out) turns 7 red; spark_aim_untested (state.rs
//! `Calib::spark_aim_tested`) turns 6 red.

use royalesim::client_arms::{client_overrides, CLIENT, CLIENT_17456, CLIENT_17456_20261207};
use royalesim::removed_arms::ARMS_REMOVED_IN;
use royalesim::state::{
    ArcPullClock, ArcPullContact, ArcPullLanding, AreaSpawnedAreaStart, AttachedAreaTiming, BarrageDropLag,
    BarrageLandingPhase, BuffDeathSpawnKamikaze, CageCaptiveDrag, Calib, CaptureDrag, CaptureRollStrikes, CardTable,
    ChainHopSpectral, CreationKnockBody, DamageMultiplierLastTick, DashStandKnock, DashStandRetarget, DeathRingDirection,
    DeathSlideKnock, DrillPendingLine, EvoCopyCount, ExplicitOffsetsFrame, FirstStepDyingContact, FlagWaterPoint, GhostPairAreaBirth,
    HeldPressRoute, HidingDamageWindow, HitStartedFlag, HitStunPressStart, IceKillOnFind,
    KeepTargetCastSearch, LevelSetHealOrder, LevelSetPhase, LifeStateAimFilter, LifeStateAimOnHold, LineSideMargin,
    LostTargetShot, NewbornFirstTarget, ProjectileHoldScope, RehideCancelClock, ReplanDropSegment, RerollHideWindow,
    RageGhostLapse, RamRecoilRunUp, RerollMovePhase, RingOnRise, SelfPullBody,
    RetargetWaitWhileHeld, ScheduledUnitFirstUpdate, SiegeEntryPick, SiegeNearStart, SightClipBehind, SpawnPathfindSurfaceAvoidance,
    SpawnPathfindSurfaceFacing, SpawnedFirstStep, SpawnerHitHoldStart, SpectralsAfterGeneral,
    SpellAsDeployNoDeployCells, SpinDeadTargetStep, SpinGuardStart, SquadMemberCast, StraightShotRangeEnd,
    StunnedDasherAvoidance, SubTickDelayRounding, SurgeEndWithoutRecovery, SwitchAvoidanceOffset, TimedJumpArrival,
    TimedJumpKnock, TroopSplashBuildingReach, WarpBackLanding, WarpHiding, WarpReturnFree, WarpReturnStart,
    WarpWalkStep,
};

/// The keys measured on client 17.456 and the arms its overrides select, written out here (not read from
/// client_arms.rs) so a change to the list is a change to this test.
const MEASURED: [(&str, &str); 54] = [
    ("combat.LOST_TARGET_SHOT", "\"client172612006_kept_point\""),
    ("combat.STRAIGHT_SHOT_RANGE_END", "\"client172612006_spark_aim_tested\""),
    ("spells.BARRAGE_LANDING_PHASE", "\"client172612006_newborn_unseen\""),
    ("spawner.SCHEDULED_UNIT_FIRST_UPDATE", "\"client172612006_start_of_tick\""),
    ("combat.RETARGET_WAIT_WHILE_HELD", "\"client172612006_hold_first_at_loss\""),
    ("actions.SUB_TICK_DELAY_ROUNDING", "\"client172612006_made_next_tick\""),
    ("status.LEVEL_SET_HEAL_ORDER", "\"client172612006_rescale_then_heal\""),
    ("targeting.PROJECTILE_HOLD_SCOPE", "\"client172612006_hit_started_buildings_too\""),
    ("spawner.SPAWNED_FIRST_STEP", "\"client172612006_births_unseen\""),
    ("combat.CAGE_CAPTIVE_DRAG", "\"client172612006_pull_centre\""),
    ("combat.DASH_STAND_KNOCK", "\"client172612006_count_runs_homes\""),
    ("spells.CAPTURE_ROLL_STRIKES", "\"client172612006_buffs_then_strikes\""),
    ("spawner.LIFE_STATE_AIM_FILTER", "\"client172612006_acquirable\""),
    ("spawner.DEATH_RING_DIRECTION", "\"client172612006_start_of_tick\""),
    ("targeting.NEWBORN_FIRST_TARGET", "\"client16635_hit_order\""),
    ("combat.TROOP_SPLASH_BUILDING_REACH", "\"client172612006_square_strict\""),
    ("combat.HIT_STARTED_FLAG", "\"client172612006_cleared_by_hit\""),
    ("targeting.SIGHT_CLIP_BEHIND", "\"client172612006_buildings_too\""),
    ("hide.DRILL_PENDING_LINE", "\"client172612006_pending_damage_too\""),
    ("formation.LINE_SIDE_MARGIN", "\"client172612006_row_margin\""),
    ("knockback.CREATION_KNOCK_BODY", "\"client172612006_knocked_point\""),
    ("spells.AREA_SPAWNED_AREA_START", "\"client172612006_life_from_next_tick\""),
    ("pathfinding.REPLAN_DROP_SEGMENT", "\"client172612006_frozen_at_plan\""),
    ("spawner.FIRST_STEP_DYING_CONTACT", "\"client16635_hit_order\""),
    ("spawner.LIFE_STATE_AIM_ON_HOLD", "\"client172612006_lost\""),
    ("movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE", "\"client172612006_from_surface_plus_2\""),
    ("movement.SPAWN_PATHFIND_SURFACE_FACING", "\"client172612006_faces_forward\""),
    ("collision.STUNNED_DASHER_AVOIDANCE", "\"client172612006_scans_from_second_held_tick\""),
    ("movement.PUSHED_JUMP_GOAL", "\"client172612006_landing_cell\""),
    ("combat.TIMED_JUMP_KNOCK", "\"client172612006_jump_waits\""),
    ("combat.TIMED_JUMP_ARRIVAL", "\"client172612006_steps_on\""),
    ("spawner.SPECTRALS_AFTER_GENERAL", "\"client172612006_with_him\""),
    ("targeting.REHIDE_CANCEL_CLOCK", "\"client172612006_from_cancel\""),
    ("status.BUFF_DEATH_SPAWN_KAMIKAZE", "\"client16635_deleted_at_hit\""),
    ("status.WARP_BACK_LANDING", "\"client16402_nearest_bank_half_row\""),
    ("spawner.EVO_COPY_COUNT", "\"client172612006_after_hit_tick\""),
    ("spawner.HIT_HOLD_START", "\"client172612006_hold_from_next_tick\""),
    ("spells.GHOST_PAIR_AREA_BIRTH", "\"client172612006_unseen_on_birth_tick\""),
    ("spawner.ICE_KILL_ON_FIND", "\"client172612006_kill_replaces_find\""),
    ("combat.WARP_HIDING", "\"client172612006_hidden_to_arrival\""),
    ("transform.SWITCH_AVOIDANCE_OFFSET", "\"client172612006_kept_decaying\""),
    ("combat.SPIN_DEAD_TARGET_STEP", "\"client172612006_route_kept\""),
    ("spells.CAPTURE_DRAG", "\"client172612006_eased_from_last_point\""),
    ("combat.CHAIN_HOP_SPECTRAL", "\"client172612006_takes_spectral\""),
    ("hide.HIDING_DAMAGE_WINDOW", "\"client172612006_hide_time_buffs_land\""),
    ("spawner.FLAG_WATER_POINT", "\"client172612006_first_dry_tile_row\""),
    ("knockback.DEATH_SLIDE_KNOCK", "\"client172612006_slide_count_kept\""),
    ("collision.SELF_PULL_BODY", "\"client172612006_pushes\""),
    ("pathfinding.HELD_PRESS_ROUTE", "\"client172612006_replanned_goal_dropped\""),
    ("charge.RAM_RECOIL_RUN_UP", "\"client172612006_recoil_steps_count\""),
    ("combat.DASH_STAND_RETARGET", "\"client172612006_kept_within_reach_plus_1000\""),
    ("hide.RING_ON_RISE", "\"client172612006_past_half_way_down\""),
    ("status.RAGE_GHOST_LAPSE", "\"client172612006_body_reached\""),
    ("combat.SIEGE_NEAR_START", "\"client172612006_past_target\""),
];

/// The heroes' keys measured on client 17.456 (RoyaleSim 0.1.72), each with its arm, written out here for the same reason.
const HEROES: [(&str, &str); 18] = [
    ("status.ARC_PULL_CLOCK", "\"client172612006_first_step_on_start\""),
    ("status.ARC_PULL_LANDING", "\"client172612006_even_ring_by_claim\""),
    ("collision.ARC_PULL_CONTACT", "\"client172612006_out_through_landing_plus_1\""),
    ("targeting.KEEP_TARGET_CAST_SEARCH", "\"client172612006_no_search\""),
    ("formation.EXPLICIT_OFFSETS_FRAME", "\"client172612006_left_lane_x_mirror_both_seats\""),
    ("status.SQUAD_MEMBER_CAST", "\"client172612006_next_tick\""),
    ("spells.ATTACHED_AREA_TIMING", "\"client172612006_every_tick_too\""),
    ("combat.SIEGE_ENTRY_PICK", "\"client172612006_again_on_new_target\""),
    ("status.LEVEL_SET_PHASE", "\"client16635_after_hits\""),
    ("status.DAMAGE_MULTIPLIER_LAST_TICK", "\"client172612006_off\""),
    ("combat.SURGE_END_WITHOUT_RECOVERY", "\"client172612006_swing_kept\""),
    ("combat.WARP_WALK_STEP", "\"client172612006_ordinary_walk\""),
    ("combat.WARP_RETURN_FREE", "\"client172612006_ordinary_walk\""),
    ("combat.WARP_RETURN_START", "\"client172612006_tick_later\""),
    ("status.HIT_STUN_PRESS_START", "\"client172612006_before_the_hold\""),
    ("combat.SPIN_GUARD_START", "\"client172612006_on_pick\""),
    ("spells.REROLL_HIDE_WINDOW", "\"client172612006_hit_through_log_tick\""),
    ("spells.REROLL_MOVE_PHASE", "\"client172612006_after_move\""),
];

/// The keys of both lists the ledger ships at another value (RoyaleSim 0.1.73 to 0.1.76), and that value: read another way on
/// recorded 16.635 battles, not yet scored on them, or met by no 16.635 card.
const LEDGER_KEEPS: [(&str, &str); 40] = [
    ("charge.RAM_RECOIL_RUN_UP", "held"),
    ("combat.DASH_STAND_RETARGET", "client16402_kept_to_mark"),
    ("hide.RING_ON_RISE", "every_rise"),
    ("status.RAGE_GHOST_LAPSE", "client16635_six_ticks"),
    ("combat.SIEGE_NEAR_START", "clamped_to_target"),
    ("pathfinding.HELD_PRESS_ROUTE", "client16402_replanned_after_stand"),
    ("combat.DASH_STAND_KNOCK", "client172612006_count_runs"),
    ("collision.SELF_PULL_BODY", "no_body"),
    ("knockback.DEATH_SLIDE_KNOCK", "slide_waits"),
    ("spawner.FLAG_WATER_POINT", "kept_on_water"),
    ("hide.HIDING_DAMAGE_WINDOW", "client16402_hide_time"),
    ("combat.CHAIN_HOP_SPECTRAL", "skips_invisible"),
    ("spells.REROLL_MOVE_PHASE", "status"),
    ("spells.REROLL_HIDE_WINDOW", "client16635_holders_let_go_next_tick"),
    ("spells.CAPTURE_DRAG", "client16635_eased_share"),
    ("combat.SPIN_DEAD_TARGET_STEP", "client16635_walks_on"),
    ("transform.SWITCH_AVOIDANCE_OFFSET", "dropped"),
    ("combat.WARP_HIDING", "client16402_first_step_both_ways"),
    ("spawner.ICE_KILL_ON_FIND", "find_kept"),
    ("spells.GHOST_PAIR_AREA_BIRTH", "struck_on_birth_tick"),
    ("spawner.HIT_HOLD_START", "client16635_one_more_step"),
    ("spawner.EVO_COPY_COUNT", "client15535_at_hit"),
    ("status.WARP_BACK_LANDING", "nominal_point"),
    ("status.BUFF_DEATH_SPAWN_KAMIKAZE", "spawns"),
    ("targeting.REHIDE_CANCEL_CLOCK", "after_last_step"),
    ("combat.TIMED_JUMP_KNOCK", "jump_ends"),
    ("combat.TIMED_JUMP_ARRIVAL", "rests_short"),
    ("movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE", "from_surface_tick"),
    ("movement.SPAWN_PATHFIND_SURFACE_FACING", "kept"),
    ("collision.STUNNED_DASHER_AVOIDANCE", "masked"),
    ("movement.PUSHED_JUMP_GOAL", "target"),
    ("actions.SUB_TICK_DELAY_ROUNDING", "floor_from_creation"),
    ("status.LEVEL_SET_HEAL_ORDER", "heal_then_rescale"),
    ("status.ARC_PULL_CLOCK", "claim_first_update_first_step_after_start"),
    ("status.ARC_PULL_LANDING", "ring_toward_start"),
    ("collision.ARC_PULL_CONTACT", "as_stunned"),
    ("formation.EXPLICIT_OFFSETS_FRAME", "owner_frame_negated_side1_left_lane_x_mirror"),
    ("status.SQUAD_MEMBER_CAST", "press_path"),
    ("combat.SURGE_END_WITHOUT_RECOVERY", "swing_dropped"),
    ("combat.WARP_RETURN_START", "client16402_next_tick"),
];

/// A 17.456 setup's table and pulse arm, then the measured arms and the heroes'.
fn setup(table: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut want = vec![("cards.CARD_TABLE", table), ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\"")];
    want.extend(MEASURED);
    want.extend(HEROES);
    want
}

/// The three 17.456 setups (the client, one of its builds, the Season 90 content) and the table each must select.
const SETUPS_17456: [(&str, CardTable); 3] = [
    ("17.456", CardTable::Client172612006),
    ("17.456.261206", CardTable::Client172612006),
    ("17.456-20261207", CardTable::Client172612006Dec07),
];

/// (1)
#[test]
fn the_modelled_client_is_the_ledger() {
    assert_eq!(CLIENT, "16.635");
    assert!(client_overrides("16.635").expect("16.635").is_empty());
    assert!(client_overrides("16.635.8").expect("16.635.8").is_empty());
}

/// (4)
#[test]
fn the_17456_client_selects_its_table_and_per_pulse() {
    assert_eq!(CLIENT_17456, "17.456");
    for name in ["17.456", "17.456.261206"] {
        let o = client_overrides(name).expect(name);
        let want = setup("\"client172612006\"");
        assert_eq!(o.len(), 2 + MEASURED.len() + HEROES.len(), "{name}: the table, per_pulse, the measured arms and the heroes': {o:?}");
        assert_eq!(o.len(), want.len(), "{name}: {o:?}");
        for (k, v) in want {
            assert_eq!(o.get(k).map(String::as_str), Some(v), "{name}: {k}");
        }
    }
    for bad in ["17.456.", "17.4561", "17.45"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains("known clients") && err.contains(CLIENT_17456), "{bad}: {err}");
    }
}

/// (5)
#[test]
fn the_17456_20261207_client_selects_its_own_table_and_per_pulse() {
    assert_eq!(CLIENT_17456_20261207, "17.456-20261207");
    let o = client_overrides("17.456-20261207").expect("17.456-20261207");
    let want = setup("\"client172612006_20261207\"");
    assert_eq!(o.len(), 2 + MEASURED.len() + HEROES.len(), "the table, per_pulse, the measured arms and the heroes': {o:?}");
    assert_eq!(o.len(), want.len(), "{o:?}");
    for (k, v) in want {
        assert_eq!(o.get(k).map(String::as_str), Some(v), "{k}");
    }
    // "17.456" and its builds keep their own table exactly
    for name in ["17.456", "17.456.261206", "17.456.20261207"] {
        let o = client_overrides(name).expect(name);
        assert_eq!(o.get("cards.CARD_TABLE").map(String::as_str), Some("\"client172612006\""), "{name}");
        assert_eq!(o.len(), 2 + MEASURED.len() + HEROES.len(), "{name}: {o:?}");
    }
    // the name is exact
    for bad in ["17.456-20261207.1", "17.456-2026120", "17.456-", "17.456-20261208", " 17.456-20261207"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains("known clients") && err.contains(CLIENT_17456_20261207), "{bad}: {err}");
    }
    // every refusal that lists the known clients names it
    for bad in ["17.0", "15.535.29", "16.402"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains(&format!("{CLIENT_17456_20261207:?}")), "{bad}: {err}");
    }
}

/// (2)
#[test]
fn an_older_client_is_refused_naming_the_release_that_removed_it() {
    for old in ["15.535", "15.535.29", "15.535.13", "16.402", "16.402.17"] {
        let err = client_overrides(old).expect_err(old);
        assert!(err.contains(ARMS_REMOVED_IN) && err.contains("known clients") && err.contains(CLIENT), "{old}: {err}");
    }
}

/// (3)
#[test]
fn an_unknown_client_is_refused_naming_the_known_one() {
    for bad in ["", "15", "15.5", "15.535.", "15.535x", "15.535.29a", "16.4", "16.635.", "17.0"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains("known clients") && err.contains(CLIENT), "{bad}: {err}");
    }
}

/// (6)
#[test]
fn the_17456_clients_run_the_arms_measured_on_their_battles_and_the_ledger_ships_what_16635_shares() {
    for (name, table) in SETUPS_17456 {
        let o = client_overrides(name).expect(name);
        let calib = Calib::shipped_with_overrides(&o).unwrap_or_else(|e| panic!("{name}: {e}")).0;
        assert_eq!(calib.card_table, table, "{name}");
        assert_eq!(calib.lost_target_shot, LostTargetShot::Client172612006KeptPoint, "{name}");
        assert_eq!(calib.straight_shot_range_end, StraightShotRangeEnd::Client172612006SparkAimTested, "{name}");
        assert_eq!(calib.barrage_landing_phase, BarrageLandingPhase::Client172612006NewbornUnseen, "{name}");
        assert_eq!(calib.scheduled_unit_first_update, ScheduledUnitFirstUpdate::Client172612006StartOfTick, "{name}");
        assert_eq!(calib.retarget_wait_while_held, RetargetWaitWhileHeld::Client172612006HoldFirstAtLoss, "{name}");
        assert_eq!(calib.sub_tick_delay_rounding, SubTickDelayRounding::Client172612006MadeNextTick, "{name}");
        assert_eq!(calib.level_set_heal_order, LevelSetHealOrder::Client172612006RescaleThenHeal, "{name}");
        assert_eq!(calib.projectile_hold_scope, ProjectileHoldScope::Client172612006HitStartedBuildingsToo, "{name}");
        assert_eq!(calib.spawned_first_step, SpawnedFirstStep::Client172612006BirthsUnseen, "{name}");
        // RoyaleSim 0.1.72.
        assert_eq!(calib.cage_captive_drag, CageCaptiveDrag::Client172612006PullCentre, "{name}");
        // RoyaleSim 0.1.75: the 0.1.72 arm with the homing of a dash whose count ran out in the knock on top.
        assert_eq!(calib.dash_stand_knock, DashStandKnock::Client172612006CountRunsHomes, "{name}");
        assert_eq!(calib.capture_roll_strikes, CaptureRollStrikes::Client172612006BuffsThenStrikes, "{name}");
        assert_eq!(calib.life_state_aim_filter, LifeStateAimFilter::Client172612006Acquirable, "{name}");
        assert_eq!(calib.death_ring_direction, DeathRingDirection::Client172612006StartOfTick, "{name}");
        assert_eq!(calib.newborn_first_target, NewbornFirstTarget::Client16635HitOrder, "{name}");
        assert_eq!(calib.troop_splash_building_reach, TroopSplashBuildingReach::Client172612006SquareStrict, "{name}");
        assert_eq!(calib.hit_started_flag, HitStartedFlag::Client172612006ClearedByHit, "{name}");
        assert_eq!(calib.sight_clip_behind, SightClipBehind::Client172612006BuildingsToo, "{name}");
        assert_eq!(calib.drill_pending_line, DrillPendingLine::Client172612006PendingDamageToo, "{name}");
        assert_eq!(calib.line_side_margin, LineSideMargin::Client172612006RowMargin, "{name}");
        assert_eq!(calib.creation_knock_body, CreationKnockBody::Client172612006KnockedPoint, "{name}");
        assert_eq!(calib.area_spawned_area_start, AreaSpawnedAreaStart::Client172612006LifeFromNextTick, "{name}");
        assert_eq!(calib.replan_drop_segment, ReplanDropSegment::Client172612006FrozenAtPlan, "{name}");
        assert_eq!(calib.first_step_dying_contact, FirstStepDyingContact::Client16635HitOrder, "{name}");
        assert_eq!(calib.life_state_aim_on_hold, LifeStateAimOnHold::Client172612006Lost, "{name}");
        // RoyaleSim 0.1.73.
        assert_eq!(calib.spawn_pathfind_surface_avoidance, SpawnPathfindSurfaceAvoidance::Client172612006FromSurfacePlus2, "{name}");
        assert_eq!(calib.spawn_pathfind_surface_facing, SpawnPathfindSurfaceFacing::Client172612006FacesForward, "{name}");
        assert_eq!(calib.stunned_dasher_avoidance, StunnedDasherAvoidance::Client172612006ScansFromSecondHeldTick, "{name}");
        // RoyaleSim 0.1.74: the Mega Knight's jump under a knockback, and its last native.
        assert_eq!(calib.timed_jump_knock, TimedJumpKnock::Client172612006JumpWaits, "{name}");
        assert_eq!(calib.timed_jump_arrival, TimedJumpArrival::Client172612006StepsOn, "{name}");
        // RoyaleSim 0.1.74: a dead General's Spectrals go on his own tick.
        assert_eq!(calib.spectrals_after_general, SpectralsAfterGeneral::Client172612006WithHim, "{name}");
        assert!(!calib.spectrals_fall_late(), "{name}: the Spectrals go with him");
        // RoyaleSim 0.1.74: a Royal Ghost's idle time counts from the tick its Target phase cancels its attack.
        assert_eq!(calib.rehide_cancel_clock, RehideCancelClock::Client172612006FromCancel, "{name}");
        // RoyaleSim 0.1.74: a Kamikaze unit that ends by its own hit leaves none of its curses' goblins.
        assert_eq!(calib.buff_death_spawn_kamikaze, BuffDeathSpawnKamikaze::Client16635DeletedAtHit, "{name}");
        // RoyaleSim 0.1.74: a Boss Bandit's warp back onto the river lands on the nearer bank.
        assert_eq!(calib.warp_back_landing, WarpBackLanding::Client16402NearestBankHalfRow, "{name}");
        // RoyaleSim 0.1.74: an Evo Skeletons group's room for a copy is read again at the end of the hit's tick.
        assert_eq!(calib.evo_copy_count, EvoCopyCount::Client172612006AfterHitTick, "{name}");
        // RoyaleSim 0.1.74: a hit's hold on a spawner steps its clock on the hold's last tick, not on the tick after the hit.
        assert_eq!(calib.spawner_hit_hold_start, SpawnerHitHoldStart::Client172612006HoldFromNextTick, "{name}");
        // RoyaleSim 0.1.74: an Evo Ghost's pair is in no area's reach on the tick it is made.
        assert_eq!(calib.ghost_pair_area_birth, GhostPairAreaBirth::Client172612006UnseenOnBirthTick, "{name}");
        // RoyaleSim 0.1.74: a Hero Ice Wizard's kill on its find's tick takes the kill branch.
        assert_eq!(calib.ice_kill_on_find, IceKillOnFind::Client172612006KillReplacesFind, "{name}");
        // RoyaleSim 0.1.74: a Hero Mega Minion's return warp hides him only to its arrival home.
        assert_eq!(calib.warp_hiding, WarpHiding::Client172612006HiddenToArrival, "{name}");
        // RoyaleSim 0.1.74: a Goblin Demolisher's switch keeps its avoidance offset, run down 10 a tick.
        assert_eq!(calib.switch_avoidance_offset, SwitchAvoidanceOffset::Client172612006KeptDecaying, "{name}");
        // RoyaleSim 0.1.74: a Hero Valkyrie standing in her spin stands on the tick she takes the next target after hers died;
        // RoyaleSim 0.1.75: and the pick after her walk-on step keeps the route she held (route_kept keeps stands_a_tick).
        assert_eq!(calib.spin_dead_target_step, SpinDeadTargetStep::Client172612006RouteKept, "{name}");
        assert!(calib.spin_walks_on() && calib.spin_stands_a_tick() && calib.spin_keeps_route(), "{name}");
        // RoyaleSim 0.1.74: an Evo Giant Snowball's carry reads the ball's point before its step.
        assert_eq!(calib.capture_drag, CaptureDrag::Client172612006EasedFromLastPoint, "{name}");
        // RoyaleSim 0.1.75: a chained shot's hop takes an Evo Skeleton Army's Spectral as a visible enemy.
        assert_eq!(calib.chain_hop_spectral, ChainHopSpectral::Client172612006TakesSpectral, "{name}");
        // RoyaleSim 0.1.75: a building going under takes what an effect carries through its going-under window.
        assert_eq!(calib.hide_hiding_damage_window, HidingDamageWindow::Client172612006HideTimeBuffsLand, "{name}");
        // RoyaleSim 0.1.75: a Hero Goblins' flag left on the river stands on the nearer bank's first dry row.
        assert_eq!(calib.flag_water_point, FlagWaterPoint::Client172612006FirstDryTileRow, "{name}");
        // RoyaleSim 0.1.75: a knock on a member mid death slide rides the slide's count at a constant speed.
        assert_eq!(calib.death_slide_knock, DeathSlideKnock::Client172612006SlideCountKept, "{name}");
        // RoyaleSim 0.1.75: a Fisherman pulling himself to a building pushes the units he passes.
        assert_eq!(calib.self_pull_body, SelfPullBody::Client172612006Pushes, "{name}");
        // RoyaleSim 0.1.75: a held press drops the route's goal cell with the route (and keeps the replan after the stand).
        assert_eq!(calib.held_press_route, HeldPressRoute::Client172612006ReplannedGoalDropped, "{name}");
        assert!(calib.held_press_replans() && calib.held_press_drops_goal(), "{name}");
        // RoyaleSim 0.1.76: an Evo Battle Ram's recoil steps out of its attack are run-up.
        assert_eq!(calib.ram_recoil_run_up, RamRecoilRunUp::Client172612006RecoilStepsCount, "{name}");
        // RoyaleSim 0.1.76: a dash stand drops a new target past the dash's reach + 1000.
        assert_eq!(calib.dash_stand_retarget, DashStandRetarget::Client172612006KeptWithinReachPlus1000, "{name}");
        // RoyaleSim 0.1.76: an Evo Tesla's rise from less than half way down makes no ring.
        assert_eq!(calib.ring_on_rise, RingOnRise::Client172612006PastHalfWayDown, "{name}");
        // RoyaleSim 0.1.76: the Rage reaches an Evo Lumberjack's ghost by its body and holds it its BuffTime.
        assert_eq!(calib.rage_ghost_lapse, RageGhostLapse::Client172612006BodyReached, "{name}");
        // RoyaleSim 0.1.76: a Hero Bowler's near siege shell starts past a nearer target.
        assert_eq!(calib.siege_near_start, SiegeNearStart::Client172612006PastTarget, "{name}");
        // The bomb's lag is no arm: the ledger ships the client's one_update, and no override names it.
        assert_eq!(calib.barrage_drop_lag, BarrageDropLag::OneUpdate, "{name}");
        assert!(!o.contains_key("spells.BARRAGE_DROP_LAG"), "{name}: {o:?}");
        // Nor are the own no-deploy cells: the ledger ships the 16.635 client's arm, and both 17.456 tables run it.
        assert_eq!(calib.spell_as_deploy_no_deploy_cells, SpellAsDeployNoDeployCells::Client16635CanPlaceOnBuildings, "{name}");
        assert!(calib.spell_no_deploy_cells_open() && calib.spark_aim_tested(), "{name}: the arms gated on client 16.635's tables act here too");
        assert!(!o.contains_key("placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS"), "{name}: {o:?}");
        // The heroes' arms: each on.
        assert_eq!(calib.arc_pull_clock, ArcPullClock::Client172612006FirstStepOnStart, "{name}");
        assert_eq!(calib.arc_pull_landing, ArcPullLanding::Client172612006EvenRingByClaim, "{name}");
        assert_eq!(calib.arc_pull_contact, ArcPullContact::Client172612006OutThroughLandingPlus1, "{name}");
        assert_eq!(calib.keep_target_cast_search, KeepTargetCastSearch::Client172612006NoSearch, "{name}");
        assert_eq!(calib.explicit_offsets_frame, ExplicitOffsetsFrame::Client172612006LeftLaneXMirrorBothSeats, "{name}");
        assert_eq!(calib.squad_member_cast, SquadMemberCast::Client172612006NextTick, "{name}");
        assert_eq!(calib.attached_area_timing, AttachedAreaTiming::Client172612006EveryTickToo, "{name}");
        assert_eq!(calib.siege_entry_pick, SiegeEntryPick::Client172612006AgainOnNewTarget, "{name}");
        assert_eq!(calib.level_set_phase, LevelSetPhase::Client16635AfterHits, "{name}");
        assert_eq!(calib.damage_multiplier_last_tick, DamageMultiplierLastTick::Client172612006Off, "{name}");
        assert_eq!(calib.surge_end_without_recovery, SurgeEndWithoutRecovery::Client172612006SwingKept, "{name}");
        assert_eq!(calib.warp_walk_step, WarpWalkStep::Client172612006OrdinaryWalk, "{name}");
        assert_eq!(calib.warp_return_free, WarpReturnFree::Client172612006OrdinaryWalk, "{name}");
        assert_eq!(calib.warp_return_start, WarpReturnStart::Client172612006TickLater, "{name}");
        assert_eq!(calib.hit_stun_press_start, HitStunPressStart::Client172612006BeforeTheHold, "{name}");
        assert_eq!(calib.spin_guard_start, SpinGuardStart::Client172612006OnPick, "{name}");
        // RoyaleSim 0.1.75: a re-rolled Barbarian takes the hits of its log's tick.
        assert_eq!(calib.reroll_hide_window, RerollHideWindow::Client172612006HitThroughLogTick, "{name}");
        // RoyaleSim 0.1.75: a re-roll's slide and ride write the Barbarian's point after the move pass.
        assert_eq!(calib.reroll_move_phase, RerollMovePhase::Client172612006AfterMove, "{name}");
    }
    let text = royalesim::py::EMBEDDED_CALIBRATION_JSON;
    let shipped: serde_json::Value = serde_json::from_str(text).expect("the ledger is JSON");
    for (key, arm) in MEASURED.into_iter().chain(HEROES) {
        let (section, name) = key.split_once('.').expect("section.KEY");
        let want = LEDGER_KEEPS.iter().find(|(k, _)| *k == key).map_or(arm.trim_matches('"'), |(_, v)| *v);
        assert_eq!(shipped[section][name]["value"], want, "{key}: the shipped value");
        let candidates = shipped[section][name]["candidates"].as_array().expect("its candidates");
        assert!(candidates.iter().any(|c| c == arm.trim_matches('"')), "{key}: {arm} is a candidate: {candidates:?}");
    }
    let ledger = client_overrides("16.635").expect("16.635");
    for calib in [Calib::shipped(), Calib::shipped_with_overrides(&ledger).expect("16.635").0] {
        assert_eq!(calib.card_table, CardTable::Client160635007Nov03);
        // Shipped since RoyaleSim 0.1.72 and 0.1.73, read on recorded 16.635 battles; the values are in `LEDGER_KEEPS`.
        assert_eq!(calib.straight_shot_range_end, StraightShotRangeEnd::Client172612006SparkAimTested);
        assert_eq!(calib.spell_as_deploy_no_deploy_cells, SpellAsDeployNoDeployCells::Client16635CanPlaceOnBuildings);
        assert!(calib.spell_no_deploy_cells_open() && calib.spark_aim_tested());
        assert_eq!(calib.lost_target_shot, LostTargetShot::Client172612006KeptPoint);
        assert_eq!(calib.projectile_hold_scope, ProjectileHoldScope::Client172612006HitStartedBuildingsToo);
        assert_eq!(calib.sub_tick_delay_rounding, SubTickDelayRounding::FloorFromCreation);
        assert_eq!(calib.level_set_heal_order, LevelSetHealOrder::HealThenRescale);
        assert_eq!(calib.creation_knock_body, CreationKnockBody::Client172612006KnockedPoint);
        assert_eq!(calib.warp_return_start, WarpReturnStart::Client16402NextTick);
        assert_eq!(calib.spin_guard_start, SpinGuardStart::Client172612006OnPick);
        // Not yet scored on recorded 16.635 battles: the ledger keeps the older values (RoyaleSim 0.1.74).
        assert_eq!(calib.timed_jump_knock, TimedJumpKnock::JumpEnds);
        assert_eq!(calib.timed_jump_arrival, TimedJumpArrival::RestsShort);
        assert_eq!(calib.rehide_cancel_clock, RehideCancelClock::AfterLastStep);
        assert_eq!(calib.buff_death_spawn_kamikaze, BuffDeathSpawnKamikaze::Spawns);
        assert_eq!(calib.warp_back_landing, WarpBackLanding::NominalPoint);
        assert_eq!(calib.evo_copy_count, EvoCopyCount::Client15535AtHit);
        assert_eq!(calib.spawner_hit_hold_start, SpawnerHitHoldStart::Client16635OneMoreStep);
        assert_eq!(calib.ghost_pair_area_birth, GhostPairAreaBirth::StruckOnBirthTick);
        assert_eq!(calib.ice_kill_on_find, IceKillOnFind::FindKept);
        assert_eq!(calib.warp_hiding, WarpHiding::Client16402FirstStepBothWays);
        assert_eq!(calib.switch_avoidance_offset, SwitchAvoidanceOffset::Dropped);
        assert_eq!(calib.spin_dead_target_step, SpinDeadTargetStep::Client16635WalksOn);
        assert!(calib.spin_walks_on() && !calib.spin_stands_a_tick() && !calib.spin_keeps_route());
        assert_eq!(calib.capture_drag, CaptureDrag::Client16635EasedShare);
        // Not yet scored on recorded 16.635 battles: the ledger keeps the older value (RoyaleSim 0.1.75).
        assert_eq!(calib.reroll_hide_window, RerollHideWindow::Client16635HoldersLetGoNextTick);
        assert_eq!(calib.reroll_move_phase, RerollMovePhase::Status);
        assert_eq!(calib.chain_hop_spectral, ChainHopSpectral::SkipsInvisible);
        assert_eq!(calib.hide_hiding_damage_window, HidingDamageWindow::Client16402HideTime);
        assert_eq!(calib.flag_water_point, FlagWaterPoint::KeptOnWater);
        assert_eq!(calib.death_slide_knock, DeathSlideKnock::SlideWaits);
        assert_eq!(calib.self_pull_body, SelfPullBody::NoBody);
        assert_eq!(calib.dash_stand_knock, DashStandKnock::Client172612006CountRuns);
        assert_eq!(calib.held_press_route, HeldPressRoute::Client16402ReplannedAfterStand);
        assert!(calib.held_press_replans() && !calib.held_press_drops_goal());
        // Not yet scored on recorded 16.635 battles: the ledger keeps the older value (RoyaleSim 0.1.76).
        assert_eq!(calib.ram_recoil_run_up, RamRecoilRunUp::Held);
        assert_eq!(calib.dash_stand_retarget, DashStandRetarget::Client16402KeptToMark);
        assert_eq!(calib.ring_on_rise, RingOnRise::EveryRise);
        assert_eq!(calib.rage_ghost_lapse, RageGhostLapse::Client16635SixTicks);
        assert_eq!(calib.siege_near_start, SiegeNearStart::ClampedToTarget);
        // Shipped since RoyaleSim 0.1.74, the 17.456 client's arm: on the 16.635 table it plays that client's next tick.
        assert_eq!(calib.spectrals_after_general, SpectralsAfterGeneral::Client172612006WithHim);
        assert!(calib.spectrals_fall_late());
        // Shipped since RoyaleSim 0.1.71: the 17.456 client's lag, which only its 17.456.261210 content reads.
        assert_eq!(calib.barrage_drop_lag, BarrageDropLag::OneUpdate);
    }
}

/// The 0.1.72 arms that read the table, as the engine asks for them. All act on the 16.635 table too.
fn gated_0172(c: &Calib) -> [bool; 8] {
    [
        c.building_hold_needs_hit_started(),
        c.life_aim_acquirable_only(),
        c.ring_keeps_attack_heading(),
        c.newborns_aim_in_hit_order() && c.births_meet_hit_order(),
        c.splash_building_square(),
        c.hit_clears_started(),
        c.sight_clips_buildings(),
        c.drill_reads_pending(),
    ]
}

/// (7) Plants: client17456_measured_arms_dropped, client17456_season90_table_left_out.
#[test]
fn the_table_gated_arms_act_under_both_17456_setups_and_all_but_two_on_the_16635_table() {
    for (name, table) in SETUPS_17456 {
        let calib = Calib::shipped_with_overrides(&client_overrides(name).expect(name)).expect(name).0;
        assert_eq!(calib.card_table, table, "{name}");
        assert!(table.is_client_17456(), "{name}: {table:?} is a table of the 17.456 client");
        assert_eq!(calib.made_clock_lag(), 1, "{name}: a made object's delays count from the next tick");
        assert!(calib.level_set_rescales_first(), "{name}: the level set rescales first, then heals");
        assert!(calib.troop_hold_needs_hit_started(), "{name}: a troop's hold past its keep reach needs its hit started");
        assert!(calib.first_update_hides_births(), "{name}: a newborn's first update leaves the tick's births out");
        assert_eq!(gated_0172(&calib), [true; 8], "{name}");
    }
    // The 16.635 setup: the shipped arms, all but the made object's lag and the level set's order.
    let c16 = Calib::shipped_with_overrides(&client_overrides("16.635").expect("16.635")).expect("16.635").0;
    assert_eq!(c16.made_clock_lag(), 0);
    assert!(!c16.level_set_rescales_first());
    assert!(c16.troop_hold_needs_hit_started());
    assert!(c16.first_update_hides_births());
    assert_eq!(gated_0172(&c16), [true; 8], "the 16.635 setup");
    // The arms forced on the 16.635 table: those two still do not turn there.
    let mut forced = client_overrides("17.456").expect("17.456");
    forced.insert("cards.CARD_TABLE".to_string(), "\"client160635007_20261103\"".to_string());
    let c = Calib::shipped_with_overrides(&forced).expect("the arms on the 16.635 table").0;
    assert_eq!(c.card_table, CardTable::Client160635007Nov03);
    assert_eq!(c.sub_tick_delay_rounding, SubTickDelayRounding::Client172612006MadeNextTick, "the arms are on");
    assert_eq!(c.made_clock_lag(), 0, "the 16.635 table: no lag");
    assert!(!c.level_set_rescales_first(), "the 16.635 table: the old order");
    assert!(c.troop_hold_needs_hit_started() && c.first_update_hides_births(), "the 16.635 table");
    assert_eq!(gated_0172(&c), [true; 8], "the 16.635 table");
}
