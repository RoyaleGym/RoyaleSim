//! THE CLIENT THE ENGINE MODELS (`client_overrides`; Python `royalesim.client_arms`).
//!
//! The ledger (data/calibration.json) ships client 16.635's mechanics. The older clients' own mechanics (15.535.29's
//! list of arms, which ran a replay of a capture that client recorded) were removed in RoyaleSim 0.1.62
//! (removed_arms.rs): a battle on an older client's rules is no longer runnable, and asking for one is refused.
#![allow(unexpected_cfgs)]

use std::collections::BTreeMap;

/// The ledger key whose arm picks the card values a battle runs (state.rs `CardValuesArm`).
pub const CARD_VALUES_KEY: &str = "cards.CLIENT16402_VALUES";

/// The client the engine models.
pub const CLIENT: &str = "16.635";

/// THE 17.456 CLIENT (build 172612006): its table, the pulse arm its per-hit buffs need, and the arms measured on
/// that client's battles (`CLIENT_17456_MEASURED`); `client_overrides` adds the heroes' (`CLIENT_17456_HEROES`). Its other
/// mechanics are the ledger's (the keys the 17.456 data reworks act only where that data's shapes appear, and ship that
/// client's reading where it was measured).
pub const CLIENT_17456: &str = "17.456";
pub const CLIENT_17456_ARMS: &[(&str, &str)] = &[
    ("cards.CARD_TABLE", "\"client172612006\""),
    ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\""),
    CLIENT_17456_MEASURED[0],
    CLIENT_17456_MEASURED[1],
    CLIENT_17456_MEASURED[2],
    CLIENT_17456_MEASURED[3],
    CLIENT_17456_MEASURED[4],
    CLIENT_17456_MEASURED[5],
    CLIENT_17456_MEASURED[6],
    CLIENT_17456_MEASURED[7],
    CLIENT_17456_MEASURED[8],
    CLIENT_17456_MEASURED[9],
    CLIENT_17456_MEASURED[10],
    CLIENT_17456_MEASURED[11],
    CLIENT_17456_MEASURED[12],
    CLIENT_17456_MEASURED[13],
    CLIENT_17456_MEASURED[14],
    CLIENT_17456_MEASURED[15],
    CLIENT_17456_MEASURED[16],
    CLIENT_17456_MEASURED[17],
    CLIENT_17456_MEASURED[18],
    CLIENT_17456_MEASURED[19],
    CLIENT_17456_MEASURED[20],
    CLIENT_17456_MEASURED[21],
    CLIENT_17456_MEASURED[22],
    CLIENT_17456_MEASURED[23],
    CLIENT_17456_MEASURED[24],
    CLIENT_17456_MEASURED[25],
    CLIENT_17456_MEASURED[26],
    CLIENT_17456_MEASURED[27],
    CLIENT_17456_MEASURED[28],
    CLIENT_17456_MEASURED[29],
    CLIENT_17456_MEASURED[30],
    CLIENT_17456_MEASURED[31],
    CLIENT_17456_MEASURED[32],
    CLIENT_17456_MEASURED[33],
    CLIENT_17456_MEASURED[34],
    CLIENT_17456_MEASURED[35],
    CLIENT_17456_MEASURED[36],
    CLIENT_17456_MEASURED[37],
    CLIENT_17456_MEASURED[38],
    CLIENT_17456_MEASURED[39],
    CLIENT_17456_MEASURED[40],
    CLIENT_17456_MEASURED[41],
    CLIENT_17456_MEASURED[42],
    CLIENT_17456_MEASURED[43],
    CLIENT_17456_MEASURED[44],
    CLIENT_17456_MEASURED[45],
    CLIENT_17456_MEASURED[46],
    CLIENT_17456_MEASURED[47],
    CLIENT_17456_MEASURED[48],
    CLIENT_17456_MEASURED[49],
    CLIENT_17456_MEASURED[50],
    CLIENT_17456_MEASURED[51],
    CLIENT_17456_MEASURED[52],
    CLIENT_17456_MEASURED[53],
];

