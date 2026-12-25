# The engine's Python API

Most people never call RoyaleSim directly. RoyaleGym wraps it as an environment, and that is the place to start.
This page is for people who want the engine itself.

## Install

```bash
pip install royalesim
```

Use Python 3.12. The wheels need no Rust, and there are wheels for Windows, Linux and macOS. Each release's wheels
are also on the project's GitHub Releases page.

## A battle in a few lines

```python
import json
import royalesim

b = royalesim.Battle(card_names=None, slot_of_k=[[0, 1, 2], [0, 1, 2]])
ids = {row[0]: i for i, row in enumerate(json.loads(b.catalogue_json()))}   # card name -> id
deck = ["Knight", "Archer", "Goblins", "Giant", "Musketeer", "Fireball", "Arrows", "Skeletons"]
b.reset(seed=0, decks=[[ids[n] for n in deck], [ids[n] for n in deck]], shuffle=1,
        start_tick=0, elixir_milli=[5000, 5000], tower_hp=None, spawns=[])
SUB = royalesim.SUBTILE_PER_MILLITILE
b.step([], 100)                                        # nobody can play in the opening seconds
r = b.step([(0, 0, 9000 * SUB, 10000 * SUB)], 20)     # blue plays hand slot 0, then 20 ticks pass
state = json.loads(b.state_json())
print(state["tick"], royalesim.DEPLOY_REASONS[r[0][1]])
```

```text
120 OK
```

Look card ids up by name, as above. An id is a card's position in the catalogue, and positions move when cards are
added.

## The pieces

**Time.** One tick is 50 ms, so 20 ticks make a second. `step(commands, ticks)` applies the commands, then runs that
many ticks. It stops early when the battle ends.

**Positions.** Integers in sub-tiles. A tile is 1000 milli-tiles, and a milli-tile is `SUBTILE_PER_MILLITILE`
sub-tiles. The arena is 18 tiles wide and 32 tiles long. Blue (team 0) plays from the bottom.

**Cards.** `card_names=None` loads the default catalogue. Pass a list of names to choose your own. A card's id is its
position in that list. `catalogue_json()` lists each card with its cost, kind and deploy rule.

**Levels.** Both sides play at one card level and one tower level unless you say otherwise. To give each side its
own, pass `levels=[blue, red]` to `reset`, each a list with one level per deck card (or empty), and
`tower_levels=[blue, red]`. The keyword-only `tower_troops=["ChefTower", None]` equips different tower troops.
Each side accepts `None` for the Princess, or `"ChefTower"`, `"Cannoneer"` or `"DaggerDuchess"`. The keyword-only
`king_levels=[13, None]` sets the blue king's own level and uses the red side's tower level for its king.
`tower_troops()` and `king_levels()` read back what the running battle was given, `[blue, red]` in the same shape, with
`None` where a side has none. A battle restored by `load` reads what was saved.

**Mirror.** A Mirror's copy is one level above the Mirror on the shipped tables, with no cap (the table's
`MIRROR_CAP_TO_MAX_LEVEL` is false): a level-17 deck's Mirror puts its copy down at 18. The calibration key
`match.MIRROR_LEVEL_BEYOND_MAX` keeps the earlier reading as its `refuse_play` arm, which refuses that play and prices
the slot -1 in `hand_costs`. On the November 16.635 card table, a form-1 Mirror charges after two basic Mirror plays. A
charged Mirror uses the last play's base card to look up its evolution, including after a hero play or a play from an
ordinary deck slot. When no evolution is available, it copies the last form as usual. The table gives the ordinary and
evolved copies separate level offsets.

**A battle under way.** `reset` can also start from the middle of a battle:

- `unit_spawns` puts down a unit by its name, a summoned one too (a Golemite, a Witch's Skeleton), each at its own
  level: `(name, team, x, y, hp, level, form)`, with -1 for the default hp and level. The unit must come from a card in
  the Battle's card list (a Golemite needs the Golem). With `form` 0 you get the unit you name, an evolved one too
  (`"Musketeer_EV1"`). A unit's `unit_type` name from `unit_types_json()` works as well, so a unit row can be put
  back as it is. With 1 or 2 you get the card's evolution or hero form (`"Musketeer"`, 1). An evolved or hero
  unit starts as if just played: an Evo Musketeer has all her snipes and a hero has its charge. Its play's own
  effects are not cast, so an Evo Cannon fires no barrage. Ask `unit_spawn_kind(name, form)` first. `"stands"` and
  `"fresh"` can be put down. A rider, a spell, a unit a hero's button makes (the Hero Musketeer's turret), the Hero
  Tombstone's waiting monster and the Evo Lumberjack's ghost cannot. `snipe_states()` gives each Evo Musketeer's
  snipes left.
- `unit_deploy_ticks` gives each `unit_spawns` entry its deploy ticks still to run, one per entry (a unit row's
  `deploy_ticks`), 0 for a deployed unit. A unit still deploying stands until its timer ends, then deploys: a Tesla
  hides then and a Furnace starts its spirits. A member of a group (a Royal Recruit) keeps the wait the group's
  stagger gives it. An evolved or hero unit's own clocks start at the copy. Leave out a unit that is under ground (a
  Miner on its way).
- `king_wake_ms=[blue, red]` sets each king tower's wake clock: the milliseconds since it was first hit or lost a
  princess tower, or -1. A player row's `king_wake_ms` in `state_json` reads it back.
