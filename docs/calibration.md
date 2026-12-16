# The calibration ledger

`data/calibration.json` holds every physics constant the engine runs on, and each one carries how
well it is known. Read this page before you rely on one of those constants or change one. It tells
you what an entry means, how far to trust it, and which keys are still open. Nothing in the Rust
core or in the Python layer may hardcode a number that appears in this file.

## Why it exists

This project's predecessor spent weeks trying to make pathfinding match the real game. The cause
was not difficulty. Plausible numbers and measured numbers were stored the same way, so a wrong
guess was indistinguishable from a fact. Later tuning then absorbed the error instead of revealing
it. A constant fitted to the one case anybody checked makes a wrong **law** read as right, on
every board at once.

The ledger's job is to keep those two kinds of number apart, permanently and visibly.

## What an entry looks like

```jsonc
"PATH_SEARCH": {
  "value": "client16402",
  "status": "measured",
  "confidence": "HIGH",
  "candidates": ["client16402", "trace_fitted_astar"],
  "provenance": "...the client version, the captures, and what was compared...",
  "promotion_rules": "...the observation that would settle or overturn it...",
  "engine_contract": "...which code reads it, and what it changes..."
}
```

| Field | Meaning |
|---|---|
| `value` | what the engine runs on. Compiled into the crate; changing it needs a rebuild |
| `status` | how the value is known, from the vocabulary below |
| `confidence` | HIGH / MEDIUM / LOW, and which *part* of a key is which when a source settles only part of it |
| `candidates` | the other values the engine implements. `state.rs::pick` refuses a candidate string with no implementation, so a candidate is always runnable |
| `provenance` | the evidence: the client version, the trace or capture, the counts |
| `promotion_rules` | the observation that would raise the status, written before it is made |
| `engine_contract` | which code reads the key and what changes when it changes |
| `refuted_for` | the part of the space this entry's own shipped `value` is known to be wrong for, or `*` for all of it. It sits beside the `confidence` that says so |
| `supersedes_globals` | present when a measured value departs from a shipped table ON PURPOSE: the key, the value that table holds, and why. `tools/extract_globals.py` reports a declared divergence and fails an undeclared one, so the two can differ without breaking the build and cannot differ silently |

### Status vocabulary, in increasing order of trust

| Status | Meaning |
|---|---|
| `guess` | nobody has evidence; a placeholder so the engine runs |
| `disputed_existence` | the key names something no shipped data or recording shows exists; ranked with `guess`, because nobody has evidence either way |
| `hypothesis` | an argument from the shape of the data, not an observation |
| `community` | multiple independent third parties agree, with no primary source |
| `third_party_measured` | one outside measurement, its source, method and sample named, not reproduced by this project's instruments; ranked with `community` |
| `datamined` | taken from shipped game data. State the file and the vintage |
| `measured` | observed in the real client by this project's own instruments |
| `owner_ruling` | a maintainer's direct observation of the live client, quoted verbatim and dated |

`third_party_measured` ranks **with** `community`, and unlike `measured` it is never overwrite-protected: this project's own measurement replaces it without `--supersede`. It was added on 2026-09-24, when two outside readings were found filed as `measured`, a status that would have resisted the very correction that should replace them.

`owner_ruling` ranks **with** `measured`, not below it: a direct observation of the live client is
a primary source, and the live client is the target. A ruling may settle only part of a key, the
sign of a push but not its vector, say. In that case `confidence` names which half is which and
a `promotion_rule` stays open for the rest. No entry holds this status today. The only one did:
`knockback.DIRECTION_ROLLING`, a ruling on the sign of the Log's push. A measurement overturned
it on 2026-09-25, and the ruling is kept in that entry's `supersedes`.

## How far to trust the provenance

The status vocabulary is one claim and the provenance prose is another, and they are not
equally well checked.

A re-read on 2026-09-22 went through 24 entries against the corpus, of the 148 the ledger held
that day. The ledger has grown since. Counted against it today, the re-read
went through 24 of the 784 entries. It moved no status and no value. What it turned up was in
the evidence the statuses rest on: 42 places where a cited number, recording name or piece of
arithmetic does not hold. Take that as a reason to re-derive, not as 42 established defects.
Only a handful of the 42 have since been recomputed by hand, and one of those did not survive
the recomputation. The supported claim is that the set needs re-reading.