/// THE ARMS MEASURED ON CLIENT 17.456, which both of its tables take. Each arm is a candidate of its key, and those
/// that read the table act on a table of the 17.456 client (state.rs `CardTable::is_client_17456`) or of client 16.635 and
/// newer (`CardTable::follows_client_16635`). Client 16.635's battles read most of them too, and the ledger ships those
/// itself: combat.STRAIGHT_SHOT_RANGE_END's since RoyaleSim 0.1.72, and since 0.1.73 every other one of this list except
/// actions.SUB_TICK_DELAY_ROUNDING's, status.LEVEL_SET_HEAL_ORDER's, the movement update's four and those of 0.1.74, 0.1.75 and 0.1.76;
/// since 0.1.74 it ships spawner.SPECTRALS_AFTER_GENERAL's too, whose arm plays the 16.635 client's next tick on
/// the 16.635 table. Those entries name the shipped value and stay listed, so the 17.456 setups' overrides do not change.
///   - RoyaleSim 0.1.69, scored together by override on six recorded 17.456 battles (within 250 0.9523 -> 0.9541, hp
///     exact 0.9690 -> 0.9721, two battles' first divergence later and none earlier): a Firecracker's swing outlives the
///     reuse of its lost target's slot and shoots and recoils from the point the target held
///     (combat.LOST_TARGET_SHOT = client172612006_kept_point), and her spark tests the step that reaches its aim point
///     (combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested).
///   - RoyaleSim 0.1.71, the seven after them (all nine on: the six battles within 250 0.9523 -> 0.9709 and hp exact
///     0.9690 -> 0.9821, three battles' first divergence later and none earlier; 42 recorded 17.456 battles from the
///     first five arms' 0.9159 / 0.9552 to 0.9363 / 0.9665, none earlier): an Evo Cannon's bomb passes over a unit
///     born on its landing tick (spells.BARRAGE_LANDING_PHASE = client172612006_newborn_unseen); a Graveyard Skeleton's
///     creation-tick update meets its neighbours where they began the tick (spawner.SCHEDULED_UNIT_FIRST_UPDATE =
///     client172612006_start_of_tick); a stun on the kill tick spends its counted phase where the post-kill wait starts
///     (combat.RETARGET_WAIT_WHILE_HELD = client172612006_hold_first_at_loss); an object made during a tick counts its
///     delayed actions from the next tick (actions.SUB_TICK_DELAY_ROUNDING = client172612006_made_next_tick); a hero's
///     level set rescales its hitpoints first and heals after (status.LEVEL_SET_HEAL_ORDER =
///     client172612006_rescale_then_heal; the level set's phase is one of `CLIENT_17456_HEROES`); a
///     projectile troop holds past its keep reach only once its hit has started (targeting.PROJECTILE_HOLD_SCOPE, then
///     client172612006_hit_started); and a newborn's first update does not meet the tick's other newborns
///     (spawner.SPAWNED_FIRST_STEP = client172612006_births_unseen).
///   - RoyaleSim 0.1.72, the sixteen keys after them, and the hold with buildings in it (targeting.PROJECTILE_HOLD_SCOPE =
///     client172612006_hit_started_buildings_too), from recorded 17.456 battles and scenes: an Evo Goblin Cage's captive
///     moves by contact while held and is dragged by its distance from the cage's pull centre (combat.CAGE_CAPTIVE_DRAG =
///     client172612006_pull_centre; that centre is not mirrored by side); a dasher's stand counts on through a knockback
///     (combat.DASH_STAND_KNOCK = client172612006_count_runs); an Evo Giant Snowball's roll strikes the tick after it finds
///     (spells.CAPTURE_ROLL_STRIKES = client172612006_buffs_then_strikes); a Goblin Hut aims at no enemy an attacker could
///     not take (spawner.LIFE_STATE_AIM_FILTER = client172612006_acquirable); a unit in its attack lays its death ring by
///     the heading the attack gave it (spawner.DEATH_RING_DIRECTION = client172612006_start_of_tick); what a death leaves can
///     aim at a unit that a later hit of the tick kills, the kamikaze whose hit it was among them
///     (targeting.NEWBORN_FIRST_TARGET = client16635_hit_order since 0.1.73); a unit's splash reaches a
///     building by its square (combat.TROOP_SPLASH_BUILDING_REACH = client172612006_square_strict); a hit leaves no swing
///     under way (combat.HIT_STARTED_FLAG = client172612006_cleared_by_hit); a troop passes over a building far behind it
///     (targeting.SIGHT_CLIP_BEHIND = client172612006_buildings_too); an Evo Goblin Drill's building is let go once the
///     shots flying at it reach its hide line (hide.DRILL_PENDING_LINE = client172612006_pending_damage_too); a line's centre
///     keeps off the outermost tile columns its row names (formation.LINE_SIDE_MARGIN = client172612006_row_margin); a unit a
///     boulder kills as it comes out pushes its neighbours from the point the knock takes it to
///     (knockback.CREATION_KNOCK_BODY = client172612006_knocked_point); the Goblin Curse's inner circle acts once more at its
///     end (spells.AREA_SPAWNED_AREA_START = client172612006_life_from_next_tick); a unit that drops its route's next node on
///     the tick it plans keeps the plan's direction (pathfinding.REPLAN_DROP_SEGMENT = client172612006_frozen_at_plan); the
///     units a later hit of its own birth tick kills push a newborn (spawner.FIRST_STEP_DYING_CONTACT =
///     client16635_hit_order since 0.1.73); and a
///     stunned Goblin Hut loses its aim and takes the nearest as the stun ends (spawner.LIFE_STATE_AIM_ON_HOLD =
///     client172612006_lost).
///   - RoyaleSim 0.1.73, four keys on the movement update: a Miner that comes up faces his side's forward
///     (movement.SPAWN_PATHFIND_SURFACE_FACING = client172612006_faces_forward) and starts his avoidance scan two ticks later
///     (movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE = client172612006_from_surface_plus_2); a Bandit a stun holds in her
///     attack runs that scan from the hold's second tick, as a held walker does (collision.STUNNED_DASHER_AVOIDANCE =
///     client172612006_scans_from_second_held_tick; collision.HELD_UNIT_AVOIDANCE = client16635_walkers_scan, which the
///     ledger ships, holds the same rule for every held unit, so the key acts only beside another value of that one); and a
///     unit pushed in its river jump flies on to its landing cell (movement.PUSHED_JUMP_GOAL = client172612006_landing_cell).
///   - RoyaleSim 0.1.74, the Mega Knight's jump: a knockback in flight does not end it, its clocks wait one tick for each
///     pushed tick, and after the push he flies at his target while it is out of his Range and stands while it is in it; a
///     jump whose blow has landed ends on its time, and a stand whose count is reached on the ladder jumps there
///     (combat.TIMED_JUMP_KNOCK = client172612006_jump_waits); and a jump that arrives a native short before its blow's tick
///     steps the native left (combat.TIMED_JUMP_ARRIVAL = client172612006_steps_on). The ledger keeps jump_ends and
///     rests_short until they are scored on recorded 16.635 battles. And a dead General's Spectrals go on his own tick, as
///     10 of 10 recorded deaths show (spawner.SPECTRALS_AFTER_GENERAL = client172612006_with_him; the ledger ships it, and
///     on the 16.635 table it takes them on the next tick, as client16635_next_tick does). And a Royal Ghost whose living
///     target its Target phase takes away mid-attack (an Archer Queen's cape) counts its idle time from that tick, hiding on
///     it + 40 where the engine's hid on + 41 (targeting.REHIDE_CANCEL_CLOCK = client172612006_from_cancel; one recorded
///     cancel; the ledger keeps after_last_step). And a Kamikaze unit (a spirit) that ends by its own hit under a Goblin
///     Curse leaves no goblin, as 5 of 5 recorded cursed spirits did, where 20 of 20 units killed there any other way left
///     one (status.BUFF_DEATH_SPAWN_KAMIKAZE = client16635_deleted_at_hit; the ledger keeps spawns until it is scored on
///     recorded 16.635 battles). And a Boss Bandit whose warp back falls on the river lands on the nearer bank's first land
///     half-row centre, her x kept, as in the one recorded 17.456 warp onto the water (status.WARP_BACK_LANDING =
///     client16402_nearest_bank_half_row, measured on client 16.402 too, 3 of 3; the ledger keeps nominal_point until it
///     is scored on recorded 16.635 battles). And an Evo Skeletons group's room for a copy is read again at the end of the
///     hit's tick: a member that died on it no longer counts, one that dies on the copy's tick still does, as on the 10 of
///     161 recorded hits where the readings differ (spawner.EVO_COPY_COUNT = client172612006_after_hit_tick; the ledger
///     keeps client15535_at_hit until it is scored on recorded 16.635 battles). And a hit's hold on a spawner stands its
///     clock from the tick after the hit and steps it once on the hold's last tick, so a wave due on the tick after the hit
///     comes 9 ticks late, as the one recorded such base Witch wave did; every later wave comes as under
///     client16635_one_more_step (spawner.HIT_HOLD_START = client172612006_hold_from_next_tick; the ledger keeps
///     client16635_one_more_step until it is scored on recorded 16.635 battles). And an Evo Ghost's pair is in no area's
///     reach on the tick it is made, so the one recorded pair made on the tick an Evo Wizard's shield-lost blast struck
///     around it stood through the blast (spells.GHOST_PAIR_AREA_BIRTH = client172612006_unseen_on_birth_tick; the ledger
///     keeps struck_on_birth_tick until it is scored on recorded 16.635 battles). And a Hero Ice Wizard's press whose find
///     fired it on the very tick its hero's shot kills a unit takes the kill branch instead, its cube behind the dead unit on
///     the kill + 2, as the one recorded such press did (spawner.ICE_KILL_ON_FIND = client172612006_kill_replaces_find; the
///     ledger keeps find_kept until it is scored on recorded 16.635 battles). And a Hero Mega Minion's return warp hides
///     him from its first step to its arrival home, the strike buff coming off there, so an enemy may take him from the
///     arrival + 1, as the one recorded retaken return before its battle's first divergence was, where the buff's time hid
///     him to the first step + 10 (combat.WARP_HIDING = client172612006_hidden_to_arrival; the ledger keeps
///     client16402_first_step_both_ways until it is scored on recorded 16.635 battles). And a Goblin Demolisher's switch to
///     its kamikaze form keeps its avoidance offset, which runs down 10 a tick from the switch tick on, as the one recorded
///     switch with an offset did, where the engine dropped it to 0 (transform.SWITCH_AVOIDANCE_OFFSET =
///     client172612006_kept_decaying; the ledger keeps dropped until it is scored on recorded 16.635 battles). And a Hero
///     Valkyrie standing in her spin, her chain spent, whose target dies takes the next on the tick after the death and
///     stands on it, her first step a tick later, as 3 of 3 recorded such deaths did, where the engine stepped on the pick's
///     tick (combat.SPIN_DEAD_TARGET_STEP = client172612006_stands_a_tick; the ledger keeps client16635_walks_on until it
///     is scored on recorded 16.635 battles). And an Evo Giant Snowball's carry reads the ball's point before the tick's
///     step for a captive's distance at the capture, the drag's aim, the snap, the ride and the release, so its captives
///     ride 300 behind the ball and are let go about a point 3,900 from the landing, as 25 recorded captives in 6 rolls
///     were, where the engine carried them on the point after the step, to 4,000 (spells.CAPTURE_DRAG =
///     client172612006_eased_from_last_point; the ledger keeps client16635_eased_share until it is scored on recorded
///     16.635 battles).
///   - RoyaleSim 0.1.75: a chained shot's hop takes an Evo Skeleton Army's Spectral as it takes a visible enemy, nearest
///     first, and goes on from it, dealing it nothing, as every hop of the one recorded chain through Spectrals did, where
///     the engine passed it over as it passes every invisible unit (combat.CHAIN_HOP_SPECTRAL =
///     client172612006_takes_spectral; the ledger keeps skips_invisible until it is scored on recorded 16.635 battles).
///     And a building going under takes what an effect carries (a buff, a stun) through the window in which it still takes
///     hits, as the one recorded Void strike on a Tesla 5 ticks under did, where the engine dropped it once the building
///     was Hidden (hide.HIDING_DAMAGE_WINDOW = client172612006_hide_time_buffs_land; the ledger keeps client16402_hide_time
///     until it is scored on recorded 16.635 battles). And a Hero Goblins' flag whose last goblin died on the river's
///     water stands on the centre of the nearer bank's first dry full-tile row, x kept, as the one recorded such flag did,
///     where the engine left it on the water (spawner.FLAG_WATER_POINT = client172612006_first_dry_tile_row; the ledger
///     keeps kept_on_water until it is scored on recorded 16.635 battles).
///   - RoyaleSim 0.1.75: a knockback that lands on a member still in its death-spawn slide rides the slide's count of ticks
///     at the ladder's first speed, nothing taken off, and steps back on the tick after the count runs out, as the two
///     Golemites a Log hit on the tick after their Golem's death did, where the engine ran the ladder and then the rest of the
///     slide (knockback.DEATH_SLIDE_KNOCK = client172612006_slide_count_kept; the ledger keeps slide_waits until it is scored
///     on recorded 16.635 battles). And a Fisherman pulling himself to a building is a body to his neighbours' contact,
///     so he pushes the units he passes, as all 4 units recorded beside such a pull (19 unit-ticks in 2 battles) were,
///     where the engine's thrower was no body (collision.SELF_PULL_BODY = client172612006_pushes; the ledger keeps no_body
///     until it is scored on recorded 16.635 battles). And a dash whose stand's count ran out during a knockback homes on
///     its target, each tick at the target's point as the tick began, and ends a whole step after its target is gone, as a
///     Boss Bandit in a recorded battle and a Bandit in a scene did, where the engine flew at the departure's cell: the
///     setups name combat.DASH_STAND_KNOCK = client172612006_count_runs_homes in place of client172612006_count_runs, which
///     the ledger keeps.
///   - RoyaleSim 0.1.75: a Hero Valkyrie whose chain's target died keeps the route she held through the pick that follows,
///     and through her chain's end when it finds none, so with no new goal she walks on along it, as 3 recorded Hero
///     Valkyries did, where the engine dropped it and stood (combat.SPIN_DEAD_TARGET_STEP = client172612006_route_kept,
///     which keeps client172612006_stands_a_tick and replaces it in this list; the ledger keeps client16635_walks_on).
///     And the press of a ground hero's button that holds him drops his route's goal cell and frozen segment with the
///     route, so on his first free tick he reaches as a standing unit, Range + both radii, as the one recorded Monk whose
///     deflect ended with his target between his walking and his standing reach did, attacking without a step where the
///     engine stepped first (pathfinding.HELD_PRESS_ROUTE = client172612006_replanned_goal_dropped; the ledger keeps
///     client16402_replanned_after_stand until it is scored on recorded 16.635 battles).
///   - RoyaleSim 0.1.76, five rules of recorded 17.456 battles, each kept off the ledger until it is scored on recorded 16.635
///     battles: an Evo Battle Ram's own recoil builds its run-up with every step it makes out of its attack, as a walking step
///     does, and its standing tick and step back leave it, so a ram that hits after about 23 walking steps comes out charged,
///     as the count fits 3 of 3 recorded rams (two came out charged; one that had walked 11 steps walked 31 more before it
///     charged), where the engine held the run-up
///     (charge.RAM_RECOIL_RUN_UP = client172612006_recoil_steps_count; the ledger ships held). A dasher whose target changes in
///     her stand drops a new one past DashMaxRange + 1000 + its radius and ends the stand, as a recorded Bandit did with the
///     King's tower 8,447 off, where the engine dashed at it (combat.DASH_STAND_RETARGET =
///     client172612006_kept_within_reach_plus_1000; the ledger keeps client16402_kept_to_mark). An Evo Tesla makes her ring
///     only on a rise from fully under or past half way down, 8 ticks under or more, as 17 of 17 recorded rises show, where the
///     engine made it on every one (hide.RING_ON_RISE = client172612006_past_half_way_down; the ledger ships every_rise). The
///     Rage of an Evo Lumberjack reaches his ghost by the ghost's body and holds it its BuffTime with no tick more, as 6 of 6
///     recorded ghosts show (status.RAGE_GHOST_LAPSE = client172612006_body_reached; the ledger keeps client16635_six_ticks).
///     And the near shell of a Hero Bowler's siege starts its whole 2,000 out, past a nearer target, as 16 of 16 recorded near
///     shells did, where the engine started it on the target (combat.SIEGE_NEAR_START = client172612006_past_target; the
///     ledger ships clamped_to_target).
///
/// NOT LISTED: spells.BARRAGE_DROP_LAG, measured on the same client (recorded 17.456.261210 battles: the 38 Evo Cannons
/// whose bombs struck a unit, in 26 battles, all struck one tick after the drop's own tick, with the same damage and
/// push). Only a bomb that drops its shot through a flight area reads it, which the 17.456.261210 content of both
/// 17.456 tables alone carries (card.rs `BarrageDrop`), so the ledger ships the client's one_update since RoyaleSim
/// 0.1.71, as it ships the other keys that act on that content alone, and every setup runs it. Nor is
/// placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS: the ledger ships the 16.635 client's client16635_can_place_on_buildings
/// since RoyaleSim 0.1.72, which acts on both 17.456 tables too, as recorded 17.456 battles show.
pub const CLIENT_17456_MEASURED: [(&str, &str); 54] = [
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

/// THE HEROES' ARMS MEASURED ON CLIENT 17.456 (RoyaleSim 0.1.72: 30 recorded battles with a champion or a hero in every deck
/// and scenes made for one rule each, content 17.456.261210), which both of its setups take beside `CLIENT_17456_MEASURED`.
/// Each is a candidate of its key. RoyaleSim 0.1.72 shipped what every setup ran before; since 0.1.73 the ledger ships the
/// arms of KEEP_TARGET_CAST_SEARCH, ATTACHED_AREA_TIMING, SIEGE_ENTRY_PICK, LEVEL_SET_PHASE, DAMAGE_MULTIPLIER_LAST_TICK,
/// WARP_WALK_STEP, WARP_RETURN_FREE, HIT_STUN_PRESS_START and SPIN_GUARD_START itself, read on client 16.635's battles too:
///   - the Barbarian King's pull steps from its own start, sets its units down evenly on its ring in the order it claimed
///     them and keeps them out of contact through the tick after their landing (status.ARC_PULL_CLOCK,
///     status.ARC_PULL_LANDING, collision.ARC_PULL_CONTACT);
///   - a hero whose button sets KeepCurrentTarget takes no target through its cast (targeting.KEEP_TARGET_CAST_SEARCH);
///   - an Evo Archer Queen's first Ranger stands on the outer side for both sides, and her Rangers' casts start a tick after
///     hers (formation.EXPLICIT_OFFSETS_FRAME, status.SQUAD_MEMBER_CAST);
///   - a Hero Ice Golem's slow lives to its area's last update (spells.ATTACHED_AREA_TIMING);
///   - a Hero Bowler's siege picks its entry again on a new target (combat.SIEGE_ENTRY_PICK);
///   - a Hero Mini P.E.K.K.A.'s level set waits for its tick's hits (status.LEVEL_SET_PHASE, measured on client 16.635 too);
///   - a Hero Berserker's rage scales no hit on its last tick (status.DAMAGE_MULTIPLIER_LAST_TICK);
///   - the end of a Hero Electro Wizard's surge keeps the swing in flight (combat.SURGE_END_WITHOUT_RECOVERY);
///   - a Hero Mega Minion's warp, out and back, carries his ordinary step, and his return starts a tick later
///     (combat.WARP_WALK_STEP, combat.WARP_RETURN_FREE, combat.WARP_RETURN_START);
///   - a hero pressed on the very tick a shot stuns him casts all the same (status.HIT_STUN_PRESS_START);
///   - a Hero Valkyrie's guard is on from the tick she finds her target, a tick before she spins (combat.SPIN_GUARD_START);
///   - RoyaleSim 0.1.75: a Hero Barbarian Barrel's re-rolled Barbarian takes the hits of its log's tick after its heal, its
///     damage immunity starting at the end of that tick (spells.REROLL_HIDE_WINDOW = client172612006_hit_through_log_tick;
///     3 of 3 recorded re-rolls hit on that tick; the ledger keeps client16635_holders_let_go_next_tick), and its slide and
///     ride write the Barbarian's point after the move pass, so the tick's targeting, attacks and path steps read the point
///     the last tick left (spells.REROLL_MOVE_PHASE = client172612006_after_move; one recorded chaser; the ledger keeps
///     status).
pub const CLIENT_17456_HEROES: [(&str, &str); 18] = [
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

/// THE 17.456 CLIENT IN SEASON 90 (build 172612006, from the 2026-12-07 switch, content 17.456.261210): that season's
/// table, the pulse arm its per-hit buffs need and the client's measured arms (`CLIENT_17456_MEASURED`). Its other
/// mechanics are the ledger's, as for "17.456". The name is exact: no build number follows it.
pub const CLIENT_17456_20261207: &str = "17.456-20261207";
pub const CLIENT_17456_20261207_ARMS: &[(&str, &str)] = &[
    ("cards.CARD_TABLE", "\"client172612006_20261207\""),
    ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\""),
    CLIENT_17456_MEASURED[0],
    CLIENT_17456_MEASURED[1],
    CLIENT_17456_MEASURED[2],
    CLIENT_17456_MEASURED[3],
    CLIENT_17456_MEASURED[4],
    CLIENT_17456_MEASURED[5],
    CLIENT_17456_MEASURED[6],
    CLIENT_17456_MEASURED[7],
    CLIENT_17456_MEASURED[8],
    CLIENT_17456_MEASURED[9],
    CLIENT_17456_MEASURED[10],
    CLIENT_17456_MEASURED[11],
    CLIENT_17456_MEASURED[12],
    CLIENT_17456_MEASURED[13],
    CLIENT_17456_MEASURED[14],
    CLIENT_17456_MEASURED[15],
    CLIENT_17456_MEASURED[16],
    CLIENT_17456_MEASURED[17],
    CLIENT_17456_MEASURED[18],
    CLIENT_17456_MEASURED[19],
    CLIENT_17456_MEASURED[20],
    CLIENT_17456_MEASURED[21],
    CLIENT_17456_MEASURED[22],
    CLIENT_17456_MEASURED[23],
    CLIENT_17456_MEASURED[24],
    CLIENT_17456_MEASURED[25],
    CLIENT_17456_MEASURED[26],
    CLIENT_17456_MEASURED[27],
    CLIENT_17456_MEASURED[28],
    CLIENT_17456_MEASURED[29],
    CLIENT_17456_MEASURED[30],
    CLIENT_17456_MEASURED[31],
    CLIENT_17456_MEASURED[32],
    CLIENT_17456_MEASURED[33],
    CLIENT_17456_MEASURED[34],
    CLIENT_17456_MEASURED[35],
    CLIENT_17456_MEASURED[36],
    CLIENT_17456_MEASURED[37],
    CLIENT_17456_MEASURED[38],
    CLIENT_17456_MEASURED[39],
    CLIENT_17456_MEASURED[40],
    CLIENT_17456_MEASURED[41],
    CLIENT_17456_MEASURED[42],
    CLIENT_17456_MEASURED[43],
    CLIENT_17456_MEASURED[44],
    CLIENT_17456_MEASURED[45],
    CLIENT_17456_MEASURED[46],
    CLIENT_17456_MEASURED[47],
    CLIENT_17456_MEASURED[48],
    CLIENT_17456_MEASURED[49],
    CLIENT_17456_MEASURED[50],
    CLIENT_17456_MEASURED[51],
    CLIENT_17456_MEASURED[52],
    CLIENT_17456_MEASURED[53],
];

/// THE CALIBRATION OVERRIDES THAT RUN ONE CLIENT'S MEASURED SETUP, `section.KEY` -> JSON value, ready for a battle's
/// `calibration_overrides` (state.rs `Calib::shipped_with_overrides`):
///   - "16.635" or "16.635.<build>": none. The ledger ships that client's setup.
///   - "17.456-20261207": the 17.456 client's table in Season 90 (from the 2026-12-07 switch), content 17.456.261210
///     (cards.CARD_TABLE = client172612006_20261207), per_pulse and the client's measured arms,
///     `CLIENT_17456_20261207_ARMS` and `CLIENT_17456_HEROES`. Matched before "17.456", exactly.
///   - "17.456" or "17.456.<build>": its table (cards.CARD_TABLE = client172612006), the pulse arm its per-hit buffs
///     need (status.BUFF_PULSE_AMOUNT = per_pulse) and the client's measured arms (`CLIENT_17456_MEASURED`),
///     `CLIENT_17456_ARMS` and `CLIENT_17456_HEROES`.
///   - "15.535" or "16.402" (or a build of either): refused; their own mechanics were removed in
///     `removed_arms::ARMS_REMOVED_IN`. The error says "the known clients are ..." as any unknown client's does
///     (RoyaleGym's client check matches that phrase).
///
/// Any other client is an error that names the known one.
pub fn client_overrides(client: &str) -> Result<BTreeMap<String, String>, String> {
    let is = |v: &str| {
        client == v
            || client
                .strip_prefix(v)
                .and_then(|rest| rest.strip_prefix('.'))
                .is_some_and(|b| !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit()))
    };
    // A 17.456 setup's arms and the heroes', `section.KEY` -> JSON value. PLANT client17456_measured_arms_dropped: the 17.456
    // tables run the ledger's arms for the keys of `CLIENT_17456_MEASURED`, as before 0.1.69. PLANT
    // client17456_heroes_arms_dropped: and for those of `CLIENT_17456_HEROES`, as before 0.1.72.
    let arms = |list: &[(&str, &str)]| -> BTreeMap<String, String> {
        list.iter()
            .chain(CLIENT_17456_HEROES.iter().filter(|_| cfg!(not(clash_plant = "client17456_heroes_arms_dropped"))))
            .filter(|(k, _)| {
                cfg!(not(clash_plant = "client17456_measured_arms_dropped")) || !CLIENT_17456_MEASURED.iter().any(|(m, _)| m == k)
            })
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    if is(CLIENT) {
        return Ok(BTreeMap::new());
    }
    // Ahead of "17.456", whose builds ("17.456.<digits>") it must never be read as.
    if client == CLIENT_17456_20261207 {
        return Ok(arms(CLIENT_17456_20261207_ARMS));
    }
    if is(CLIENT_17456) {
        return Ok(arms(CLIENT_17456_ARMS));
    }
    if is("15.535") || is("16.402") {
        return Err(format!(
            "client {client:?}: its own mechanics were removed in {}; the known clients are \"{CLIENT}\", \"{CLIENT_17456}\", \
             \"{CLIENT_17456_20261207}\"",
            crate::removed_arms::ARMS_REMOVED_IN
        ));
    }
    Err(format!("client {client:?}: the known clients are \"{CLIENT}\", \"{CLIENT_17456}\", \"{CLIENT_17456_20261207}\""))
}