- `evo_counts=[blue, red]` gives each evolved deck card's plays since its last evolved one, one count per deck card.
- `last_played=[blue, red]` is the card id each side's Mirror would copy, or -1.
- `spells_in_flight` puts one flying spell object on its way:
  `(card_id, form, team, x, y, aim_x, aim_y, level, delay_ms)`. One Arrows wave is one entry. `form` is 0 for the
  card, 1 for its evolution, 2 for its hero form and 3 for an evolution's decoy. Ask
  `spell_in_flight_kind(card_id, form)` first: only `"flies"` can be put in flight.
- `projectiles_in_flight` puts one shot of a unit or crown tower on its way:
  `(firer, team, x, y, aim_x, aim_y, target)`. `firer` and `target` point at the copy's own board: 0 and up is that
  `unit_spawns` entry, and -1, -2, -3 are crown towers 0, 1, 2 in the order `reset`'s `tower_hp` takes them, 0 the
  king (the firer's of `team`, the target's of the other side). A row's `tower_slot` is not that order, and a row's
  `target_uid` -1 is `None` here, not -1. `target=None` is a shot whose target is gone: it flies on to its aim. The
  shot is the firer's own, at its level, so the firer must be on the board, and the target must be an enemy. Ask
  `projectile_in_flight_kind(name, form)` first: only `"flies"` can be put in flight. A straight shot (the Hunter's),
  a chain or bounce (the Electro Dragon's), an evolution's special shot (the Evo Musketeer's snipe) and a melee hit
  cannot.

**Commands.** A command is `(team, hand_slot, x, y)`. `step` returns one row per command:
`(card_id, reason, tick, x, y)`, where `reason` indexes `DEPLOY_REASONS` (`0` is accepted) and `x, y` is where
the card actually went down. Ask first with
`check_deploy(team, slot, x, y)`, which returns the same reason without playing.

**State.** `state_json()` returns the whole battle as JSON bytes: towers, units, spells, hands, elixir and the tick.
`spells` lists every live spell object, not only spell cards. An evolution's effects, a death bomb, a deploy blow and a
hero's ability are spells too, each under the card that was played. An area the game draws nothing for is left out:
on the 16.402 and 16.635 tables, the Earthquake's second area, which hits the Teslas, shows as the one Earthquake.
`state_hash()` is one number for the whole state. Two runs with the same seed and commands give the same hash.

**Units.** Each unit is a list of values in `ENTITY_FIELDS` order. `card_id` is the card that put the unit down, so a
Witch's Skeletons report the Witch. `unit_type` is the unit itself: an index into `unit_types_json()`, a sorted list of
unit names. Every Skeleton has the same `unit_type`, whichever card made it. The list is the same for every Battle
built on one card table. `unit_types_digest()` is a short hash of it, so you can tell when a new table changes the
numbering. `buffs` lists what is on the unit as `[name, milliseconds left]` pairs. `buff_kinds_json()` lists every name
a unit can carry under the card table, sorted, and `buff_kinds_digest()` is its short hash. Some names join several of
the table's buffs with `|`, where the table gives them identical values, so split a name on `|` for the buffs in it.
Two identical buffs that an `IgnoreBuff` list tells apart (it names one and not the other) stay separate names. A
unit's own idle buff is listed while it is on (the Evo Knight's `Knight_Fortify_EV1`, until his next attack), with
`IDLE_BUFF_SHOWN_MS` as its milliseconds, since it has no clock.
A unit's `uid` is never reused and never changes. A unit charmed to the other side (the Super Elite Archer's charm)
keeps its `uid`, and a charmed crown tower keeps its `tower_slot`; only `team` names the side it fights for until
the charm ends. So while a charm holds a crown tower, its row and the other side's own tower in the same slot read the
same `team` and `tower_slot`. Key crown towers by `uid`, not by `team` and `tower_slot`, or read each side's tower
hit points from its player row's `tower_hp`, which keeps every tower with the side it belongs to.

**More per player.** `state_json(extra=True)` adds five player fields. `queue` lists the draw queue in order.
`ability_uids` gives the live carrier's UID for each ability button, or null when there is no carrier.
`hand_plays` gives `[record_name, form]` for each hand slot: the record the slot would play, such as
`"Knight_EV1"` for an evolved Knight, not the catalogue card's name. An empty slot, a Mirror with no target or a
copy beyond the loaded level ladder gives null. `refill_ms` is the milliseconds until the next empty hand slot fills (0
when it fills at once). `ability_windows` gives each ability button, beside its row in `abilities`, the two values
`ABILITY_WINDOW_FIELDS` names: the ticks until a press is taken again, and the ticks for which one still is, each 0 where
no clock sets it.

**More per unit.** `state_json(extra=True)` adds the columns `ENTITY_EXTRA_FIELDS` names to the end of every unit row.
Without it the rows are exactly as before. They are:
- `spawn_ms` and `spawn_wave_left`: a spawner's clock in milliseconds and the units its wave still has to put down (0
  and 0 for a unit that spawns nothing). The spawner fires on the tick that takes the clock to 0 or below.
- `dash_state` (0 none, 1 standing before a dash, 2 dashing) and `dash_ticks`: while standing, the dash starts that many
  ticks from now; while a Mega Knight dashes, his blow lands that many ticks from now. 0 otherwise.
- `speed_pct` and `hit_speed_pct`: how its buffs change the unit's walking speed and attack speed, in percent (100
  with no buff, 0 frozen). A charge is not a buff and is in `charge`.
- `jumping`: 1 while the unit leaps over the river.
- `spawn_speed_pct`: how its buffs change the step of its spawner's clock or its elixir payout clock, in percent: 130
  under a Rage, 70 under an Ice Wizard's slow, 0 under a Freeze, 100 with no buff. It is 100 whatever the buffs when the
  calibration has that clock ignore them.


