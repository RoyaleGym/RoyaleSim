"""client_arms: the calibration overrides that run one client's measured setup (docs/api.md).

WHAT THIS PINS. The engine models client 16.635: `royalesim.client_arms("16.635")` is {} (the ledger is that client's).
The older clients' own mechanics were removed in RoyaleSim 0.1.62, so asking for "15.535.29" or "16.402" is a
ValueError naming that release, and an unknown client is a ValueError naming the known one. "17.456-20261207" (exactly)
selects the table of the 17.456 client's Season 90 content (2026-12-07) with per_pulse; "17.456" keeps its own table.
Both 17.456 setups also run the arms measured on that client's battles (RoyaleSim 0.1.69 to 0.1.76; MEASURED
below), and a battle builds under each; "16.635" stays {}, the ledger's own arms.
spells.BARRAGE_DROP_LAG, measured on the same client, is no arm: the ledger ships its one_update since 0.1.71.

PLANTS. client17456_measured_arms_dropped and client17456_heroes_arms_dropped (client_arms.rs `client_overrides`) turn
the 17.456 cases red.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")


def test_the_modelled_client_is_the_ledger():
    assert royalesim.client_arms("16.635") == {}
    assert royalesim.client_arms("16.635.8") == {}


@pytest.mark.parametrize("old", ["15.535.29", "15.535", "16.402", "16.402.17"])
def test_an_older_client_is_refused(old):
    # the phrase RoyaleGym's client check matches stays in the error
    with pytest.raises(ValueError, match=r"removed in RoyaleSim.*known clients.*16\.635"):
        royalesim.client_arms(old)


def test_an_unknown_client_is_refused():
    with pytest.raises(ValueError, match=r"known clients.*16\.635"):
        royalesim.client_arms("17.0")


#: The arms measured on client 17.456, which both of its setups run.
MEASURED = {"combat.LOST_TARGET_SHOT": '"client172612006_kept_point"',
            "combat.STRAIGHT_SHOT_RANGE_END": '"client172612006_spark_aim_tested"',
            "spells.BARRAGE_LANDING_PHASE": '"client172612006_newborn_unseen"',
            "spawner.SCHEDULED_UNIT_FIRST_UPDATE": '"client172612006_start_of_tick"',
            "combat.RETARGET_WAIT_WHILE_HELD": '"client172612006_hold_first_at_loss"',
            "actions.SUB_TICK_DELAY_ROUNDING": '"client172612006_made_next_tick"',
            "status.LEVEL_SET_HEAL_ORDER": '"client172612006_rescale_then_heal"',
            "targeting.PROJECTILE_HOLD_SCOPE": '"client172612006_hit_started_buildings_too"',
            "spawner.SPAWNED_FIRST_STEP": '"client172612006_births_unseen"',
            "combat.CAGE_CAPTIVE_DRAG": '"client172612006_pull_centre"',
            "combat.DASH_STAND_KNOCK": '"client172612006_count_runs_homes"',
            "spells.CAPTURE_ROLL_STRIKES": '"client172612006_buffs_then_strikes"',
            "spawner.LIFE_STATE_AIM_FILTER": '"client172612006_acquirable"',
            "spawner.DEATH_RING_DIRECTION": '"client172612006_start_of_tick"',
            "targeting.NEWBORN_FIRST_TARGET": '"client16635_hit_order"',
            "combat.TROOP_SPLASH_BUILDING_REACH": '"client172612006_square_strict"',
            "combat.HIT_STARTED_FLAG": '"client172612006_cleared_by_hit"',
            "targeting.SIGHT_CLIP_BEHIND": '"client172612006_buildings_too"',
            "hide.DRILL_PENDING_LINE": '"client172612006_pending_damage_too"',
            "status.ARC_PULL_CLOCK": '"client172612006_first_step_on_start"',
            "status.ARC_PULL_LANDING": '"client172612006_even_ring_by_claim"',
            "collision.ARC_PULL_CONTACT": '"client172612006_out_through_landing_plus_1"',
            "targeting.KEEP_TARGET_CAST_SEARCH": '"client172612006_no_search"',
            "formation.EXPLICIT_OFFSETS_FRAME": '"client172612006_left_lane_x_mirror_both_seats"',
            "status.SQUAD_MEMBER_CAST": '"client172612006_next_tick"',
            "spells.ATTACHED_AREA_TIMING": '"client172612006_every_tick_too"',
            "combat.SIEGE_ENTRY_PICK": '"client172612006_again_on_new_target"',
            "status.LEVEL_SET_PHASE": '"client16635_after_hits"',
            "status.DAMAGE_MULTIPLIER_LAST_TICK": '"client172612006_off"',
            "combat.SURGE_END_WITHOUT_RECOVERY": '"client172612006_swing_kept"',
            "combat.WARP_WALK_STEP": '"client172612006_ordinary_walk"',
            "combat.WARP_RETURN_FREE": '"client172612006_ordinary_walk"',
            "combat.WARP_RETURN_START": '"client172612006_tick_later"',
            "formation.LINE_SIDE_MARGIN": '"client172612006_row_margin"',
            "knockback.CREATION_KNOCK_BODY": '"client172612006_knocked_point"',
            "spells.AREA_SPAWNED_AREA_START": '"client172612006_life_from_next_tick"',
            "pathfinding.REPLAN_DROP_SEGMENT": '"client172612006_frozen_at_plan"',
            "spawner.FIRST_STEP_DYING_CONTACT": '"client16635_hit_order"',
            "spawner.LIFE_STATE_AIM_ON_HOLD": '"client172612006_lost"',
            "movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE": '"client172612006_from_surface_plus_2"',
            "movement.SPAWN_PATHFIND_SURFACE_FACING": '"client172612006_faces_forward"',
            "collision.STUNNED_DASHER_AVOIDANCE": '"client172612006_scans_from_second_held_tick"',
            "movement.PUSHED_JUMP_GOAL": '"client172612006_landing_cell"',
            "combat.TIMED_JUMP_KNOCK": '"client172612006_jump_waits"',
            "combat.TIMED_JUMP_ARRIVAL": '"client172612006_steps_on"',
            "spawner.SPECTRALS_AFTER_GENERAL": '"client172612006_with_him"',
            "targeting.REHIDE_CANCEL_CLOCK": '"client172612006_from_cancel"',
            "status.BUFF_DEATH_SPAWN_KAMIKAZE": '"client16635_deleted_at_hit"',
            "status.WARP_BACK_LANDING": '"client16402_nearest_bank_half_row"',
            "spawner.EVO_COPY_COUNT": '"client172612006_after_hit_tick"',
            "spawner.HIT_HOLD_START": '"client172612006_hold_from_next_tick"',
            "spells.GHOST_PAIR_AREA_BIRTH": '"client172612006_unseen_on_birth_tick"',
            "spawner.ICE_KILL_ON_FIND": '"client172612006_kill_replaces_find"',
            "combat.WARP_HIDING": '"client172612006_hidden_to_arrival"',
            "transform.SWITCH_AVOIDANCE_OFFSET": '"client172612006_kept_decaying"',
            "combat.SPIN_DEAD_TARGET_STEP": '"client172612006_route_kept"',
            "spells.CAPTURE_DRAG": '"client172612006_eased_from_last_point"',
            "combat.CHAIN_HOP_SPECTRAL": '"client172612006_takes_spectral"',
            "hide.HIDING_DAMAGE_WINDOW": '"client172612006_hide_time_buffs_land"',
            "spawner.FLAG_WATER_POINT": '"client172612006_first_dry_tile_row"',
            "knockback.DEATH_SLIDE_KNOCK": '"client172612006_slide_count_kept"',
            "collision.SELF_PULL_BODY": '"client172612006_pushes"',
            "pathfinding.HELD_PRESS_ROUTE": '"client172612006_replanned_goal_dropped"',
            "charge.RAM_RECOIL_RUN_UP": '"client172612006_recoil_steps_count"',
            "combat.DASH_STAND_RETARGET": '"client172612006_kept_within_reach_plus_1000"',
            "hide.RING_ON_RISE": '"client172612006_past_half_way_down"',
            "status.RAGE_GHOST_LAPSE": '"client172612006_body_reached"',
            "combat.SIEGE_NEAR_START": '"client172612006_past_target"',
            "status.HIT_STUN_PRESS_START": '"client172612006_before_the_hold"',
            "combat.SPIN_GUARD_START": '"client172612006_on_pick"',
            "spells.REROLL_HIDE_WINDOW": '"client172612006_hit_through_log_tick"',
            "spells.REROLL_MOVE_PHASE": '"client172612006_after_move"'}


@pytest.mark.parametrize("name", ["17.456", "17.456.261206"])
def test_the_17456_client_selects_its_table_and_per_pulse(name):
    assert royalesim.client_arms(name) == {"cards.CARD_TABLE": '"client172612006"',
                                           "status.BUFF_PULSE_AMOUNT": '"per_pulse"', **MEASURED}


def test_the_17456_20261207_client_selects_its_own_table_and_per_pulse():
    assert royalesim.client_arms("17.456-20261207") == {"cards.CARD_TABLE": '"client172612006_20261207"',
                                                        "status.BUFF_PULSE_AMOUNT": '"per_pulse"', **MEASURED}


@pytest.mark.parametrize("bad", ["17.456-20261207.1", "17.456-20261208", "17.0"])
def test_an_unknown_client_names_the_20261207_key(bad):
    with pytest.raises(ValueError, match=r'known clients.*"17\.456-20261207"'):
        royalesim.client_arms(bad)


@pytest.mark.parametrize(("name", "table"), [("17.456", "cards-172612006.5"),
                                             ("17.456-20261207", "cards-172612006-20261207.3")])
def test_a_battle_builds_and_plays_under_each_17456_setup_with_its_measured_arms(name, table):
    over = royalesim.client_arms(name)
    assert len(MEASURED) == 72
    assert all(over.get(k) == v for k, v in MEASURED.items())
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    assert b.card_table() == table
    b.reset(1, [list(range(8)), list(range(8))], 0, 0, None, None, [])
    b.step([], 40)
    blob, h = b.save(), b.state_hash()
    again = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    again.load(blob)
    assert again.state_hash() == h, "a save made under the measured arms restores under them"


@pytest.mark.parametrize("name", ["16.635", "17.456", "17.456-20261207"])
def test_the_bomb_lag_is_the_ledgers_in_every_setup(name):
    """spells.BARRAGE_DROP_LAG: no client's overrides name it, and the compiled-in ledger ships the 17.456 client's
    one_update (RoyaleSim 0.1.71), which only that client's 17.456.261210 content reads."""
    assert "spells.BARRAGE_DROP_LAG" not in royalesim.client_arms(name)
    ledger = json.loads(royalesim.EMBEDDED_CALIBRATION_JSON)
    assert ledger["spells"]["BARRAGE_DROP_LAG"]["value"] == "one_update"