`formation.GROUND_Y_CLAMP` is the worked example. Its status of `measured` was defensible and
four of its statements were wrong, including a capture whose real numbers are 31053/31057
where the entry said 31000. It has been rewritten. What is true of that key now: the clamp is
pinned by 34 members over 17 clean groups, the two seats' back-edge bounds are a full row apart
rather than half a row, side 1's river bound is one native unit looser than the rotation rather
than tighter, and side 0's range is pinned by nothing at all, which the entry now says.

760 entries have not been re-read. So, concretely (every count on this page comes from
`python tools/ledger_census.py`, and `tests/test_ledger_census.py` fails when the page and the
ledger disagree, because these figures went stale twice in one afternoon before that gate existed):

- **The status on a key is worth trusting.** No status moved in the re-read.
- **The shape of an entry is worth trusting where a judgement was made, but it is not
  universal, so check rather than assume.** All 784 carry a status. That 784 counts TOP-LEVEL
  entries; one further entry, `pathfinding.PATHFINDING_COSTS.application`, is nested inside
  another and carries its own `measured` status, so counting every status in the file gives 785
  and 659 measured. The tools agree on 784 by convention, and the convention undercounts by one. 725 name the rivals the
  value was chosen against and 531 state what would move it, and 510 do both. The gap is mostly
  the 30 `datamined` keys, where the number was read out of a shipped table and no choice was
  made, so a candidate list would be a category error; those carry a vintage and an engine
  contract instead, which is the right shape for them. But the gap is not only those. 26 of
  the 658 `measured` entries name no rival at all, and 13 of those state no promotion criterion
  either. This file's rule is that evidence is discrimination and never origin. A measured key
  with no candidate list has therefore recorded nothing that it was discriminated against. Some
  are harmless (`time.TICK_MS` has no plausible rival). `pathfinding.PATH_GOAL_RULE` and
  `movement.CONTACT_DOMAIN` are exactly the kind of rule that should say what it beat. They
  are on the re-read list.
- **Any specific number inside a provenance string is worth re-deriving before you build on
  it, and that includes a rival's score and a promotion criterion.** Those are not safer than
  the rest. Of the 24 entries re-read, 10 findings land on a candidate list and 7 on a
  promotion rule. `GROUND_Y_CLAMP`'s fourth error was in its `promotion_rules`, which called
  side 1's river bound undiscriminated while a clean group stood two Goblins exactly on it.
  `targeting.ATTACK_RANGE_RULE` states a losing candidate's sum as 8500, which is Range plus
  the tower's own radius, the very term that arm drops; the real sum is 8100, so the
  observation still discriminates, but eight ticks later than the entry implies.

The ledger is checked against its own corpus, and that check is not finished.

## Changing a value

Change a value only with new evidence, and write the evidence into the entry: what was measured,
on which client version, and in which trace or capture.

`oracle/calibrate.py` enforces the ordering. A value at `measured` or `owner_ruling` cannot be
overwritten with a different value without `--supersede`, so a later result that disagrees with an
earlier measurement is refused rather than applied quietly. Superseded readings stay in the
entry's history instead of being deleted. An argument that loses to a measurement belongs beside
what overturned it.

After changing any `value`, rebuild: `..\.venv\Scripts\maturin develop --release`. Prose-only
edits need no rebuild (see `contributing.md`).

## Ground truth, and which source wins

Three bodies of evidence sit behind the `measured` entries:

| Source | Client | Where |
|---|---|---|
| Offline traces | 15.535.29 | `data/oracle-native/` (gitignored, large) |
| Live captures | 16.402, 16.635 | recorded from the real game by the client instrument; each entry names the capture it rests on, and the recordings are not distributed |
| Shipped game data | 2016-2018 vendored, 2023 cross-reference | `data/raw/` |

Where the clients disagree, **the newest live client wins** (16.635 today) and the entry says so: the
target is the live game, not a frozen build. Since RoyaleSim 0.1.62 the ledger keeps the newest client's arms
only: an arm read on an older client alone, which the newest client's battles beat, is removed, and a
calibration or a save that names it is refused by name (`docs/api.md`). Shipped data from 2016-2018 is evidence, not spec. Ground
movement was rewritten on 2025-03-31, so anything pre-2025 about movement is archaeology until
somebody re-measures it.