RoyaleSim 0.1.73 adds the columns below after `spawn_speed_pct`, and gives projectile, spell and frame rows extras of their
own. New columns only ever go on the end, no column moves or changes its meaning, and no code is renumbered.

Three rules hold for all of them. "Nothing" is 0 for a count, a clock, a code or a flag, 100 for a percent, -1 for a uid, an
index or a point (0 is a real one), null for a name and `[]` for a list. Ticks count the tick the event happens on, so 1 is
the next tick. Milliseconds are the game's own clocks, 50 a tick, and a clock stands still while a stun, a freeze or a
deploy stops it. Positions are in the same units and the same frame as the plain rows, for both sides.

| Column | What it is |
|---|---|
| `life_ms` | until a building, a Skeleton Barrel at its target, an ice cube or a decoy is gone by its own clock; hits shorten it |
| `attack_ms`, `attack_load_ms` | the game's two attack counters; a hit falls each time `attack_ms` passes a multiple of `hit_speed_ms` |
| `hit_speed_ms`, `load_time_ms` | the unit's attack cycle and load time as they stand now, without its buffs |
| `attack_step_ms` | what `attack_ms` gains on a tick it runs: 50, through its buffs (0 frozen) |
| `hit_ticks` | ticks until the swing under way hits; 0 with none under way and when its target is gone. It goes by the attack step of now, so a strong slow can make it far longer than the slow lasts: compare it with the time left on the slowing entry in `buff_rows` |
| `buff_rows` | one `BUFF_ROW_FIELDS` list per entry of `buffs`: the buff's own name, never joined with another's, its milliseconds left (0 for a buff with no clock; from 900,000 up it lasts as long as its source, such as a Hero Ice Wizard's cube), and for a buff that pulses the milliseconds to its next pulse and the hitpoints that pulse takes (gives, when negative) |
| `next_unit_ms` | until it next puts a unit or a wave down, its deploy included, for every unit that spawns (a Goblin Hut and an Evo Witch too); the clock takes `spawn_speed_pct` percent of a tick's 50 ms off it a tick |
| `spawner_state` | `SPAWNER_STATES`, a Goblin Hut's: its clock runs to a first look, it sleeps until an enemy comes, or it is awake |
| `payout_ms` | until an Elixir Collector pays, its clock running as `next_unit_ms`'s does |
| `cast_ticks` | ticks a hero or champion still stands in its own cast |
| `effect_ticks` | ticks until a pressed ability takes effect |
| `ability_phase`, `ability_phase_ticks`, `ability_left` | `ABILITY_PHASES`: what the ability is doing from its effect on, the ticks until that ends where a clock ends it, and what it still has to do (dashes, blows, copies) |
| `stage`, `stage_left` | an Inferno's damage stage (1 to 3, an Evo Inferno Dragon's 1 to 4) and what is left to the next: ms of attack, or hits for the Evo Inferno Dragon |
| `hide_state`, `hide_ms` | `HIDE_STATES` and that state's clock (a Tesla, an Evo Goblin Drill's digs) |
| `enchant_uid`, `enchant_count`, `enchant_next`, `enchant_ms` | a Rune Giant's enchant: the giant, the attacks made under it, how many attacks off the next bonus is (1 is the next attack), and the time left once the giant is gone |
| `snipes_left` | an Evo Musketeer's aimed shots |
| `grounded_ms` | how long a flier the Vines or a net caught is still held down, counted from the catch |
| `souls` | a Skeleton King's souls |
| `charges`, `recharge_ms` | a Dagger Duchess's daggers and her rest until the next |
| `quest_count`, `quest_ms` | a Hero Mini P.E.K.K.A.'s filled bars and the time to the next; the plays a Barbarian King has counted |
| `held_by_uid`, `held_state`, `held_ticks` | who holds it (an Evo Goblin Cage, a Fisherman, a Barbarian King), `HELD_STATES`, and the ticks until that state ends where a clock ends it. In an Evo Giant Snowball's ball the holder is -1 |
| `speed` | its step a tick as it stands now, in the units of `x` |
| `deploy_total_ms` | the whole deploy time it came out with, while it deploys |
| `land_ticks`, `land_x`, `land_y` | when and where a leap, a dash, a throw, a pull or a falling Royal Hog lands; -1 where nothing fixes the point |
| `taunted_by_uid`, `taunt_ticks` | the Hero Knight whose taunt turns it on him, and for how long; -1 and 0 for a unit no taunt turns, such as one that targets only buildings |
| `parry_ms` | until a Ronin's counter is ready |
| `special_ms`, `special_count` | the unit's own second clock (an Evo Hunter's net, a Goblin Machine's rocket, an Evo Electro Giant's pulse, a Royal Chef's pancake...), and how many attacks off its special one is (an Evo Mega Knight's uppercut, an Evo Princess's freezing volley, a Monk's third blow) |
| `untargetable_ticks` | for how many ticks to come no enemy may target a unit a death or an action has just made |
| `z`, `vz` | how high it stands, 1000 a tile and 0 on the ground (below 0 for a knocked ground unit's last steps), and what that gains over the next tick |

**More per projectile, per spell, and areas.** With `extra=True` a projectile row goes on with `PROJECTILE_EXTRA_FIELDS`: its
`uid`, its firer's (`firer_uid`, kept once the firer is gone) and the shot it was made from (`parent_uid`), its `level` and
`kind` (`PROJECTILE_KINDS`), what it deals to the unit it flies at (`damage`), to a troop or a building (`unit_damage`) and to
a crown tower (`crown_damage`), a straight shot's `reach`, its `speed`, `ticks_flown`, `ticks_left` until it lands, the
`hops_left` of a chain (255 for an Evo Electro Dragon's, which is endless until he fires a new shot; it then reads 0 and ends
where the hop in flight lands), the buff it hangs (`buff_row`, `buff_ms`), `z` and `vz`. `exact` is 1 when `ticks_left` is fixed; for a
shot that follows a troop it is 0, and the ticks are to where the troop stands now.

A spell row goes on with `SPELL_EXTRA_FIELDS`: its `uid`, the unit it rides on (`owner_uid`), `left_ticks` until it is gone,
`effect_ticks` until it next does something, its `radius` (a roll's box: `half_w`, `half_h`), what one hit of it takes
(`damage`, `crown_damage`) or one pulse of its buff (`pulse`), the strikes, units or arrows it still has (`hits_left`), its buff,
`arrows` (one `ARROW_FIELDS` list for every arrow in the air), `z` and `vz`.

The frame gains `tiebreak` (`TIEBREAK_STATES`) and `areas`, a list of `AREA_FIELDS` rows of two sorts. One is what the engine
runs without a spell object: an Evo Tesla's ring, a Goblinstein's tether, a Skeleton King's circle, a Goblin Machine's mark and
so on (`AREA_KINDS`). The other is what is coming down and has no body yet: a Hero Balloon's trooper, an Evo Furnace's spirits,
a Little Prince's guard. Those say where they land (`aim_x`, `aim_y`), in how many ticks (`left_ticks`), and what stands there
then (`becomes`, an index into `unit_types_json()`, and `count`).

**Base units.** `unit_bases_json()` is a list as long as `unit_types_json()`'s: entry k names the unit that type k is a version
of, or itself. An evolution's and a hero form's unit name the plain card's, and every plain Skeleton reads `"Skeleton"`. What a
hero puts beside itself (a turret, a mount, a flag) is a unit of its own.

**Heights.** The battle is played on the ground plane, and no rule reads a height. `z` is worked out from what is under way, by
the laws the game's data gives. Shots and spells in flight were measured against the client (17.456). So were a unit's
river leap, a Mega Knight's dash, a Barbarian King's pull, a falling Royal Hog and a flier the Vines or a net hold down. An
uppercut, a slap, a Hero Wizard's lift and heights below 0 were not: they equal those of another engine that replays recorded
16.635 battles exactly in position and hitpoints. A flier stands at its own height. A leap, a
Mega Knight's dash, an uppercut, a slap, a Hero Wizard's lift, a falling Royal Hog, a Barbarian King's pull and a flier the Vines or a net hold down
each move a unit up or down. 0 is the ground, and a knocked ground unit's last steps go below it, so a negative
`z` is a height like any other. A shot flies from its firer's height to its target's. On the 15.535 and 16.402 card tables a
shot's `z` and `vz` are null, and so are a thrown spell's and a roll's (and on 16.402 a cast spell's), because those tables do
not say how they fly.

**What an opponent could not see.** The export gives both sides everything, and what a reader hides is the reader's
choice. A person playing one side does not see these values of the other: its hand, queue, next card, elixir, waiting plays, evolution counts, buttons and their windows; where a
Miner or a Goblin Drill under ground will come up (`dest_x`, `dest_y`); the row of a hidden building; and the counters nobody
sees on the board (`souls`, `quest_count`, `charges`, `special_ms`, `special_count`, `next_unit_ms` and their like), `effect_ticks`,
and the `queued`, `scheduled` and `split` areas.

**Columns to read in place of older ones.** Five plain values are kept as they are, and an extra column has the right one:

- `charge` of an Evo Inferno Dragon follows the plain dragon's ramp: read `stage` and `stage_left`;
- the ability bits of `status_flags` miss some runs (a Hero Electro Wizard's surge, Goblinstein's tether, a Little Prince's
  guard, a Barbarian King's pull, a pressed flag or tomb, a standing ice cube): read `ability_phase`;
- `stun_ticks` and the milliseconds in `buffs` show a very large number for a buff with no clock (a cage's captive): read
  `held_state` and `buff_rows`;
- `spawn_ms` of an Evo Witch counts from 300,000: read `next_unit_ms`;
- `stun_ticks` counts a hero's own cast as a stun: `cast_ticks` is the part of it that is.

RoyaleGym 0.1.30 and later check every column the engine names when a `RustEngine` is built, with the extra columns on or
off, so a RoyaleGym release runs on a RoyaleSim release only if it lists that release's columns.

**Progress.** `progress_json()` returns JSON text with the progress of what is under way: `projectiles`, `spells` and
`entities`, each in `state_json()`'s order for that key, so row k of one is row k of the other, and `areas`. Every shot
and spell object has a stable `uid`. A shot gives its firer's `firer_uid` (kept when the firer dies on the tick it
fires), the projectile `row` it was made from (its firer's attack entry, so the Princess's real arrow, an Evo Musketeer's
snipe or a Hero Bowler's siege shell reads its own row; a spark its spark row), the height it left from (`start_z`:
its attack entry's `CustomProjectileStartZ` where the entry sets one, so a Hero Bowler's far siege shell leaves from
4000, else its firer's `ProjectileStartZ`, above the height the firer stands at, so a Baby Dragon's shot leaves from 5400), `ticks_flown`, `total_ticks`, its height `z`, the shot it was made from
(`parent_uid`: a chain hop's, a spark's rocket) and its place in a chain (`hop`).
A spell object gives its `row`, including the areas a unit or a hero's ability puts down and the objects further down
a spell's chain (the Rage's area, the Royal Delivery's crate) where the card table names them, and `left_ticks` until
it ends. A unit gives the deploy time it came out with and, mid river-jump or dash, the ticks into it and left of it; a
unit the Hero Giant has thrown gives the tick and the point it lands on (`thrown`); a unit the Hero Knight's taunt
holds gives the hero, the ticks left and the buff row (`taunted`). `areas` lists what the engine runs without a spell
object: the Evo Tesla's ring, the Evo Electro Giant's pulse, the Evo Baby Dragon's wind and the Hero Knight's taunt,
and the 16.635 Earthquake's hidden split (`split`), each with its row, owner, centre, reach and the ticks it has left.
The height is the one `state_json(extra=True)` gives; on the 15.535 and 16.402 tables it is an estimate. `cycle_queue(team)` lists a side's cycle queue as card ids, front
first. Neither changes the battle or its hash.

**Saving.** `save()` returns bytes, and `load(blob)` restores them into a Battle with the same cards. The loaded battle goes
on as the saved one would have, its extra rows included. A save made before RoyaleSim 0.1.73 lacks three things the extra rows
read, so for what was under way at the save they are worked out as well as they can be, until it is over: a buff reads its
joined name, as in `buffs`, until it is applied again; a shot's height is estimated from its steps; and a unit off its own
height shows its own until a tick has run. A save made on
another card table raises ValueError naming both tables and the override that loads it. A save made by RoyaleSim 0.1.64
or older with no table chosen ran the 15.535.29 table, so it loads in a Battle built with
`calibration_overrides={"cards.CARD_TABLE": '"client15535"'}`. When the save's own table refuses it too (a save from an
older release whose card data has changed since), the error gives that table's reason and names no override.

**Play delay.** `set_command_delay_ticks(blue, red)` makes a play land that many ticks after it is sent, like the
real client. `pending_commands()` lists what is waiting, and `step_commands_run()` lists what ran during the last
`step`, each `(tick, team, kind, what, reason)`.

**Refunds.** A hero or champion that dies after its button is pressed, and before the press takes effect, gets the
press's elixir back on the tick after its death. `step_refunds()` lists the refunds of the last `step` as
`(tick, team, card_id, cost)`. `tick` is numbered the same way `step_commands_run()` numbers a delayed command,
`card_id` is the card whose button it was, and `cost` is what the press paid. Within its tick a refund comes after the
tick's elixir regeneration and before an Elixir Collector's payout, and it is capped at the bar's maximum like any gain.

**Card table.** A Battle runs the current client's card table (16.635, from its game update of 2026-11-03) unless you
pass `calibration_overrides={"cards.CARD_TABLE": '"client15535"'}`, which runs the 15.535.29 client's table instead, the
default before RoyaleSim 0.1.65. The engine does not load two event cards from the 16.635 table, the Super Hog Rider and
GlobalLightning, the last two ids of the 15.535.29 catalogue. `card_table()` names the table a Battle runs, and
`card_table_fnv1a64()` gives the hash of the file it read. Card ids are the same on every table. A build from a checkout
also takes `"client160402017"`, the 16.402 client's table from before its 2026-10-06 update; a wheel has no copy. The
same client's later tables, `"client160402017_20261006"` and `"client160402017_20261019"`, were removed in RoyaleSim
0.1.65: an override or a saved battle that names one raises ValueError, naming `"client160635007_20261103"`.
`calibration_overrides=royalesim.client_arms("17.456")` runs the 17.456 client's table (`"client172612006"`: the
16.635 table's card ids with the Barbarian King appended) under `status.BUFF_PULSE_AMOUNT = "per_pulse"`, which its
per-hit buffs need; that table under another pulse arm raises ValueError at `reset`.
`calibration_overrides=royalesim.client_arms("17.456-20261207")` runs the same client's table in Season 90 (from the
2026-12-07 switch; `"client172612006_20261207"`, `card_table()` `"cards-172612006-20261207.3"`) the same way: the
17.456 table's card ids, with any card new to that content appended, under `"per_pulse"` only. Both 17.456 tables carry
the client's 2026-12-10 content (17.456.261210); the Season 90 table adds what the season releases.
`client_arms("17.456")` and `client_arms("17.456.<n>")` select the newest 17.456 content's table
(`"cards-172612006.5"`). The Season 90 table alone loads the Evo Archer Queen (`forms=` 1 on the Archer Queen), and
on it a deck with an evolved champion holds at most one more evolution, hero or champion: `reset` refuses a second with
ValueError naming `EVO_CHAMPION_SLOT_TRANSFORM_ENABLED`.

