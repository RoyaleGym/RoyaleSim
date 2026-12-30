# Changelog

The battle logic changes often, as it is measured against the real game. This file lists changes to how you install
and call the engine. Logic changes are listed by release in the [GitHub Releases](https://github.com/RoyaleGym/RoyaleSim/releases).

## 0.1.77 (2026-12-29)

- Battles run faster, with the same results. On one machine, 17.456 battles stepped about 1.6 times as fast with 11 units
  and towers on the board on average, and about 1.4 times as fast with 28; a `reset()` took 0.07 ms where it took 0.62.
  The grid that finds nearby units, the path search and the reset each did work they did not need. 1,200 random battles
  on three card tables gave the same state hashes and the same saves, byte for byte. Thanks to Sevthered (PR #8).

## 0.1.76 (2026-12-27)

- `save()` and `load()` are much faster. Each one printed the whole card table as text and hashed it; the value is now
  kept with the table once computed. On a 17.456 battle on one machine a save took 0.14 ms where it took 3.4, and a load
  0.5 where it took 4.0. The saves are the same, byte for byte.
- On both 17.456 tables an Evo Battle Ram's own recoil now builds its charge: each step it is thrown back out of its
  attack counts as run-up, as a walking step does. A ram that hits a building not yet charged, after about 23 walking
  steps or more, leaves the recoil charged, where it left with the run-up it had at the hit before. The count fits 3 of
  3 such rams in the recorded 17.456 battles: two left the recoil charged, and one that had walked 11 steps charged 31
  steps after it. Both 17.456 setups name the new key's arm `charge.RAM_RECOIL_RUN_UP =
  "client172612006_recoil_steps_count"`; the ledger keeps `held`, so battles on the 16.635 table play as before.
- On both 17.456 tables a dasher (a Bandit, a Boss Bandit, a Mega Knight) whose target changes during the wind-up now
  drops a new one farther off than the dash's reach + 1,000 + that target's radius and ends the wind-up, as a Bandit did
  in the recorded 17.456 battles, where it dashed at a King's tower 8,447 away before. Both 17.456 setups name the new
  arm `combat.DASH_STAND_RETARGET = "client172612006_kept_within_reach_plus_1000"`; the ledger keeps
  `client16402_kept_to_mark`, so battles on the 16.635 table play as before.
- On both 17.456 tables an Evo Tesla now makes its ring only when it comes up from more than half way down, that is
  after 8 ticks or more under ground, as 17 of 17 rises in the recorded 17.456 battles show, where every rise made one
  before. Both 17.456 setups name the new key's arm `hide.RING_ON_RISE = "client172612006_past_half_way_down"`; the
  ledger keeps `every_rise`, so battles on the 16.635 table play as before.
- On both 17.456 tables the Rage an Evo Lumberjack leaves now reaches his ghost by the ghost's body, not its centre
  alone, and the ghost goes 20 ticks after the last pulse that reached it, as 6 of 6 ghosts in the recorded 17.456
  battles did, where it went 26 ticks after the last pulse that reached its centre before. Both 17.456 setups name the
  new arm `status.RAGE_GHOST_LAPSE = "client172612006_body_reached"`; the ledger keeps `client16635_six_ticks`, so
  battles on the 16.635 table play as before.
- On both 17.456 tables a Hero Bowler's near siege shell now starts its whole 2,000 out along its aim, past a nearer
  target, as 16 of 16 near shells in the recorded 17.456 battles did, so it lands a tick or two later on a target nearer
  than 1,600; it started on such a target before. Both 17.456 setups name the new key's arm `combat.SIEGE_NEAR_START =
  "client172612006_past_target"`; the ledger keeps `clamped_to_target`, so battles on the 16.635 table play as before.

## 0.1.75 (2026-12-25)

- On both 17.456 tables a Hero Barbarian Barrel's re-rolled Barbarian now takes the hits that land on its log's tick,
  after that tick's heal, as 3 of 3 such re-rolls in the recorded 17.456 battles did, where it was immune from the start
  of that tick before. No new scan takes it on that tick, as before, and it is immune from the tick after. Both 17.456
  setups name the new arm `spells.REROLL_HIDE_WINDOW = "client172612006_hit_through_log_tick"`; the ledger keeps
  `client16635_holders_let_go_next_tick`, so battles on the 16.635 table play as before.
- On both 17.456 tables a Hero Barbarian Barrel's re-roll now moves its Barbarian on its slide and its ride after the
  tick's other moves, so a unit that targets, hits or chases it on that tick reads where it stood the tick before, as a
  Hero Goblin chasing a re-rolled Barbarian did in the recorded 17.456 battles; where it ends each tick is unchanged.
  Both 17.456 setups name the new key's arm `spells.REROLL_MOVE_PHASE = "client172612006_after_move"`; the ledger ships
  `status`, the engine's order until now, so battles on the 16.635 table play as before.
- On both 17.456 tables a chained shot's hop (an Electro Dragon's or an Electro Spirit's) now takes an Evo Skeleton Army's
  Spectral as it takes any enemy, nearest first, deals it nothing and goes on from its point, as in the recorded 17.456
  battles, where it passed every Spectral over before. Both 17.456 setups name the new arm
  `combat.CHAIN_HOP_SPECTRAL = "client172612006_takes_spectral"`; the ledger keeps `skips_invisible`, so battles on the
  16.635 table play as before.
- On both 17.456 tables a building going under (a Tesla) now takes a buff or a stun that lands on it in the window in which
  it still takes hits, so a Void strike that picks it there deals its damage, as in the recorded 17.456 battles, where it
  was dropped once the building was hidden before. Both 17.456 setups name the new arm
  `hide.HIDING_DAMAGE_WINDOW = "client172612006_hide_time_buffs_land"`; the ledger keeps `client16402_hide_time`, so
  battles on the 16.635 table play as before.
- On both 17.456 tables a Hero Goblins' flag whose last goblin died on the river's water now stands on the centre of the
  nearer bank's first dry row of tiles, its x kept, as in the recorded 17.456 battles, where it was left on the water
  before. Both 17.456 setups name the new arm `spawner.FLAG_WATER_POINT = "client172612006_first_dry_tile_row"`; the
  ledger keeps `kept_on_water`, so battles on the 16.635 table play as before.
- On both 17.456 tables a knockback that lands on a unit still sliding out from its parent's death (a Golemite) now
  carries it at the push's first speed for the ticks the slide had left, with nothing taken off, then steps it 25 back,
  and the slide never starts again, as in the recorded 17.456 battles; before, the knockback slowed by 25 a tick and the
  slide took its remaining steps afterwards. Both 17.456 setups name the new arm
  `knockback.DEATH_SLIDE_KNOCK = "client172612006_slide_count_kept"`; the ledger keeps `slide_waits`, so battles on the
  16.635 table play as before.
- On both 17.456 tables a Fisherman pulling himself to a building now pushes the units he passes off his way, as in the
  recorded 17.456 battles, where he went through them before; his own pull is unchanged. Both 17.456 setups name the
  new arm `collision.SELF_PULL_BODY = "client172612006_pushes"`; the ledger keeps `no_body`, so battles on the 16.635
  table play as before.
- On both 17.456 tables a Bandit or Boss Bandit whose dash wind-up ran out during a knockback now homes on her target:
  each tick of the dash aims at the target's point as the tick began, and on the tick the target is gone she takes one
  more full step at its last point and then walks, as in the recorded 17.456 battles; before, the dash flew at the
  point chosen when it left. Both 17.456 setups now name `combat.DASH_STAND_KNOCK = "client172612006_count_runs_homes"`
  in place of `"client172612006_count_runs"`, which the ledger keeps, so battles on the 16.635 table play as before.
- `movement.HELD_FIRST_TICK_ROUTE` has a new candidate, `"client172612006_plans_at_the_take"`, for scoring by override on
  the 17.456 tables: on the first tick a hit's stun holds a unit it plans to the target it held, as it would on taking that
  target, with no fresh search, and keeps a route that already ends at the right cell. No setup names it, and on the other
  tables it plans nothing in the hold, so no battle changes.
- On both 17.456 tables a Hero Valkyrie whose chain's target dies now keeps the route she held through the pick that
  follows her walk-on step, and through her chain's end when nobody is left to take; after such an end she walks on
  along it on the ticks after, without asking for a path to her new target, until it runs out, as recorded 17.456 Hero
  Valkyries did, where she dropped it and stood before. A next target elsewhere still
  plans afresh on the tick after, and the stand of 0.1.74 is kept. Both 17.456 setups name the new arm
  `combat.SPIN_DEAD_TARGET_STEP = "client172612006_route_kept"` in place of `client172612006_stands_a_tick`; the ledger
  keeps `client16635_walks_on`, so battles on the 16.635 table play as before.
- On both 17.456 tables the press of a ground hero's button that holds him (a Monk's deflect, for one) now drops his
  route's goal with the route, so on his first free tick after the hold he reaches as a standing unit, Range and both
  radii, and attacks a target in that reach without a step, as the recorded 17.456 Monk did, where he stepped first and
  hit a tick late before. Both 17.456 setups name the new arm
  `pathfinding.HELD_PRESS_ROUTE = "client172612006_replanned_goal_dropped"`; the ledger keeps
  `client16402_replanned_after_stand`, so battles on the 16.635 table play as before.

## 0.1.74 (2026-12-23)

- `client_arms("17.456")` and `client_arms("17.456-20261207")` name two more arms measured on the 17.456 client's recorded
  battles, so a Mega Knight jump on those tables plays as the client does: a knockback in flight no longer ends the jump,
  whose blow and end come one tick later for each pushed tick, and after the push he flies straight at his target while it
  is out of reach and stands while it is in reach; a jump whose blow has landed ends on its time, and a stand whose count
  runs out during a push jumps there (`combat.TIMED_JUMP_KNOCK = "client172612006_jump_waits"`); a jump that arrives a
  native short of its goal before its blow's tick steps onto it (`combat.TIMED_JUMP_ARRIVAL = "client172612006_steps_on"`).
  The ledger keeps `jump_ends` and `rests_short`, so battles on the 16.635 table play as before.
- An Evo Skeleton Army's Spectrals now leave the board on the very tick their General dies on both 17.456 tables, as in
  every recorded 17.456 battle (10 of 10 deaths), where they stood one tick longer before. The ledger ships the new arm
  `spawner.SPECTRALS_AFTER_GENERAL = "client172612006_with_him"`, and both 17.456 setups name it. On the 16.635 table it
  takes them on the tick after, as `client16635_next_tick` did, so those battles play as before.
- On both 17.456 tables a Royal Ghost whose target is taken from it mid-attack (an Archer Queen putting her cape on) now
  hides again 40 ticks after that tick, as in the recorded 17.456 battles, where it hid one tick later before. Both 17.456
  setups name the new arm `targeting.REHIDE_CANCEL_CLOCK = "client172612006_from_cancel"`; the ledger keeps
  `after_last_step`, so battles on the 16.635 table play as before.
- On both 17.456 tables a spirit (a Kamikaze unit) that ends by its own hit while under an enemy Goblin Curse now leaves
  no goblin, as in the recorded 17.456 battles (5 of 5 such spirits; a unit killed under the curse any other way still
  leaves one). Both 17.456 setups name the arm `status.BUFF_DEATH_SPAWN_KAMIKAZE = "client16635_deleted_at_hit"`; the
  ledger keeps `spawns`, so battles on the 16.635 table play as before.
- On both 17.456 tables a Boss Bandit whose warp back falls on the river now lands on the nearer bank's first row of land,
  her x kept, as in the recorded 17.456 battles, where she was left on the water before. Both 17.456 setups name the arm
  `status.WARP_BACK_LANDING = "client16402_nearest_bank_half_row"`; the ledger keeps `nominal_point`, so battles on the
  16.635 table play as before.
- On both 17.456 tables an Evo Skeletons group's room for a copy is now read at the end of the hit's tick: a member that
  died on that tick no longer counts, and one that dies on the copy's tick still does, as in the recorded 17.456 battles
  (10 of 10 hits where the readings differ), where a full group with a member dying on the hit's tick made no copy before.
  Both 17.456 setups name the new arm `spawner.EVO_COPY_COUNT = "client172612006_after_hit_tick"`; the ledger keeps
  `client15535_at_hit`, so battles on the 16.635 table play as before.
- On both 17.456 tables a hit's hold on a spawner (a Witch, a hut, a Furnace) now stands its clock from the tick after the
  hit and lets it take its one extra step on the hold's last tick, so a wave due on the tick after the hit comes 9 ticks
  late, as in the recorded 17.456 battles, where it came on time before; every later wave comes on the same tick as
  before. Both 17.456 setups name the new arm `spawner.HIT_HOLD_START = "client172612006_hold_from_next_tick"`; the ledger
  keeps `client16635_one_more_step`, so battles on the 16.635 table play as before.
- On both 17.456 tables an Evo Royal Ghost's pair is out of every area's reach on the tick it is made, so an area that
  strikes on that tick (an Evo Wizard's shield-lost blast) no longer kills or pushes it, as in the recorded 17.456
  battles. Both 17.456 setups name the new arm `spells.GHOST_PAIR_AREA_BIRTH = "client172612006_unseen_on_birth_tick"`;
  the ledger keeps `struck_on_birth_tick`, so battles on the 16.635 table play as before.
- On both 17.456 tables a Hero Ice Wizard press put down on the tick the hero's shot kills a unit now takes the kill
  branch: its cube comes two ticks after the kill, behind the dead unit, as in the recorded 17.456 battles, where the
  press's own find put the cube behind another unit three ticks later before. Both 17.456 setups name the new arm
  `spawner.ICE_KILL_ON_FIND = "client172612006_kill_replaces_find"`; the ledger keeps `find_kept`, so battles on the
  16.635 table play as before.
- On both 17.456 tables a Hero Mega Minion on his warp back is hidden only until he arrives home, so an enemy may take him
  from the tick after his arrival, as in the recorded 17.456 battles, where his strike buff hid him for its full 500 ms
  from his first step back before. Both 17.456 setups name the new arm
  `combat.WARP_HIDING = "client172612006_hidden_to_arrival"`; the ledger keeps `client16402_first_step_both_ways`, so
  battles on the 16.635 table play as before.
- On both 17.456 tables a Goblin Demolisher's switch to its kamikaze form now keeps its avoidance offset, which runs down
  10 a tick from the switch on, so its first steps after the switch still bend round what it was avoiding, as in the
  recorded 17.456 battles, where the offset was dropped to 0 before. Both 17.456 setups name the new arm
  `transform.SWITCH_AVOIDANCE_OFFSET = "client172612006_kept_decaying"`; the ledger keeps `dropped`, so battles on the
  16.635 table play as before.
- On both 17.456 tables a Hero Valkyrie standing in her spin, her chain spent, whose target dies now takes the next target
  on the tick after the death and stands on it, her first step coming a tick later, as in the recorded 17.456 battles
  (3 of 3 such deaths), where she stepped on the tick she took it before. Both 17.456 setups name the new arm
  `combat.SPIN_DEAD_TARGET_STEP = "client172612006_stands_a_tick"`; the ledger keeps `client16635_walks_on`, so battles
  on the 16.635 table play as before.
- On both 17.456 tables an Evo Giant Snowball now carries its captives on the ball's point as it stood before the tick's
  step: they are dragged toward it, ride one step behind the ball and are let go about a point 3,900 from the landing, as
  in the recorded 17.456 battles (25 captives in 6 rolls), where they rode on the point after the step, to 4,000, before.
  Both 17.456 setups name the new arm `spells.CAPTURE_DRAG = "client172612006_eased_from_last_point"`; the ledger keeps
  `client16635_eased_share`, so battles on the 16.635 table play as before.

## 0.1.73 (2026-12-18)

- `state_json(extra=True)` says far more. `docs/api.md` describes every value; without `extra` the rows are byte for byte
  what they were, and no battle plays differently:
  - every unit row goes on with 47 more columns after `spawn_speed_pct` (`ENTITY_EXTRA_FIELDS`): its life, both attack
    counters and the ticks to its next hit, each buff's own row name, its spawn and payout clocks, the phase of its ability,
    an Inferno's stage, hiding, enchants, counters, who holds it, where it lands and how high it stands;
  - projectile rows go on with `PROJECTILE_EXTRA_FIELDS` and spell rows with `SPELL_EXTRA_FIELDS`: damage, time left, the
    buff they hang, height, and every arrow of a volley;
  - the frame gains `areas` (what runs without a spell object, and what is coming down) and `tiebreak`, a player
    `refill_ms` and `ability_windows`;
  - new module lists name every value and every code: `BUFF_ROW_FIELDS`, `ARROW_FIELDS`, `AREA_FIELDS`,
    `ABILITY_WINDOW_FIELDS`, `ABILITY_PHASES`, `HELD_STATES`, `SPAWNER_STATES`, `HIDE_STATES`, `DASH_STATES`,
    `PROJECTILE_KINDS`, `AREA_KINDS` and `TIEBREAK_STATES`.

  On the 15.535 and 16.402 card tables `z` and `vz` of a projectile are null, as are those of a thrown spell and of a roll
  (and of a cast spell on 16.402): those tables do not say how they fly. Everywhere else they are numbers, and a height can be
  negative. A RoyaleGym release that does not list the new columns refuses this release when it builds a `RustEngine`.
- New `Battle.unit_bases_json()`: for each name of `unit_types_json()`, the unit it is a version of.
- Fixed: `progress_json()`'s `start_z` and `z` of a shot left out the height of a flying firer and of a flying target, so a
  Baby Dragon's shot left from 1900 in place of 5400. Both now count them, and follow the arc measured on the client (17.456),
  on the 16.635 and 17.456 tables. A shot whose row sets a ConstantHeight leaves from that, so a Hero Bowler's near siege shell reads 2000
  in place of 0. On the 15.535 and 16.402 tables they read as before.
- Fixed: `progress_json()` names the row of a Ram Rider's bola (`RamRiderBola`), where it gave null.
- Fixed: `progress_json()`'s `taunted` named the Hero Knight for a unit his taunt does not turn, one that targets only
  buildings or cannot strike him. It reads null for them now.
- A save now keeps which of the card table's rows each buff came from, where each shot was launched, and the height of a unit
  off its own. The save format does not change and no state hash does: an older save loads, and what was under way at the save
  is estimated until it is over (`docs/api.md`, Saving).
- The ledger ships thirty-nine values that recorded battles of client 16.635 read, which until now only the 17.456 setups
  ran or no setup did (two more come with the hit order below). Each key's value before is the one 0.1.72 shipped:
  - twenty-seven at the value `client_arms("17.456")` gives them, as described for those setups in 0.1.69 to 0.1.72:
    `pathfinding.REPLAN_DROP_SEGMENT`, `spawner.SCHEDULED_UNIT_FIRST_UPDATE`, `spawner.SPAWNED_FIRST_STEP`,
    `spawner.LIFE_STATE_AIM_FILTER`, `spawner.LIFE_STATE_AIM_ON_HOLD`, `spawner.DEATH_RING_DIRECTION`,
    `status.LEVEL_SET_PHASE`, `status.DAMAGE_MULTIPLIER_LAST_TICK`, `status.HIT_STUN_PRESS_START`,
    `targeting.PROJECTILE_HOLD_SCOPE`, `targeting.SIGHT_CLIP_BEHIND`, `targeting.KEEP_TARGET_CAST_SEARCH`,
    `combat.WARP_WALK_STEP`, `combat.WARP_RETURN_FREE`, `combat.TROOP_SPLASH_BUILDING_REACH`, `combat.HIT_STARTED_FLAG`,
    `combat.RETARGET_WAIT_WHILE_HELD`, `combat.CAGE_CAPTIVE_DRAG`, `combat.SIEGE_ENTRY_PICK`, `combat.DASH_STAND_KNOCK`,
    `combat.LOST_TARGET_SHOT`, `spells.CAPTURE_ROLL_STRIKES`, `spells.AREA_SPAWNED_AREA_START`,
    `spells.ATTACHED_AREA_TIMING`, `spells.BARRAGE_LANDING_PHASE`, `hide.DRILL_PENDING_LINE` and
    `formation.LINE_SIDE_MARGIN`;
  - a unit a Hero Ice Wizard's cube lets go holds its load timer on that tick too (`status.ICE_RELEASE_LOAD_TIMER` =
    `client16635_held_next_tick`, was `runs`), and a flier walks the route it held as a ground unit does
    (`status.ICE_RELEASE_WALK` = `client16635_route_kept_fliers_too`, was `client16635_route_kept`);
  - a Monk's Deflect fires on the tick whose step completes its delay (`status.DEFLECT_TRIGGER_TICK` =
    `client16635_last_partial_tick`, was `whole_ticks`), and a shot it sends back deals a crown tower a quarter of its
    damage (`combat.DEFLECT_RETURN_TOWER_SHARE` = `client16635_tower_quarter`, was `whole`);
  - a chained hop passes over a unit at exactly its radius (`combat.CHAIN_HOP_REACH` = `client16635_strict`, was
    `inclusive`), and a shot that tests collisions hits one unit (`combat.COLLISION_HITS` = `client16635_first_unit`,
    was `every_unit_in_reach`);
  - a Hero Valkyrie's step after her spin follows her route as a chaser's does (`combat.SPIN_REACH_STEP` =
    `client16635_one_more_chase_step`, was `client16635_one_more_step`);
  - no pull moves a Little Prince's guard in its charge (`combat.GUARD_CHARGE_ATTRACT` = `client16635_unpulled_in_charge`,
    was `pulled`);
  - a re-rolled Barbarian takes no target through its cast and one every tick from the cast's end to its landing
    (`spells.REROLL_HOLD_END` = `client16635_cast_end_clock`, was `held_to_landing`);
  - a spawn area's first pulse (the Battle Healer's spawn heal) comes two ticks later (`spells.SPAWN_AREA_FIRST_PULSE` =
    `client16402_two_ticks_later`, was `frequency_less_tick`);
  - an attacking mount's turn moves its riders on its own tick (`rider.OFFSET_FACING` = `client16635_after_attack`, was
    `tick_start`), and a rider's death spawn comes down around the rider (`rider.DISMOUNT_POINT` = `rider_position`, was
    `mount_position_plus_offset`).
- The ledger ships 96 more arms measured on recorded battles of client 16.635, 67 of them on new keys, so a battle on the
  16.635 default table plays differently wherever they come up:
  - a unit's wait after a kill starts as its target leaves the battle and counts the ticks its load timer runs; a knock or a
    stun landing with the kill no longer ends it, and a hero's cast started in it does (new `combat.POST_KILL_WAIT_CLOCK` =
    `client16635_visits_from_removal`, new `combat.CAST_ENDS_WAIT` = `client16635_cleared`);
  - a runner ahead is chased to the full sight, and only an enemy behind by more than the sight less 1000 is let go
    (`targeting.CHASE_DROP_RANGE` = `client16635_behind_only`, was `client_sight_minus_1000`); a shooter with nobody in
    sight holds its old target by its stored route (`targeting.CHASE_HOLD_BACKWARDS` = `client16635_every_walker`, was
    `client16402_backwards_path_stored_all`);
  - a Firecracker's launch that is not made throws her back no more (`combat.LAUNCH_BEYOND_CANCEL_RANGE` =
    `client16635_no_recoil_either`, was `not_launched`), and a launch from beyond reach ends no hold by itself
    (`targeting.LAUNCH_BEYOND_KEEP` = `client16635_progress_alone`, was `client15535_plain_keep`);
  - a unit a hit stuns runs its load timer once more, and a swing whose target has left its reach ends on that tick (new
    `status.REFLECT_HOLD_START` = `client16635_one_more_visit`);
  - a Fisherman's hook pulls its victim to a point fixed at the catch, and him to where it stopped before a building (new
    `combat.HOOK_DRAG_AIM` = `client16635_fixed_at_landing`); a Fisherman whose target dies under the flying hook stands a tick more
    (new `combat.SPECIAL_LOST_TARGET` = `client16635_resets_then_takes`);
  - a Hero Wizard's and a Hero Mega Minion's instant hit leaves on the first free tick under a slow too (new
    `combat.INSTANT_HIT` = `client16635_rounds_up`);
  - an Electro Spirit's or Electro Dragon's shot whose target dies in flight lands on its last point and hops on
    (`combat.CHAIN_HOP_DEAD_TARGET` = `client16635_fired_shot_too`, was `client16402_hops_on_from_last_point`);
  - an Evo Archer's stronger arrow and a Three Musketeers' bayonet are chosen as the attack starts, at each hit for the next,
    and again for a target taken mid-swing (`combat.FAR_SHOT_SELECT_MOMENT`, was `client15535_at_load_start`, and
    `combat.ATTACK_SELECT_MOMENT`, was `at_swing_start`, both = `client16635_start_hit_and_new_target`);
  - a unit exactly between the lanes walks for the princess tower at x 3500, and one made there has the right lane
    (`targeting.CENTRE_LANE_FRAME` = `client16635_least_dx_first_created`, was `own_frame_tie_left`);
  - an Evo Knight's own hit takes his guard off before that tick's damage, and it stays off through his post-kill wait
    (`status.IDLE_BUFF` = `client16635_off_with_the_hit`, was `client16402_on_through_deploy`);
  - shots in flight doom a unit only when they would kill it: never through a shield, and after its damage reduction (new
    `targeting.DOOMED_LETHAL_TEST` = `client16635_shield_and_reduction`); an Evo Elite Barbarian keeps a doomed target he
    has struck (`targeting.DOOMED_DROP_SPEAR_MEMBERS` = `client16635_melee_hit_counts`, was `client15535_projectile`);
  - a stun on a Ram Rider's ram or a Goblin Giant holds its riders too (new `rider.MOUNT_HOLD` = `client16635_held_with_mount`);
  - a shooter whose shot does not home and whose attack started on a full load fires on at its dead target's point, and a Wall Breaker in its charge
    blows up there (new `combat.LOST_TARGET_SHOT_ENTRY` = `client16635_flag_at_entry`);
  - a bite that deals nothing heals an Evo Bat nothing (new `status.AFTER_HIT_BUFF_ON_MISS` = `client16635_none`), and an
    Evo Barbarian's rage lasts a tick more (new `status.EVO_BARBARIAN_RAGE_LENGTH` = `client16635_tick_longer`);
  - no enemy area's or hit's slow or stun lands on a unit in its dash, while its own side's buffs and an action's buff still
    do (`status.DASH_IMMUNE_BUFFS` = `client16635_every_dasher_unbuffed`, was `client16402_guard_charge_unslowed`); a
    Bandit whose dash struck nobody has no reload (new `combat.DASH_END_LOAD` = `client16635_only_if_struck`);
  - a deploying Sparky, a Goblin Cage, Hut and Drill and a unit knocked out of its attack show the client's progress and
    load timer, a Sparky's shot tick reads progress 0, and a Goblin Cage turns to its enemy (new
    `combat.ATTACK_COUNTERS_SHOWN` = `client16635_row_clocks`);
  - a hero pressed while a hit's stun holds him casts on his second free tick (new `status.HELD_PRESS_START` =
    `client16635_a_tick_later`);
  - an enemy whose taunter dies stands a tick before its next target (new `targeting.TAUNTER_DEATH_STEP` =
    `client16635_stands_a_tick`);
  - a homing shot at a target on its attacker's own point starts there and lands the next tick (new
    `combat.ZERO_DISTANCE_LAUNCH` = `client16635_on_the_point`);
  - a stun or freeze that takes a Monk's target ends his swing, and he enters afresh with the blow his combo had come to
    (new `combat.COMBO_STUN_RESTART` = `client16635_with_the_target`);
  - a unit made on a tick meets that tick's dead by the order of the hits that kill them: what a death leaves is pushed by,
    and can aim at, those a later hit kills; an Evo Skeleton Army's Spectrals turn round all of the tick's dead; an area's
    victims die in creation order, and a building that runs out dies before the tick's hits
    (`spawner.FIRST_STEP_DYING_CONTACT`, was `client15535_avoidance_only`, and `targeting.NEWBORN_FIRST_TARGET`, was
    `client15535_tick_survivors`, both = `client16635_hit_order`; `spawner.SPECTRAL_FIRST_UPDATE` =
    `client16635_all_dead_static`, was `client15535_same_tick_apart`);
  - a unit steering round several still bodies drops every next waypoint they cover (new `pathfinding.AVOIDANCE_DROPS` =
    `client16635_one_an_obstacle`), and a death bomb, a Skeleton Barrel's container, a Rage's bottle and four heroes'
    dummies make ground troops look at their route again as a building does (new `pathfinding.OCCLUDER_BODIES` =
    `client16635_buildings_table`);
  - an Ice Wizard or Electro Wizard that lands is an obstacle to the troops beside it for that tick
    (`spells.DEPLOY_AREA_BIRTH_CONTACT` = `client16635_waiting_static`, was `client16402_unpushed_creation_tick`);
  - a unit a Bowler's boulder strikes as it comes out pushes others from its first step back
    (`knockback.CREATION_KNOCK_BODY` = `client172612006_knocked_point`, was `start_point`);
  - an Evo Elite Barbarian raises his spear once his target is within 5,000 and walks only as far as the throw reaches (new
    `targeting.EVO_SPEAR_LATCH` = `client16635_5000_latched`);
  - a Cannon Cart steps on the tick it breaks (`transform.SWITCH_TICK_WALK` = `client16635_cart_steps`, was
    `client16402_stands`);
  - a Battle Ram that dies frozen lays its Barbarians along its own heading, a Night Witch's Bat looks ahead as it is made,
    and a dead Goblin Giant's Spear Goblins are not pushed on their first frame (new `spawner.RAM_HEADING` =
    `client16635_own_heading`, `spawner.DEATH_CHILD_FACING` = `client16635_forward_without_deploy`,
    `rider.DISMOUNT_FIRST_UPDATE` = `client16635_none`);
  - a unit in line with two buildings is pushed along both axes (new `collision.ALIGNED_STATIC_PUSH` =
    `client16635_copied`, in place of `spawner.HERO_TOMB_EMISSION_NUDGE` there);
  - a unit whose row sets AVOIDANCE_AS_OBSTACLE steers round nobody (`movement.AVOIDANCE_OBSTACLE_TAG` =
    `client16635_no_scans`, was `client15535_unpushed_obstacle`); a flying target no longer opens the building boxes to a
    ground unit's goal (new `pathfinding.GOAL_BOXES_FLYING_TARGET` = `client16635_still_avoided`);
  - a death bomb on its fuse is a body of radius 450 and mass 5 that pushes both sides' ground units
    (`movement.DEATH_BOMB_AVOIDANCE` = `client16635_body_mass_5`, was `client15535_static_blocker`);
  - an avoidance offset running as a dash begins shrinks by 10 a tick (new `combat.DASH_OFFSET_DECAY` =
    `client16635_decays`), and a unit under ground drops its next node once what is left of its segment is at most its
    speed (new `spawner.TUNNEL_REACHED` = `client16635_by_projection`);
  - a held unit acts on what the hold caught it doing: on a hit stun's first tick a walker plans its route, a held walker
    scans and an attacker does not, a dash wind-up turns round nobody, and a unit frozen in its attack blocks whichever way
    it faces (new `movement.HELD_FIRST_TICK_ROUTE` = `client16635_plans`, `movement.AVOIDANCE_GATE` =
    `client16635_by_state`, `movement.BLOCKER_STATES` = `client16635_held_and_fired_too`;
    `collision.HELD_UNIT_AVOIDANCE` = `client16635_walkers_scan`, was `client16635_cube_scanned`). On the 17.456 tables a
    unit a hit's stun holds plans no route in the hold;
  - a unit plans its route on the tick it takes a new target (new `pathfinding.PLAN_ON_NEW_TARGET` =
    `client16635_at_the_take`);
  - a knocked unit on a corner cell is held 250 inside the arena, and a dash's end, a chain's hop and a Skeleton King's copy
    on the river go to the nearest land (new `knockback.RELOCATION` = `client16635_one_routine`);
  - a Hero Bowler stands on the tick his siege ends, a Hero Giant and a Hero Dark Prince's mount drop their route as their
    hold begins, and a Golden Knight acts two ticks after his chain's last frame (new `combat.SIEGE_END_STEP` =
    `client16635_stands`, new `pathfinding.OWN_HOLD_ROUTE` = `client16635_dropped`, `combat.DASH_CHAIN_END` =
    `client16635_one_tick_less`, was `client15535_no_target_two_ticks`); his later chain dashes aim where their target
    has walked to on the tick (`combat.DASH_CHAIN_AIM` = `client16635_moved_point`, was `client15535_goal_cell`);
  - a Hero Valkyrie's spin sees a unit from its second frame, walks on toward a target already in reach, steps on after
    her target's death, and her guard is on from the pick (new `combat.SPIN_PICK_NEWBORN` = `client16635_second_frame`,
    `combat.SPIN_PRESS_STEP` = `client16635_chase_step`, `combat.SPIN_DEAD_TARGET_STEP` = `client16635_walks_on`;
    `combat.SPIN_GUARD_START` = `client172612006_on_pick`, was `with_spin`);
  - an Evo Skeleton Army's Spectrals outlive their General by a tick (new `spawner.SPECTRALS_AFTER_GENERAL` =
    `client16635_next_tick`);
  - who chases a hopping Hero Dark Prince heads for where his hop has reached (new `movement.LEAP_GOAL_POINT` =
    `client16635_moved_after_first`);
  - an Evo Valkyrie stays unpushed a tick past her buff (new `status.NO_PUSH_TAG_END` = `client16635_tick_longer`);
  - a Bandit whose target stood too near at first sight dashes once it no longer does, and a dash ends once its goal is
    less than a step off (new `combat.DASH_MIN_RANGE_TEST` = `client16635_every_tick`, `combat.DASH_GOAL_END` =
    `client16635_less_than_a_step`);
  - a unit spawned alone on a river point stands one unit to the right, and every unit a spawner, an action, an area or a death makes (not the members of a ring that slides out of a dead unit) is held 250 inside the
    arena (`spawner.RELEASE_WATER_POINT` = `client16635_x_plus_1`, was `client16635_kept_on_water`; new
    `spawner.SPAWN_POINT_INSET` = `client16635_250`);
  - a slow reaches a Furnace's spawn clock the tick after the hit, a hit's stun lets a spawner's clock take one more step,
    and a Witch a Hero Ice Wizard's cube lets go keeps her clock still a tick more (`spawner.SPAWN_SPEED_READ` =
    `client16635_interval_start_of_tick`, was `client16635_end_of_tick`; new `spawner.HIT_HOLD_START` =
    `client16635_one_more_step`; `spawner.ICE_RELEASE_SPAWNER` = `client16635_rows_held`, was `runs`);
  - an Evo Baby Dragon's wind buffs on its last update too and takes a unit by its circle, strictly (new `spells.WIND_END`
    = `client16635_last_update_too`, `spells.WIND_BOX` = `client16635_strict_round`);
  - an Evo Skeleton Barrel's blow lands on the tick its Skeletons appear (new `spawner.EVO_BARREL_BLOW_TICK` =
    `client16635_with_the_units`);
  - a unit another unit makes with a deploy time of its own faces as its maker does (new `spawner.DEPLOYING_CHILD_FACING` =
    `client16635_parents`);
  - an Evo Goblin Cage strikes its captive at its own hit speed (new `combat.CAGE_STRIKE_CLOCK` = `client16635_hit_speed`),
    and a shot flying at the captive still lands the tick after the snap (`combat.CAGE_CAPTIVE_SHOTS` =
    `client16635_hidden_two_after_snap`, was `client15535_before_shots_hidden_after_snap`);
  - an Evo Giant's Rage areas and an Evo Elite Barbarian's spear pulse on their first update and every six ticks after,
    the last included, and a Giant a Hero Ice Wizard's cube lets go puts down his next area a tick later (new
    `spells.EVO_RAGE_PULSES` = `client16635_after_the_moves`, `spells.EVO_RAGE_CLOCK` = `client16635_free_tick_plus_2`);
  - an area's pulse, a splash, a death blast and an Evo Tesla's ring pass over a unit on the tick it is made (new
    `spells.AREA_NEWBORN` = `client16635_unseen_until_next`);
  - a unit that only touches a circle's edge is not inside it (new `spells.CIRCLE_REACH` = `client16635_strict`), a death
    blast reaches a crown tower or a building by its square (new `combat.DEATH_BLAST_CROWN_REACH` =
    `client16635_square_strict`), and a Hero Balloon trooper's landing blow is centred where he stands after being pushed
    (`combat.THROW_LANDING_BLOW` = `client16635_landing_plus_2_where_it_stands`, was `client16635_landing_plus_2`);
  - an Evo Furnace's launched spirit comes down where the Furnace stood as the tick started (new
    `spawner.EVO_FURNACE_LAUNCH_POINT` = `client16635_start_of_tick`);
  - an Evo Giant Snowball takes every enemy troop it reaches all its roll long and drags each by an eased share over 300 ms
    (new `spells.CAPTURE_ON_STRIKE` = `client16635_every_victim`, `spells.CAPTURE_DRAG` = `client16635_eased_share`);
  - an Evo Lumberjack's ghost that has left its Rage is gone a tick later, and an Evo Royal Ghost's pair member that has not
    attacked hides a tick later (new `status.RAGE_GHOST_LAPSE` = `client16635_six_ticks`, `targeting.GHOST_PAIR_HIDE` =
    `client16635_idle_plus_one`);
  - a Mirror's units all end their deploy on one tick (new `formation.MIRROR_STAGGER` = `client16635_none`);
  - a Skeleton King's refused soul is drawn again up to five times (new `spells.SOUL_REDRAWS` = `client16635_five`);
  - the Hero Mini P.E.K.K.A.'s quest bar keeps what passed it at a fill and stands while he is held (new
    `status.QUEST_BAR` = `client16635_keeps_overflow`);
  - of the Vines' tied candidates a catch takes the one nearest the centre (new `spells.SELECTOR_TIE_BREAK` =
    `client16635_nearest_centre`);
  - a unit an Evo Tesla's ring stops still runs its load timer on that tick (`status.RING_STOP_LANDING` =
    `client16635_load_runs_on_landing`, was `client16635_stun`);
  - an Evo Battle Ram's charge pushes a troop from its foot on the line through the push's centre (new
    `knockback.RAM_PUSH_FOOT` = `client16635_from_push_centre`);
  - on the first step of each Hero Mega Minion warp and a Hero Dark Prince's first hop back, every shot homing on him
    loses him (new `combat.WARP_DROPS_SHOTS` = `client16635_first_step`);
  - a buff's pulse and an area's damage go through the target's damage reduction twice, and a hit cut to 0 is not dealt
    (new `status.DAMAGE_REDUCTION_PASSES` = `client16635_twice_for_areas_and_buffs`);
  - an Evo Electro Giant's pulse takes units after the move pass, and a hold costs his pulse clock a tick more (new
    `status.DELEVEL_PULSE_AGE` = `client16635_after_the_moves`).

  All act only on the tables of client 16.635 and newer (`CardTable::follows_client_16635`); the 15.535.29 and 16.402
  tables play each key's old value, as they do the thirty-nine above's.
  `calibration_overrides` accepts every old value. A save made by 0.1.72 loads and plays on with the arms it was saved
  with (the new keys read their old value).
- Fixed: on the tables of client 16.635 and newer, a re-rolled Barbarian of a Hero Barbarian Barrel looks for a target as soon as its cast ends, while it still rides
  its log, so a swing under way starts over there.
- Fixed: two Evo Skeletons that hit on one tick with room for one copy make the older hitter's, and with room for both the
  older one's comes first, on every table.
- `royalesim.client_arms("17.456")` and `client_arms("17.456-20261207")` run the hit order above
  (`client16635_hit_order` in place of `client172612006_reap_dead_push` and `client172612006_kamikaze_seen`), and name four
  more measured arms; the ledger ships each key's older value: a Miner comes up facing his side's forward and steers
  round nobody for two ticks (new `movement.SPAWN_PATHFIND_SURFACE_FACING` = `client172612006_faces_forward`, shipped
  `kept`; new `movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE` = `client172612006_from_surface_plus_2`, shipped
  `from_surface_tick`), a Bandit a stun holds in her attack scans from the hold's second tick (new
  `collision.STUNNED_DASHER_AVOIDANCE` = `client172612006_scans_from_second_held_tick`, shipped `masked`: it acts only beside an older value of `collision.HELD_UNIT_AVOIDANCE`, whose shipped `client16635_walkers_scan` already plays it for every held unit), and a unit
  pushed in its river jump flies on to its landing cell (new `movement.PUSHED_JUMP_GOAL` =
  `client172612006_landing_cell`, shipped `target`).
- Three candidates ship at their old value, so no table plays differently: a Mega Knight pushed after his jump's blow ends
  the jump on its time, and a stand whose count runs out during a push jumps there (`combat.TIMED_JUMP_KNOCK`'s
  `client172612006_jump_waits`, corrected; shipped `jump_ends`); a jump that arrives a native short before its blow's
  tick steps the rest (new `combat.TIMED_JUMP_ARRIVAL`: `client172612006_steps_on`, shipped `rests_short`); and a Kamikaze
  unit's own hit takes its buffs' death spawns off it (new `status.BUFF_DEATH_SPAWN_KAMIKAZE`:
  `client16635_deleted_at_hit`, shipped `spawns`). A new candidate of new key `spells.CAPTURE_RELEASE_SPREAD`,
  `client16635_none`, sets every Evo Giant Snowball captive down on the ball's last point; it ships `pair_apart_150`.

## 0.1.72 (2026-12-17)

- The ledger ships two arms measured on the 16.635 client's battles, so a battle on the 16.635 default table plays
  differently wherever they come up:
  - `placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS` = `client16635_can_place_on_buildings` (was `refuse`): the Log, the
    Barbarian Barrel and the Royal Delivery (and their hero forms) may be played on their own side's `NO_DEPLOY` cells
    (the king tower's block, the back-row strips, the river corners), so `check_deploy` and `step` take a tap there
    where they returned `NO_DEPLOY`. Water, the river band and the enemy side still refuse them, and the Heal and every
    troop keep the test. A tap of one of the three on the enemy king's `NO_DEPLOY` block is now refused
    `OUT_OF_TERRITORY`, so `spells.ILLEGAL_SPELL_TAP` = `client16402_clamp_to_legal_edge`, which moves a tap refused for
    territory and not one refused `NO_DEPLOY`, moves it to the legal edge. Both 17.456 tables take it too;
  - `combat.STRAIGHT_SHOT_RANGE_END` = `client172612006_spark_aim_tested` (was `client16402_aim_point_tested`): a
    Firecracker's spark also tests the step that reaches its aim point, so a building it reaches only there takes its
    damage. `client_arms("17.456")` and `client_arms("17.456-20261207")` already ran it and still name it.

  Both act only on the tables of client 16.635 and newer. On the 15.535.29 table and the 16.402 one each key plays its
  old value, so those tables play exactly as in 0.1.71; that holds even when `calibration_overrides` forces the new arm
  there, which 0.1.71 ran. `calibration_overrides` accepts the old value of either key on any table. A save made by
  0.1.71 loads and plays on with the arms it was saved with, but for one made on an older table with the new arm forced on,
  which plays on with the old value. RoyaleGym's action mask has followed
  `placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS` since RoyaleGym 0.1.32, but reads it without the table: a RoyaleGym
  engine on the 15.535.29 or 16.402 table also needs `"placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS": "refuse"` in its
  `calibration_overrides`, or its mask offers taps the engine refuses.
- New ledger key `combat.NET_GROUND_ONSET`: `client16635_after_transition` (shipped) or `landing_tick` (0.1.69 to
  0.1.71). An Evo Hunter's net makes the flier it lands on a ground unit only once its row's TransitionDuration has run
  (200 ms on the 16.635 and 17.456 tables) and the hold after it has begun, not on the landing tick: ground units'
  bodies meet the flier from the sixth tick after the landing, ground-only attackers and ground hits from the seventh.
  Status bit 9 (`grounded`) follows: it is set from the sixth tick after the landing. `clone_states()` still lists the
  netted flier from the landing, with its window counted from there.
- New value `total_less_transition_plus_run` for `spells.AIR_TO_GROUND_WINDOW`, shipped (was
  `total_plus_both_transitions`, still accepted): the flier an Evo Hunter's net holds is back in the air 2950 ms after the
  landing on the 16.635 and 17.456 tables, not 3400, so ground-only attackers let it go on the 60th tick, not the 69th,
  and the window `clone_states()` gives starts at 2950. A Vines catch keeps its 2100 ms.

  For both keys, the 15.535.29 and 16.402 tables' nets carry no TransitionDuration and play as before, and a save made by
  0.1.71 loads and plays on as it did (it names `total_plus_both_transitions`, and the new key reads `landing_tick`).
- New ledger key `spells.CATCH_GROUND_ONSET`: `client16635_after_transition` (shipped) or `catch_tick` (to 0.1.71). A flier
  the Vines catch is a ground unit only once the catch's 50 ms transition has run, as recorded 16.635 battles show: ground
  units' bodies meet it from the third tick after the catch, ground-only attackers and ground hits from the fourth, not
  the first. Status bit 9 (`grounded`) is set from the third tick after the catch; the window in `clone_states()` still
  counts from the catch and ends where it did. It acts on the 16.635 and 17.456 tables only, and a save made by 0.1.71
  plays on at `catch_tick`.
- Fixed: a battle no longer aborts the process when an Evo Electro Giant's pulse has taken a unit below the levels its
  card is played at (a Monk at level 10 landing the third hit of his combo). What such a unit hits, casts, spawns and
  leaves is read at the level it stands at. A level no card is played at is still refused at a play, a deck and a setup.
- `royalesim.client_arms("17.456")` and `client_arms("17.456-20261207")` name sixteen more measured arms on both 17.456
  tables. The shipped values, the 16.635 client's, do not move, so every other table plays as before:
  - new key `combat.CAGE_CAPTIVE_DRAG` (shipped `pinned_fitted_shares`) = `client172612006_pull_centre`: a troop held by an Evo Goblin Cage can be pushed while it
    is held, and is dragged in at the game's own pace, slower for the top side's cage than for the bottom side's;
  - new key `combat.DASH_STAND_KNOCK` (shipped `stand_ends`) = `client172612006_count_runs`: a knockback no longer restarts a Bandit's, a Boss Bandit's
    or a Mega Knight's wind-up before the dash;
  - `spells.CAPTURE_ROLL_STRIKES` = `client172612006_buffs_then_strikes`: enemies an Evo Giant Snowball rolls into take its
    damage two ticks later;
  - new key `spawner.LIFE_STATE_AIM_FILTER` (shipped `every_enemy`) = `client172612006_acquirable`: a Goblin Hut neither
    wakes for nor aims at an enemy nothing could target, a unit a death has just left or an invisible one;
  - `spawner.DEATH_RING_DIRECTION` = `client172612006_start_of_tick`: a Battle Ram pushed as it hits leaves its Barbarians
    along the line it attacked on;
  - `targeting.NEWBORN_FIRST_TARGET` = `client172612006_kamikaze_seen`: the Spear Goblin of a Goblin Hut a Battle Ram broke
    starts its attack at that Ram;
  - new key `combat.TROOP_SPLASH_BUILDING_REACH` (shipped `disc`) = `client172612006_square_strict`: a unit's splash reaches
    a building by its square, so it takes one whose corner is inside;
  - new key `combat.HIT_STARTED_FLAG` (shipped `progress_alone`) = `client172612006_cleared_by_hit`: a raged Hero Berserker
    whose target steps out of reach as her hit lands walks after it instead of swinging on;
  - new key `targeting.SIGHT_CLIP_BEHIND` (shipped `troops_only`) = `client172612006_buildings_too`: a troop does not turn
    back for a building far behind it;
  - new key `hide.DRILL_PENDING_LINE` (shipped `hitpoints_alone`) = `client172612006_pending_damage_too`: units let an Evo
    Goblin Drill go as soon as the shots flying at it would send it under;
  - `formation.LINE_SIDE_MARGIN` (new key, shipped `half_tile_off`) = `client172612006_row_margin`: Royal Hogs played at a
    side edge come down with their line's centre off the two outermost tile columns;
  - `knockback.CREATION_KNOCK_BODY` (new key, shipped `start_point`) = `client172612006_knocked_point`: a unit a Hero
    Bowler's boulder kills as it comes out pushes the units beside it from the point the knock takes it to;
  - `spells.AREA_SPAWNED_AREA_START` = `client172612006_life_from_next_tick`: the Goblin Curse's inner circle acts once more
    at its end;
  - `pathfinding.REPLAN_DROP_SEGMENT` (new key, shipped `frozen_at_step`) = `client172612006_frozen_at_plan`: a unit that
    plans a route and passes its first node on the same tick keeps the route's first direction;
  - `spawner.FIRST_STEP_DYING_CONTACT` = `client172612006_reap_dead_push`: a unit is pushed on its first frame by the units
    that died as it was made, as under a Royal Delivery;
  - `spawner.LIFE_STATE_AIM_ON_HOLD` (new key, shipped `kept`) = `client172612006_lost`: a stunned or frozen Goblin Hut loses
    the enemy its waves aim at and takes the nearest as it thaws.

  The new key `combat.TIMED_JUMP_KNOCK` (shipped `jump_ends`) has a second value, `client172612006_jump_waits`, for a Mega
  Knight pushed in mid-jump. No setup runs it yet: it is right for a push in the air and wrong for one that finds him landed.

  `targeting.PROJECTILE_HOLD_SCOPE`, which both already named, is now `client172612006_hit_started_buildings_too`: an idle
  X-Bow or Mortar whose target stands just past its reach takes the first enemy that comes into it. The
  seven from `spawner.LIFE_STATE_AIM_FILTER` to `hide.DRILL_PENDING_LINE` act only on the two 17.456 tables, even when
  `calibration_overrides` forces them on another one. A save made by 0.1.71 loads and plays on with the arms it was saved
  with (the new keys read their shipped values).
- `royalesim.client_arms("17.456")` and `client_arms("17.456-20261207")` also run sixteen arms for the champions' and
  heroes' play on client 17.456. The ledger ships each key's older value, so the 16.635, 16.402 and 15.535.29 tables play as before:
  - the Barbarian King's pull (`status.ARC_PULL_CLOCK`, `status.ARC_PULL_LANDING`, `collision.ARC_PULL_CONTACT`, the last
    one new): the units he pulls move a tick earlier, land spaced evenly on a ring 0.8 tiles around its centre, the closest
    on the arena's +x side and the rest round from there, and nobody pushes them until the second tick after they land. A building or
    a crown tower in reach takes a place on the ring and does not move;
  - new key `targeting.KEEP_TARGET_CAST_SEARCH`: a hero whose button keeps its target (the Barbarian King, the Evo Archer
    Queen's Rangers, the Hero Mini P.E.K.K.A. and others) takes no new target until its cast is over;
  - an Evo Archer Queen's first Ranger always comes down on the outer side (`formation.EXPLICIT_OFFSETS_FRAME`), and her
    Rangers cast and cloak a tick after her (`status.SQUAD_MEMBER_CAST`);
  - a Hero Ice Golem's slow lasts a tick longer (`spells.ATTACHED_AREA_TIMING`);
  - new key `combat.SIEGE_ENTRY_PICK`: a Hero Bowler's siege shot leaves from the start its new target asks for when the
    target changes in mid-swing;
  - a Hero Mini P.E.K.K.A.'s level-up counts the hits of its own tick (`status.LEVEL_SET_PHASE`);
  - new key `status.DAMAGE_MULTIPLIER_LAST_TICK`: a Hero Berserker's hit on her rage's last tick deals her normal damage;
  - a Hero Electro Wizard's swing runs on when his surge ends, and lands with his normal damage
    (`combat.SURGE_END_WITHOUT_RECOVERY`);
  - a Hero Mega Minion takes a normal step with each tick of his warp, out and back, lands back where his first step left
    him, and starts back a tick later (`combat.WARP_WALK_STEP`, `combat.WARP_RETURN_FREE` and the new
    `combat.WARP_RETURN_START`);
  - new key `status.HIT_STUN_PRESS_START` (shipped `waits_for_the_hold`) = `client172612006_before_the_hold`: a hero whose
    button is pressed on the very tick a shot stuns it casts all the same; a spell's stun still holds it at once;
  - new key `combat.SPIN_GUARD_START` (shipped `with_spin`) = `client172612006_on_pick`: a Hero Valkyrie's damage reduction
    is on a tick before she starts to spin.

  A save made by 0.1.71 loads and plays on with the arms it was saved with.

## 0.1.71 (2026-12-12)

- `royalesim.client_arms("17.456")` and `client_arms("17.456-20261207")` run seven more arms measured on recorded
  17.456 battles, nine in all, on both 17.456 tables. Each is a candidate of its ledger key; the shipped values, the
  16.635 client's, do not move, so the 16.635 default table, the 16.402 one and the 15.535.29 one play exactly as in
  0.1.70:
  - `spells.BARRAGE_LANDING_PHASE` = `client172612006_newborn_unseen`: an Evo Cannon's bomb does not reach a unit that
    appears on the tick it lands;
  - `spawner.SCHEDULED_UNIT_FIRST_UPDATE` = `client172612006_start_of_tick`: a Graveyard Skeleton's first update, on
    the tick it appears, meets the other units where they stood at the start of that tick;
  - `combat.RETARGET_WAIT_WHILE_HELD` = `client172612006_hold_first_at_loss`: a unit stunned on the tick its target
    dies waits out its post-kill wait one tick longer after the stun;
  - `actions.SUB_TICK_DELAY_ROUNDING` = `client172612006_made_next_tick`: an object made during a tick counts its
    delayed actions from the next tick, so a Suspicious Bush's goblins, a Little Prince's guard, an Evo Elite
    Barbarians spear's trail and a Hero Dark Prince's mount blow come on the ticks client 16.635 gave;
  - `status.LEVEL_SET_HEAL_ORDER` = `client172612006_rescale_then_heal`: a Hero Mini P.E.K.K.A.'s level-up rescales
    its hitpoints to the new level first and then heals 30 % of what it was missing at the old level;
  - `targeting.PROJECTILE_HOLD_SCOPE` = `client172612006_hit_started`: a ranged troop whose target slips just out of
    its reach right after a shot lets it go and picks again, its attack running on;
  - `spawner.SPAWNED_FIRST_STEP` = `client172612006_births_unseen`: a unit made during a tick (a Tombstone's
    Skeletons, an Evo Skeletons copy) is not pushed on its first frame by another unit made on the same tick.

  A battle built from either 17.456 setup plays differently wherever these come up. The four that read the table
  (the delays, the level-up, the hold and the newborns) act only on the two 17.456 tables, even when forced on another
  table by `calibration_overrides`.
- New ledger key `status.LEVEL_SET_HEAL_ORDER`: `heal_then_rescale` (shipped, the engine's order until now) or
  `client172612006_rescale_then_heal`. It is the order of a hero's level-up rescale and heal; the level-up's phase stays
  `status.LEVEL_SET_PHASE`'s. A save made by 0.1.70 loads and plays on as it did (the key reads `heal_then_rescale`).
- The other six arms are new candidates of existing keys, so `calibration_overrides` now accepts them on any table.
- `spells.BARRAGE_DROP_LAG` ships `one_update` (0.1.70 ran `none`, its one arm): on both 17.456 tables an Evo Cannon
  bomb that drops its shot through a flight area lands one tick later, 45, 41 and 43 ticks after the cannon's first
  frame for its slow, fast and JULIO areas (44, 40 and 42 under `none`), as recorded 17.456.261210 battles show,
  whatever client arms a battle runs; `client_arms` does not list the key. Only those two tables' 17.456.261210
  content has such a bomb, so every other table plays exactly as in 0.1.70. `calibration_overrides` accepts `none`
  for the old landing. A save made by 0.1.70 loads and plays on as it did (the key reads `none`).
- `Battle.tower_troops()` and `Battle.king_levels()` read back what `reset`'s `tower_troops` and `king_levels` keywords
  (0.1.61) gave the running battle, `[blue, red]` in the shape the keywords take: `["ChefTower", None]` and
  `[13, None]`, or `[None, None]` for a battle reset without them. A battle restored by `load` reads what was saved.
  Both raise RuntimeError before `reset`.
- `Battle.step_refunds()` lists every press the last `step` gave back, as `(tick, team, card_id, cost)`: a hero or
  champion that died after its button was pressed and before the press took effect, credited `cost` elixir on `tick`,
  numbered as `step_commands_run()` numbers a command. Within the tick the refund comes after the elixir regeneration
  and before an Elixir Collector's payout, and it is capped at the bar's maximum. A save made by 0.1.71 with such a
  press pending records the card whose button it was; a save made by 0.1.70 loads and plays on as it did.
- `ENTITY_EXTRA_FIELDS` gains `spawn_speed_pct`, appended after `jumping`, so `state_json(extra=True)` rows have eight
  extra columns where they had seven. The seven before it keep their places and meanings. It is the percent the unit's
  buffs make the step of its spawner's clock or its elixir payout clock (130 under a Rage, 70 under an Ice Wizard's
  slow, 0 under a Freeze, 100 with none, and 100 whatever the buffs when the calibration has that clock ignore them).
  RoyaleGym 0.1.30 to 0.1.36 check every column the engine names when a `RustEngine` is built, with the extra columns
  on or off, and refuse an engine with a column they do not know: they refuse 0.1.71. A RoyaleGym release that lists
  `spawn_speed_pct` is needed with this engine.
- The card table loader keeps the engine's own buff rows (a hero's hold, a decoy's stay, the Hero Mega Minion's strike,
  the Evo Cannon's bomb mark, the Hero Ice Wizard's marks) apart from every row of the card data both ways: no row read
  later with the same columns shares one's index. It refuses a record whose engine-made row would carry the name of one
  of the card table's buff rows, since anything that looks a buff name up in the table would take that row's values for
  it. No shipped table has either case, so every table's buffs, `buff_kinds_json()` and card fingerprint are unchanged.

## 0.1.70 (2026-12-11)

- Both 17.456 card tables carry the client's 2026-12-10 content update (17.456.261210) and move to
  `"cards-172612006.5"` (`client_arms("17.456")`) and `"cards-172612006-20261207.3"` (the Season 90 table,
  `client_arms("17.456-20261207")`), so a save made on either by 0.1.69 is refused: its card data changed.
  `Battle.card_table()` and `Battle.card_table_fnv1a64()` name the new tables; their flight files move to
  `flight-172612006.3` and `flight-172612006-20261207.3` (names only, no column moved). The update's numbers ride in
  the existing columns (the P.E.K.K.A.'s hitpoints, damage and sight, the Bowler's speed, the Skeleton King's, the
  Little Prince's and the Golden Knight's damage, and others), and the Season 90 table differs from the 17.456 one
  exactly where it did. The 16.635 default table does not move.
- New keys in the 17.456 tables' blocks, each written only where the 2026-12-10 rows carry it:
  - the Barbarian King's `arc_pull` block carries `special_stun`, the stuns his pull's filters give Sparky and the
    Evo Inferno Dragon (the rows `if_data`, both stuns, their times and their tags), which the engine runs: those two
    units are held by a buff that is no stun (no HitSpeedMultiplier, NO_ATTACK among its tags), every other unit is
    stunned as before;
  - each Evo Cannon barrage bomb carries `drop_ms`, `flight_area` and `flight_life_ms`, the flight area its shot now
    drops through; its `life_ms` is its area's longer life (2050, 1850 or 1950 ms). The engine runs the drop: the shot
    starts `drop_ms` (750) into the area's life and falls over the flight area's `flight_life_ms`, so a bomb lands 44,
    40 or 42 ticks after the cannon's first frame (29, 25 or 27 on the 16.635 table). A bomb whose drop and flight do
    not end with its area refuses the Evo Cannon;
  - the Evo Battle Ram's `evo_ram` block carries `follow_up` (`damage_special` 112), which the engine runs: the ram's
    first hit, charged or not, moves it to its second attack entry for good, so only its first charged hit deals its
    DamageSpecial (224, 573 at level 11) and every charged hit after its first hit deals 112 (286 at level 11),
    level-scaled as DamageSpecial is. A table whose follow-up is 0 or none refuses the Evo Battle Ram;
  - the Hero Ice Wizard's cube carries `lifetime_ms` (3450), its row's LifeTime, beside its kill timer `life_ms`
    (4500), and its freeze's `after` is null (the freeze leaves no slow). The engine runs both clocks: the cube
    (32 hitpoints, 81 at level 11) is killed 4500 ms after its creation and drains over 3450 ms from the end of
    its deploy, so it is gone 90 ticks after its creation (100 before), and the units it froze walk on unslowed.
- A save made by 0.1.69 on the 16.635 default table, the 16.402 one (`client160402017`) or the 15.535.29 one still
  loads: the card data a save is checked against does not move on any of them.
- A battle recorded on the client's 17.456.261209 content (before 2026-12-10) was played on numbers neither 17.456
  table carries now: replay it on RoyaleSim 0.1.69. `tools/make_replay_fixture.py` makes a fixture on either 17.456
  table only from a capture stamped 17.456.261210, and refuses an older one with that reason.
- On both 17.456 tables `buff_kinds_json()` names the slow entry the Hero Ice Wizard's after-slow shared without
  `IceWizardHero_SlowBuff`, which nothing lands now, and gains `BarbarianKing_Stun_special_no_reset`, the Barbarian
  King's hold of Sparky and the Evo Inferno Dragon (73 entries, from 72); an entity row's `buffs` may name it.
  `catalogue_json()` gives the P.E.K.K.A. and the Ram Rider their new level-11 hitpoints (3891 and 1861).
  `unit_types_json()` does not move, and neither list moves on the 16.635 and 15.535.29 tables.
- Four new ledger keys, each with one arm (its rival listed, and an override to it refused):
  - `status.NO_ATTACK_BUFF` (`client17456_swing_cleared_load_runs`; rival `not_read`): what a buff whose row sets
    NO_ATTACK does. No row of the 16.635 or 15.535.29 tables sets it, so neither plays otherwise;
  - `spawner.ICE_CUBE_TWO_CLOCKS` (`client17456_kill_from_creation_drain_from_deploy_end`; rival
    `one_clock_row_lifetime`): the Hero Ice Wizard's cube is killed on its interval's clock from its creation and
    drains over its row's LifeTime from its deploy's end. The older tables give the two one number, so they play
    alike under either;
  - `spells.BARRAGE_DROP_LAG` (`none`; rival `one_update`): an Evo Cannon bomb that drops its shot through a flight
    area lands the drop's whole ticks after its area's start would have dropped it, with no update more for the
    flight area's own start. No bomb of the 16.635 or 15.535.29 tables drops through a flight area, so neither plays
    otherwise;
  - `charge.RAM_FOLLOW_UP_MOMENT` (`client17456_first_landed_hit`; rival `first_swing_start`): the Evo Battle Ram's
    first landed hit moves it to its follow-up entry once that hit is dealt, so its first charged hit deals its
    DamageSpecial. No ram of the 16.635 or 15.535.29 tables carries a follow-up, so neither plays otherwise.

## 0.1.69 (2026-12-10)

- One new setting, `economy.PRODUCTION_SPAWN_SPEED` (default `"buffed"`, also `"tick_ms"`): whether an elixir
  producer's payout timer runs at its composed SpawnSpeed, as a periodic spawner's clock does, so a Rage on an Elixir
  Collector pulls its next payout earlier and an Ice Wizard's slow pushes it later. `"tick_ms"` is the engine as it
  ran, with the timer stepping a fixed tick whatever the producer carried. No save, table or pin moves: the key is a
  calibration arm, and a battle saved before it runs the old arm.
- One new setting, `combat.WARP_PICK_FILTER` (default `"client16635_buildings_and_shield"`, also `"troops_max_hp"`):
  what a Hero Mega Minion's mark may take and how it ranks it. The Hero Mega Minion's warp block in the 16.635, 17.456
  and Season 90 tables carries `pick_ignore_buildings` (false) and `pick_counts_shield` (true), as its target filter and
  order read, and on those tables the mark may now be an enemy building (never a crown tower), ranked by its maximum
  hitpoints plus its shield. A Tesla may be the mark while it goes under and is none once fully under, and a formation
  member still waiting out its deploy stagger is none. So the hero's button row in `state_json` (`abilities`) can read
  available with only an enemy building standing, and a warp can end on a building and name it as the hero's target.
  `"troops_max_hp"` is the engine as it ran: enemy troops alone, by maximum hitpoints. The 15.535 and 16.402 tables
  carry neither key and run that rule under either arm. `Battle.card_table_fnv1a64()` moves with the three tables; the
  version stems stay `"cards-160635007-20261103.3"`, `"cards-172612006.4"` and `"cards-172612006-20261207.2"`. A battle
  saved before the key loads on the old arm.
- `royalesim.client_arms("17.456")` and `client_arms("17.456-20261207")` return two more keys, the arms measured on
  that client's battles: `combat.LOST_TARGET_SHOT = "client172612006_kept_point"` (new) and
  `combat.STRAIGHT_SHOT_RANGE_END = "client172612006_spark_aim_tested"` (new). A battle built with either runs them, so
  a Firecracker plays differently there; what each does is in the release notes. Both keys ship their old values, so
  the default 16.635 battle (`client_arms("16.635")` is still `{}`) does not move, and an override naming either old
  arm on a 17.456 table runs it as 0.1.68 did.
- A battle saved while a ramped Little Prince walks now resumes exactly as the battle that was not saved. The loaded
  battle missed one tick of his grace running down, so it could keep his faster attack where the other had lost it.
  His walk is now part of the save and of `state_hash`.
- A save made by 0.1.68 is refused on every card table: each pulsing area the engine loads now carries the
  `HitSpeedOffset` its own row names, so the card data a save is checked against changed. What that value does is in
  the release notes: the Warm Spell's first WarmUp now lands ten ticks after its area instead of on it, and the Evo
  Giant's rage areas apply on their first update.
- The 16.635 and 17.456 card tables move to `"cards-160635007-20261103.3"` and `"cards-172612006.4"`, so a save made
  on either by 0.1.68 is refused: its card data changed. The Evo P.E.K.K.A.'s kill-heal block now carries the level it
  sizes a victim at as the client's `HitpointsLevelIndex` names it (unified level 11, not 10), and says whether the
  victim's shield is added to its size (it is, on both tables). The Evo Hunter's net block now carries the
  `TransitionDuration` of the air-to-ground action its hit runs (`ground_transition_ms`, 200 ms, beside the 3000 ms it
  already carried), and the guard on that hit, `hit_unless`, which the block already carried, is now read.
  `Battle.card_table()` and `Battle.card_table_fnv1a64()` name the new tables.
- The Season 90 table (`client_arms("17.456-20261207")`, new in 0.1.68) moves to `"cards-172612006-20261207.2"`, so a
  save made on it by 0.1.68 is refused: its card data changed. 0.1.68 made it with that release's extractor; it is now
  made with this one's, so it carries every row this release adds to the 17.456 table (the Evo P.E.K.K.A.'s kill-heal
  level and the Evo Hunter's net above, the death spawn's second row, the hero blocks, `no_deflect` and the readers'
  rows below), and no other change: its rows differ from the 0.1.68 file exactly where the 17.456 table's differ from
  0.1.67's. Every item below that names the 17.456 table holds on it too, and `Battle.card_table_fnv1a64()` moves with
  it. Its Evo Archer Queen and its deck rule are as in 0.1.68.
- A battle saved while a Goblin Rocket Silo waits for its changes, or while the Super Elite Archer's charm holds a crown
  tower, loads again. `Battle.load` refused the first as an inconsistent snapshot and the second as a board entity
  outside the catalogue.
- A unit charmed to the other side (the Super Elite Archer's charm) keeps its `uid` in `state_json`, `progress_json`
  and the `*_states` readers, and a charmed crown tower keeps its `tower_slot`. Only its `team` column names the side
  it fights for while the charm holds. Before, the charm changed its uid, which could equal another live entity's, and
  a charmed crown tower read `tower_slot` -1. A shot's `firer_uid` follows the same rule. While the charm holds, the
  charmed tower's row and the other side's own tower in that slot read the same `team` and `tower_slot`, so key crown
  towers by `uid`, or read tower hit points from the player rows' `tower_hp`, which keep each tower with its own side.
- The 16.635 and 17.456 card tables' `death_spawn` block carries a second row, `character2` and `count2`, where the
  client's row names one (the Goblin Party Hut's GoblinBrawler), and `Battle.card_table_fnv1a64()` moves with it. The
  version stems stay `"cards-160635007-20261103.3"` and `"cards-172612006.4"`.
- The 16.635 and 17.456 card tables' hero blocks carry more of their rows. The Hero Giant's slap block carries its
  landing blow's reach, `landing_ignore_buildings` and `landing_no_effect_to_crown_towers` (both false), in place of
  `landing_filter`. The Hero Mega Minion's warp block carries `died_cooldown_ms` and `remark_delay_ms` (1000 each). On
  those tables the hero's button row in `state_json` (`abilities`) now reads not ready, and a press is refused as
  `AbilityNotReady`, for the 20 ticks after its held mark's enemy dies before the press. The Hero Barbarian Barrel's
  button carries its `refund_window_ms` (400). A hero button whose row leaves `IsChampion` out now reads `is_champion`
  true, as the client reads such a row: the Hero Berserker's, Wizard's, Mini P.E.K.K.A.'s and Mega Minion's.
  `Battle.card_table_fnv1a64()` moves with them; the version stems stay as above. A Hero Mega Minion's held mark is now
  part of `state_hash` before its press too (it was saved, but hashed only beside other warp state), so such a battle's
  hash moves.
- The Mirror now reads its table's `MIRROR_CAP_TO_MAX_LEVEL` (false in every shipped table): its copy is no longer held
  to the levels a card is played at, so a level-17 deck's Mirror is priced in `hand_costs` where it read -1, and its
  play puts the copy down at 18. A card table whose `globals` say true, or leave the row out, loads without its Mirror.
  The flag is part of the card data a save is checked against (0.1.68 saves are refused already, above). The
  calibration key `match.MIRROR_LEVEL_BEYOND_MAX` ships the new reading, `ladder_tail`; the old one, `refuse_play`,
  is still a candidate, so `calibration_overrides={"match.MIRROR_LEVEL_BEYOND_MAX": "\"refuse_play\""}` runs the
  Mirror as it ran before this change.
- The 16.635 and 17.456 card tables' projectile records carry `no_deflect` (true) where the client's row says
  `NoDeflect` (the Electro Dragon's, the Electro Spirit's, the Fire, Ice and Heal Spirits', the Wall Breakers', the
  Princess's decoration and a few spell rows), and `Battle.card_table_fnv1a64()` moves with it; the version stems stay
  `"cards-160635007-20261103.3"` and `"cards-172612006.4"`. A table whose projectile row names a deflect flag the
  extractor does not know stops the build. The flag is part of the card data a save is checked against (0.1.68 saves
  are refused already, above).
- `Battle.progress_json()` names more of what is under way after the client's rows:
  - A shot's `row` is the row it was made from: the attack sequence entry its firer fired it from, on the entry's
    `CustomFirstProjectile` where it flies on that. The Princess's real arrow reads `PrincessProjectile`, not her
    decoration; the Evo Princess's two arrows, the Evo Musketeer's snipe, the Evo Archer's far shot, the Hero
    Bowler's own shot and siege shells and the Evo Elite Barbarian's spear read their own rows; an Evo Electro
    Dragon's hops read his chain's rows by hop; the Firecracker's sparks read their spark row, where they read null.
    A shot's `gravity` follows its row.
  - A shot whose firer died on the tick it fired (a Fire Spirit's, always) keeps the firer's `firer_uid`, where it
    read -1. A chain hop or a spark keeps its parent shot's.
  - A spell object further down a chain names its row: the Rage's area and its damage (`Rage`, `RageDamage`), the
    Goblin Curse's circle, the Royal Delivery's crate, a unit's death or deploy area (the Evo Princess's death freeze,
    the Tri-Wizards' spawn area, the Hero Musketeer's turret push), an Evo Goblin Barrel's decoy barrel. They read null
    before.
  - An entity gains `taunted`: for a unit the Hero Knight's taunt holds, the hero's uid (`by_uid`), the ticks the
    hold still runs (`left_ticks`) and the buff row it hangs (`row`, `Knight_hero_IsTauntedBuff`); null otherwise.
  - `areas` lists a 16.635 Earthquake's hidden split (`kind` "split", row `EarthquakeHiddenDamage`), the area it
    puts down for the units it leaves out. It is still no row of `spells` in `state_json` or `progress_json`.
  - A hero form's shots read their unit's `ProjectileStartZ` and their row's `Gravity` (the Hero Bowler's boulder
    from 1000, the gravity of his siege shells 100 and 40...), where they read 0: the flight columns of the 16.635 and
    17.456 tables now carry the client's hero form rows (`flight-160635007-20261103.2`, `flight-172612006.2`,
    `flight-172612006-20261207.2`; the 15.535 file is unchanged).
  - A shot fired from an attack entry that sets its own `CustomProjectileStartZ` leaves from that height (`start_z`):
    the Hero Bowler's far siege shell 4000 and his near one 0, the Evo Elite Barbarian's spear 1400, on every table.
    They read their unit's `ProjectileStartZ` before (0 for the shells, 450 for the spear).
- A unit's entity `buffs` in `state_json` can now list five or more distinct rows. The engine kept four and dropped a
  fifth, so a unit under the Goblin Curse's two rows, a Poison and a slow never took an Earthquake cast on it, and a
  pressed Archer Queen under the same three spells never took her rapid. This change moves nothing in a battle where no
  unit carries more than four rows. A reader that keeps a fixed number of buff slots may now see more rows than it
  keeps.
- `state_json`'s entity `buffs` lists a unit's own idle buff while it is on: the Evo Knight's `Knight_Fortify_EV1`,
  whose damage reduction the engine already ran, with `royalesim.IDLE_BUFF_SHOWN_MS` (`i32::MAX / 4`) as its ms,
  since it holds until his next attack. The name was already in `buff_kinds_json()`.
- The 16.635 and 17.456 card tables' Hero Knight taunt step carries its buff rows (`troop_buff`, `tower_buff`) and the
  Evo Electro Dragon's chain block its rows by hop (`rows`), for the readers alone, and `Battle.card_table_fnv1a64()`
  moves with them; the version stems stay `"cards-160635007-20261103.3"` and `"cards-172612006.4"`.

## 0.1.68 (2026-12-07)

- A new card table for Season 90 (2026-12-07): the 17.456 client's, with the content live at the season's switch
  (17.456.261209; the season's balance changes are not in the client yet, and will come as this table's next version)
  and what that content releases for the season. `calibration_overrides=royalesim.client_arms("17.456-20261207")` runs it (`cards.CARD_TABLE =
  "client172612006_20261207"` with `status.BUFF_PULSE_AMOUNT = "per_pulse"`); `card_table()` on it returns
  `"cards-172612006-20261207.1"`. Every card keeps its 17.456 id, and a card new to that content comes after them.
  Like the 17.456 table, it raises ValueError at `reset` under any other pulse arm.
- On that table alone the Archer Queen has an evolution: `reset(..., forms=)` may mark her 1 (the Evo Archer Queen, whose
  play puts her down with two Rangers and whose button cloaks all three; the timings are read off its rows, not
  measured). The catalogue's `evo_cycle` for her is 1 there. A deck with an evolved champion holds at most one more
  evolution, hero or champion on that table: a deck with two raises ValueError at `reset`, naming
  `EVO_CHAMPION_SLOT_TRANSFORM_ENABLED`. Its `unit_types_json` gains `ArcherQueen_EV1` and `ArcherQueen_EV1_Ranger`, so
  the ids of the unit types after `ArcherQueen` move by two on that table.
- The Golden Knight's ability row (`state_json` players' `abilities`, `ability_buttons`) now reads `spent` from the
  press on, and a second press is refused as `AbilitySpent`, as every one-charge champion's is. It read not spent and
  `AbilityNotReady` forever, though his charge never comes back under the shipped `combat.DASH_CHAIN_COOLDOWN =
  "none"`. Every champion has one charge but the Boss Bandit, whose two come back one at a time, so `cooldown_ticks`
  is non-zero for his button only. Battles play and hash as before.
- Nothing else changes: `client_arms("17.456")` and every `"17.456.<build>"` still run the `"client172612006"` table
  (`"cards-172612006.3"`), and the other tables, the default and saves are as in 0.1.67. The error for an unknown
  client now also names `"17.456-20261207"`.

## 0.1.67 (2026-12-04)

- `Battle.progress_json()` gains an `areas` list: what the engine runs without a spell object (the Evo Tesla's ring,
  the Evo Electro Giant's pulse, the Evo Baby Dragon's wind and the Hero Knight's taunt), each with its `kind`, area
  `row`, `owner_uid`, `team`, centre `x` and `y`, `made_tick`, reach (`radius`, or a wind's `half_w` and `half_h`) and
  `left_ticks`. A shot also carries `parent_uid`, the shot it was made from (a chain hop's last shot, a spark's
  rocket), and `hop`, its place in a chain. A spell object's `row` also names the areas a unit's hit, its evolution or
  a hero's ability puts down where the card table names them (the Battle Healer's heal, the Evo Valkyrie's tornado,
  the Hero Wizard's landing). A unit the Hero Giant has thrown carries `thrown`: the tick it lands and where.
- A battle saved while the Hero Bowler is in its siege, or while the Hero Wizard is in the air, loads again:
  `Battle.load` refused it as an inconsistent snapshot.
- The Hero Bowler's siege shells splash their own radius, 2000, not the 1800 of his boulder. The 16.635 and 17.456
  tables move to `"cards-160635007-20261103.2"` and `"cards-172612006.3"`, so a save made on either by 0.1.66 is
  refused: its card data changed.
- A save made by 0.1.66 on the 15.535 or the 16.402 table is refused too: each card the engine loads now carries its
  splash shot's own layers and pushback, so the card data a save is checked against changed.
- The Evo Lumberjack plays on the 17.456 table (`client_arms("17.456")`), where it never loaded before: the Barbarian
  King's rage buff is now a buff of its own, apart from the Rage its ghost ignores. On that table only (the other
  tables' lists and catalogues are unchanged):
  - `catalogue_json()` gives the Lumberjack an `evo_cycle` of 2.
  - `unit_types()` gains `RageBarbarianEvoGhost` and `RageBarbarian_EV1`, so every unit type after them in the sorted
    list moves up two (`unit_types_digest` names the list).
  - `buff_kinds_json()` lists `BarbarianKing_Rage_Buff` and `Rage` as two names where it listed
    `BarbarianKing_Rage_Buff|Rage`: a unit in a Rage spell or in the Lumberjack's rage carries `Rage`, and only a
    King raged by his quest carries `BarbarianKing_Rage_Buff`. The joined name that starts
    `BossBandit_ability_buff|` gains the ghost's `RageBarbarianEvoGhostForeverInvisibleBuff` as a member.
  - A RoyaleGym `unit_names` or `buff_names` pin made on this table by an earlier release is refused until it
    appends the new names (`RageBarbarianEvoGhost`, `RageBarbarian_EV1`,
    `RageBarbarianEvoGhostForeverInvisibleBuff`). A unit in a Rage then gets `Rage`'s `entity_buffs` id, not the
    King's buff's.

## 0.1.66 (2026-12-04)

- `Battle.progress_json()` returns, as JSON text, the progress of what is under way, with no save:
  `{"tick", "projectiles", "spells", "entities"}`, each list in `state_json()`'s order for that key. A shot carries a
  stable `uid`, its firer's `firer_uid` (kept after the firer is gone), its projectile `row`, `start_z`, `gravity`,
  `ticks_flown`, `total_ticks` and its height `z`; a spell object its `uid`, `row`, `left_ticks` until it ends and
  `drop_ticks` until it puts units down; a unit its `uid`, `deploy_total_ms` and, mid river-jump or dash,
  `leap_ticks` and `leap_left_ticks`. The height follows an arc law measured for three firers only (the Princess
  Tower, the Ice Wizard and the Cannon); for every other shot it is the card table's flight columns read through that
  law. A homing shot's `total_ticks` assumes its target stays where it stood at the shot's last step. Saves are
  unchanged and `state_hash()` does not read any of it.
- `Battle.cycle_queue(team)` returns a side's cycle queue as catalogue card ids, front first.
- The 17.456 table follows the client's 2026-12-03 content (17.456.261209): `card_table()` on it returns
  `"cards-172612006.2"`. The Barbarian King's damage and his ability's slash move with that content. A save made on
  that table by 0.1.65 is refused: its card data changed.
- `Battle.load` of a save made on another card table names the override that loads it only when the save's own table
  restores it. When that table refuses it too (a save from an older release), the error gives that table's reason
  instead.
- New module constants `EMBEDDED_FLIGHT_15535_JSON`, `EMBEDDED_FLIGHT_160635007_20261103_JSON` and
  `EMBEDDED_FLIGHT_172612006_JSON`: the flight columns compiled into the build, which `progress_json` reads.

## 0.1.65 (2026-12-02)

- **The default card table is the current client's** (16.635, content 16.635.8): `cards.CARD_TABLE` now ships
  `"client160635007_20261103"`, so a `Battle` with no override runs it and `Battle.card_table()` returns
  `"cards-160635007-20261103.1"`. Card values and the playable evolved and hero forms follow that table (among them
  the Evo Giant, Evo Mirror, Evo Electro Giant, Hero Ice Wizard and Hero Electro Wizard). The default catalogue has 143
  cards: the Super Hog Rider and GlobalLightning (ids 143 and 144 before) do not load from it; every other card id is
  unchanged. For the old default pass `calibration_overrides={"cards.CARD_TABLE": '"client15535"'}`;
  `cards.CLIENT16402_VALUES` only changes that table.
- A save is restored only on the card table it ran. `Battle.load` of a save made on another table raises ValueError
  naming both tables and the override that loads it: a save made by 0.1.64 or older with no table chosen ran
  `"client15535"`.
- A wheel's `royalesim.data_dir()` also carries the default table's file
  (`derived/cards-160635007-20261103.json`) and the 17.456 table's (`derived/cards-172612006.json`).
- **The 17.456 client's table, as an option**: `royalesim.client_arms("17.456")` returns
  `{"cards.CARD_TABLE": "\"client172612006\"", "status.BUFF_PULSE_AMOUNT": "\"per_pulse\""}`; pass it as
  `calibration_overrides`. Its buffs give their damage and healing per hit, which only `per_pulse` reads, so a battle
  on that table under another pulse setting is refused. It adds the Barbarian King (id 143, after the 16.635 cards) and
  the client's reworked Ronin parry, Earthquake, Hero Balloon and Hero Electro Wizard. No 17.456 battle has been
  measured against it yet.
- The Fisherman's drag steps on native axes, and the Evo Mega Knight's thrown unit holds and leaves the push pass from
  the hit's next tick, as client 16.402 measured and the 16.635 battles now confirm (combat.HOOK_DRAG_ROUNDING,
  knockback.UPPERCUT_FLIGHT_CONTACT, knockback.UPPERCUT_FLIGHT_HOLD).
- `Battle.set_command_delay_ticks` also applies to the battle running now, so a call right after `reset` takes effect
  in that battle (before, it reached only the next battle and was silently ignored for this one). It raises ValueError
  while a command is already waiting under the old delay.
- Removed: the 16.402 client's 2026-10-06 and 2026-10-19 card tables (`cards.CARD_TABLE` `"client160402017_20261006"`
  and `"client160402017_20261019"`) and the constants `royalesim.EMBEDDED_CARDS_160402017_JSON` and
  `royalesim.EMBEDDED_CARDS_160402017_20261019_JSON`. An override or a save that names either raises ValueError: use
  `"client160635007_20261103"`. `"client160402017"`, the 16.402 table from before its 2026-10-06 update, still works in
  a build from a checkout.
- Removed calibration values: `combat.PASS_KILL_CHASE` `"client15535_chaser_reads_pass"`, `combat.KAMIKAZE_LAUNCH_PASS`
  `"client15535_gone_at_launch"` and `"client15535_launcher_reads_start"`, `movement.STRUCK_CONTACT_ORDER`
  `"client15535_after_striker"` and `movement.DOOMED_OWN_UPDATE` `"client15535_kamikaze_stays"` (these five did nothing
  since 0.1.62), `spawner.ABILITY_BOMB_FUSE` `"client15535_tick_after_fuse"` and `pathfinding.ICE_CUBE_REPLAN`
  `"client16635_ground_replan"`. An override or a save that names one raises ValueError naming 0.1.65 and the value that
  remains; so does a save made before `spawner.ABILITY_BOMB_FUSE` existed.

## 0.1.64 (2026-12-02)

- Arrows: each wave is ten projectiles on a ring, each with one draw of the battle generator (30 per cast), landing on
  its own tick and dealing damage about its ring point, as the client does (`spells.WAVE_AREA_MODEL =
  "client16635_ring_chain"`). Saves from earlier builds are refused: the card data carries the volley.
- The ring is not mirrored between the two seats (each cast draws its own), so `spells.WAVE_AREA_MODEL` joins the
  settings a seat-symmetric setup selects: `"single_disc_one_hit_per_wave"`, the old behaviour, through
  `calibration_overrides`.

## 0.1.63 (2026-12-02)

- `match.DELAYED_PLAY_HAND` now defaults to `"client16635_cycles_at_touch"`. With a command delay, a played card
  leaves the hand at the touch, as a play at once does, so the card it brings in can be played before the first play
  runs; the elixir is spent and the units go down when the play runs. Without a command delay nothing changes. Pass
  `calibration_overrides={"match.DELAYED_PLAY_HAND": "cycles_at_run"}` for the old behaviour. The live client's own
  hand display still cycles a waiting play's card when the play runs.
- The Hero Knight's taunt takes the enemies within its reach as it starts, and no enemy that comes within it later in
  its 1.1 seconds.
- A standing Hero Ice Wizard cube is an obstacle for pathfinding, as a building is: troops route around its cells
  (`pathfinding.ICE_CUBE_REPLAN`, new value `"client16635_occluder_box"`).
- A battle or bank saved by 0.1.62 loads on 0.1.63 and keeps the `match.DELAYED_PLAY_HAND` and
  `pathfinding.ICE_CUBE_REPLAN` it was saved with.
- The package's licence reads `MIT AND Apache-2.0`, and the wheel and the source package carry
  `THIRD_PARTY_NOTICES.md` (the Apache-2.0 licence and notice for the adapted engine code) beside `LICENSE`. 0.1.62
  shipped that file in the repository only.

## 0.1.62 (2026-12-02)

- **The engine models one client, 16.635.** `client_arms("16.635")` (or `"16.635.<build>"`) returns `{}`, because the
  shipped settings are that client's. `client_arms("15.535.29")` and `client_arms("16.402")` (and their builds) raise
  `ValueError` saying that client's own mechanics were removed in 0.1.62; any other name raises `ValueError` listing
  the known clients. `replay_parity` no longer keeps an older client's values for its battles.
- 245 settings lose a value that only an older client used. None of them is a default, so apart from the two changes
  below, a battle on the shipped settings plays as on 0.1.61. Selecting a removed value, through
  `calibration_overrides`, a ledger, or one of the binding's direct arguments (`path_search`, `ground_y_clamp`,
  `ground_deploy_point`, `death_spawn_pushback`, `tap_snap`), raises an error that names the setting, the removed
  value and the value that remains, instead of running it. Among them, `placement.ILLEGAL_TROOP_TAP` keeps `"refuse"`
  and `"client16635_nearest_legal_tile"`; `"client15535_clamp_to_legal_edge"` is gone.
- **Battles and banks saved by earlier versions no longer load.** A save keeps the settings it ran, and every save
  from 0.1.61 or earlier ran `targeting.TAUNT_ENDS_WAIT = "waits"`, a removed value (see below), so it is refused at
  load with the same message rather than played on another value. Save again on 0.1.62.
- Two settings default to the current client's behaviour, each measured against its recorded battles:
  - A Little Prince's guard knocked back during its charge lands two ticks after the knockback lets it go, whatever its
    charge reached (`combat.GUARD_KNOCKED_CHARGE`, value `"client16635_lands_after_ladder"`).
  - A taunt ends a unit's wait after a kill, and the unit takes the hero on the taunt's tick
    (`targeting.TAUNT_ENDS_WAIT`, value `"client16402_taunt_ends_wait"`; the old value, `"waits"`, is removed).
- Five more behaviours follow the current client, with no setting: a Little Prince's guard is born from his point
  after his press tick's moves; a Hero Magic Archer's arrow tests its first step's segment; a unit holding a hiding
  building lets it go once the building is fully under; a Hero Wizard walks during his lift's descent; and a first
  attack whose target is lost runs on only with full credit.
- Nine settings no longer change anything a battle computes, because each acted only together with a removed value:
  `combat.DOOMED_READ_IN_PASS`, `combat.PASS_KILL_CHASE`, `combat.KAMIKAZE_LAUNCH_PASS`, `combat.DEATH_BLOW_VICTIM_REAP`,
  `movement.STRUCK_CONTACT_ORDER`, `movement.KNOCKED_DOOMED_AVOIDANCE`, `movement.KAMIKAZE_DEATH_CONTACT`,
  `movement.DOOMED_OWN_UPDATE` and `spawner.DEATH_BOMB_TIMING_SCOPE` (which still changes one tick's state hash, and
  nothing else, when a death bomb's fuse ends).
- Some engine code is now under the Apache License 2.0; `THIRD_PARTY_NOTICES.md` lists it. The rest stays MIT.

## 0.1.61 (2026-12-01)

- `Battle.reset` takes two new keyword-only arguments. `tower_troops` equips each side's crown tower troop (`None` for
  the Princess, or `"ChefTower"`, `"Cannoneer"` or `"DaggerDuchess"`), and `king_levels` sets each side's king level
  apart from its tower level. A tower or king level under 1, or past its record's ladder, is refused with an error that
  names the side and the tower, at reset and now also when a save loads. Thanks to jin-wind (PR #4) and 155xp (PR #2).
- `state_json(extra=True)` also gives each player its draw queue (`queue`), each ability button's carrier
  (`ability_uids`) and what each hand slot would play (`hand_plays`).
- On every table, a fallen tower's `tower_max_hp` comes from the same ladder as its live maximum: a level-11 Princess
  Tower reports 3052 after it falls, where it reported 3584.
- The November 16.635 table supports Mirror Evolution (`match.MIRROR_EVOLUTION`, read off the table, not measured). A
  charged Mirror plays the evolution of the last card played, the table's `MIRROR_EVO_LEVEL_OFFSET` above the Mirror,
  after a play from an ordinary deck slot or a hero play too. A card with no evolution is copied as before, and the
  charge is spent either way. On that table the catalogue now gives the Mirror an evolution cycle of 2 and takes a
  Mirror in an evolution slot, so an observation that counts evolution cycles, such as RoyaleGym's card status, now
  counts the Mirror's. Thanks to jin-wind (PR #4).
- One new setting whose default is unchanged: `placement.TAP_REFUSAL` (default `"touched_cells"`, also
  `"client16635_own_cell"`). Under `"client16635_own_cell"` a building tap is refused only off the arena or on its own
  water or no-deploy half-cell, and any other illegal one is moved to the nearest place the building fits. A troop tap
  is judged the same way only with a moving `placement.ILLEGAL_TROOP_TAP` (client 16.635 pairs it with
  `"client16635_nearest_legal_tile"`); under that key's shipped `"refuse"` it is refused as before. Spells, line cards
  and tunnellers keep their own rules. Thanks to Kazox61, whose
  measurement of the client in PR #5 this is.
- With a moving `placement.ILLEGAL_TROOP_TAP` (`"client15535_clamp_to_legal_edge"` or
  `"client16635_nearest_legal_tile"`), a troop tapped on the far edge of the enemy king's block is moved like any other
  tap outside its territory. It used to be taken and laid where it was tapped, inside the enemy king's area.
- **Battles and banks saved on the `client160635007_20261103` table by an earlier build no longer load.** Recreate them
  with this build. Mirror Evolution adds a record to that table, which changes its card fingerprint and moves every
  hero-form and tower troop record index up by one, so state hashes change where those records are on the board. Saves
  on the other tables load as before.

## 0.1.60 (2026-12-01)

- 23 more settings default to the current client's behaviour, each measured against its recorded battles (19 of the
  settings are new, marked new):
  - An Evo Royal Ghost puts its pair down only on a hit that ends a swing begun while it was hidden (its first hit
    always does); a swing begun while it was still visible makes none (`targeting.GHOST_PAIR_HIDDEN`, new).
  - A straight shot (a Bowler's boulder, an Executioner's axe, a Hunter's pellet) passes over a Little Prince guard in
    its charge and for a few ticks after it lands, instead of being spent on it (`combat.GUARD_LANDING_STRAIGHT_SHOT`,
    new).
  - The Evo P.E.K.K.A.'s kill heal sizes every victim by its card's hitpoints at level 10 of the Common ladder, a
    champion included (`combat.KILL_HEAL_SIZE_LEVEL`, new).
  - After her warp back, the Boss Bandit's next sight of a target is a first sight from where she landed, so she can
    dash at it again (`combat.WARP_BACK_DASH_SIGHT`, new).
  - A rolling spell hits a troop only when the troop's body reaches strictly inside the rolling box, and a building or a
    crown tower by its square (`spells.ROLLING_HIT_SHAPE`, new value `"client16635_troop_strict_building_square"`).
  - The Evo Firecracker's fireworks start, pulse and end a tick later (`spells.FIREWORKS_SCHEDULE`, new).
  - A unit caught by an Evo Giant Snowball cannot be targeted while it rides the ball (`spells.CAPTURE_TARGETABILITY`,
    new).
  - An Evo Tesla's ring takes an ordinary building by its square, strictly inside the ring; troops and crown towers as
    before (`spells.RING_BUILDING_REACH`, new).
  - A pulsing spell's crown-tower damage is worked out per second and then shared between its pulses, so the Tornado's
    pulse deals 40, not 41, to a tower at level 16 (`status.CROWN_PULSE_SHARE`, new).
  - An Evo Tesla's ring stop also stuns: the unit drops its target and picks again once it is free
    (`status.RING_STOP_LANDING`, new).
  - A Phoenix egg that would land on water stands on the nearest land (`spawner.DEATH_PROJECTILE_WATER_POINT`, new).
  - A kamikaze that launches itself on the tick a Hero Ice Wizard's shot lands is no longer the hero's kill
    (`spawner.ICE_KILL_LAUNCH`, new).
  - A Lava Pup or a Golemite sliding out of its dying troop near an arena edge stops 250 inside the edge
    (`spawner.TROOP_SLIDE_END`, new).
  - A line spawn's members may stand on the second row behind the King (`formation.LINE_KING_BACK_ROW`, new value
    `"client16635_second_row_members"`).
  - An arc rider's offset reads its mount's heading through the game's octant table instead of the nearest whole degree
    (`rider.OFFSET_DEGREE`, new).
  - An enchanter gathers its targets again on the tick before its launch, from the friends then in reach
    (`enchant.LAUNCH_TARGETS`, new).
  - A Hero Ice Wizard's ice cube and the Goblin Demolisher's kamikaze form are no longer read as doomed by the shots in
    flight at them, so attackers keep and take them (`targeting.DOOMED_LIFETIME_TARGET`, new).
  - The King tower, as the princess towers do, keeps a target past its reach only once its attack cycle has passed its
    first tick (`targeting.TOWER_HOLD_HIT_STARTED`, new value `"client16635_king_too"`).
  - A homing shot works out its arrival once and counts it down; an attacker deciding whether a target is already doomed
    reads that (`targeting.DOOMED_ETA`, new).
  - A Hero Ice Wizard's ice cube appearing or melting makes its side's ground troops re-plan their step
    (`pathfinding.ICE_CUBE_REPLAN`, new).
  - The Evo Dart Goblin's poison pulses a tick later (`combat.DART_POISON_PULSE`, new value
    `"client16635_pulses_tick_later"`).
  - The Hunter's pellets spread at the angles the game's sine table gives (`combat.FAN_AIM_TURN`, new).
  - A Hero Wizard who was attacking when his lift's descent comes takes one step toward his target, then stands for his
    next swing (`status.LIFT_DESCENT_STEP`, new).
- Three new settings whose defaults are unchanged: `status.LEVEL_SET_PHASE` (default `"status_phase"`, also
  `"client16635_after_hits"`), `combat.COLLISION_HITS` (default `"every_unit_in_reach"`, also
  `"client16635_first_unit"`) and `match.DELAYED_PLAY_HAND` (default `"cycles_at_run"`, also
  `"client16635_cycles_at_touch"`: with a command delay, a played card leaves the hand at the touch, so the card it
  brings in can be played before the first one runs, while the elixir and the units still go when it runs).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles.
- A battle or bank saved by 0.1.59 loads on 0.1.60, but it keeps the settings it was saved with, so it plays the 23
  changes above the old way. The new settings read their old values from a save that lacks them. Save banks again on
  0.1.60 to get the new behaviour.

## 0.1.59 (2026-11-25)

- 3 more settings default to the current client's behaviour, each measured against its recorded battles (2 of the
  settings are new, marked new):
  - A Void's strikes and a Vines' catch reach a crown tower by its crown square, strictly inside the radius, as an
    ordinary spell's impact does (`spells.SELECTOR_REACH`, new value `"client16635_crown_square_strict"`).
  - The walking Furnace's shot, and its evolution's, starts 2000 out toward its target, past the target when it stands
    nearer, keeps the aim it was fired with, and on landing hits its target wherever the target then stands
    (`combat.DIRECT_NON_HOMING_SHOT`, new).
  - A Monk's deflect catches a shot on the tick its point, at its flight height, comes strictly inside his 1500 (a
    princess tower's arrow, an Ice Wizard's or a Cannon's shot), or on its arrival. A splash shot is caught too and
    lands on him alone, and the caught shot goes back from where it was caught (`combat.DEFLECT_CATCH`, new).
- One new setting whose default is unchanged: `combat.CHAIN_HOP_REACH` (default `"inclusive"`, also
  `"client16635_strict"`).
- A tower level far past the game's levels is refused with an error. A level of about 366 or more in
  `reset(tower_levels=...)` used to abort the process.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles.
- A battle or bank saved by 0.1.58 loads on 0.1.59, but it keeps the settings it was saved with, so it plays the three
  changes above the old way. The new settings read their old values from a save that lacks them. Save banks again on
  0.1.59 to get the new behaviour.

## 0.1.58 (2026-11-25)

- 4 more settings default to the current client's behaviour, each measured against its recorded battles (3 of the
  settings are new, marked new):
  - With one enemy princess tower down, a troop from the standing tower's lane walks to that tower when it is nearer
    than the enemy king, and to the king otherwise. A troop from the fallen tower's lane still walks to the king
    (`targeting.FALLEN_LANE_TOWER_PICK`, new value `"client16635_king_distance"`). Thanks to Kazox61, whose lane work
    in PR #3 led to this rule and whose five client tracks are now its tests.
  - A pulling area such as a Tornado moves only the units its update saw on the tick before. A unit just placed, the
    Barbarian a Barbarian Barrel releases and a Bats member still waiting to deploy are first pulled a tick or two
    later (`status.ATTRACT_VICTIM_ONSET`, new).
  - A unit that spawns others on a timer, under a slow such as an Ice Wizard's shot or an Ice Golem's death, counts
    down at the slowed rate from the tick the slow lands, a slow that lands on a release tick included, and at its own
    rate again from the tick the slow runs out (`spawner.SPAWN_SPEED_READ`, new).
  - A Hero Bowler's siege lasts one tick past its buffs: on that tick it still swings at the siege's rate, and it walks
    from the next (`combat.SIEGE_END_TICK`, new).
- 5 new settings whose defaults are unchanged: `combat.DEFLECT_RETURN_TOWER_SHARE` (default `"whole"`, also
  `"client16635_tower_quarter"`), `rider.OFFSET_FACING` (default `"tick_start"`, also `"client16635_after_attack"`),
  `spawner.ICE_RELEASE_SPAWNER` and `status.ICE_RELEASE_LOAD_TIMER` (default `"runs"`, also
  `"client16635_held_next_tick"`), and `spells.REROLL_HOLD_END` (default `"held_to_landing"`, also
  `"client16635_cast_end_wait"` and `"client16635_cast_end_clock"`).
- One new value that is not a default: `combat.SPIN_REACH_STEP` `"client16635_one_more_chase_step"`.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles.
- A battle or bank saved by 0.1.57 loads on 0.1.58, but it keeps the settings it was saved with, so it plays the four
  changes above the old way. The new settings read their old values from a save that lacks them. Save banks again on
  0.1.58 to get the new behaviour.

## 0.1.57 (2026-11-23)

- **Saved battles from earlier versions do not load.** A Goblin Drill building's card gains three fields, so the card
  data's fingerprint changes, and a battle or bank saved by 0.1.56 or earlier is refused at load as saved against other
  card data. Save again on 0.1.57.
- 10 more settings default to the current client's behaviour, each measured against its recorded battles (6 of the
  settings are new, marked new):
  - A unit frozen by a Hero Ice Wizard's cube still steers around the cube while it is held, so it walks off at the
    client's angle when the cube lets it go (`collision.HELD_UNIT_AVOIDANCE`).
  - A hero ability pressed while its hero is frozen in a Hero Ice Wizard's cube starts one tick after the cube lets go
    (`status.ICE_RELEASE_PRESS`, new).
  - A hero Barbarian Barrel's re-rolled Barbarian neither pushes nor is pushed by other units while it rides its log,
    until the tick after it lands (`collision.REROLL_RIDE_BODY`, new).
  - Units attacking a re-rolling Barbarian keep it through the log's first tick and let it go on the next
    (`spells.REROLL_HIDE_WINDOW`).
  - A Skeleton Barrel's (and an Evo Skeleton Barrel's) skeletons burst out slightly pushed off nearby units, as one of
    the skeletons would be (`spawner.CONTAINER_BURST_PUSH`).
  - A Bandit or Boss Bandit whose dash target dies stops its dash half a step sooner when the goal is less than a step
    away (`combat.DASH_TARGET_DEATH`).
  - A Hero Valkyrie whose spin chain ends takes one more step toward her last target before she stands
    (`combat.SPIN_REACH_STEP`, new).
  - A Hero Balloon's thrown Skeleton Trooper is pushed off the unit it lands on, on the tick it lands
    (`spawner.THROWN_UNIT_FIRST_UPDATE`, new).
  - A Hero Balloon throw's landing blow strikes two ticks after the trooper lands (`combat.THROW_LANDING_BLOW`, new).
  - A Goblin Drill building turns to face its targets (it never hits), and the Goblins from its death face the way it
    last faced (`spawner.FIXED_RING_FACING`, new).
- One new setting whose default is unchanged: `status.DEFLECT_TRIGGER_TICK` (default `"whole_ticks"`, also
  `"client16635_last_partial_tick"`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles.

## 0.1.56 (2026-11-23)

- 15 more settings default to the current client's behaviour, each measured against its recorded battles (13 of the
  settings are new, marked new):
  - A Mega Knight caught mid-stand by a stun, a freeze or a Hero Ice Wizard's cube keeps the time he had already stood,
    and jumps that much sooner once he can act again (`combat.DASH_STAND_STUN_HOLD`, new).
  - A Mega Knight frozen or stunned in mid-jump finishes the jump and lands his blow; the hold takes effect where he
    lands (`combat.DASH_STUN`, new).
  - A Bowler's boulder that hits on the tick it is thrown moves every unit it hits on that same tick, including units
    placed before the Bowler (`knockback.CREATION_HIT_KNOCK`).
  - That first knockback step turns the way the hit unit was already steering around others
    (`knockback.CREATION_STEP_OFFSET`, new).
  - A Hero Electro Wizard's surge sends its second bolt to the enemy it last reached, not to whichever enemy is nearest
    at that moment (`combat.SURGE_SECOND_BOLT`, new).
  - Units attacking an Evo Goblin Drill's building let go of it as it goes underground (`hide.DRILL_UNDER_HELD`, new).
  - Units that target only buildings keep attacking a building through its hide, whatever their reach
    (`hide.HELD_THROUGH_HIDE`).
  - A Tornado pulls a Hero Ice Wizard's cube along with everything else it pulls (`status.ICE_CUBE_ATTRACT`, new).
  - A unit let go by a Hero Ice Wizard's cube walks on along the route it had before it was frozen; one with no route
    stands still (`status.ICE_RELEASE_WALK`, new).
  - A Hero Valkyrie's spin can begin on, and chain to, buildings and crown towers as well as troops
    (`combat.SPIN_TARGETS`, new).
  - When a Hero Valkyrie's spin has reached every enemy in its circle, it waits and begins again on the next enemy that
    comes into the circle (`combat.SPIN_CHAIN_END`, new).
  - A Hero Valkyrie's spin strikes from where she stood at the start of the tick, its first blow a tick after the spin
    begins (`combat.SPIN_BLOWS`, new).
  - When an attacker finds several members of a Skeleton Barrel ring at nearly the same distance, it picks the one with
    the higher ring index (`targeting.CONTAINER_RING_RANK`, new).
  - Skeleton Barrel ring members that would slide out past an arena side edge stop 250 inside it
    (`spawner.CONTAINER_SLIDE_END`, new).
  - A hero Barbarian Barrel's re-roll log hits the units it lands on during its first tick
    (`spells.REROLL_LOG_FIRST_HIT`, new).
- Two new values that are not defaults: `spells.REROLL_HIDE_WINDOW` `"client16635_holders_let_go_next_tick"` and
  `status.ICE_RELEASE_WALK` `"client16635_route_kept_fliers_too"`.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles. A battle saved by 0.1.55 loads on 0.1.56: the new settings read their
  old values from a save that lacks them.

## 0.1.55 (2026-11-19)

- 12 more settings default to the current client's behaviour, each measured against its recorded battles (10 of the
  settings are new, marked new):
  - A spell landing beside the King's Tower reaches it by the tower's own square, which is wider than a princess
    tower's (`spells.CROWN_SQUARE_HALF_SIDE`, new).
  - A Phoenix egg disappears on the tick after its Phoenix hatches (`spawner.DESTROY_AT_LIMIT`, new).
  - A Phoenix reborn from its egg deploys for its own deploy time before it moves
    (`spawner.SPAWN_CHARACTER_WITH_DEPLOY`, new).
  - A Mighty Miner switching lanes goes underground on the tick he starts the switch, so a hit landing on that tick
    misses him (`hide.LANE_SWITCH_UNDER_TICK`, new).
  - A Mighty Miner keeps his target while he tunnels to the other lane and does not start an attack underground
    (`targeting.LANE_SWITCH_TARGET`, new).
  - A Hero Ice Wizard's ability looks only for enemies slowed by his own shots, not by another Hero Ice Wizard's
    (`status.ICE_FIND_OWN_MARK`, new).
  - A Hero Ice Wizard's cube fired by a kill appears one tick sooner (`spawner.ICE_KILL_CUBE_TICK`, new).
  - A Hero Ice Wizard who dies as his ability fires (on the tick it finds its target, or the next) still drops the
    cube, on the tick he dies; if he dies a few ticks later, no cube comes (`spawner.ICE_CUBE_HERO_DEATH`, new).
  - The Hero Wizard's lift starts pulling one tick sooner, two ticks after his shot hits
    (`status.SHOT_AREA_ATTRACT_ONSET`, new).
  - An Evo Goblin Drill placed on the ring just round an enemy princess tower moves along that ring each time it digs
    (`hide.DRILL_DIG_POINT`).
  - Golemites and Lava Pups pick their own target as soon as they appear, looking from where their parent died
    (`spawner.DEATH_SPAWN_BIRTH_TARGET`).
  - Golemites and Lava Pups can change target while they are still sliding out from their parent's death
    (`spawner.DEATH_SLIDE_TARGET`, new).
- New setting `placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS`: whether the Log, the Barbarian Barrel, the Royal Delivery and
  their hero forms may be placed on no-deploy cells. The default is unchanged (`"refuse"`);
  `"client16635_can_place_on_buildings"` is the current client's rule.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles. A battle saved by 0.1.54 loads on 0.1.55: the new settings read their
  old values from a save that lacks them.

## 0.1.54 (2026-11-19)

- 27 more settings default to the current client's behaviour, each measured against its recorded battles (19 of the
  settings are new, marked new):
  - A Mighty Miner switching lanes pushes the units he surfaces on with his first underground step
    (`movement.LANE_SWITCH_FIRST_STEP_CONTACT`, new).
  - A Rune Giant picks a friend walking into reach on the same tick, measured after everyone has moved
    (`enchant.PICK_REACH`).
  - Troops planning a route while a death bomb (Bomb Tower, Giant Skeleton, Balloon) is fusing walk round it
    (`pathfinding.DEATH_BOMB_OBSTACLE`).
  - A unit knocked by a Bowler boulder on the boulder's first tick moves on that tick (`knockback.CREATION_HIT_KNOCK`,
    new).
  - Lightning and the other strikes pick a troop whose edge is within their radius plus 170, on the strike tick and the
    next, and reach a building by its square footprint, strictly inside the radius (`spells.STRIKE_REACH`).
  - Units holding the Boss Bandit let her go one tick later (`status.WARP_BACK_CLOAK`).
  - The Hero Ice Wizard's ability waits for an enemy slowed by his own shots; his deploy chill no longer counts
    (`status.ICE_FIND_MARKS`, new).
  - A unit let go by a Hero Ice Wizard's cube resumes its attack one tick later (`status.ICE_RELEASE_ATTACK`, new), and
    picks its next target one tick later (`status.ICE_RELEASE_TARGET`, new).
  - A unit whose shot finishes a Hero Ice Wizard's cube pauses before its next target, as after any kill
    (`combat.CUBE_LOSS_WAIT`, new).
  - A shot in flight at a unit that goes underground (a Mighty Miner switching lanes) is lost; a splash shot still
    bursts where it was aimed (`hide.TUNNEL_SHOT`, new).
  - A troop's splash reaches a crown tower by the tower's square (`combat.TROOP_SPLASH_CROWN_REACH`, new).
  - A building can be placed in the pocket a fallen princess tower opens, as a troop can, as long as its footprint
    stays clear of the standing towers' zones (`placement.BUILDING_TERRITORY`).
  - A flier pulled to the ground by Vines collides as a ground unit while it is held (`movement.GROUNDED_FLIER_BODY`,
    new).
  - A hog from a Goblin Curse steers round its dying parent on its first step, whatever killed the parent
    (`status.BUFF_DEATH_SPAWN_FIRST_UPDATE`).
  - The Barbarian Barrel's Barbarian appears at the end of the roll and takes its first push there, over water too
    (`spells.ROLL_RELEASE_WATER_POINT`).
  - Graveyard Skeletons and Evo Skeleton Barrel Skeletons are born facing forward (`spawner.AREA_SPAWN_FACING`, new).
  - An Evo Cannon bomb lands before units attack, so a unit it kills does not get its hit off on that tick
    (`spells.BARRAGE_LANDING_PHASE`, new).
  - An Evo Skeleton Barrel destroyed before its first drop drops both of its containers
    (`spawner.EVO_BARREL_EXTRA_AT_DEATH`, new).
  - A Ram Rider's rider attacks at the Ram's pace: a slow or Rage on the Ram changes the rider's attack speed too
    (`rider.MOUNT_BUFFS_ON_CLOCK`, new).
  - The Executioner's axe flies at his attack speed: slower when he is slowed, faster under Rage
    (`combat.PINGPONG_CLOCK`, new).
  - An Evo Goblin Drill knocked past a health line by a hit goes under one tick later; its own drain still takes it
    under at once (`hide.DRILL_LINE_TEST`, new).
  - A troop stunned on the tick its target dies serves the pause after a kill; a tower or building in the same spot
    keeps its attack timing (`status.STUN_CLEARS_TARGET`).
  - The Evo Witch's skeleton waves speed up under Rage and slow under chills, freezes and stuns
    (`spawner.EVO_WITCH_WAVE_SPAWN_SPEED`, new).
  - Building-targeting troops notice a Cannon Cart's broken cannon one tick later (`transform.BECAME_BUILDING_TARGET`,
    new).
  - Units released onto the river (Furnace spirits, Battle Ram Barbarians, Goblin Curse goblins) stand on the water and
    walk off it (`spawner.RELEASE_WATER_POINT`, new).
  - The Mega Knight's pause before a jump scales with his attack speed: Rage shortens it, slows lengthen it
    (`combat.DASH_STAND_CLOCK`, new).
- New settings `hide.DRILL_DIG_POINT` and `spawner.DEATH_SPAWN_BIRTH_TARGET`: where an Evo Goblin Drill digs, and what a
  unit born from a death spawn targets first. The defaults are unchanged.
- New values that are not the default: `placement.ILLEGAL_TROOP_TAP` gains `"client16635_nearest_legal_tile"`, the
  current client's move of an illegal troop tap to the nearest legal tile (the default still refuses; between equally
  near tiles it treats the two sides differently); `combat.GUARD_KNOCKED_CHARGE` gains
  `"client16635_lands_after_ladder"`, `status.STUN_CLEARS_TARGET` gains `"client16635_kill_before_late_clear"` and
  `enchant.STUN_AT_PICK` gains `"client16635_cooldown_pauses_held_less_one"`.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles. A battle saved by 0.1.53 loads on 0.1.54: the new settings read their
  old values from a save that lacks them.

## 0.1.53 (2026-11-13)

- The Hero Electro Wizard plays on the current client's card table (`cards.CARD_TABLE = "client160635007_20261103"`).
  For 3 seconds after his button his attack runs at 360 %: a pair of bolts every half second, each at his surge
  damage, stunning 600 ms and dealing half to a crown tower. Then he attacks nothing for half a second while he walks,
  rooted only while his target stands in reach. The older card tables still refuse the form. On that table
  `unit_types()` gains `ElectroWizardHero`, so every unit type after it in the sorted list moves up one
  (`unit_types_digest` names the list). The other tables' lists are unchanged.
- `Battle.buff_kinds_json()` lists every name an entity row's `buffs` can carry under the loaded card table, sorted,
  and `buff_kinds_digest()` is a short hash of it. Some names join several of the table's buffs with `|`, where the
  table gives them identical values, so split a name on `|` for the buffs in it.
- `state_json(extra=True)` adds the columns `ENTITY_EXTRA_FIELDS` names to the end of every unit row: a spawner's clock
  and the units its wave still has to put down, the dash state and the ticks until the dash starts or the Mega
  Knight's blow lands, how its buffs change the unit's walking and attack speed in percent, and whether it is leaping
  over the river. Without `extra` the rows are exactly as before.
- A saved battle with a buff the card table does not have is refused at load. A battle saved by 0.1.52 loads on
  0.1.53.

## 0.1.52 (2026-11-11)

- 15 more settings default to the current client's behaviour, each measured against its recorded battles:
  - A troop landing from a leap over the river pushes a flying troop off its landing point on the landing tick, if the
    flier was played after it. Before, the landing troop never pushed a flier (`movement.JUMP_LANDING_CONTACT`).
  - A newly played Electro Wizard or Ice Wizard, the Tri-Wizards' among them, can't be targeted on the tick it appears.
    The setting is new (`spells.DEPLOY_AREA_CHARACTER_FIRST_FRAME`); its old value lets it be targeted on that tick.
  - A Sparky whose target dies while it charges, and that turns to a new target, starts its charge again from the full
    load time, even when the new target is already in reach. The setting is new
    (`combat.LOAD_FIRST_HIT_CORPSE_SWITCH`); its old value keeps the charge for a target in reach.
  - When the Little Prince's guard pushes a unit again, the new push replaces the one already running, even when it is
    slower. The setting is new (`combat.GUARD_PUSH_REARM`); its old value keeps the faster push.
  - A Bandit, Boss Bandit or Mega Knight standing before a dash no longer swings at a target that comes into reach; it
    dashes at it. The setting is new (`combat.DASH_STAND_ATTACK`); its old value swings.
  - The Skeleton Barrel flies at the point from which it reaches its target, not at the target's centre
    (`movement.FLY_DIRECT_PATHS`).
  - Vines and the Void reach a building by the square around its circle, not by the circle itself; crown towers are
    unchanged (`spells.SELECTOR_REACH`).
  - An Evo Skeleton Barrel on the red side drops its Skeletons at the same left-right offset as a blue one, both when
    its health falls to its drop point and when it bursts. The setting is new (`spawner.EVO_BARREL_OFFSET_FRAME`); its
    old value mirrors the offset for red.
  - A Firecracker's sparks hit a building or a crown tower by the square around its circle, as other straight shots
    already do, not by the circle itself (`combat.STRAIGHT_SHOT_BUILDING_REACH`).
  - A Bandit or Boss Bandit whose target dies mid-dash keeps dashing toward where it was headed and stops just short,
    instead of ending the dash at once and walking. The setting is new (`combat.DASH_TARGET_DEATH`); its old value ends
    the dash.
  - A Little Prince's guard knocked back just before its charge no longer charges: it slides with the knockback and
    lands when the charge would have. The setting is new (`combat.GUARD_KNOCKED_CHARGE`); its old value charges.
  - A card that puts down several troops, deployed in a column whose river end one of its own buildings covers, keeps
    its troops behind the building: the building's rows no longer count as rows they can stand on
    (`formation.GROUND_Y_CLAMP`).
  - While a Rune Giant pauses to cast his enchant in the middle of an attack, a pull (a Tornado's) does not move him; if
    he walks on during the pause, he is pulled. The setting is new (`enchant.ON_BUFF_HOLD_ATTRACT`); its old value
    always pulls him.
  - If the Hero Wizard loses his target just after his ability is pressed, he still fires the shot his ability readied
    when his cast ends, at whatever target he has by then. The setting is new (`status.LIFT_CAST_END_SHOT`); its old
    value drops the shot.
  - On red's own left lane, the red side's Three Musketeers put their two back Musketeers in each other's places,
    compared with the mirror image of a blue deploy (`formation.EXPLICIT_OFFSETS_FRAME`).
- `formation.EXPLICIT_OFFSETS_FRAME` and `spawner.EVO_BARREL_OFFSET_FRAME` treat the two sides differently, as the game
  does. A seat-symmetry check can turn each off with `calibration_overrides`:
  `{"formation.EXPLICIT_OFFSETS_FRAME": '"owner_frame_negated"'}` and
  `{"spawner.EVO_BARREL_OFFSET_FRAME": '"owner_frame"'}` (each value is JSON).
- New setting `combat.GUARD_CHARGE_ATTRACT`: whether a pull (a Tornado's, the Hero Wizard's lift) moves the Little
  Prince's guard while it charges. The default is unchanged (it is pulled).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles. The Three Musketeers' order is the exception: the older client's
  battles show the same order, so they get it too. A battle saved by 0.1.51 loads on 0.1.52: the new settings read
  their old values from a save that lacks them.

## 0.1.51 (2026-11-08)

- 1 more setting defaults to the current client's behaviour, measured against its recorded battles: a unit pulled by a
  Tornado while it touches another unit is no longer slowed to 150 a tick. The pull and the push between the two are
  averaged with no cap (`collision.ATTRACT_CONTACT_MEAN`).
- New setting `targeting.TAUNT_ENDS_WAIT`: whether a taunt that turns a unit onto a hero ends that unit's wait to
  retarget after a kill. The default is unchanged (it waits).
- The older behaviour stays available as the setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  keep the older client's values for its battles. A battle saved by 0.1.50 loads on 0.1.51.

## 0.1.50 (2026-11-07)

- 5 more settings default to the current client's behaviour, each measured against its recorded battles:
  - A stunned or frozen Electro Giant no longer reflects a hit. The setting is new (`combat.REFLECT_WHILE_HELD`); its
    old value reflects.
  - A Phoenix's egg can't be targeted until its 8th frame (`targeting.SPAWNED_UNIT_ACQUIRE_DELAY`).
  - The Hero Barbarian Barrel's re-rolled Barbarian can be hit while it slides back. It becomes untargetable from its
    log's tick and can be targeted again two ticks after it lands. The setting is new (`spells.REROLL_HIDE_WINDOW`); its
    old value hides it from the trigger.
  - When a unit's shield breaks, an Inferno Dragon or Inferno Tower attacking it restarts its attack, and its damage
    ramp starts over. The setting is new (`combat.SHIELD_BREAK_RESETS_ATTACK`); its old value keeps the attack.
  - The Fisherman drags a victim at a speed set by the victim's own speed, never slower than a Knight's: a Hog is
    dragged twice as fast as a Knight, a Giant as fast as a Knight. The setting is new (`combat.HOOK_DRAG_SPEED`); its
    old value drags every victim at one speed.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` keep the older client's values for its battles.
- A battle saved by 0.1.49 loads on 0.1.50: the new settings read their old values from a save that lacks them.

## 0.1.49 (2026-11-07)

- 2 more settings default to the current client's behaviour, each measured against its recorded battles:
  - A troop chasing a target that has left its sight keeps it only while its path to it goes backwards (round by a
    bridge, for one), whether the target is a troop or a building. Otherwise it turns to the lane's tower. A flying
    troop lets such a target go (`targeting.CHASE_HOLD_BACKWARDS`).
  - A shot launched while the Little Prince's guard is charging no longer lands on the last tick of the guard's
    immunity. A shot that was already flying at it when the charge began still does (`combat.DASH_IMMUNE_HITS`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` keep the older client's values for its battles.

## 0.1.48 (2026-11-06)

- `reset` takes two more optional arguments for copying a battle under way. Leaving them out keeps the old
  behaviour:
  - `unit_deploy_ticks` gives each `unit_spawns` entry its deploy ticks still to run, one per entry (a unit row's
    `deploy_ticks`), 0 for a deployed unit. A unit still deploying stands until its timer ends, then deploys. A
    negative count, and a count above 0 for a unit that has no deploy time, are refused.
  - `projectiles_in_flight` puts one shot of a unit or crown tower on its way:
    `(firer, team, x, y, aim_x, aim_y, target)`. `firer` and `target` point at the copy's own board: 0 and up is
    that `unit_spawns` entry, and -1, -2, -3 are crown towers 0, 1, 2 in `reset`'s `tower_hp` order. `target=None`
    is a shot whose target is gone: it flies on to its aim. The shot is the firer's own, at its level, so the firer
    must be on the board.
- New `projectile_in_flight_kind(name, form=0)` says first whether a unit's or crown tower's shot can be put in
  flight. Only `"flies"` can. The others are `"straight"` (the Hunter's shots), `"hops"` (a chain or bounce),
  `"form_shot"` (an evolution's special shot), `"warp_shot"` (a hero whose warp remakes its shots), `"kamikaze"`
  and `"no_projectile"` (a melee hit). A crown tower is `"KingTower"` or `"PrincessTower"`.
- `state_json` is unchanged, so royalegym needs no upgrade.

## 0.1.47 (2026-11-05)

- 2 more settings default to the current client's behaviour, each measured against its recorded battles:
  - The Evo Mega Knight no longer starts a jump while he is still standing after an uppercut. If a target is in
    reach when the stand ends, he jumps then (`combat.UPPERCUT_STAND_DASH`).
  - The Goblin Machine fires its rocket. It marks where the closest enemy 2.5 to 5 tiles away stands and, a second
    later, fires a rocket that damages every enemy near that spot, once every 5 seconds while targets are in reach.
    The setting is new (`combat.GOBLIN_MACHINE_ROCKET`); its old value leaves the rocket out.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles.
- New setting `targeting.CHASE_HOLD_BACKWARDS`: how long a troop keeps chasing a target that has left its sight when
  nothing else is in sight. The default is unchanged, and `client_arms("15.535.29")` lists it.

## 0.1.46 (2026-11-04)

- 4 more settings default to the current client's behaviour, each measured against its recorded battles:
  - A unit being healed (an Evo Bat after each of its hits, a Battle Healer, a unit in a Heal Spirit's area) is not
    written off as doomed until the homing shots in flight at it add up to its full hitpoints
    (`targeting.DOOMED_HEAL_BUFF`).
  - The Evo Skeleton Army's General stays inside the arena when the army is played on the back row
    (`formation.ARMY_GENERAL_CLAMP`).
  - The Little Prince's guard's charge passes over a troop leaping the river. The troop takes the hit, and the push,
    on its first tick out of the leap if the charge still reaches it (`combat.GUARD_CHARGE_LEAP`).
  - An Executioner knocked back while his axe is out keeps his attack and waits for the axe, instead of starting a
    fresh throw (`knockback.PINGPONG_WAIT_RESET`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles.
- New settings `combat.HOOK_DRAG_ROUNDING` (how the Fisherman's drag step is rounded) and
  `combat.UPPERCUT_STAND_VICTIM` (when the Evo Mega Knight may attack a unit he has just thrown). The defaults are
  unchanged, and `client_arms("15.535.29")` lists both.

## 0.1.45 (2026-11-04)

- Upgrade royalegym to 0.1.27 with this release. Its state reader carries the new columns below; an older royalegym
  refuses this engine's state rows.
- `reset` can start from a battle under way. Each new argument is optional, and leaving it out keeps a fresh battle's
  state:
  - `unit_spawns` puts down any unit by its name, a summoned one too (a Golemite, a Witch's Skeleton), at its own
    level: `(name, team, x, y, hp, level, form)`. With `form` 0 you get the unit you name, an evolved or hero one
    too (`"Musketeer_EV1"`), and a unit row's `unit_type` name works as well, so a unit row puts it back. With 1 or 2
    you get a card's evolution or hero form (`"Musketeer"`, 1). An evolved or hero unit starts as if just played (an
    Evo Musketeer has all her snipes, a hero has its charge), but its play's own effects are not cast (an Evo Cannon
    fires no barrage). `unit_spawn_kind(name, form)` says first whether a unit can be put down: a rider, a unit a
    hero's button makes, the Hero Tombstone's waiting monster and the Evo Lumberjack's ghost cannot.
    `snipe_states()` gives each Evo Musketeer's snipes left.
  - `king_wake_ms` sets each king tower's wake clock, `evo_counts` each evolved card's plays since its last evolved
    one, and `last_played` the card each side's Mirror would copy.
  - `spells_in_flight` puts a flying spell object on its way, one Arrows wave per entry. Ask
    `spell_in_flight_kind(card_id, form)` first: only `"flies"` can be put in flight.
- `state_json` gains columns, each after the existing ones: a player's `king_wake_ms`, and a spell row's `level` and
  `form` (0 the card, 1 its evolution, 2 its hero form, 3 an evolution's decoy).
- A battle saved against different card data (a release that changed the cards, or another card table) is refused
  with a message that says so.
- 7 more settings default to the current client's behaviour, each measured against its recorded battles:
  - A hero's attack keeps loading while it uses its ability (the Skeleton King, Archer Queen, Monk, Boss Bandit,
    Mighty Miner and the hero forms), unless it is stunned (`combat.PRESS_LOAD_TIMER`).
  - A unit the Evo Mega Knight throws can be targeted only by air attackers while it flies
    (`targeting.UPPERCUT_FLIGHT_TARGETABILITY`).
  - The Little Prince's guard's charge also hits enemy buildings in its path (`combat.GUARD_CHARGE_BUILDINGS`).
  - Units knocked back by the Mega Knight's jump start moving a tick earlier when they were placed after him
    (`combat.DASH_PUSHBACK`).
  - The Giant Skeleton's death bomb pushes units back (`knockback.DEATH_PUSHBACK`).
  - A unit the Fisherman drags onto the river is set down on the nearest land (`combat.HOOK_WATER_LANDING`).
  - A Bandit, Boss Bandit or Mega Knight stops pushing units the moment its dash starts (`combat.DASH_START_CONTACT`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles.

## 0.1.44 (2026-11-04)

- The Evo Giant runs on the 16.635 table (`cards.CARD_TABLE` `"client160635007_20261103"`). Below half its
  hitpoints it puts a Rage area down behind it at once and then every 1500 ms, held while it is stunned or frozen.
  Each area is wider the more hits the giant has made since (2 to 3.5 tiles). The areas rage its own side only and
  deal no damage. A Clone of it makes a plain Giant. This is read off the game's table and not yet measured. The
  Evo Mirror is still not supported. On that table `unit_types()` gains `Giant_EV1`, so every unit type after it in
  the sorted list moves up one (`unit_types_digest` names the list). The other tables' lists are unchanged.
- 10 more settings default to the current client's behaviour, each measured against its recorded battles:
  - A Poison does not touch a unit exactly on its edge (`spells.PULSE_EDGE`).
  - The Inferno Tower, Inferno Dragon and Mighty Miner wait one tick more after a guard's charge before they target
    it (`targeting.VARIABLE_DAMAGE_IMMUNE_TARGET`).
  - A dashing Bandit, Boss Bandit or Mega Knight keeps its target (`targeting.DASH_TARGET_SCAN`).
  - The Dark Witch's Bats come out at her facing's eighth of a turn (`spawner.SPAWN_POINT`).
  - The Little Prince: a charging guard is not slowed (`status.DASH_IMMUNE_BUFFS`), an area hit passes over a guard
    on its first landing ticks (`combat.GUARD_LANDING_AREA`), and his load timer runs through his cast unless he is
    stunned (`combat.PRESS_LOAD_TIMER`).
  - A unit the Evo Mega Knight throws takes one free step, then is rooted (`knockback.UPPERCUT_ROOT_WINDOW`).
  - A walker does not count a dasher's attack stand as a walk stand (`movement.DASH_STAND_HEADING`).
  - The Hero Mega Minion marks its warp target before the press (`combat.WARP_PICK`).
- Replay fixtures (`tools/make_replay_fixture.py`) carry a shielded unit's shield, and `replay_parity` scores it on
  its own, apart from hitpoints. A recording without shields gives the same fixture as before.
- `replay_parity` follows the 16.635 client's random number generator, the same as 16.402's. The fixture maker drops
  the generator's states from a 16.635 recording that read them at the old place in memory, and says so in the
  fixture's `rng_unread`. A 16.635 fixture's generator column is read only when it names the place its states were
  read at (`rng.place`), so one made by an earlier maker plays on the engine's own draws.
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles.
- Battles saved by an earlier release do not load: a saved battle is checked against the card data it ran on, and
  the Evo Giant's support changed that data on every table (`SNAPSHOT_FORMAT` is still 20).

## 0.1.43 (2026-11-03)

- A new card table: the 16.635 client's, from the game update of 2026-11-03 (content 16.635.8). Pick it with
  `calibration_overrides={"cards.CARD_TABLE": '"client160635007_20261103"'}`. The update changes no card's numbers,
  so the table carries the Season 88 values. The default table is unchanged.
  - On it the Evo Electro Giant's pulse takes the Clone spell's copies again.
  - The Evo Giant and the Evo Mirror are not supported yet: a deck may play the Giant and the Mirror, not their
    evolutions.
  - Some new details of the client are recorded in the table and not yet simulated: hero abilities and the Golden
    Knight's dash are refunded until they land, the Evo Mega Knight stands while it uppercuts, the Little Prince's
    guard charge passes over units that are immune while they dash, and the Evo Cannon's and Evo Firecracker's
    damage buffs stack once per cast. In Rust, a loaded table's `CardDb.unmodelled` lists them.
- `tools/make_replay_fixture.py --table 160635007-20261103` makes fixtures from recordings of the new client
  (16.635.8), and no 16.402 table takes such a recording.
- `Battle.unit_mana_json()` gives the elixir each unit of the table produces, carries or pays out on its death.
- 28 more settings default to the current client's behaviour, each measured against its recorded battles:
  - Dashes and charges: a timed dasher whose target dies takes its next one after the dash
    (`combat.DASH_KILL_RETARGET`); a standing dasher keeps a new target and dashes at it
    (`combat.DASH_STAND_RETARGET`); a shot already flying at a unit that starts a dash lands on the unit's last
    immune tick (`combat.DASH_IMMUNE_HITS`).
  - The Little Prince: his guard is born heading for the nearest enemy in sight (`combat.GUARD_BIRTH_GOAL`), walks its
    first landed steps without avoiding (`combat.GUARD_LANDING_AVOIDANCE`), takes no stun or freeze during its charge
    (`status.DASH_IMMUNE_BUFFS`), and is passed over then by Lightning (`spells.STRIKE_DASH_IMMUNE`) and by the
    Inferno Tower, Inferno Dragon and Mighty Miner (`targeting.VARIABLE_DAMAGE_IMMUNE_TARGET`); a knockback resets
    his ramp (`combat.RAMP_KNOCK_RESET`).
  - The Evo Mega Knight: his deploy blow counts toward his uppercut and his dash blows do not
    (`combat.UPPERCUT_COUNT`), and he stands a moment after a throw (`combat.UPPERCUT_STAND`).
  - The Hero Mega Minion: it hides from its first warp step both ways (`combat.WARP_HIDING`), walks during its warp
    (`combat.WARP_WALK_STEP`), and stays hidden one tick longer after its strike (`combat.WARP_STRIKE_REVEAL`).
  - Targeting: a troop leaping the river takes no target in the air (`targeting.LEAP_TARGET_SCAN`); a unit in a
    knockback decides its target on the ladder (`targeting.KNOCKED_TARGET_HOLD`); a building without a projectile
    keeps a target only within its range (`targeting.BUILDING_KEEP_REACH`); a stun or freeze clears its victim's
    target a tick later (`status.STUN_CLEARS_TARGET`); the Inferno and Mighty Miner rows walk into reach as the
    client does (`targeting.VARIABLE_DAMAGE_WALK_REACH`, `targeting.VARIABLE_DAMAGE_LADDER_WALK`).
  - Shots: a straight shot tests its aim point (`combat.STRAIGHT_SHOT_RANGE_END`) and hits a building by its square
    (`combat.STRAIGHT_SHOT_BUILDING_REACH`).
  - Others: a stun or freeze resets a Sparky's charge (`combat.LOAD_FIRST_HIT_HOLD`); the Rune Giant walks on during
    his launch's hold (`enchant.ON_BUFF_HOLD_WALK`); the Clone's slide crosses the river (`spells.CLONE_SLIDE_WATER`);
    a buff's death spawn takes its victim's facing and moves on its first tick (`status.BUFF_DEATH_SPAWN_FACING`,
    `status.BUFF_DEATH_SPAWN_FIRST_UPDATE`); a unit that transforms stands on its switch tick
    (`transform.SWITCH_TICK_WALK`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles. `replay_parity` plays a tick's plays in the
  client's order. Saved battles from earlier releases load unchanged (`SNAPSHOT_FORMAT` is still 20).

## 0.1.42 (2026-10-22)

- One more setting defaults to the current client's behaviour, measured against its recorded battles: a charging
  unit (the Prince, the Dark Prince) lands its charge hit only after a step at full charge, so a run-up that fills on
  the tick before its swing gives a plain hit (`charge.CHARGED_HIT_TIMING`).
- The older behaviour stays available as the setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  use it for the older client's battles. Saved battles from earlier releases load unchanged (`SNAPSHOT_FORMAT` is
  still 20).

## 0.1.41 (2026-10-21)

- Two more settings default to the current client's behaviour, each measured against its recorded battles:
  - A Royal Ghost that hides again stays hidden through the start of its next swing and is shown by the hit
    (`targeting.INVISIBILITY`).
  - A unit that takes no damage while it dashes, such as the Little Prince's guard, is not pushed then either
    (`knockback.DASH_IMMUNE_PUSH`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles. Saved battles from earlier releases load
  unchanged (`SNAPSHOT_FORMAT` is still 20).

## 0.1.40 (2026-10-20)

- A new card table: the current client's after its Season 88 mid-season balance update of 2026-10-19. Pick it with
  `calibration_overrides={"cards.CARD_TABLE": '"client160402017_20261019"'}`. It changes the Minion Giant, the Rune
  Giant (his enchant now ends 0.5 s after his death), the Cannon Cart, the Dart Goblin, the Evo Skeleton Barrel, the
  Electro Dragon, the Flying Machine, the Void, the Skeleton Barrel and the Skeletons' spawn ring. The default table
  is unchanged.
- On that table the Evo Electro Giant's pulse passes over the Clone spell's copies, as the client has done since its
  2026-10-08 content update.
- `Battle.card_table_fnv1a64()` gives the hash of the card table a Battle read, whichever table it runs.
- `tools/make_replay_fixture.py --table 160402017-20261019` makes fixtures from recordings of the new content
  (16.402.22).
- Saved battles from earlier releases load unchanged (`SNAPSHOT_FORMAT` is still 20).

## 0.1.39 (2026-10-18)

- One more setting defaults to the current client's behaviour, measured against its recorded battles: while a Little
  Prince's guard is being born, rolling spells, shots that pass through units and Lightning's picks pass over it, and
  area hits still land (`combat.GUARD_BIRTH_PASS_THROUGH`).
- The older behaviour stays available as the setting's old value, and `client_arms("15.535.29")` and `replay_parity`
  use it for the older client's battles. Saved battles from earlier releases load unchanged (`SNAPSHOT_FORMAT` is
  still 20).
- `tools/make_replay_fixture.py` refuses a recording whose content stamp the 2026-10-06 card table is not known to fit
  (16.402.19 and 16.402.21 are), since a later content update may change cards.

## 0.1.38 (2026-10-17)

- Four more settings default to the current client's behaviour, each measured against its recorded battles:
  - A ground hero whose button holds it plans a fresh route once the hold ends (`pathfinding.HELD_PRESS_ROUTE`), and
    one whose button does not hold it, a dash included, plans a fresh route on the press (`pathfinding.PRESS_ROUTE`).
  - A princess tower keeps a target past its reach only once its attack has started (`targeting.TOWER_HOLD_HIT_STARTED`).
  - A unit's buff for not attacking is on from its deploy (`status.IDLE_BUFF`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles. Saved battles from earlier releases load
  unchanged (`SNAPSHOT_FORMAT` is still 20).

## 0.1.37 (2026-10-16)

- Thirteen more settings default to the current client's behaviour, each measured against its recorded battles:
  - A dying unit's death blow hits what is in its circle when the blow lands (`combat.DEATH_BLOW_VICTIM_POINT`).
  - A Tesla that goes underground still takes hits for its hide time (`hide.HIDING_DAMAGE_WINDOW`).
  - The Evo Giant Snowball's rolling ball keeps hitting what it rolls onto (`spells.CAPTURE_ROLL_STRIKES`).
  - The Evo Mega Knight's uppercut throws toward the thrown unit's nearest standing crown tower
    (`knockback.UPPERCUT_THROW_AIM`).
  - The Evo Bats' heal after hits first pulses a full period after the hit (`status.AFTER_HITS_HEAL_PULSE`).
  - An Electro Giant's reflected stun holds a tick longer too (`status.HIT_STUN_SPAN`).
  - A unit released onto the river stands on the centre of the nearest dry half-cell
    (`spells.ROLL_RELEASE_WATER_POINT`), and a Little Prince's guard that would land in the river lands on the
    nearest land (`combat.GUARD_WATER_LANDING`).
  - The Little Prince's ramp keeps its level for the attack on the tick it resets (`combat.RAMP_LEVEL_DROP`), and a
    Fisherman's hook resets it (`combat.RAMP_HOOK_RESET`).
  - A unit standing before its dash is not pushed, and a timed dash's unit joins the contact pass the tick after it
    ends (`combat.DASH_STAND_CONTACT`, `combat.DASH_END_CONTACT`).
  - The unit a card's deploy area puts down (the Electro Wizard's, the Ice Wizard's) is not pushed on its first tick
    (`spells.DEPLOY_AREA_BIRTH_CONTACT`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles. Saved battles from earlier releases load
  unchanged (`SNAPSHOT_FORMAT` is still 20).

## 0.1.36 (2026-10-16)

- Twenty-two more settings default to the current client's behaviour, each measured against its recorded battles:
  - The Battle Healer's hits heal her friends around her (`combat.AREA_EFFECT_ON_HIT`), and the Royal Chef cooks
    pancakes that level up a friendly troop (`combat.TOWER_TROOP_COOKING`).
  - A stun from an Electro Wizard's bolt or an Electro Giant's reflect holds one tick longer (`status.HIT_STUN_SPAN`).
  - A Royal Delivery's crate lands a tick later (`spells.STRIKE_DUE`).
  - A shield takes a tick's hits one by one, and the hit that breaks it is absorbed whole (`combat.SHIELD_TICK_SUM`).
  - A tower judging whether its target is already doomed counts each shot's own damage, not its enchant bonus
    (`targeting.DOOMED_ENCHANT_BONUS`). A ranged unit whose target dies during its first attack still fires
    (`combat.LOST_TARGET_SHOT`). A snipe never picks a crown tower (`targeting.SNIPE_TOWER_FILTER`).
  - A Miner who comes up is no body to his neighbours for two ticks (`movement.SPAWN_PATHFIND_SURFACE_CONTACT`). A
    rolling Log does not hit a unit a spawner makes on that tick (`spells.LIVE_SPAWN_ROLL_BIRTH`). A pull starts a
    tick later (`status.ATTRACT_ONSET`).
  - The Little Prince's guard stays hit-immune a tick longer and keeps pushing on its landing ticks
    (`combat.GUARD_CHARGE_IMMUNITY`, `combat.GUARD_LANDING_PUSH`), and the Little Prince is not pushed while he
    attacks in his press hold (`collision.GUARD_PRESS_CONTACT`).
  - The Rune Giant is not pushed in his enchant hold (`enchant.ON_BUFF_HOLD_CONTACT`), and the Golden Knight is no
    contact body between chain hops (`movement.CHAIN_LANDED_BODY`).
  - The Evo P.E.K.K.A.'s kill heal flies to her and can heal past her maximum (`combat.EVO_KILL_HEAL`).
  - The Mother Witch's hog appears on the first dry point near where the cursed unit died
    (`status.BUFF_DEATH_SPAWN_POINT`).
  - The Evo Goblin Cage takes and holds its captive a tick or two later (`combat.CAGE_DEPLOY_TAKE`,
    `combat.CAGE_HOLD_START`), and the Evo Goblin Barrel's decoy goblins land on the real goblins' mirror points
    (`spells.EVO_BARREL_DECOY_POINTS`).
  - The Hero Tombstone's button can be pressed while its tomb fades, like the Hero Goblins' flag
    (`combat.FLAG_PRESS_WINDOW`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles. Saved battles from earlier releases load
  unchanged (`SNAPSHOT_FORMAT` is still 20).
- The card tables carry two more blocks: the area a unit puts down on each hit (`area_effect_on_hit`) and the Royal
  Chef's cooking timings (`chef_cooking`, on the Chef's king tower).

## 0.1.35 (2026-10-16)

- Eleven more settings default to the current client's behaviour, each measured against its recorded battles:
  - A unit a Witch, Tombstone or Goblin Hut makes on a Poison pulse's tick is not hit by that pulse
    (`spells.LIVE_SPAWN_AREA_BIRTH`).
  - A walker steering round a Little Prince who stands after his button press turns whatever way he faces
    (`movement.CAST_HOLD_HEADING`).
  - Lightning reaches a troop only within its radius plus the troop's own (`spells.STRIKE_REACH`). On a tie in
    hitpoints it strikes the one nearest its centre (`spells.STRIKE_TIE_BREAK`).
  - An own-side Rage reaches a rider on its mount (`rider.OWN_AREA_BUFFS_WHILE_ATTACHED`).
  - Goblinstein's tether keeps running from where its Monster died (`combat.TETHER_MONSTER_GONE`).
  - A Tornado does not pull the Little Prince while his press holds him (`status.GUARD_PRESS_ATTRACT`).
  - A ground troop laid on the river stays on the water (`formation.MEMBER_WATER_POINT`).
  - The Hero Balloon's throw can pick a building and counts the target's size (`targeting.THROW_PICK`).
  - A rolling log hits only what is under it now (`spells.ROLLING_HIT_SWEEP`), and passes over a unit mid-jump or
    mid-dash (`spells.ROLLING_SPARES_LEAPERS`).
- Each older behaviour stays available as that setting's old value, and `client_arms("15.535.29")` and
  `replay_parity` use the old values for the older client's battles. Saved battles from earlier releases load
  unchanged (`SNAPSHOT_FORMAT` is still 20).

## 0.1.34 (2026-10-13)

- One more setting defaults to the current client's behaviour, measured against its recorded battles: the Little
  Prince's guard waits one tick longer after its charge lands before it picks a target and moves
  (`combat.GUARD_FREE_TICK`). The older behaviour stays available as that setting's old value, and `replay_parity`
  uses it for the older client's battles.

## 0.1.33 (2026-10-11)

- The Hero Ice Wizard plays on the current client's card table (`calibration_overrides={"cards.CARD_TABLE":
  '"client160402017_20261006"'}`, the Ice Wizard marked as form 2 in `reset(..., forms=)`). Its button waits for the
  closest enemy its deploy chill or its shots slowed, then puts an ice cube down behind that enemy. Every enemy around
  the cube is frozen and takes a hit, and stays frozen while the cube stands: 5 seconds at most, and 2 seconds after
  nothing is left frozen. When the cube is gone they move again, slowed for 2 seconds. The timings are measured
  against 34 recorded cubes. What the button does when the hero's shot kills a unit, or the hero dies, while it waits
  is read off the game's data, not measured.
- Four more settings default to the current client's behaviour, each measured against its recorded battles. Only a
  Tesla acts on the last tick of its deploy; every other building waits for its countdown to end
  (`combat.BUILDING_DEPLOY_LAST_TICK`). A Royal Recruit or Royal Hog keeps the lane of the point it stands on
  (`targeting.SUMMON_LANE_FLIP_SCOPE`), and Royal Hogs and Royal Recruits tapped into an opened pocket stand there
  (`formation.LINE_TERRITORY`). A Poison cloud applies once more as it ends, so a unit still in it takes one more pulse
  (`spells.PULSING_AREA_LIFE`). Each older behaviour stays available as that setting's old value, and `replay_parity`
  uses the old values for the older client's battles.
- New: `royalesim.client_arms(client)`. `client_arms("15.535.29")` gives the `calibration_overrides` that run the older
  client's measured mechanics and the card tables' own values, the setup `replay_parity` uses for that client's
  battles. Any 15.535 build gets the same; `client_arms("16.402")` is `{}`.
- Each value in `calibration_overrides` is JSON text: `'"none"'` or `json.dumps("none")`, not `"none"`. The 0.1.28 and
  0.1.30 entries below now say so.

## 0.1.32 (2026-10-11)

- Two settings now default to the current client's behaviour, each measured against its recorded battles. A building
  lets go of a target that has moved out of its reach after it fires, as a crown tower does
  (`targeting.LAUNCH_BEYOND_POSITION`). The Little Prince's guard appears 2000 behind him and takes its first step on
  the tick it appears, and after its charge it finds a fresh path (`combat.GUARD_BIRTH_POINT`). Each older behaviour
  stays available as that setting's old value, and `replay_parity` uses the old values for the older client's
  battles.

## 0.1.31 (2026-10-11)

- Four settings now default to the current client's behaviour, each measured against its recorded battles. A flying
  unit that is still deploying can be pushed over the river; a ground one still stops at the bank
  (`movement.DEPLOY_WATER_EDGE`). The Little Prince is not pushed by other units while he holds his press
  (`collision.GUARD_PRESS_CONTACT`); a knockback, a hook or a pull still moves him. The Evo Electro Dragon's chain hops
  are timed as on the current client: every hop waits, the first one too (`combat.EVO_CHAIN_HOP_WAIT` and
  `combat.EVO_CHAIN_HOP_FIRST_STEP`). Each older behaviour stays available as that setting's old value, and
  `replay_parity` uses the old values for the older client's battles.
- New setting `combat.GUARD_BIRTH_POINT`: where the Little Prince's guard appears. The default is unchanged.

## 0.1.30 (2026-10-10)

- 114 more settings now default to the current client's behaviour. These are the settings where the current client
  behaves as the older client (15.535.29) does, so battles recorded on the current client replay more closely. Each
  older behaviour stays available as that setting's old value, and `replay_parity` uses the old values for the older
  client's battles.
- More settings default to the current client's behaviour, each measured against its recorded battles. The Dagger
  Duchess throws her daggers in bursts and recharges when she is not attacking (the engine now reads the card tables'
  `burst_attack`). The Golden Knight's dash chain can pick any enemy ground unit near him, buildings and towers
  included. A unit attacking a Tesla keeps it as its target while the Tesla hides. An Electro Spirit's chain goes on
  when its target dies before the hop lands. The Little Prince's guard also hits units that walk into it just after it
  lands, and his press holds him 3 ticks longer. A building can attack on the last tick of its deploy. A unit stunned
  or frozen by a hit keeps its reload timer still from one tick later. The Evo Witch's waves are made in the game's
  order, and the Evo Battle Ram's charge skips a unit that is still waiting to appear.
- Illegal taps are still refused by default: `placement.ILLEGAL_TROOP_TAP` and `spells.ILLEGAL_SPELL_TAP` ship
  `refuse`, and will keep doing so. A tap outside the legal area is usually a bug in the caller, and a refusal shows
  it. The game's clamp, which moves the tap to the edge of the legal area, is a setting you can turn on with
  `calibration_overrides`: `{"placement.ILLEGAL_TROOP_TAP": '"client15535_clamp_to_legal_edge"'}` or
  `{"spells.ILLEGAL_SPELL_TAP": '"client16402_clamp_to_legal_edge"'}` (each value is JSON).
- Six settings treat the two sides differently, as the game does. A seat-symmetry check can switch each to a symmetric
  version with `calibration_overrides`: `targeting.EQUAL_DISTANCE_TIE` to `own_frame_high_x`, `formation.LINE_FRAME`
  to `rotation`, `formation.LINE_CENTRE_SEARCH` to `ring_corner_walk`, `placement.RELOCATION_TIE_ORDER` and
  `placement.TROOP_RELOCATION_TIE_ORDER` to `placer_frame_first_found`, and `placement.ENEMY_BUILDING_TAPS` to
  `ignored`.
- The state's building footprint (the 15th element of each row) is the box a tap is checked against. A building on the
  tile grid is unchanged; a building off the grid (a hero's turret) is reported where it blocks taps.
- Tools: `tools/make_replay_fixture.py` reads more of a live capture. A unit first seen after missing frames, already
  walking, is dated so its deploy ends where it was first seen. A Goblinstein is placed from its card's own layout. An
  Evo Goblin Barrel's decoy and the Hero Goblins' flag spawns are no longer read as plays. `replay_parity` plays a
  group row given only as its centre point from its tile.

## 0.1.29 (2026-10-10)

- Six settings now default to the current client's behaviour, each measured against its recorded battles: a Rune
  Giant holds his attack for 14 ticks after each enchant; a buildings-only troop ignores a building farther across the
  board than its sight allows (`targeting.BUILDING_SCAN_X_CUT` now reads the card tables' `sight_clip_side_milli`, on
  both clients); the Little Prince's ramp holds through his own press; his guard takes no hit while it charges, and
  its push resets the pushed troop's swing; and a formation member waiting to step in takes no hit and no area. Each
  older behaviour stays available as that setting's old value, and `replay_parity` uses the old values for the older
  client's battles.
- The card tables carry the Dagger Duchess's burst attack (`burst_attack` on her unit: her charges, their recharge
  and the order of her attacks). The engine does not read it yet. The tables' hashes change with it.

## 0.1.28 (2026-10-10)

- Two new `BattleConfig` fields. `tower_troops` names each side's crown tower troop: `"DaggerDuchess"`, `"Cannoneer"`
  or `"ChefTower"`. The default, `[None, None]`, keeps the Princess. `king_level` sets each King Tower's own level; the
  default uses `tower_level`, as before. Both are read when the battle is made. The tower troops load as the last three
  card slots, so no deck, catalogue or existing index moves.
- Twenty-five settings now default to the current client's behaviour, each measured against its recorded battles.
  Among them: a dying troop's death push, the ring a death spawn is laid on, a Witch's ring point at the arena's edge,
  the Hero Mega Minion's warp and return, the Little Prince's guard, the Mighty Miner's bomb, the tower troops' damage,
  an Evo Skeletons copy (now on the tick after its hit), and a Poison's first pulse (now 25 ticks after its cast). Each
  older behaviour stays available as that setting's old value, and `replay_parity` uses the old values for the older
  client's battles. The full list is in the release notes on GitHub.
- `spells.RELEASE_GROUND_POINT` treats the two sides differently, as the game does. A seat-symmetry check can turn it off
  with `calibration_overrides={"spells.RELEASE_GROUND_POINT": '"none"'}` (the value is JSON).
- On the current client's card tables, a Skeleton King counts a soul once it lands, 1.45 s after the death, not at the
  death.
- A hero's level-up can take it past level 17 along its rarity's level ladder (the client's Hero Mini P.E.K.K.A went
  from 16 to 18 in one level-up). A card is still played at 17 at most.
- The card tables carry a new field, `sight_clip_side_milli`: how far a unit's sight is cut at its sides (the Hog
  Rider's 4000, the Giant's 2000). The engine does not read it yet. The tables' hashes change with it.
- Tools: `tools/make_replay_fixture.py` reads more of a live capture. It recovers casts the elixir check had dropped,
  Poison and Earthquake levels, a hero's or a champion's ability presses and the game mode. It also reads a Zap that
  leaves no object (from the capture's header), a Rage whose area shows after its elixir drop, a Lightning or a Royal
  Delivery from its area (dated on its cast, its level from its bolt or crate), and a spell's level from what it took
  off a crown tower. A Poison or an Earthquake first seen after missing frames is dated by its pulses, and a Hero
  Musketeer's turret is read as its card's.

## 0.1.27 (2026-10-09)

- The 2026-10-06 card table now has that update's Evo Skeletons summon ring (400, was 700). The extractor read the
  update's evolution overrides for no other row, and this is the only value that moves.
- A third card table: `cards.CARD_TABLE = "client160402017"` is the same client before its 2026-10-06 update (content
  16.402.2). It is read from a checkout (`data/derived/cards-160402017.json`); a wheel carries no copy.
- A card can be played one level past its rarity's level count: level 17, which max-level players reach in the live
  game, on the next multiplier of its level ladder (a Common's 450 %). Levels 1 to 16 are unchanged, and so are the
  card tables. A Mirror of a level-16 card now plays at 17.
- A new setting, `match.BATTLE_END`. The default, `rules`, is the game's end. `overtime_end` lets nothing end a battle
  before overtime's end, for scoring a replay past the point where the engine's battle would have ended and the
  recorded one did not.
- `replay_parity` puts each deck card at the level its plays recorded, not at the side's most common level. A
  battle whose most common level was below one card's lowest level was refused whole. It also reads the random
  generator that the current client's recorded battles carry; it used to read only the older client's.
- Tools: `tools/make_replay_fixture.py` takes `--table 160402017`, and refuses a capture whose content stamp is not
  its table's. It reads an Evo Skeletons copy as that group's spawn, not as a new play, and a Graveyard's cast off its
  skeletons. It takes a spell's level from the units it puts down where it can, and only ever a level the card can
  be played at. An opponent's troop seen only as its members' centroid is played on that point's tile centre. It
  names each side's tower troop (`tower_troops`: the Princess, the Dagger Duchess, the Cannoneer or the Royal Chef).

## 0.1.26 (2026-10-09)

- This release adds settings used to measure upcoming fixes against the game (a struck troop's last step, a Log tapped
  on the water, a doomed target and its attackers' wait, a curse's first step, a Sparky's windup after its target dies,
  a launcher and a kamikaze, a troop tapped on an enemy building, the Evo Skeleton Army's General); every one defaults
  to the engine's current behaviour.
- Tools: `tools/make_replay_fixture.py` reads an evolution's or a hero form's units as its card's (an Evo Bats deploy was
  read as an unknown object), reads the time stamp of a live capture's name, and gives a live capture no partner seat.
  A `replay_parity` report names the card table it loaded, not the checkout's `cards.json`.

## 0.1.25 (2026-10-09)

- New: `cards.CLIENT16402_VALUES` can set a unit's `HitSpeed` and `LoadTime`, as it already sets hitpoints, damage and a
  few area timings. Its `table` may name either card table, so one card's value can be moved on the current client's
  table too. Defaults are unchanged.
- Tools: `replay_parity --census` stamps the card table it loaded and, on the current client's table, writes its own
  census file. `tools/make_replay_fixture.py --table 160402017-20261006` builds fixtures against that table, its card
  ids and its census together.

## 0.1.24 (2026-10-09)

- New: the event cards load. Global Clone, Super Witch, Goblin Party Rocket, Global Lightning, Super Mini P.E.K.K.A.,
  Super Elite Archer, Super Lava Hound, Super Hog Rider and the Goblin Rocket Silo now run, as recorded in the game.
  Every card of the 15.535.29 table loads.
- Battle logic: the Evo Hunter never casts his net at a building. A Golden Knight waiting to dash goes the tick after
  his target comes in reach. A hero's turret pushes no one on the tick it is made.
- This release also adds settings used to measure upcoming fixes against the game (a Clone's hold and slide, a death
  spawn's deploy, death projectile copies, an Evo Skeleton Barrel's drop point, a chaser and a sliding target, a
  launch from beyond reach, the Evo Mega Knight's uppercut); every one defaults to the engine's current behaviour.

## 0.1.23 (2026-10-08)

- New: the current client's card table. `Battle(..., calibration_overrides={"cards.CARD_TABLE":
  json.dumps("client160402017_20261006")})` runs that Battle on the 160402017 client's table, with its 2026-10-06
  update: its own hitpoints, damage and timings, the 2026-10-06 balance changes included. `Battle.card_table()` names
  the table a Battle runs. The default is still the 15.535.29 table, and card ids are the same on both. The wheel
  carries both tables.
- On the current client's table the Evo Electro Giant runs too: every 6 seconds a ring grows out of him, and each enemy
  it reaches drops a level. This is read off the table, not measured yet.
- A few newer keys still play as on the older table, among them the Little Prince's ability and the Rune Giant's
  enchant hold. `examples/table_census` lists them.
- Battle logic: a strike due exactly at the end of an area's life now lands, as measured in the game. No area on the
  default table has one.

## 0.1.22 (2026-10-07)

- Battle logic: when the Evo Goblin Drill's building dies, its two Goblins come out to its left and right, 500 either
  side, as the plain Goblin Drill's do. They came out above and below it.
- Battle logic: the Evo Lumberjack's ghost is no longer sped up by his death Rage. Its row says it ignores Rage, and the
  engine now reads that.
- This release also adds settings used to measure upcoming fixes against the game (a sniper letting go of its target,
  a captive's route and facing, spear throwers and doomed targets, an impact area's spot, a chain's first hop, a Goblin
  Drill building going under and rising, a tomb on the path grid, a new unit's first target, a poison area's pulses, a
  ring member on water, an uppercut's flight, routes during a knockback, a chase past a kill, a caged unit's avoidance,
  an evolved copy's spot); every one defaults to the engine's current behaviour.

## 0.1.21 (2026-10-07)

- Placement, as recorded in ladder battles and measured in the game: once a lane's enemy princess tower has fallen, a
  troop (and the Log) may be placed on that lane's bridge. The other lane's bridge stays closed while its princess
  stands, and the river off the bridges stays water. `Battle.territory_model()` now returns
  `"enemy_tower_no_deploy_rects_open_bridge"`.
- RoyaleGym 0.1.19 or later is needed with this engine: older RoyaleGym versions refuse the new territory model.

## 0.1.20 (2026-10-07)

- `status_flags` bit 3 (evolved) and bit 4 (hero) now follow the unit, not the row it is on right now. A landed Evo
  Royal Hog, a lifted Hero Wizard and a Hero Bowler in its siege keep their bit, and an evolution's own summons (the
  Evo Royal Ghost's pair) now carry bit 3. A champion no longer carries bit 4, and neither does anything a hero puts
  down beside itself (a turret, a mount, a flag, a tomb's monster).
- `status_flags` gains bit 9 (512): a flier that Vines holds to the ground. `flying` keeps its meaning; a unit is in the
  air for targeting when it is flying and bit 9 is not set.
- New: `royalesim.STATUS_BITS`, the names of the status bits in bit order (name k is bit k). A bit missing from the list
  is one this engine does not report.
- Battle logic: the Evo Goblin Cage's Brawler plays with the plain Brawler's hitpoints (1121 at level 11, not 1080).
- This release also adds settings used to measure upcoming fixes against the game (a combo hit's step, a target lost
  past its reach, a net cast between shots, a pull among touching units, the Hero Tombstone's monster and its
  Skeletons, a dash's range check); every one defaults to the engine's current behaviour.

## 0.1.19 (2026-10-06)

- No change to installing or calling the engine.
- No change to battle logic. This release adds settings used to measure upcoming fixes against the game (a unit
  that loses its target while knocked back, a thrown target out of sight, units a death blow kills); every one
  defaults to the engine's current behaviour.

## 0.1.18 (2026-10-06)

- No change to installing or calling the engine.
- No change to battle logic. This release adds settings used to measure upcoming fixes against the game (a death
  bomb's body, the Little Prince's ramp, the Hero Dark Prince's mount, a death ring's direction); every one defaults
  to the engine's current behaviour.

## 0.1.17 (2026-10-06)

- Each unit in `state_json()` has a new last value, `unit_type`: what the unit is, while `card_id` stays the card that
  put it down. A Witch's Skeletons and a Tombstone's report two card ids and one `unit_type`. It is an index into
  `Battle.unit_types_json()`, a sorted list of unit names, the same for every Battle on one card table.
  `Battle.unit_types_digest()` is a short hash of that list. `ENTITY_FIELDS` names the new value.
- An ability button's `available` value now matches whether a press would be taken (apart from elixir): a Hero Mega
  Minion's button reads not ready until it has waited and has a target, and a Hero Tombstone's or Hero Goblins' button
  reads not ready once its time runs out.
- No change to battle logic. This release also adds settings used to measure upcoming fixes; every one defaults to
  the engine's current behaviour.

## 0.1.16 (2026-10-05)

- No change to installing or calling the engine.
- No change to battle logic. This release adds settings used to measure upcoming fixes against the game; every one
  defaults to the engine's current behaviour.

## 0.1.15 (2026-10-05)

- No change to installing or calling the engine.
- Battle logic, as measured in both clients: a Golemite (or any unit a death spawns) keeps the first leg of the route
  it was born with while it slides. If it slides past the next point of that route, it goes on to the point after,
  as the game does, instead of turning back for it.

## 0.1.14 (2026-10-04)

- No change to installing or calling the engine.
- Battle logic, as measured in both clients: the units a death spawns (a Golem's Golemites, for example) plan their
  route from where they appear, not from where their slide ends.

## 0.1.13 (2026-10-04)

- No change to installing or calling the engine.
- Battle logic, as measured in both clients: a unit that is already dead to the shots in flight is judged by homing
  shots only, and a ranged unit does not launch a shot at a target that has moved well beyond its reach.

## 0.1.12 (2026-10-04)

- No change to installing or calling the engine.
- Battle logic: a Hunter's pellets now reach a building's square, not only the circle inside it, and the engine
  draws its random delays (the Hunter's pellets) the way the game does, as measured in both clients.
- New per-client rules for replays of the 15.535.29 client: death bombs and paths, line formations, Evo Hunter nets,
  Evo Electro Dragon hops, the Evo Archer's far shot, Skeleton King souls, knockback ladders and recoil, heal pulses,
  Evo Skeleton Army spectrals, thrown units, kamikaze launches, held presses and the Monk's deflect.

## 0.1.11 (2026-10-04)

- The source package (sdist) now carries LICENSE, so PyPI accepts it.
- Battle logic: no change to how a battle plays by default. New per-client rules for replays of the 15.535.29 client
  (chases, target keeping, load timers, Evo Electro Dragon and Evo Hunter timings, warps, Skeleton King souls, freeze
  lengths), as measured in that client.
- A MIRRORED shuffle with per-card `levels` now keeps each card at its own level. Before, the levels stayed in the
  setup's order while the shuffle moved the cards, so a card could play at another card's level.
- `state_json()` players' `deck` and `forms` are the order the battle deals from: the setup's order, except under a
  MIRRORED shuffle, which permutes both decks the same way (each card's form and level go with it).

## 0.1.10 (2026-10-03)

- No change to installing or calling the engine. Battle logic: the Golden Knight's ability is one use per deploy, like
  every champion's except the Boss Bandit's. It used to come back 11 seconds after his dash chain, which was never
  measured; the game gives it no recharge.

## 0.1.9 (2026-10-03)

- `state_json()`: each player gains `deck`, the side's eight card ids as set up, and `forms`, parallel to it (0 the
  card itself, 1 its evolution, 2 its hero form). A battle restored with `load` reports them too.
- Battle logic: troops now see a crown tower from their full sight range (their own size was left out before), and
  units made by the Evo Goblin Drill and the Hero Goblins' flag wait before they can be targeted. Also champion
  dashes, hero buttons, Hunter pellets on buildings, kamikaze launches, line formations, troop placement ties and Evo
  Skeleton Army spectrals, as measured in the game.

## 0.1.8 (2026-10-03)

- `state_json()`: each entity row gains four values after `mount_uid` (27 in all): `charge`, the build-up a player
  watches in permille (a Prince's run-up, an Inferno's ramp; 0 when none); `dest_x` and `dest_y`, where a unit under
  ground will come up (-1 when it is not tunnelling); and `ability_ticks`, the ticks left in a hero's or champion's
  ability where that has a fixed end (0 otherwise).
- `status_flags` gains bit 5 (a Clone's copy), bit 6 (an ability winding up), bit 7 (an ability active: the Archer
  Queen's cloak, the Golden Knight's dash chain, the Monk's deflect and the rest) and bit 8 (fully charged).
- `catalogue_json()`: each card row gains a 13th value, `evo_cycle`, the plays before each evolved play of the card's
  evolution (0 for a card with none), so the opponent's evolution charge can be counted from the plays you see.
- RoyaleGym reads the new values from commit e1fca68 on. An older RoyaleGym refuses this engine, because its rows are
  longer than it knows.

## 0.1.7 (2026-10-03)

- Each side, and each card in a deck, can have its own level, as in a real match. `Battle.reset` takes
  `levels=[blue, red]`, each empty or one unified level per deck card, and `tower_levels=[blue, red]`. A play is at its
  card's level: an evolution or a hero form at its base card's, and a Mirror's copy at the Mirror's level plus one.
  Leaving both out plays both sides at the battle's single level, as before.
- `Battle.step_commands_run()` lists every delayed command that ran or was dropped during the last `step`, over all
  its ticks: `(tick, team, kind, what, reason)`, where `what` is the card id of a play or the command slot of an
  ability press. A command still waiting when a level overtime ends is now reported dropped, with reason `GAME_OVER`.

## 0.1.6 (2026-10-03)

- No change to installing or calling the engine. Battle logic: crown-tower target ties, jump landings, Evo Musketeer
  snipes, a hooked unit's release, chase limits, death bombs and headings while casting, as measured in the game.

## 0.1.5 (2026-10-03)

- `state_json()`: an entity's `card_id` is now the card whose play put the unit on the board, all the way down its
  chain. A Tombstone's Skeletons report the Tombstone, a Barbarian Hut's Barbarians the hut, the Goblin Drill's
  Goblins the Drill, and the Tri-Wizards' Electro and Ice Wizards the Tri-Wizards. Before, a unit several cards can
  make reported the first such card in the catalogue (every Skeleton reported the Witch). A projectile's
  `firer_card_id` is unchanged: the unit that fired it.
- Battle logic: knockback and death pushback, units that strike and move in the same tick, kamikaze contact, cage
  shots, barrages, dash and chain-hop timing, ghost pairs, hidden buildings, equal-distance targets and pulls at the
  water's edge, as measured in the game.

## 0.1.4 (2026-10-02)

- A level overtime now ends as in the game. From tick 6067 every crown tower loses the same hit points each tick, and
  the first tower to fall decides the match (1-0, or 2-1 from 1-1). If both sides' weakest towers are exactly level,
  the match is a draw at tick 6147. At the end of a level overtime no more cards can be played, and every troop, building
  and spell leaves the board, so only the towers and the drain remain.
- `state_json()`: each spell row gains a 12th value, `ticks_flown`, the ticks a flying spell has moved.
- `catalogue_json()`: each card row gains a 12th value, `champion`, true for a champion card.
- Wheels are tested on CPython 3.10, 3.11, 3.12, 3.13 and 3.14.
- Battle logic: illegal troop taps, Furnace spirits, first hits, random delays, death rings and chases after a kill,
  as measured in the game.

## 0.1.3 (2026-10-02)

- A played card's slot can now stay empty for a moment, as in the game. Each player has one refill timer: a new card
  enters the hand once every 1 second (0.5 s in double elixir, 0.35 s in triple). Play two cards quickly and the
  second slot is empty until the timer lets the next card in. An empty slot reads `-1` in `state_json()`'s `"hand"`,
  and playing it is refused with `EMPTY_SLOT`.
- Battle logic changes: shots, Skeleton King copies, placement ties, targets of knocked-back and slapped units, death
  spawns, containers and building scans, as measured in the game.

## 0.1.2 (2026-10-02)

- No change to installing or calling the engine. Battle logic changes only: the Skeleton King's copies are placed,
  and take their first step, as in the game.

## 0.1.1 (2026-10-02)

- No change to installing or calling the engine. Battle logic changes only: a unit keeps chasing a target just past
  its sight range, and the Skeleton Barrel flies straight at its target, as in the game.

## 0.1.0 (2026-10-01)

- Prebuilt wheels for Windows, Linux and macOS. One wheel per platform runs on CPython 3.10 and later. You no longer
  need Rust to install the engine.
- The engine carries its card table inside the wheel. An installed engine no longer reads files from the machine it
  was built on.
- New: `royalesim.data_dir()`, the folder holding the engine's data files.
- New: `royalesim.card_table_source()`, which card table a battle loads.
- `state_json()`: each row of a player's `"evo"` list gains a fourth value, the plays the evolution needs. Plays
  divided by it is the progress to the next evolved play. Readers of the first three values are unaffected.
- `royalesim` is now a package. The compiled module is still `royalesim.royalesim`, and everything in it is
  available as `royalesim.<name>`, as before.