A client newer than the one the ledger ships runs under its client arms (`royalesim.client_arms`,
`crates/royalesim/src/client_arms.rs`): its card table, and the arm of each key that was measured on its own
battles. Both 17.456 setups (`"17.456"` and `"17.456-20261207"`) run `combat.LOST_TARGET_SHOT =
client172612006_kept_point` and `combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested`
since RoyaleSim 0.1.69. The pair was scored together on six recorded 17.456 battles: unit-ticks
within 250 native units of the recording went from 0.9523 to 0.9541 and hit points exact from 0.9690
to 0.9721, with the first divergence later in two battles and earlier in none. Since RoyaleSim 0.1.71
they also run seven more arms measured on that client (`client_arms.rs` `CLIENT_17456_MEASURED`):
`spells.BARRAGE_LANDING_PHASE`, `spawner.SCHEDULED_UNIT_FIRST_UPDATE`, `combat.RETARGET_WAIT_WHILE_HELD`,
`actions.SUB_TICK_DELAY_ROUNDING`, `status.LEVEL_SET_HEAL_ORDER`, `targeting.PROJECTILE_HOLD_SCOPE` and
`spawner.SPAWNED_FIRST_STEP`, each at its `client172612006_*` candidate. With all nine on, the six
battles read 0.9709 within 250 and 0.9821 hit points exact, the first divergence later in three and
earlier in none; on 42 recorded 17.456 battles the last four of them took the pool from 0.9159 / 0.9552
(the first five arms) to 0.9363 / 0.9665, no first divergence earlier. The four that read the table
act only on the two 17.456 tables (`CardTable::is_client_17456`). Since RoyaleSim 0.1.72 both setups also run the
arms of the champions and heroes recorded on that client (`client_arms.rs` `CLIENT_17456_HEROES`): the Barbarian
King's pull (`status.ARC_PULL_CLOCK`, `status.ARC_PULL_LANDING`, `collision.ARC_PULL_CONTACT`), the casts that keep
their target (`targeting.KEEP_TARGET_CAST_SEARCH`), the Evo Archer Queen's Rangers
(`formation.EXPLICIT_OFFSETS_FRAME`, `status.SQUAD_MEMBER_CAST`), the Hero Ice Golem's slow
(`spells.ATTACHED_AREA_TIMING`), the Hero Bowler's siege (`combat.SIEGE_ENTRY_PICK`), the Hero Mini P.E.K.K.A.'s
level set (`status.LEVEL_SET_PHASE`), the Hero Berserker's rage (`status.DAMAGE_MULTIPLIER_LAST_TICK`), the Hero
Electro Wizard's surge (`combat.SURGE_END_WITHOUT_RECOVERY`) and the Hero Mega Minion's warp (`combat.WARP_WALK_STEP`,
`combat.WARP_RETURN_FREE`, `combat.WARP_RETURN_START`); the ledger ships each key's older value. Every one of the first nine keys but
`combat.STRAIGHT_SHOT_RANGE_END` (see below) still ships the 16.635 client's older value, so those eight
move no 16.635 battle, and each entry's `meaning` records the 17.456 arm. A key that acts only on the 17.456.261210 content ships its 17.456 reading instead, and
the client arms leave it out: since RoyaleSim 0.1.71 `spells.BARRAGE_DROP_LAG` ships `one_update`, so
an Evo Cannon bomb that drops its shot through a flight area lands one tick later than under `none`
(shipped through 0.1.70), 45, 41 and 43 ticks after the cannon's first frame. In recorded
17.456.261210 battles the 38 Evo Cannons whose bombs struck a unit all struck one tick after
`none`'s tick, and a scripted barrage's fast and JULIO bombs struck on the cannon's first frame + 41
and + 43. Only that content has such a bomb, so the older tables play alike under either arm.