**Overrides are JSON.** Each value in `calibration_overrides` is JSON text: pass `json.dumps("none")`, which is
`'"none"'`. A bare `"none"` raises ValueError.

**Older clients.** The engine models the current client, 16.635. The older clients' own mechanics were removed in
RoyaleSim 0.1.62: `client_arms("15.535.29")` and `client_arms("16.402")` raise ValueError, and so does an override
that names a removed value whose engine branch is gone (the error names the value that remains).
`client_arms("16.635")` is `{}`. `client_arms("17.456")` selects the 17.456 client's table, the pulse arm its
per-hit buffs need and the arms measured on that client's battles:

- `combat.LOST_TARGET_SHOT = "client172612006_kept_point"`: a Firecracker's swing that lost its target keeps going
  when another unit takes the target's slot, and shoots and recoils from the point the target held;
- `combat.STRAIGHT_SHOT_RANGE_END = "client172612006_spark_aim_tested"`: her spark tests the step that reaches its aim
  point;
- `spells.BARRAGE_LANDING_PHASE = "client172612006_newborn_unseen"`: an Evo Cannon's bomb does not reach a unit that
  appears on the tick it lands;
- `spawner.SCHEDULED_UNIT_FIRST_UPDATE = "client172612006_start_of_tick"`: a Graveyard Skeleton's first update meets
  the other units where they stood at the start of its tick;
- `combat.RETARGET_WAIT_WHILE_HELD = "client172612006_hold_first_at_loss"`: a unit stunned on the tick its target dies
  waits one tick longer after the stun;
- `actions.SUB_TICK_DELAY_ROUNDING = "client172612006_made_next_tick"`: an object made during a tick counts its delayed
  actions from the next tick;
- `status.LEVEL_SET_HEAL_ORDER = "client172612006_rescale_then_heal"`: a Hero Mini P.E.K.K.A.'s level-up rescales its
  hitpoints first, then heals;
- `targeting.PROJECTILE_HOLD_SCOPE = "client172612006_hit_started_buildings_too"`: a ranged troop, and a building that
  shoots, hold a target just past their reach only once their hit has started (before 0.1.72
  `"client172612006_hit_started"`, troops alone);
- `spawner.SPAWNED_FIRST_STEP = "client172612006_births_unseen"`: a unit made during a tick is not pushed on its first
  frame by another unit made on the same tick;
- `combat.CAGE_CAPTIVE_DRAG = "client172612006_pull_centre"`: an Evo Goblin Cage's captive is moved by contact while it
  is held, and dragged by its distance from a point 1,000 down the arena from the cage, for both sides;
- `combat.DASH_STAND_KNOCK = "client172612006_count_runs_homes"`: a dasher's wind-up counts on through a knockback, and
  a dash whose wind-up ran out during the knock homes on its target (the ledger ships `"client172612006_count_runs"`, the
  same without the homing; the homing came in 0.1.75);