Since RoyaleSim 0.1.72 the ledger ships two more arms measured on the 16.635 client's battles:
`combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested` (a Firecracker's spark tests the step
that reaches its aim point, the arm both 17.456 setups already ran) and
`placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS = client16635_can_place_on_buildings` (the Log, the Barbarian
Barrel and the Royal Delivery may be played on their own side's `NO_DEPLOY` cells). They were scored
together on RoyaleSim 0.1.69 against the pair shipped before. On 2,840 recorded 16.635 battles replayed
from their decks and plays, the winner agreed with the recorded result in 0.6958 of them (0.6827 before)
and the crowns exactly in 0.6338 (0.6141), and the mean crown-tower hit point error went from 0.3889 to
0.3651; on 58 battles scored tick by tick the unit-ticks within 250 went from 0.5988 to 0.6012. Both act
on the tables of client 16.635 and newer (`CardTable::follows_client_16635`). The 15.535.29 and 16.402
tables play either arm as the older one, so their battles do not move. The same release ships
`spells.CATCH_GROUND_ONSET = client16635_after_transition` behind the same gate: ground bodies meet a flier the
Vines caught three ticks after the catch, not one, as both recorded 16.635 battles with one show.

`tools/oracle_diff.py` diffs the engine against a trace tick by tick;
`crates/royalesim/tests/oracle2026.rs` gates the recorded first paths.

## Open keys and what would settle them

Everything below is at `guess`, `hypothesis`, `community` or `datamined`-but-unverified. The
engine runs on a placeholder for these, so the behaviour it produces is not evidence about the
real game. Each row names what a recording would have to show. The ledger is the authority; this
table is a reading guide over it, and a key's own `status` and `promotion_rules` win where the two
disagree. Of the 784 top-level keys with a status, 658 are `measured`; one more entry, nested inside another, is measured too (785 in all).

| Key | Value today | Status | Settled by |
|---|---|---|---|
| `collision.PUSH_MODEL` | `mass_weighted` | guess, LOW | a mass-ladder recording: units of known Mass pushing each other |
| `collision.BUILDING_FOOTPRINT_MODEL` | `collision_radius_circle` | guess, LOW | a walk past a building; note that circle and 2x2 box differ by 0.044 tile at best, so only 3x3-vs-not is separable |
| `collision.SEPARATION_ITERATIONS` | 1 | guess, LOW | a crowd recording with per-tick positions |
| `pathfinding.TIE_BREAK` | `ortho_first_placeholder` | guess, LOW | read only by the trace-fitted arm (`path2026.rs`); the selected arm reproduces the published node lists outright, so the key no longer gates it |
| `combat.DAMAGE_ARITHMETIC` | `integer` | guess, LOW | hit counts to kill a tower at known levels |
| `targeting.LOGIC_RANGE_EXTENSION_TO_KEEP_TARGET` | 25 | datamined, LOW | vendor the modern data, or measure a target held past its range |
| `targeting.LOGIC_XPOS_BASED_TOWER_TARGETING` | true | datamined, LOW | a centre-column deploy: which tower it walks at |
| `match.LOGIC_BATTLE_START_COOLDOWN_MS` | 4500 | datamined, LOW | any recording of a match start |
| `arena.ARENA_SOURCE_VINTAGE` | ~2018 tilemap | datamined, MEDIUM | a calibrated screenshot of a live arena; bridge width varied by arena even in 2018 |
| `knockback` (5 of 13 keys) | the measured ladder, with its duration, water, stacking, zero-vector and deploying-unit edges unfixed | guess / hypothesis, LOW-MEDIUM | each key's `promotion_rules` names the capture it needs. `DISPLACEMENT_LAW`, `ATTACK_RESET`, `PUSH_LOAD_TIMER`, `DIRECTION_ROLLING`, `ROLLING_CONTACT_RADIUS`, `ATTACK_PUSHBACK` and `DEATH_PUSHBACK` are measured |
| `spells.*` (8 of 47 keys) | `AOE_HIT_TEST` and `SPAWNING_SPELL_WATER_RULE` are in `spell-spec.md`; the other six are not, so read their ledger entries | guess / hypothesis / community | each key's own `promotion_rules` in the ledger names its deciding observation |
| `status.*` (13 of 26 keys: stun and buff timing) | see `spell-spec.md` | community / hypothesis / guess | likewise |
| `economy` (2 of 8 keys) | the elixir a death pays the opponent, the starting-hand rule | guess / community, LOW-MEDIUM | each key's `promotion_rules` names the 15.535.29 scenario it needs. `MANA_ON_DEATH_FOR_OPPONENT_UNIT` rests on the tables' pattern. The other six are measured: the Elixir Collector's payout at the cap, its overflow, its step in double elixir, its stun, the elixir its death pays its owner, and the Rage that speeds its timer (`PRODUCTION_SPAWN_SPEED`, one 15.535.29 run; which of the three speed columns drives it is open) |
| `spawner.INTERVAL_START_ORIGIN` | `placement_counter_first_frame_counts` | hypothesis, MEDIUM | an interval spawner whose DeployTime is not StartCounterAt - 950: the tick of its first unit |
| `rng.GENERATOR` | `pcg32` | guess, LOW | not settleable, and not a goal. See `architecture.md`, Determinism |
| `enchant` (5 of 17 keys) | the Rune Giant's places, cooldown origin, stun at the pick, crown-tower bonus and arrival reach | hypothesis / guess, LOW-MEDIUM | each key's `promotion_rules` names the run it needs; the other 12 are measured on client 15.535.29 |
| `transform.HEALTH_TRIGGER_COMPARE` | `at_or_below` | guess, LOW | a hit that brings a Goblin Demolisher to exactly 650 of its 1300 hp |
| `parry.SAME_TICK_PICK` | `first_created_attacker` | guess, LOW | two melee hits landing on one tick on a ready Ronin (a swarm's first contact) |
| `parry.READY_AT` | `spawn` | guess, LOW | a melee hit on a Ronin within its first 20 ticks, while it deploys |
| Three of the Barbarian King's keys (client 17.456): `targeting.ARC_PULL_FLIGHT_TARGETABILITY`, `actions.RAGE_QUEST_COUNT`, and from the 17.456.261210 content `status.NO_ATTACK_BUFF` | the readings the 17.456 rows and the measured champions argue for; each is one arm, its rivals listed (his pull's other keys are measured on that client). `NO_ATTACK_BUFF` is `client17456_swing_cleared_load_runs`: the special stun his pull gives Sparky and the Evo Inferno Dragon (no HitSpeedMultiplier, NO_ATTACK among its tags) is no stun, so they keep their load and their count, and their swing is dropped each tick while it lasts, their target kept and their load timer running, as a reference engine reads the tag | hypothesis, LOW | a 17.456 capture of a rage quest, of a carried unit held by a ground-only attacker other than the King, and of a pull taking a Sparky or an Evo Inferno Dragon; each key's `promotion_rules` names the frame |
| `match.EVO_CHAMPION_SLOT` (the 17.456 client's Season 90 table alone; the Evo Archer Queen's other keys are measured) | `one_more_special`: beside an evolved champion one more evolution, hero or champion | hypothesis, LOW | the client's deck builder; the key's `promotion_rules` names it |
| `spawner.ICE_CUBE_TWO_CLOCKS` (the 17.456.261210 content on) | `client17456_kill_from_creation_drain_from_deploy_end`: the Hero Ice Wizard's cube is killed 4500 ms after its creation (its interval's ActionKill) and drains its 32 hitpoints over its row's 3450 ms LifeTime from the end of its deploy; both take it 90 ticks after its creation on the engine's clock, and its freeze leaves no slow. Its rival `one_clock_row_lifetime` (the kill on the LifeTime too) is listed | hypothesis, LOW | a 17.456.261210 capture of a cube left alone: its hitpoints on each tick and the tick it is gone, and its victims' first steps |
| `combat.NET_GROUND_ONSET` | `client16635_after_transition`: an Evo Hunter's net makes the flier it lands on a ground unit only once its ActionAirToGround has run its TransitionDuration (200 ms on the 16.635 and 17.456 tables, read off its row) and turned to its hold, so ground bodies meet it from the landing + 6 and targeting takes it from the landing + 7, as the reference engine runs the row. The client's recorded Vines catches of a flier (the same action at 50 ms, 2 of 2) bear that run's timing out. Its rival `landing_tick` (0.1.69 to 0.1.71) is listed | hypothesis, MEDIUM | a recorded battle with a netted flier that lives seven ticks past the landing: the first tick a ground body pushes it and the first a ground-only attacker takes it |
| `spells.AIR_TO_GROUND_WINDOW`, the net's part | `total_less_transition_plus_run`: a Vines catch or an Evo Hunter's net holds its flier to the ground for its action's TotalDuration less one TransitionDuration, plus three ticks. For the Vines that is the measured 42 ticks, let go on the 43rd (client 15.535.29, 2 runs); for the net it is 59, let go on the 60th, as the reference engine runs the row, and no recording shows it. Its rival `total_plus_both_transitions` (to 0.1.71) gives the Vines the same 42 and the net 68; `total_duration` is refuted on the Vines | measured for the Vines (LOW), not for the net (MEDIUM) | a recorded battle with a netted flier that lives 60 ticks past the landing: the tick a ground-only attacker lets it go |
| `charge.RAM_FOLLOW_UP_MOMENT` (the 17.456.261210 content on) | `client17456_first_landed_hit`: the Evo Battle Ram's first landed hit, charged or not, moves it to its second attack entry once that hit is dealt, and nothing moves it back, so its first charged hit deals its DamageSpecial (224, 573 at level 11) and every charged hit after its first hit the entry's DamageSpecialOverride (112, 286 at level 11), as its rows read. Its rival `first_swing_start` (the entry moved as the first swing starts, so even the first charged hit deals 112) is listed | hypothesis, LOW | a 17.456.261210 capture of an Evo Battle Ram bumping a crown tower twice or more: the tower's hitpoints on each bump |