- `spells.CAPTURE_ROLL_STRIKES = "client172612006_buffs_then_strikes"`: an Evo Giant Snowball's roll strikes the tick
  after it reaches an enemy;
- `spawner.LIFE_STATE_AIM_FILTER = "client172612006_acquirable"`: a Goblin Hut counts no enemy that nothing could target;
- `spawner.DEATH_RING_DIRECTION = "client172612006_start_of_tick"`: a unit that dies in its attack lays its death spawn
  along the heading of that attack, whatever pushed it on the tick;
- `targeting.NEWBORN_FIRST_TARGET = "client16635_hit_order"`: what a Battle Ram's hit leaves of a building still
  sees the Ram on its first frame, as what any death leaves sees the units a later hit of the tick kills;
- `combat.TROOP_SPLASH_BUILDING_REACH = "client172612006_square_strict"`: a unit's splash reaches a building by its square;
- `combat.HIT_STARTED_FLAG = "client172612006_cleared_by_hit"`: a hit leaves no swing under way, however far its step ran
  past it;
- `targeting.SIGHT_CLIP_BEHIND = "client172612006_buildings_too"`: a troop's scan passes over a building far behind it;
- `hide.DRILL_PENDING_LINE = "client172612006_pending_damage_too"`: an Evo Goblin Drill's building is nobody's target once
  the shots flying at it would send it under;
- `formation.LINE_SIDE_MARGIN = "client172612006_row_margin"`: the centre of a Royal Hogs line keeps off the two
  outermost tile columns;
- `knockback.CREATION_KNOCK_BODY = "client172612006_knocked_point"`: a unit a Hero Bowler's boulder kills as it comes out
  pushes its neighbours from the point the knock takes it to;
- `spells.AREA_SPAWNED_AREA_START = "client172612006_life_from_next_tick"`: the Goblin Curse's inner circle acts once more
  at its end;
- `pathfinding.REPLAN_DROP_SEGMENT = "client172612006_frozen_at_plan"`: a unit that plans a route and passes its first
  node on the same tick keeps the route's first direction;
- `spawner.FIRST_STEP_DYING_CONTACT = "client16635_hit_order"`: a unit is pushed on its first frame by the units that a
  later hit of that tick killed;
- `spawner.LIFE_STATE_AIM_ON_HOLD = "client172612006_lost"`: a stunned Goblin Hut loses the enemy its waves aim at and
  takes the nearest as the stun ends;
- `movement.SPAWN_PATHFIND_SURFACE_FACING = "client172612006_faces_forward"` and
  `movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE = "client172612006_from_surface_plus_2"`: a Miner comes up facing his side's
  forward, and steers round nobody for two ticks;
- `collision.STUNNED_DASHER_AVOIDANCE = "client172612006_scans_from_second_held_tick"`: a Bandit stunned in her attack
  turns toward a side from the second tick of the stun;
- `movement.PUSHED_JUMP_GOAL = "client172612006_landing_cell"`: a Royal Hog pushed in its river jump still lands where the
  jump was to;
- `combat.TIMED_JUMP_KNOCK = "client172612006_jump_waits"`: a Mega Knight pushed in his jump keeps it, and its blow comes
  one tick later for each pushed tick; after the push he flies at his target, or stands if it is in reach;
- `combat.TIMED_JUMP_ARRIVAL = "client172612006_steps_on"`: a Mega Knight's jump that lands a native short of its goal
  before the blow steps onto it;
- `spawner.SPECTRALS_AFTER_GENERAL = "client172612006_with_him"`: an Evo Skeleton Army's Spectrals go on the very tick
  their General dies;
- `targeting.REHIDE_CANCEL_CLOCK = "client172612006_from_cancel"`: a Royal Ghost whose target is taken from it mid-attack
  hides again 40 ticks after that tick, a tick sooner than before;
- `status.BUFF_DEATH_SPAWN_KAMIKAZE = "client16635_deleted_at_hit"`: a spirit that ends by its own hit under a Goblin
  Curse leaves no goblin;
- `status.WARP_BACK_LANDING = "client16402_nearest_bank_half_row"`: a Boss Bandit whose warp back falls on the river
  lands on the nearer bank instead;
- `spawner.EVO_COPY_COUNT = "client172612006_after_hit_tick"`: an Evo Skeletons group's room for a copy is read at the
  end of the hit's tick, so a member that died on it no longer counts;
- `spawner.HIT_HOLD_START = "client172612006_hold_from_next_tick"`: a hit's hold on a spawner steps its clock once on
  the hold's last tick, not on the tick after the hit;
- `spells.GHOST_PAIR_AREA_BIRTH = "client172612006_unseen_on_birth_tick"`: an Evo Royal Ghost's pair is out of every
  area's reach on the tick it is made;
- `spawner.ICE_KILL_ON_FIND = "client172612006_kill_replaces_find"`: a Hero Ice Wizard's press on the tick its shot
  kills a unit puts the cube behind that unit two ticks later;
- `combat.WARP_HIDING = "client172612006_hidden_to_arrival"`: a Hero Mega Minion's warp back hides him only until he
  arrives home;
- `transform.SWITCH_AVOIDANCE_OFFSET = "client172612006_kept_decaying"`: a Goblin Demolisher's switch to its kamikaze form
  keeps its avoidance offset;
- `combat.SPIN_DEAD_TARGET_STEP = "client172612006_route_kept"`: a Hero Valkyrie standing in her spin whose target
  dies stands a tick on the next one before she walks, and one running at it keeps her route through the next pick
  (before 0.1.75 `"client172612006_stands_a_tick"`, which dropped it);
- `spells.CAPTURE_DRAG = "client172612006_eased_from_last_point"`: an Evo Giant Snowball carries its captives on the
  ball's point before its step, one step behind it;
- `combat.CHAIN_HOP_SPECTRAL = "client172612006_takes_spectral"`: a chained shot's hop (an Electro Dragon's or an
  Electro Spirit's) may go to an Evo Skeleton Army's Spectral, dealing it nothing, and goes on from it;
- `hide.HIDING_DAMAGE_WINDOW = "client172612006_hide_time_buffs_land"`: a building going under (a Tesla) takes a buff
  or a stun through the same window in which it still takes hits;
- `spawner.FLAG_WATER_POINT = "client172612006_first_dry_tile_row"`: a Hero Goblins' flag whose last goblin died on the
  river's water stands on the nearer bank's first dry row instead;
- `knockback.DEATH_SLIDE_KNOCK = "client172612006_slide_count_kept"`: a knockback on a Golemite still sliding out from
  its Golem's death runs at a constant speed for the ticks the slide had left, then steps back once;
- `collision.SELF_PULL_BODY = "client172612006_pushes"`: a Fisherman pulling himself to a building pushes the units he
  passes;
- `pathfinding.HELD_PRESS_ROUTE = "client172612006_replanned_goal_dropped"`: a hero whose button holds him (a Monk's
  deflect) reaches as a standing unit on his first free tick, so a target within Range and both radii is hit without a
  step;
- `charge.RAM_RECOIL_RUN_UP = "client172612006_recoil_steps_count"`: an Evo Battle Ram's own recoil builds its charge, so
  a ram that hits a building after a long enough walk, not yet charged, leaves the recoil charged;
- `combat.DASH_STAND_RETARGET = "client172612006_kept_within_reach_plus_1000"`: a Bandit, a Boss Bandit or a Mega Knight
  whose target changes in the wind-up drops a new one farther than its dash reaches + 1,000 and ends the wind-up;
- `hide.RING_ON_RISE = "client172612006_past_half_way_down"`: an Evo Tesla makes its ring only when it comes up from more
  than half way down (8 ticks or more under ground);
- `status.RAGE_GHOST_LAPSE = "client172612006_body_reached"`: the Rage an Evo Lumberjack leaves reaches his ghost by the
  ghost's body, and the ghost goes 20 ticks after its last pulse;
- `combat.SIEGE_NEAR_START = "client172612006_past_target"`: a Hero Bowler's near siege shell starts its whole 2,000 out,
  past a nearer target;
- the Barbarian King's pull: `status.ARC_PULL_CLOCK = "client172612006_first_step_on_start"`,
  `status.ARC_PULL_LANDING = "client172612006_even_ring_by_claim"` and
  `collision.ARC_PULL_CONTACT = "client172612006_out_through_landing_plus_1"`;
- `targeting.KEEP_TARGET_CAST_SEARCH = "client172612006_no_search"`: a hero whose button keeps its target takes no
  other one while it casts;