The keys that carry the measured 2026 movement and pathfinding model are at `measured`, most of
them at HIGH; each entry's `confidence` names the ones that are not. They are `time.TICK_MS`,
`time.SPEED_TO_SUBTILES_PER_TICK`, `time.PROJECTILE_SPEED_TO_SUBTILES_PER_TICK`,
`pathfinding.PATH_SEARCH`, `collision.CONTACT_LAW`, the `movement.*` section except
`BUFF_SPEED_COMPOSITION`, `SPAWN_PATHFIND_STATES`, `SPAWN_PATHFIND_START` and `JUMP_LANDING_CONTACT` (hypotheses), and the cost, goal and replan
keys. Their evidence is in `pathfinding.md` and `movement-measurements.md`.

These keys were measured later, on the 16.402 corpus or client 15.535.29, and are `measured` too:

| Key | What it settles |
|---|---|
| `match.TICK_ORDER` | attack updates before move updates, the move pass in creation order |
| `match.KING_ACTIVATE_TIME_MS` | the king's activation delay, 3550 ms |
| `combat.CROWN_TOWER_DAMAGE_ROUNDING` | how a crown tower's reduced share of a spell's damage rounds (`ceil_kept_share`) |
| `movement.JUMP_WATER_HOP` | a `JumpEnabled` troop's river hop |
| `movement.DYING_UNIT_VISIBILITY` | whether a dying neighbour is still an obstacle this tick |
| `combat.STAT_BASE_LEVEL`, `combat.TOWER_HITPOINT_LADDER` | level scaling and the crown-tower ladder |
| `combat.ATTACK_CYCLE`, `combat.PROJECTILE_LAUNCH`, `combat.KAMIKAZE_DEATH` | the attack cycle, the launch point, the kamikaze death |
| `lifetime.HP_DECAY` | a building's hit-point drain over its lifetime |
| `formation.LAYOUT`, `DEPLOY_STAGGER`, `GROUND_Y_CLAMP` | where a card's summons stand, and when each appears |
| `spawner` (34 of 41 keys) | emission timing, the first wave, the start-time origin, the two deploy-time defaults, the death-spawn layout, an emission's water turn, and more. The Goblin Hut's wake reach, wake targets and spawn speed (`LIFE_STATE_WAKE_REACH`, `LIFE_STATE_WAKE_TARGETS`, `ACTION_SPAWNER_SPAWN_SPEED`) were measured on client 15.535.29 only |
| `knockback.DISPLACEMENT_LAW`, `ATTACK_RESET` | the push ladder and what a landed push does to the attack |
| `charge.CHARGE_RANGE_UNIT`, `CHARGED_HIT_TIMING` | the run-up's unit and when the charged hit lands |

The `hide.*` section is mostly community (5 of its 7 keys). Half of the `status.*` section is
community, hypothesis and guess (13 of its 26 keys). `hide.RISE_LAW`,
`hide.TARGETABLE_WHILE_RISING`, `status.ATTRACT_LAW`, `status.ATTRACT_WHILE_HELD`,
`status.FULL_STOP_BUFF_IS_STUN`, `status.BUFF_PULSE_AMOUNT`, `status.AREA_BUFF_SOURCE_BINDING`,
`status.APPLY_BUFF_BEFORE_DAMAGE`, `status.BUFF_DEATH_SPAWN_DEPLOY_TIME`,
`status.CROWN_TOWER_DAMAGE_PER_HIT_SCALING`, `status.DAMAGE_REDUCTION`, `status.IDLE_BUFF`,
`status.STUN_CLEARS_TARGET`, `status.RESUME_RETARGET_WINDUP` and `status.WAITED_PRESS_CAST` are measured.
`status.DAMAGE_REDUCTION` is measured at reductions of 100 and 65 on client 15.535.29 and at 15 and 60
on 16.402.
Each open key carries the observation that would settle it.