- the Evo Archer Queen's Rangers: `formation.EXPLICIT_OFFSETS_FRAME =
  "client172612006_left_lane_x_mirror_both_seats"` and `status.SQUAD_MEMBER_CAST = "client172612006_next_tick"`;
- `spells.ATTACHED_AREA_TIMING = "client172612006_every_tick_too"`: a Hero Ice Golem's slow lasts one tick longer;
- `combat.SIEGE_ENTRY_PICK = "client172612006_again_on_new_target"`: a Hero Bowler's siege picks its near or far shell
  again when its target changes in mid-swing;
- `status.LEVEL_SET_PHASE = "client16635_after_hits"`: a Hero Mini P.E.K.K.A.'s level-up waits for that tick's hits;
- `status.DAMAGE_MULTIPLIER_LAST_TICK = "client172612006_off"`: a Hero Berserker's hit on her rage's last tick deals
  her plain damage;
- `combat.SURGE_END_WITHOUT_RECOVERY = "client172612006_swing_kept"`: a Hero Electro Wizard's swing runs on when his
  surge ends;
- a Hero Mega Minion's warp: `combat.WARP_WALK_STEP` and `combat.WARP_RETURN_FREE =
  "client172612006_ordinary_walk"`, and `combat.WARP_RETURN_START = "client172612006_tick_later"`;
- `status.HIT_STUN_PRESS_START = "client172612006_before_the_hold"`: a hero pressed on the very tick a shot stuns it
  casts all the same; a spell's stun still holds it at once;
- `combat.SPIN_GUARD_START = "client172612006_on_pick"`: a Hero Valkyrie's guard is on a tick before she spins;
- `spells.REROLL_HIDE_WINDOW = "client172612006_hit_through_log_tick"`: a Hero Barbarian Barrel's re-rolled Barbarian
  takes the hits of its log's tick after its heal, and is immune from the end of that tick;
- `spells.REROLL_MOVE_PHASE = "client172612006_after_move"`: the same Barbarian's slide and ride move it after the
  tick's other moves, so what targets, hits or chases it that tick reads where it stood the tick before.

The first two came in RoyaleSim 0.1.69, the next seven in 0.1.71, the Miner's and the Bandit's in 0.1.73, the Mega
Knight's two, the Spectrals', the Royal Ghost's, the curse's, the Boss Bandit's, the Evo Skeletons' copy, the spawners' hit hold, the Evo Royal Ghost's pair, the Hero Ice Wizard's kill on a press, the Hero Mega Minion's return, the Goblin Demolisher's switch, the Hero Valkyrie's stand after her target's death and the Evo Giant Snowball's carry in 0.1.74, the chain's hop onto a Spectral, the hiding building's buffs, the Hero Goblins' flag on the river, the knock on a death slide, the Fisherman's self-pull and the held press's goal in 0.1.75, the Evo Battle Ram's recoil, the dash wind-up's far target, the Evo Tesla's ring, the Evo Lumberjack's ghost and the Hero Bowler's near shell in 0.1.76 and the rest in 0.1.72; the Hero Barbarian Barrel's two re-roll arms came in 0.1.75. Its other mechanics are the
ledger's. Since 0.1.72
the ledger ships `combat.STRAIGHT_SHOT_RANGE_END = "client172612006_spark_aim_tested"` itself, so the 16.635 table runs
that arm too; the list still names it. Since 0.1.74 the ledger ships the Spectrals' arm too; on the 16.635 table it
takes them on the tick after their General dies, as that client does. `client_arms("17.456-20261207")` does the same with the table of that client's
Season 90 content (2026-12-07).
The name is exact: `"17.456.<build>"` still means the `"17.456"` setup.

`spells.BARRAGE_DROP_LAG`, measured on the same client, is not among the arms: since 0.1.71 the ledger ships its
`"one_update"`, as only the 17.456.261210 content has a bomb that reads it. So on both 17.456 tables, with or without
the client's arms, an Evo Cannon bomb that drops its shot through a flight area lands 45, 41 and 43 ticks after the
cannon's first frame for its slow, fast and JULIO areas (44, 40 and 42 under `"none"`).

Three shipped values act only on the tables of client 16.635 and newer, since 0.1.72: `combat.STRAIGHT_SHOT_RANGE_END`'s
for a Firecracker's spark, `spells.CATCH_GROUND_ONSET`'s for a flier the Vines catch, and `placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS = "client16635_can_place_on_buildings"`, under
which a Log, a Barbarian Barrel or a Royal Delivery may be played on its own side's `NO_DEPLOY` cells. On the 15.535.29
and 16.402 tables (`cards.CARD_TABLE` = `"client15535"`, `"client160402017"`) each key plays its older value whatever
the calibration names. RoyaleGym's action mask reads the last of them without the table, so a RoyaleGym engine on one of
those two tables also needs `"placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS": "refuse"` in its `calibration_overrides`.

## Module-level helpers

| Name | What it gives you |
|---|---|
| `royalesim.data_dir()` | The folder with the engine's data files: calibration, arena and card table. |
| `royalesim.card_table_source()` | Where the default card table comes from: `"embedded"` for an installed wheel, or `"file:<path>"` in a source checkout. |
| `royalesim.client_arms(client)` | The `calibration_overrides` that run one client's setup: `"16.635"` (`{}`), `"17.456"` (its card table, `per_pulse` and the arms measured on that client), `"17.456-20261207"` (the table of its Season 90 content (2026-12-07), `per_pulse` and the same arms). |
| `Battle.provenance()` | The commit the engine was built from, and whether that tree was clean. |
| `DEPLOY_REASONS` | Names for the reason codes a command returns. |
| `ENTITY_FIELDS` | Names for the values in each unit's row of `state_json()`, in order. |
| `HAND_SIZE`, `ABILITY_BUTTONS` | Hand slots per player, and champion/hero ability buttons per player. |

Methods whose names start with `debug_`, and the `*_states` readers, are for testing the engine. They may change
without notice.

## What stays stable

The battle logic changes as it is measured against the real game. The calls on this page are meant to stay put. When
one has to change, the CHANGELOG says so.
