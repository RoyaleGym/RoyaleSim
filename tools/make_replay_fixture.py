#!/usr/bin/env python3
r"""A live capture -> a whole-battle REPLAY FIXTURE (script + truth) for replay_parity.rs.

    python tools/make_replay_fixture.py <capture.native.oracle.jsonl.gz>
                    [--placements <p.jsonl> ...] [--out <dir>] [--truth-stride N] [--until-tick T]
    python tools/make_replay_fixture.py --all [--reports <dir>] [--out <dir>] [--truth-stride N]
    python tools/make_replay_fixture.py <capture> --check <fixture.json>   # STALE or current
    ... [--table <name>]   # the card table; default the ledger's (cards.CARD_TABLE), as replay_parity

    <capture> is a *.native.oracle.jsonl.gz file, or its fixture name (NAMES below), which
    the tool looks up in --reports. `--check` ignores the `census` note, which records the
    state of the run rather than anything about the battle.

    `--table` (TABLES) picks the card file, the id pack and the census together. Its default is
    the ledger's table (data/calibration.json cards.CARD_TABLE, `ledger_table`), the one
    `replay_parity` runs and `replay_parity --census` writes the census of, so the two agree
    with no flag: the 16.635 client's since RoyaleSim 0.1.65. `--table 15.535.29` (cards.json)
    stays a choice. `--check` with no `--table` reads the table the fixture was made on (its
    `cards_json_fnv1a64` names that file, `fixture_table`), so a fixture made on another table
    still checks. The module's own constants (CARDS, RAW, CENSUS, TABLE) are the 15.535.29
    table's until `select_table` moves them.

THE COMMITTED SAMPLE
    crates/royalesim/tests/fixtures/replay/sample.json is this tool run on the capture
    20260920-003751-B, cut at tick 1440, on the 15.535.29 table (`--table 15.535.29`: the
    capture is client 16.402's, from before any content stamp). With ROYALELIVE_REPORTS set to
    the captures folder, this says whether it is still current:

      python tools/make_replay_fixture.py 20260920-003751-B --until-tick 1440 --table 15.535.29 \
          --check crates/royalesim/tests/fixtures/replay/sample.json

    It prints "is current" and exits 0, or prints STALE and exits 1. To rebuild the sample,
    run the same command with `--out <dir>` in place of `--check ...`, then copy
    <dir>/20260920-003751-B.replay.json over sample.json. tests/test_replay_fixture.py runs
    the check. Without ROYALELIVE_REPORTS that test skips, and a skip there is not a pass.

    ROYALELIVE_REPORTS  the captures folder (the default for --reports; required for
                        --all when --reports is not given)

    Default output dir: data/derived/replay/ (gitignored). `--all` walks every
    *.native.oracle.jsonl.gz in --reports and writes the MANIFEST (manifest.json)
    beside the fixtures: every capture, playable or not, with why.

WHAT A FIXTURE IS
    The capture is a per-tick record of the real game's entity table (the ground-truth
    captures of the live client, CR 16.402): both sides, whole battle. This tool splits
    it into

      script   what a player DID: the decks, the tower level and starting hp, each
               side's card levels, and the DEPLOY LIST -- one deploy per group of the
               card's OWN units that first appears on one tick with one (side, card),
               at that tick, plus the spell casts the capture's `effects` stream shows.
      truth    what the game then SHOWED: per frame tick, per entity, the columns the
               harness scores (side, card, x, y, hp, alive, target, path-node count,
               behavior_state), the path's cells and the attack timers (ATTACK TIMERS
               below), run-length encoded per entity column; a shielded unit's shield
               (A SHIELD below); and per frame, each side's elixir when the capture
               carries it (ELIXIR below).

    replay_parity.rs plays the script through the engine and scores the engine's
    entities against the truth, entity by entity, tick by tick.

THE SIDE CONVENTION (written into every fixture as `frame`)
    Native side 0 = engine Blue, native side 1 = engine Red, and native millitiles map
    to engine subtiles by the identity scale (x18): in every capture native side 0
    defends LOW y (its king at y 3000, the header's `towers`), which is exactly what
    Blue does in the engine (lib.rs `Team`: "Blue defends the low-y side"). So nothing
    is rotated. If a capture ever recorded side 0 at the top, the tool takes it that the
    capture's coordinates were turned on the way (the game always puts side 0 at the
    bottom), turns every position of the capture back by (W - x, H - y) in native units
    (18000 x 32000) -- entities, path cells, spell objects -- KEEPING the sides, and says
    so in `frame.transform`. Turning AND swapping the sides would not do it: that pair is
    the game's seat symmetry (tests/common/mod.rs `mirror()`), which maps a battle to an
    equivalent one with side 0 still at the top (until 2026-09-22 this branch did both,
    and put Blue's king at y 29000). The placements log's taps are not turned: the log's
    own rule (below) already gives the game's frame. The absolute frame is kept on
    purpose: the shipped pathfinder is the game's own absolute-grid search (not
    seat-symmetric, tests/mirror.rs), so a rotated replay would score a different
    tie-break than the game ran.

A DEPLOY'S FORM (`form`, `form_row`, and the fixture's `forms_read`)
    A play's units carry its form's own card id: class 13 for an evolved play (the
    spells_evolved.csv row: Skeletons_EV1 13000010, Musketeer_EV1 13000014, Cannon_EV1
    13000096, measured on client 15.535.29 in scripted scenes), class 203 for a hero play
    (spells_hero_form.csv: 203000014 the hero Musketeer on every play of a hero-form slot in
    five battles on client 16.402), and the plain card id for a base play. So each deploy is
    published with `form` "ev1", "hero" or "base" and `form_row` the form's row
    (Skeletons_EV1, Musketeer_hero, Skeletons), and the id table names a class-13 unit by its
    base card, as it does a class-203 one. `forms_read` says how each form was read. No
    evolved play is recorded on client 16.402 yet. OPEN: the copies an evolved unit makes
    (Skeleton_EV1's SkeletonDuplication) carry the evolved id and the card's own hp, so they
    would be taken for untapped deploys; no 16.402 capture holds one to measure the rule.

A HERO'S FLAG SPAWNS
    The hero Goblins' ability plants a flag building (its effect `flag_spawns`:
    GoblinHero_Flag_Building) that puts down Goblin_dummy units at fixed offsets from it,
    (+-1000, -500) in its owner's frame, the second 200 ms after the first. They carry the
    hero form's card id and a Goblin's hitpoints (79 at their base, as Goblin_Stab), so
    each was read as a Goblins play of its own: live 20261002-092029 t632 and t635 at the
    flag (8741, 20967) + (1000, -500) and + (-1000, -500), and 20261008-070739 t1031 and
    t1035, played on tile centres deep in the enemy half (Parity's r68 trace). A unit of
    a flag's card whose first point is a flag's point plus one of its spawn offsets
    (within FLAG_SPAWN_TOLERANCE), while that flag stands, is the flag's spawn
    (`flag_spawns`): role "spawned", its unit the spawn's; the engine's flag puts it down.

A HERO'S DISPLAY TWIN
    The Hero Ice Wizard carries a floating ice (its hero form's `display_attached`,
    IceWizardHeroFloatingCube): a second object under the hero's card id with the hero's
    hitpoints, made with the hero (on its point, or 150 behind it toward its own king on the
    first frame), sitting on it and gone with it, never damaged (live, the 2026-10 set: 96 of
    96). Read by its hitpoints, every hero deploy was a group of two Ice Wizards. The engine
    has no object for it (display only), so the twin of each hero (`display_twins`) is role
    "display", which the harness pairs with nothing.

DEPLOYS VERSUS SPAWNS
    A truth entity carries its CARD's id even when it was not deployed: Tombstone
    Skeletons carry 27000009, Golemites the Golem's id, a Battle Ram's Barbarians
    26000036, a Witch's Skeletons the Witch's (spawner troops carry the spawner's card
    id in every capture). Each entity is classed by its
    `max_hp` at its `level` against the hitpoints of every object its card can put on
    the board (cards.json: the card's own summon, its second summon, its spawner /
    death-spawn / spell-released units, the building a tunnel leaves (`spawn_pathfind`
    `morph`: the Goblin Drill's), an interval spawner's unit (`interval_spawner`: the
    Furnace's Fire Spirits), a death projectile's release (the Phoenix's PhoenixFireball:
    its PhoenixEgg), a death area's units (the Suspicious Bush's BushGoblins), an action
    graph's character spawns (the Evo Skeleton Army's Spectral, the Evo Goblin Giant's
    Goblins), a form's own mechanic units (the Evo Royal Ghost's pair, the Evo Lumberjack's
    ghost, the Hero Dark Prince's mount), a spell's summon (the Heal card's HealSpirit),
    each record's and each unit's own such blocks below it, on the
    ladder cards.json gives each one -- the same resolution
    tools/make_live_levels_fixture.py uses): an entity whose hp is
    the card's OWN unit's (or its second summon's) is a deploy summon; any other is a
    SPAWNED unit and is truth only, never a deploy. An hp that matches no object (a
    16.402 balance delta) takes the nearest object within NEAREST_MAX_ERROR_PERCENT
    and is flagged `hp_match: nearest`; beyond that it is an UNKNOWN OBJECT (role
    `unknown_object`, truth only, never a deploy and never paired: the game put
    something on the board under the card's id that cards.json does not derive from
    the card). Until 2026-09-27 the Goblin Drill's building and its Goblins and the
    Furnace's Fire Spirits were unknown objects: the resolution did not follow a
    tunnel's morph or an interval spawner, so they were never paired; until 2026-10-15 so
    were the eggs, the bush's goblins, the evolutions' and the heroes' own units above and
    the Heal card's spirits (live ob10: 832 unknown objects, 55 left, all but one hp -1
    dummies the harness skips). An
    unknown-object group that coincides with a deploy TAP of its card makes the fixture
    unplayable from that tick (the engine cannot reproduce the deploy). A cross-check
    is recorded per group: a deploy group of a card with a spawner or death_spawn block
    (mechanic_register.json families) is expected to be that card's own unit; a spawned
    group's tick is expected NOT to coincide with a hand card leaving (a tap for that
    card in the placements log within the tap window). The fixture records the FNV-1a
    64 hash of the cards.json it was classified against (`cards_json_fnv1a64`); the
    harness notes a mismatch with the engine's, the manifest says when the census is
    stale.

A SOUL COPY
    The Skeleton King's soul summon puts down copies of his SkeletonKingSkeleton, each at
    the copy hitpoints (calibration spells.CLONE_HITPOINTS: 1) at every level, off every
    ladder, so each was an unknown object (live ob10: 223 of 223). An object of a card with
    a soul summon at exactly the copy hitpoints, with no ladder match, is that summon's
    unit (`hp_match` "soul copy"), a spawn.

A SPAWNED OBJECT'S HATCHLING
    The Phoenix's egg (PhoenixEgg, a spawn) puts one PhoenixNoRespawn down on its last
    frame (its spawner has a `limit`), and the hatchling has the Phoenix's 411 base, so by
    its hitpoints each was a deploy summon, a Phoenix play nobody made (live ob10: 17 of 17,
    on the egg's last frame or the next, 1050 to 1171 from its last point). A deploy-summon
    entity of a spawned object's side and card id, first shown on the object's last frame
    or the next, within HATCH_REACH of its last point, whose hitpoints at its level are the
    object's spawner unit's, is that unit (`hatched_spawns`): role "spawned".

A BUFF'S DEATH SPAWN
    The client gives a buff's death spawn no card (card id -1, as a crown tower): the
    Mother Witch's VoodooHog and the Goblin Curse's goblin, put down where a cursed unit
    died, on the caster's side. Read as towers, each was named PrincessTower, which the
    harness pairs only by a crown tower's slot, and the engine's (rooted "cardless_unit")
    paired with nothing (live ob10: 322 in 35 fixtures). A card -1 entity is a crown tower
    when it is one of the first frame's towers, or is first shown on a tower's point with
    its max hp (a tower re-keyed by a capture, named by its slot); any other is card
    "cardless_unit" (CARDLESS_UNIT, the harness's root for a buff's death spawn), role
    "spawned", its unit the buff death spawn whose hitpoints at its level are its own
    (`buff_spawn_unit`; none on a tie).

A FRAME GAP RE-KEYS THE BOARD
    The converter gives a (pointer, card) track a new key when it was last seen more than
    20 ticks before, so a capture frame gap longer than that re-keys every entity on the
    board at once, the crown towers too. Read as new entities, the towers were second towers
    the harness never pairs (the old key "died" at the gap) and every survivor a play with
    no tap, dated across the gap (live ob10: 29 gaps of 21 to 121 ticks in 27 captures, 162
    tower entities and 54 phantom plays). A key first seen on the frame after another's
    last, under its pointer and card id with its side, level and max hp, within its reach
    of its last point (THE CONVERTER'S RE-KEY, `rejoin_reach`), is that entity
    (`rejoin_gap_rekeys`; `truth_rejoined` lists each). A unit played inside the gap has
    a new pointer, so it stays a play.

DEPLOY POSITION AND TICK
    The tick is the tick the entities came to exist with their deploy timer running
    (kind 14, behavior_state 4); the harness issues the deploy so that the engine's
    units materialise on that tick (spawn_unit the tick before). The captures miss
    frames (below), so the first frame a group is SEEN in can be later than its spawn.
    Two constraints pin it: the spawn lies in (previous frame's tick, first-seen tick],
    and the deploy-end transition (the first frame with behavior_state != 4, at tick
    t1, after a state-4 frame at t0) lies at spawn + DeployTime / 50 ms - 1 -- measured
    on every gap-free spawn of the corpus (19 ticks for the 1000 ms cards, 23
    for the Princess's 1200, 69 for the X-Bow's 3500; the action-graph huts flip at 10
    and are not simulable anyway). The intersection is the spawn tick; when it still
    holds several ticks and the group is a SINGLE unit, its first step decides
    (`first_step_spawn_tick`: the first frame off the spawn point, when the frame
    before it was seen, is spawn + DeployTime / 50) if that lands inside the range;
    else the EARLIEST is used and `tick_evidence` says "range [a, b]"; when the range is
    empty the first-seen tick is used and `tick_evidence` says so. `first_seen` keeps
    the raw frame tick.

    Why the earliest: a range is left by a missed frame, and the missed frame is where
    the group was created. On the 16.402 corpus, 12 of 12 range rows whose battle the
    other seat recorded without the gap (Tombstone, Tesla x2, Royal Hogs, Goblin Hut x2,
    Bats, Goblin Drill x2, Heal, Skeleton Warriors, Skeleton Army) were created on the
    range's first tick, and 0 on its last; the lifetime drain of the three buildings among
    them with a clean drain dates them the same way, and so do the first steps of the one
    single-seat group checked (20260918-122757.b1 Goblins, 2414 of [2414, 2415]). The
    frame of a creation tick is missed more often than others (26 % of 643 creation ticks
    one seat pins, against 18 % of all ticks). Every range in the corpus is two ticks
    wide; a wider one has no evidence.

    A capture can also SHOW a group late: some ticks after the spawn its own deploy
    timers give, later than any missed frame explains (`shown_late_spawn`). The frame
    gap then bounds the showing, not the spawn, and the group's first deploy end decides
    alone, narrowed by its other members' ends at the card's stagger where they all
    agree. On the 16.402 corpus (73 fixtures) this moves 3 deploy rows: side 1's Goblins
    of 20260920-010218, shown on 572 by seat B and on 577 by seat A, whose deploy ends
    give a spawn on 569 in both seats; and side 0's Knight of 20260919-181741, which
    seat B shows on 1192 and seat A on 1193 (spawn 1192).

    A card that travels UNDER GROUND (`spawn_pathfind`: the Miner, the Goblin Drill) is
    timed by its tunnel instead (`tunnel_spawn_ticks`): its first frame stands two
    SpawnPathfindSpeed steps from its King's centre and each tick after it one step
    more, so a tunnel first seen n steps out had its first frame n - 2 ticks before (a
    Miner first seen already surfaced shows its last tunnel point as x2, y2). Its deploy
    timer starts when it SURFACES, so the deploy-end rule would time the surfacing. On
    20260920-083112-A this moves three rows by one tick, onto the ticks seat B saw.

    The position is the TAP when the placements log recorded beside the capture (the
    taps a scripted player made: side, card, tick, requested tile) has one for that
    side and card in the window [tap tick + 5, tap tick + 80] (the tap-to-entity
    latency in the captures runs 23-38 ticks) and the group has several members:
    `requested` (screen tiles)
    converted to native by the log's own rule (side 0: (18 - x, y); side 1:
    (x, 32 - y)), i.e. the tile centre the game snapped the tap to -- the centre a
    formation was laid around, which its members' centroid need not be (the game
    displaces a formation off a footprint or an edge, and the centroid then says where
    the units went, not where the player tapped; the engine is charged with that
    difference). A single unit is placed where it appeared (its centroid, which is the
    tap snapped to the game's grid), or where it was created when its first tick pushed
    it (CREATION POINT below), or on its tile's laid point when the capture missed its
    creation tick and a push moved it off that point (LATE SINGLE below). Without a tap
    the centroid is used, except where
    the group's members agree on the tile centre it was laid around (RECOVERED TILE
    below). `source` says which. A matched tap is kept on the row as `tap` (`tick`,
    `native`, `cycled`): the harness resolves a tapped troop's point on the board of
    `tap.tick`, where the client resolved it (replay_parity/harness.rs `resolve_tick`).
    A log names a card as the client showed it; `canon_name` matches that to cards.json
    by name or display name. A spell cast comes from the `effects` stream (`spell_casts`: the stream
    lists every projectile object on every frame it exists, so ONE cast is the run of
    class-28 objects of one (side, card) with no gap over CAST_GAP_TICKS between
    sightings -- a Fireball seen on 15 frames, a Log's airborne object then its rolling
    object, an Arrows volley of 9-30 objects on one tick are one cast each; its tick
    is the first frame and its aim point the mean of the first frame's projectile
    targets: a point spell's exact tap, a Log's landing = the roll's start, a volley's
    centre; `cast_objects` / `cast_frames` / `aim` record the evidence) or, for a
    spell the effects stream does not show (no projectile: Zap, Rage, Freeze, ...),
    from the tap plus this capture's median tap latency, flagged `timing: estimated`; a spell tap
    with no latency measurement is listed under `unresolved` instead of guessed.

PAIR DATING
    A battle recorded from both seats shows each deploy twice. In each capture a row could have
    appeared on any tick of its WINDOW, (the frame before its first sighting, its first
    sighting]; a cast dated by its elixir drop is sighted on the drop's frame, and a row the
    rules above dated outside its window (a group shown late, a tunnel's count, a Barbarian
    Barrel's flight) has the one tick they gave it. Where the other seat's capture holds the
    same deploy (exactly one row of the same card and side, dated within PAIR_MATCH_TICKS) and
    the two windows share exactly one tick, that tick is the row's, whatever the rules above
    chose: each of them chooses inside the one window its own capture shows. `tick_evidence`
    then reads "exact (pair-dated with <partner>: ...; this capture alone gave <tick>: <its
    evidence>)". A row whose windows share two ticks or none, or with no partner row, keeps its
    tick. Both seats' fixtures carry the game's sides and positions in one frame (THE SIDE
    CONVENTION), so the same deploy has the same card and side in both; its position is not
    compared (083112's Miner of t1203, first seen under ground by seat B and already surfaced by
    seat A, is published 1,277 apart on one axis).

    The partner is the other seat's capture of the same battle (`battle_partners`): another
    seat tag, a stamp within BATTLE_STAMP_SECONDS (164951 and 164953 are one battle), and
    every part of a capture split into parts (.b1, .b2). A capture without a seat tag has
    none. Wherever a capture is built -- alone, with --all or for --check -- the maker also
    builds its partners from their own captures and logs, as each is dated alone (no pair
    dating of its own), and takes only their rows' windows (`seat_offer`). So a fixture does
    not depend on which captures a run was handed, and --check of one capture is complete.

    On the 16.402 corpus (73 fixtures, 2026-09-28), 428 rows have a window of two or more
    ticks. 314 are pinned by a partner: 288 were already on the shared tick and 26 move by one
    tick (20 casts dated by their elixir drop, 2 Arrows volleys, 4 unit groups, among them
    005517-A's Ice Wizard 641 -> 640, which its deploy-end transition had dated). 82 rows share
    two ticks, 3 share none, 8 have no partner row and 21 no partner capture.

RECOVERED TILE
    A group of several members with no tap is played at its centroid, and the centroid is
    not where the game put the group when a member was clamped. The game snaps a troop tap
    to a tile centre, lays the formation around it, then clamps each member into its tile
    column's deploy range and into the arena's bounds, each along one axis. A clamped
    member pulls the centroid a few hundred off the tile, and the engine then lays the
    whole formation that far off. Side 1's Skeletons laid on the king's back row are the
    plainest case: their two back members are clamped to y 31000, and their centroid sits
    600 below the tile they were laid on.

    So such a group is played at the tile centre its members agree on, when they agree on
    exactly one (`source` `recovered_tile`). The members are read at their CREATION POINT:
    the capture's x2, y2 on the member's first frame, where it stood before that tick's
    movement (the frame's x, y already carry the first tick's contact push). They agree
    through NOMINAL OFFSETS: the member offsets from the tap that the committed formation
    measurement shows for the card (FORMATIONS, tools/make_formation_fixture.py), on its
    groups with a logged tap whose members stand centred on it, both lanes, and each side
    also taking the other side's offsets turned a half-turn. A candidate is a tile centre
    that some member's creation point minus a nominal offset lands on, to within
    RECOVER_TOLERANCE on both axes. Nothing in the offsets puts a candidate on a tile
    centre, so landing on one is the check. The candidate taken is the only one with the
    most members on a nominal offset from it, and either two or more members are, or one
    is and every other member matches a nominal offset on one axis (a clamped member).
    Otherwise the centroid stays. `recovery` says what decided, on every row that tried.
    The group's `centroid` is kept as it was.

    A TIE IS BROKEN BY THE TAP POINT: where two candidates have as many members on them, and
    the card has a member on the tap point itself (a zero offset), the one that member stands
    on is taken. Laid on the tap's own point it was never clamped, so a candidate that reads it
    as clamped reads a clamp that moved it off a legal tile. Side 1's Goblinstein on a back-row
    tile is the case: its Doctor, 3500 behind, is clamped to y 31000, which is 3500 behind the
    tile centre two rows down, so the Monster's tile and that one tie with one member each
    (live 20261011-192922 t916 and t2845, 20261007-161836 t1962: played on the centroid,
    the engine's Monster 1250-1345 off).

    THE MEMBERS' TILE OF A TAPPED GROUP: a group with a logged tap is read this way too, and
    where its members agree on a tile that is not the tap's, the row records it as
    `members_tile` (`recovery` naming the tap's tile) and stays on its tap (`source`
    tap_tile). Two things put a group a tile or more off its logged tap, and only the replay
    can tell them apart. The game RELOCATES a tap its tile does not take (an own building's or
    crown tower's box, an enemy building's, outside the territory): the engine's placement law
    answers that from the tap, and is charged with it. Or the log's tap is not the play's (the
    bot's tap registered on the next tile, a drag, a request taken elsewhere), which no law
    answers. So the harness plays `members_tile` only where the engine keeps the tap on its own
    tile (replay_parity/harness.rs `members_point`). Live ob12: 14 of 6,605 tap_tile plays stand
    a tile or more off their tap. 9 had a building or crown tower within two tiles of the tap,
    and r73's engine relocated each of the 6 it traced: 4 exactly as the client did, one onto
    the same tile, and 20261008-051029 t4342's Bats 2000 toward -x where the client moved them
    2000 toward +x (an engine law to fix, which a played members' tile would hide). 5 had none
    and r73 laid them on the tap (20261009-162704 t724, 20261007-014738 t2335, 20261011-215918
    t1415: first divergences; 20261008-012501 t3583, 20261009-195106 t3354).

    A TAP FAR OFF ITS GROUP whose members recover no tile (seen a tick or more after their
    creation, pushed off their ring) is not where the game laid them either: a group whose
    first-frame centroid stands TAP_OFF_NATIVE or more on an axis from where its tap would
    centre it (the tap plus the mean nominal offset) records its centroid's tile centre as
    `members_tile`, when every member was first seen deploying and the centroid is on no tile
    line (AN UNLOGGED SIDE'S TROOP's conditions). Nearer than that, with no tile recovered, a
    relocation off a box is likelier (the committed sample's Skeletons stand 945 off), so
    nothing is recorded. A card with no nominal offsets (a line: the Royal Recruits, which the
    game's own clamp centres off their tap) records nothing.

    A TWO-PART PLAY the measurement has no group of (the Goblinstein: one Monster, and
    its Doctor as the second summon) takes its card's own layout as the offsets
    (`layout_offsets`): the first summon on the tap, the second SummonRadius behind it in
    its owner's frame and |SummonWidth| toward the arena's centre line from the first
    summon's own point. Live (the 2026-10 set's Goblinsteins): the Doctor stands 3500
    behind the Monster and 1000 toward the centre, +1000 on the left half and -1000 on the
    right, 31 of 32 for both sides; the Monster's first point is its tile's laid point on
    27 of 33; read at the members' centroid, each was played 1750 off (Parity's r68
    trace).

    A RING MEASURED ON ANOTHER TABLE is scaled to this one: a ring's offsets are its
    SummonRadius times a factor of its count, and the measurement ran the 2026-09 table
    (FORMATIONS_TABLE). The 2026-10-06 update cut the Skeletons' SummonRadius from 700 to 400,
    and their ring from 808 to 462 (live ob12: (0, -462) and (+-399, 229) from the tile, side 1).
    Read at the old ring, no Skeletons play of the new table was ever recovered (106 of 106
    tapped plays of a 20-battle sample: "no member's creation point is a nominal offset from a
    tile centre"), so every clamped one stayed on its centroid or its tap.

    The recovery reads the client's measured offsets, not the engine's formation law, so
    a group it places is still evidence against that law. tools/replay_formations.py
    reports such a group at its centroid, so the formation measurement never reads a tile
    this recovery chose.

    A group the nominal offsets place nowhere (no measured group of the card, as for every
    Archer pair in the corpus) is read off its RING'S LAID POINT instead: a ring is
    symmetric about the point the game lays it on, so the exact mean of the members'
    creation points is that point, and a ground ring is laid one native unit lower in x
    on the arena's left half and one lower in y for side 1 than the tile centre it was
    tapped on (calibration formation.GROUND_DEPLOY_POINT; a flying ring on the tile
    centre itself). The group is played on the tile centre whose laid point that mean
    sits within RECOVER_TOLERANCE of, on both axes, when there is one (`laid_tile`; the
    source is recovered_tile). The first frame cannot say this: two Archers are created
    exactly touching, 1000 apart at radius 500 each, and the first tick's contact push
    moves the first one a unit away, so the first-frame mean is half a unit off and the
    floored centroid a whole unit off the laid point. 20260918-112751 t354: created on
    (8999, 500) and (7999, 500), the laid point (8499, 500) of the tile (8500, 500), first
    seen on (9000, 500) and (7999, 500), centroid (8499, 500), and the engine laid the
    pair one unit left of both.

CREATION POINT
    A single unit is played where it appeared, and its first frame's x, y already carry
    that tick's contact push: a Knight deployed onto a unit stands up to 150 off the point
    it was created on. So a single unit the capture shows deploying (behavior_state 4 or
    11) on its creation tick is played at its creation point, the first frame's x2, y2,
    when the two differ (`source` `creation_point`). Its creation tick is its first frame
    when `first_seen` = `tick` and either no frame was missed before it
    (`first_seen_gap` 1) or its deploy end pins the spawn there (`tick_evidence` exact).
    Otherwise the unit keeps its first frame (but see LATE SINGLE): its x2, y2 may be a tick
    after its creation, already pushed. A unit that travels under ground keeps its row (it
    is played at its `destination`).

A UNIT FIRST SEEN OUT OF ITS DEPLOY
    A play first seen after a frame gap could have been made on any tick of the gap, and
    without a deploy-end transition the earliest is taken. But a unit first seen walking
    or attacking (behavior_state neither 4 nor 11) has finished its deploy, and it stands
    where it walked to: played on the gap's earliest tick at that point, the engine's
    unit waited out a deploy there and then walked on from a point the client's had
    already reached (Parity's r68 trace, 7 battles of the 2026-10 live set: 1 to 73
    ticks too far). So such a play, after a gap at least a deploy long, is dated to end
    its deploy on its first frame (first seen - DeployTime / 50): the tick and the point
    from one frame (`refine_spawn_tick`). A shorter gap keeps the earliest tick, unless the
    play's own tap was early enough for its deploy to end on its first frame: then the frames
    before it did not show it, and it is dated the same way. Live 20261008-055422: frames 232
    to 254 repeat one stale board (towers, and both sides' elixir at 10), and side 1's
    Skeletons, tapped on 234, are first seen on 256 taking their first step from their creation
    points; side 1's elixir there, 93738 and rising 178 a tick from a capped 10, says their
    cost left 20 or 21 ticks before (on 236 or 235, as the cap is taken after or before it).
    Played on the gap's earliest tick, 255, the engine's Skeletons deployed 19 ticks late.

AN UNLOGGED SIDE'S TROOP
    A side no placement log covers (the opponent of a live capture: only our own taps are
    logged) has no tap to play a troop on. A troop play of such a side that RECOVERED TILE,
    CREATION POINT and LATE SINGLE all leave on its members' centroid is played on the
    centre of the tile that centroid lies in (`source` `tile_centre`, x // 1000 * 1000 +
    500, the same in y): the game puts a troop down around a tile centre, and the
    centroid of members already pushed, or of a formation clamped at a river bank, is
    off it. Only a play the capture shows deploying (every member's first frame in
    behavior_state 4 or 11): a unit first seen walking is not at its creation point. And
    not a centroid on a tile line (x or y a whole thousand): that is a point the game
    relocated a tap to, on no tile's centre (a tower tap's troop on the king's back row
    at y 31000, a line of three there at c and c +- 549).
    Live (593 fixtures, the 10-06 table, measured before those two exclusions): 8,517
    such plays moved, troops within 250 64.07 % -> 66.72 % of both-alive unit-ticks, 175
    fixtures up and 47 down, the first divergence later in 59 and earlier in 5 (a
    Skeleton Army tapped on the river edge at (3500, 14500) lies 330 low on its centroid,
    and on its tile it is laid exactly). A logged side keeps what its units show: our
    own plays on their logged taps instead scored 4,675 fewer within 250 (the game
    relocates some taps, 1,164 of 8,996 by more than 250).

THE TOWER TROOP
    A side's princess towers may hold a tower troop other than the Princess (the Dagger
    Duchess, the Cannoneer, the Royal Chef: rows DaggerDuchess, Cannoneer, ChefTower), and
    the capture names none. Each has its own hitpoints (1270, 1200, 1240 against the
    PrincessTower's 1400), on the princess tower's ladder (`princess_tower_percent`, as
    the engine scales it: globals HITPOINT_INCREASE_PERCENT_PER_TOWER_LEVEL to
    combat.TOWER_HITPOINT_LADDER's cap level, _AFTER_TOURNAMENTCAP above it, compounded
    and floored). So `tower_troops` names, per side, the one row whose hitpoints at the
    side's tower level are its princess towers' max_hp, or null where none (or two)
    fit or the towers disagree. Live (602 fixtures): 1152 sides the Princess, 22 the
    Cannoneer, 18 the Dagger Duchess, 10 the Royal Chef, every side read.

AN EVOLVED MIRROR CAST
    The Evo Goblin Barrel throws its barrel and a decoy to the mirrored point (its
    evolution's `evo_mirror`: GoblinBarrelSpell_EV1_Decoy, which drops GoblinDummy units),
    and every object and unit of it carries the plain card id, so no class says the play
    was evolved. Both objects are on the cast's first frame, their targets mirrored about
    the arena's centre line, and the cast was read as one play at their mean: live
    20261008-015445 t2092, (9000, 25500) for barrels to (14500, 25500) and (3500, 25500)
    (Parity's r68 trace: 5000 off). Such a cast, of a card whose evolution has a mirror,
    is one evolved play (`form` "ev1", `form_row` the evolution) at the real object's
    target (`evo_mirror_cast`): the one the card's own units land under within
    MIRROR_LANDING_TICKS (BarrelGoblin, 323 hp at 11), not the decoy's GoblinDummy (130);
    the engine throws the decoy itself. With no unit to tell, the object the frame lists
    first. The decoy's units are the evolution's (`reachable_units`), so they pair as
    spawned units instead of unknown objects.

AN EVOLVED ROLL CAST
    The Evo Giant Snowball's flight (SnowballSpell_EV1, no damage) spawns a ball
    (SnowballSpell_EV1_Rolling) on its target, which rolls 4000 along its caster's forward at
    300 a tick and captures what it hits (card.rs CaptureRollDef); a base Snowball's flight
    spawns nothing. The ball carries the plain card id and the cast releases no unit, so no
    class says the play was evolved, and every such cast was played as a base Snowball (Parity
    agents14; live11 holds 49). The capture shows the ball as a second object, first seen on
    the flight's arrival frame on the flight's target: live ob12, 49 of 283 Snowball casts, the
    ball 0 off the target on all 49, each the third play of its side's base-base-evolved cycle
    (the evolution's 2 cycles; 34 sides, no other order). A cast of a card whose evolution's
    flight spawns a roll its base card's does not (`evo_capture`: the Snowball alone), whose
    second object is first seen after the flight's last sighting and no later than its arrival
    within ROLL_LAUNCH_TOLERANCE of its target, is one evolved play (`form` "ev1", `form_row`
    the evolution, `form_evidence`; `evo_roll_cast`), which the harness plays as the form
    (deploy_play), its ball's capture included.

AN EVOLVED SPELL'S AREA
    A capture that lists area objects lists an evolved spell's under its evolved id, class 13
    (the Evo Zap's 13000085, area: true; the converter passes the Zap's, the Snowball's and the
    Goblin Barrel's). The Evo Zap leaves no class-28 object: live 20261008-003238 t3523, side
    0's three objects at its tile from 3523 (one stands to 3622, one to 3554, the echo 3552 to
    3560, which strikes on 3553), so one run of them is one cast, the echo's object inside it.
    Read as a cost-only Zap, the cast was a basic Zap a tile off. A run of class-13 area
    objects of a spell card is that card's cast in its evolved form (`form` "ev1" by
    `deploy_form`, `form_evidence`), on the area's point; where a class-28 run of the same card
    and side lies within CAST_GAP_TICKS (an Evo Snowball's flight, an Evo Goblin Barrel's
    barrels) it is that cast's area, no second cast, and says the evolution only where the
    mirror and roll rules read none (`evo_area_casts`). A class-13 run of a card that is no
    spell is no cast.

A SPELL'S HIT FRAMES
    A cast the effects stream shows is read where and when its objects strike (`hit_span`), not
    on the first drop after its tick: a projectile spell's hit is its landing (the first
    object's last sighting + 1; the drop shows on the next frame present), and a volley's its
    first wave's landings (the objects departing with the first). Live ob12, the drops that fit a
    level on an enemy in reach: Snowball 301 of 312 on the landing frame, Fireball 921 of 969,
    Rocket 99 of 101; Arrows 1,404 on a wave's first landing and 809 one tick after. Before, a
    drop inside the flight passed for the hit whenever it reached the card's least damage (a
    Common Snowball's is 70): live 20261009-032259-A t2729's Snowball read level 10 off a
    Musketeer's 164 on 2736, where its own 135 on its landing 2743 is level 8. An evolved roll
    strikes CAPTURE_DELAY_TICKS after the flight's landing, 600 on along its ball's line (42 of
    the 42 evolved casts with a fitting drop have one there). A rolling spell (the
    Log, the Barbarian Barrel: its projectile spawns a ball with a range) hits along its ball's
    line from the ball's first sighting to its arrival, each victim on the frame its ball
    reaches it (ROLL_LEAD ahead of the ball's centre): before, its reach was a disc around the
    landing point, so live 20261007-005625-A t883's Log missed the Goblinstein it took 295 off
    (level 12) 3752 along and read a 246 on 978, after the roll, as level 10. Every hit frame
    reads: a frame whose drops one level fits votes for it, the most votes win (a tie is an
    ambiguous read), and with no such frame the levels every frame's kills allow. A cast whose
    objects never land inside the capture is no read. A cast with no objects (a tap-dated cast,
    an area, a strike) keeps the first drop after its tick.

A COST-ONLY SPELL
    A spell whose cast leaves no object the capture shows (the Zap: an area that lives one
    millisecond) is seen only as its caster's elixir drop and what it hits. A live capture's
    header carries the results screen's decks (`reveal`, by native side) and every enemy
    payment the live reader saw (`opponent_plays`: tick = the drop's frame, side, card or
    null, cost, evidence). A payment with evidence "elixir" (nothing readable) that no row
    of its side explains within a tick, whose cost fits exactly one INSTANT spell (no
    projectile, an area of at most a tick) in the side's revealed deck, is that spell
    (`cost_only_casts`, `source` `cost_only`). Its HIT is the first of COST_ONLY_HIT_FRAMES
    frames from the drop on which enemy units take its damage at a level it can be played at
    (up to SPELL_HIT_SLACK more, or a kill of no more); its level is the one most victims fit
    (nearest the side mode on a tie). With no victim it is not played (`unresolved` says so).
    Live 20261007-141917: the opponent revealed Zap and paid 2 with nothing readable on t282
    (five Bats died together) and t2744.
    A CROWN TOWER IS A VICTIM TOO: one that took the area's own crown hit at a level
    (`instant_crown_hit_at`: the Zap's TowerDamage 19, 64 at level 14, 77 at 16) votes for
    that level with the units (20261007-153404 t982: two kills fit 13 to 17, the side mode is
    13, the princess tower's 64 is level 14's).
    The cast is DATED ON ITS HIT's frame, and `first_seen` keeps the drop (so the drop stays
    explained): the engine lands an instant area on its row's tick (r73's traces: 33 of 33),
    and 8 of ob12's 219 hits come one to five ticks after the drop (20261011-213425: drop 371,
    frame 372 missing, hit 373).
    A CAST FIRST SEEN AFTER A FRAME GAP: a row of the same card first seen after missed frames
    explains a payment on the frame before them, as one within a tick does (20261103-211240
    t3141: an Evo Zap's objects first seen on 3143, 3142 missed, and the payment, logged on
    3141, was read as a second, cost-only Zap).
    THE CAST'S TILE (`cast_tile`): every spell's point is a tile centre (placement.TAP_SNAP),
    so the cast goes on the tile centre whose area reaches the most victims, then the fewest
    of the units it SPARED (an enemy it could have reached that lost less than its damage
    there and lived: not a display twin, an unknown object, a shield holder, nor a unit in a
    state no area reaches, UNREACHABLE_STATES), then the one nearest the victims' centroid,
    each reached as the engine reaches it (`area_body`, `area_reaches`: a troop's disc edge
    inclusive, an ordinary building's square, a crown tower's square of half-side
    CROWN_SQUARE_HALF_NATIVE, the squares strictly). The victims' centroid was aimed at
    before: its tile reached a Bat the client spared (20261007-183256 t824) or missed the
    tower it hit (20261012-002126 t2633). Live ob12 (785 fixtures, 219 casts): the old tile
    reached exactly the truth's victims and none it spared in 161, the fitted tile in 216 (a
    victim missed 35 -> 2, a spared unit reached 28 -> 1); r73's engine on its own positions,
    before each battle's first divergence, 24 -> 31 of 33.
    A BUILDING'S DECAY ON THE HIT FRAME (`decay_slack`): a building victim may also lose its
    own lifetime decay over the frame, its max hp over its lifetime's ticks rounded up, beyond
    SPELL_HIT_SLACK (20261017-015724 t2092: our level-16 Cannon took 309, the Zap's 306 and 3
    of decay, and the cast was left unresolved for want of a victim). It can also put the hit
    on an earlier frame: 20261017-022842's Zap hit on its drop's frame 3246 (our Evo Cannon
    -309, a princess tower the crown hit 77), which was read on 3249, where the Cannon's decay
    death passed for a kill.
    A HIT SUMMED WITH ANOTHER: a unit that lost more than the damage and its slack on the hit
    frame took the area and another hit together. It votes for no level, but the tile should
    reach it: after the fewest spared, the tile reaching the most of them, and the centroid
    counts the ones those tiles reach (20261008-021040 t1633: the Little Prince's guard lost
    479, the Zap's 306 and a 173 hit, and the tile aimed at the killed Prince alone missed it
    by 3.66 tiles). One no such tile reaches took no part of the area, nor does one in a state
    no area reaches (UNREACHABLE_STATES): counted, a unit 6 to 8 tiles off drew the cast 1.6 to
    2.8 tiles off its victims (live ob14: 20261002-060350 t2504, 20261009-194300 t1748,
    20261011-234940 t3172).
    A PRESS THE SPELL'S DAMAGE OVERRULES: the live reader logs a payment "ability" whenever a
    hero or a champion whose ability costs as much is up, so a Zap paid beside a Hero Ice
    Golem was its press (20261008-064926 t745: three Bats die and a princess tower takes 77
    on the drop's frame). Such a payment is the spell when its read level is within
    CONTESTED_LEVEL_SLACK of the side mode, at least CONTESTED_MIN_VICTIMS victims (a crown
    tower counts) show its damage, one tile reaches them all, and no hero or champion of that
    cost with a cast hold enters CAST_STATE on the drop's frame or beside it
    (`held_press_at`); else it is left to the press (`ability_presses`, which skips a drop a
    cast row's `first_seen` explains). Live ob12, 46 such payments of 2 on a side that
    revealed the Zap: 10 hero presses become Zaps (none shows its hero's own trace: no Ice
    Golem pulse, no Balloon trooper, no ice cube), 13 payments no row explained become Zaps,
    and 20 presses and 3 unexplained payments stay.
    A PRESS THAT SHOWS NOTHING OF ITSELF (`press_unseen`): one victim is enough when it took
    the damage exactly (a kill fits many levels) and no press the payment could be shows,
    each hero or champion of that cost holding a cast (one without could press unseen) and
    none entering CAST_STATE or putting its ability's unit down within PRESS_ONSET_TICKS and
    before the side's next payment of that cost, as `ability_presses` reads a press
    (20261012-030450 t838: a 2-elixir payment logged as a Skeleton King press, our Little
    Prince -306 and no Soul Summoning skeletons; neither row was written).

AN AREA SHOWN AFTER ITS DROP
    Live's measurement over 580 area plays (2026-10-09): 532 areas appear on their elixir
    drop's own frame and 5 a tick or two later behind a frame skip, but every Rage 8 to 10
    ticks after (43 of 43). An area spell (no projectile) with no drop within
    EFFECT_DROP_SLACK of its first frame takes one up to AREA_DROP_LOOKBACK ticks before
    it, on a frame no unit deploy explains, and is dated there.

AN AREA FIRST SEEN AFTER A FRAME GAP
    A cast's area shows on its cast tick, so one first seen after missed frames was dated on
    its first frame, up to the gap late: live ob13, 6 of the 9 Royal Deliveries first seen
    after a gap were cast on the missed tick. A single-strike area says better: the Royal
    Delivery's crate comes `effect_leads` (40 ticks) after its cast and its recruit
    STRIKE_UNIT_AFTER_TICKS after that; each sighting bounds the cast to its own window
    shifted back by its lead, and the one tick the area's window and theirs all leave
    (`area_strike_tick`), inside the gap, is the cast's (Parity's six: the crate on four,
    the recruit on the two whose crate fell on a missed frame). An area that strikes more
    than once (a Lightning's bolts come 10, 20 or 30 ticks after) is left on its first
    frame.

A PULSING SPELL FIRST SEEN AFTER A FRAME GAP
    A Poison's or an Earthquake's area appears on its elixir drop's frame, so a cast first
    seen after missing frames was dated on the first frame after them, up to the gap late,
    and its drop (read on that same frame) cannot say better. Its pulses can: on the current
    client the first falls PULSE_AFTER_DROP ticks after the drop (Oracle, 2026-10-10, 10-06
    content: a Poison dropped on t102 pulses on t127, 147, 167, 187, 207; an Earthquake
    dropped on t102 on t121, 141, 161), then one every HitFrequency. Each pulse a victim
    shows (`spell_pulse_at` at the row's read level, on an enemy within the area's radius +
    SPELL_VICTIM_MARGIN) fell somewhere between the frame before it and its own; the cast
    tick inside the gap that the most of them fit is the cast's (`pulse_dates`, `timing`
    "pulse_train"), when it is the only one and at least PULSE_DATING_MIN fit. Live, 248
    fixtures (ob4 maker): on the rows dated on a frame with no gap before it, the trains put
    730 of 734 Poisons and 35 of 35 Earthquakes on their own tick; a two-tick gap laid over
    those rows dates 1,486 right, 1 wrong, and leaves 221 alone. Of the 33 rows first seen
    after a gap, 14 Poisons move 1 to 17 ticks earlier (20261007-161446: first seen 810
    after 18 missing ticks, its train's drop 793), 12 rows keep their tick, and 7 have no
    train to read. A 15.535.29 capture is left alone (its pulses were not measured).

A SCHEDULED SPELL'S CAST
    The 16.402 Graveyard puts its skeletons down on its area's schedule (its action
    graph's ActionSpawnToLocation entries: the first 2200 ms after the cast, then 500 or
    600 ms apart, each at a fixed offset from the cast point), and a capture shows no
    object for the cast itself, so the opponent's Graveyard has no cast row. Its
    skeletons are its spawn (truth only; read as no object, each was a Graveyard cast of
    its own: 126 of 168 rows in 8 live battles, 1.33M engine unit-ticks with no
    counterpart). The cast is read off them (`schedule_casts`, `source` `schedule`): a
    side's skeletons of the card that fall within the area's life of the first are one
    cast; the k-th to appear is the schedule's k-th entry, so the cast's tick is the
    earliest of each one's first tick less its entry's delay, its x the creation point of
    the ones whose entry has no x offset, and its y that of the ones with no y offset
    (each the median). A cast row of the card on that side already within
    SCHEDULE_CAST_SLACK ticks (one from a tap) is kept instead.

A SPELL SUMMON'S CAST
    The Heal card is a spell that deploys a unit (`spell.summon`: HealSpirit), and a
    capture shows no object for the cast, only the spirit, born deploying under the card's
    id. With no tap of ours to answer it, no row was written and the engine never played
    it (live ob10: 53 spirits, 49 the opponent's, rows for the 4 we tapped). The cast is
    read off its unit (`summon_casts`, `source` "summon"): one row per spawned group of the
    summon first seen deploying that no cast row of the card on its side stands for
    (within SUMMON_CAST_SLACK before its spawn tick to its first frame), dated as a deploy
    group is (its unit's DeployTime: 19 frames on 49 of 53 from a gap-free first frame), at
    its creation point's tile centre, its level the unit's (`spawn_keys`). Its elixir drop
    is claimed, so no ability press reads it (two false Golden Knight presses beside a
    Heal, live).

A SPELL'S LEVEL FROM ITS SPAWN
    A spell that puts units down (the Goblin Barrel's goblins, the Barbarian Log's
    Barbarian, the Graveyard's skeletons) records its level on them, so a cast whose
    spawn is seen takes its units' level (`level_source` `spawn`), over the side mode,
    the card level and a damage read alike: live 20261007-011702-A's Barbarian Log was
    played at the side mode 11, where its Barbarian stood at 12. The spawn is the
    earliest group of that side and card first seen within SPELL_SPAWN_WINDOW ticks after
    the cast, each claimed once.

A MIRRORED SPELL'S UNITS
    The units a Mirror cast of a spell puts down carry the Mirror's id, which the Mirror
    card derives no object for, so a Mirror'd Goblin Barrel's goblins were card Mirror with
    no object, while the harness plays the copied card and roots its units to it (live
    20261007-125654: 3 casts, 9 goblins, none paired). Each Mirror row of a spell, in tick
    order, takes the earliest unclaimed group of its side under its id with no object, first
    seen within SPELL_SPAWN_WINDOW ticks after it, when every member reads as an object of
    the copied card (`mirror_spawns`): the members and the group become the copied card's,
    and the row takes their level (`level_source` spawn) instead of the mirrored row's + 1
    (the goblins stood at the copied barrel's level 11, not 12).

EVO COPIES
    An Evo Skeleton's hit makes a copy of it (its evolution's `evo_duplication`: up to the
    group's GroupMaxSize living members, spawner.EVO_COPY_POINT for where). The capture shows
    each copy as a new unit of the card, under the evolution's id, so a group of them read
    as a deploy was played AGAIN: the engine makes its own copies too, and the harness
    paired neither. Live 20261002-152325-A: side 0's Evo Skeletons of t1362 (count 3) were
    followed by rows of 2, 1, 1, 1 on t1392 to t1419 (keys 55-59) and one on t2818 (key
    122); with those rows out, unmatched engine units fell 55 -> 1 and the troops within
    250 rose 3,871 -> 11,176 of 15,905 unit-ticks. A copy is born out of its deploy (first
    shown walking or attacking: 820 of 820 in live ob10) and a play deploying. A summon
    group under an evolution that duplicates is its living group's copies, not a play,
    WHATEVER ITS SIZE (three hitters make three copies on one tick), when every member is
    born out of its deploy on a frame its deploy could not have ended in (less than the
    evolution's DeployTime after the frame before) and first stands within EVO_COPY_REACH of
    a living member, on the frame before, of an earlier group of the same side and id (a
    hitter: a member born out of its deploy, a copy, from its first frame, since a copy
    hits at once; a played member once it has finished its deploy, so a play whose members
    first show on two frames is not its own copies). A tap of the card in its window is not
    its own (the evolution's units carry the base card's id in the tap log: a base
    Skeletons play shown some ticks later keeps it). Live ob10: 137 rows read as plays
    before 2026-10-15 (copies made by copies, and pairs and triples) are copies, and all
    301 plays born deploying stay plays. Its entities are spawned (truth only), listed in
    `spawned_groups` with `copy_of`, which says how near each stood.

LATE SINGLE
    A single troop whose creation tick comes before its first frame (`tick` <
    `first_seen`: a missed frame, or a unit shown late) was pushed on the ticks the capture
    did not show, so its first frame's x2, y2 is already off the point it was created on,
    and playing it there moves it twice (the engine pushes it again from there). Such a
    unit is played on the LAID POINT of the tile its first frame's x2, y2 lies in (`source`
    `laid_point`, and `recovery` says so): the tile centre one native unit lower in x on the
    arena's left half and in y for side 1 for a ground unit (formation.GROUND_DEPLOY_POINT,
    as `laid_tile` reads a ring), the tile centre for a flyer. Only when that point is off
    the first frame's centroid (a unit that stood still is left as it is), the capture shows
    it deploying (behavior_state 4 or 11) on its first frame, and x2, y2 lies within
    LATE_SINGLE_PUSH_PER_TICK per missed tick of the laid point on each axis. That box holds
    every push the contact law can add on the missed ticks (at most 150 on either axis a
    tick) and more: one tick's push is at most about 151 long ((150, 15), for one: the
    engine's own push lays 20260918-134739-B's Ice Spirit there from its laid point on
    t1935), while the box's corners lie 212 off a tick. A unit a tower tap put on the king's
    back row at y 31000 is on no tile's laid point, 499 in y from its tile's: the box leaves
    it on its centroid when it is seen 1 to 3 ticks late and takes it from 4 ticks late
    (4 x 150 = 600); none of the rows the maker lays over the 16.402 captures is such a unit.
    Measured on the 16.402 corpus: a Bomber of 20260918-122757.b1 deployed on t588 and first
    seen on t589 at (5660, 25656), its x2, y2 (5610, 25601), 111 and 102 off the laid point
    (5499, 25499) of its tile; played there, the engine puts it on the client's point on
    t589 and on every frame after, where from its first frame it stood 97 off. The same holds
    for the seven such units of the corpus's playable fixtures whose first frame is off their
    laid point (20260918-134739-B t1935, 20260918-164953-A t2288, 20260919-145440-A t202,
    20260919-181741-A t262, 20260919-183504-B t1253, 20260920-005517-A t2084 and the Bomber
    above): each first frame lands on the client's to the unit.

SPELL OBJECTS
    A cast from the effects stream also publishes every object of the run, in the fixture's
    frame (`objects`, one record per object, in order of first sighting):

      first      the tick of the object's first sighting
      launch     where the object stood on the tick BEFORE that sighting (the stream's
                 previous position on the first sighting): its launch point when the first
                 sighting was its first tick (compare `first` with the frame before it)
      depart     the first sighting on which it is off `launch`; null if never seen moving
      target     the point the object flies to, as the stream gives it on the first sighting
      last_seen  the last frame the object is on, and `end` its position there
      arrival    the next frame of the capture (the object is gone from it): the tick it
                 arrived, exactly when arrival = last_seen + 1; null when the capture ends first

    The positions turn with the arena like every other position (`arena_point`; no capture
    of the corpus is turned, so tests/test_replay_fixture.py TestSpellPointRotation and the
    both-ways-up battle test are that branch's only checks). `departures` groups the
    objects by `depart`: [[tick, objects], ...].
    What the 73 distinct captures show (2026-09-22): each of the 23 Arrows casts has all its
    objects first seen on one tick; 21 are 30 objects, of which 19 depart exactly 10 + 10 + 10
    on ticks t, t + 4, t + 8 (the later waves sitting at their launch points until then) and
    two split 10 + 10 + 10 with one gap of 3 or 5; the other two are 23 objects in broken-up
    departures. Within a wave the arrivals spread over a few ticks with the flight distance,
    so a wave is a departure tick, not an arrival tick. A Fireball, Rocket or Snowball is one
    object launched from the caster's king tower centre (27 of 32, 5 of 6, 17 of 18); each of
    the other 7 follows a frame gap and sits one or two flight steps from that centre, i.e.
    was first seen a tick or two into its flight. The Log and the Barbarian Barrel (BarbLog)
    are two objects (7 of 7, 8 of 8): the airborne one, then the rolling one, launched from
    the airborne one's target. No object's target changes during its flight (0 of 770).
    Lightning's objects are never seen off their launch point (4 of 4). arrival - last_seen is
    1 for 544 of the 768 objects with an arrival, 2 for 214, 3 for 10. The one Fireball whose
    damage can be told apart (20260920-072148-A, cast tick 1334) was last seen on 1367 and its
    two victims, a princess tower and a Tesla, lost hp on 1368: its arrival.

FRAMES
    A capture holds one frame per 50 ms tick; frames are missed now and then (tick
    deltas of 2-12) and, in the earliest captures, REPEATED while the game was frozen
    (the ledger names them). Frames are de-duplicated by tick (first wins;
    `frames_duplicate` counts the rest) and a group whose first frame follows a gap
    carries `first_seen_gap` > 1. That gap bounds how much earlier the spawn is only
    for a group the capture showed on time. A group it showed LATE (`shown_late_spawn`)
    can have spawned more ticks before its first frame than the gap: on the 16.402
    corpus 3, 8 and 1 ticks before, with gaps of 1, 2 and 1. For every group, its
    deploy row's `first_seen` minus `tick` says how many ticks before its first frame
    it spawned.

ATTACK TIMERS
    Four more truth columns, as the capture records them per entity per frame, in ms; they
    need no transform when the arena rotates:

      attack_progress_ms      the attack's own clock. It is already above zero on the frame
                              the entity enters behavior_state 2 (2,655 of 2,729 entries),
                              grows 50 a tick (186,023 of 190,963 one-tick steps while above
                              zero; the rest are 0, 35, 65, 70 or 100 -- the clock stopped,
                              slowed or sped up -- and one reset), and does NOT fall back when
                              a hit lands: inside state 2 it fell 765 times against 5,252
                              hits. So > 0 means the entity is inside an attack, windup AND
                              cooldown together, not the windup alone.
      attack_load_timer_ms    splits that cycle: it jumps up on the tick of each hit (to a
                              per-card value, 300 to 1,600; 500 is the commonest) and on
                              2,037 of the 2,729 entries into the attack, then counts down 50
                              a tick to 0 and waits there for the next hit. On 2,258 of the
                              5,252 hit ticks a new projectile from the attacker appears in the
                              effects stream on the same tick.
      event_timer_ms          a further per-entity countdown (50 a tick on 43,528 of 43,550
                              one-tick decreases), re-armed to 150 to 650 at intervals while
                              the entity walks or attacks
      attack_component_valid  1 when the entity has an attack, else 0 (published as 0/1 so
                              every column is an integer); 1 on all 1,713,889 entity rows of
                              the corpus

    Measured 2026-09-22 over the 73 distinct captures, reading only frame pairs one tick
    apart; a hit here is such a pair, both frames in state 2, on which attack_load_timer_ms
    went up. Plain run-length encoding was chosen over a (value, slope, run) encoding after
    measuring both: 24 KB against 5 KB on the 110 KB 20260920-003751-B, 62 KB against 25 KB
    on the 1.4 MB 20260920-010218-B, where path_cells alone is 960 KB; the plain runs keep
    ONE decoder for every column (harness.rs decode_rle).

ELIXIR
    `truth.elixir_raw`, when the capture carries the per-frame `elixir_raw` pair: per side
    ("0", "1"; the pair is indexed by the capture's sides, which the fixture keeps), that
    side's elixir on each frame of `ticks`, run-length encoded like an entity column, null
    on a frame the capture has no value for. 10,000 is one elixir: each of the 8 deploys of
    20260920-003751-B takes its cost times 10,000 off its own side, less the regeneration over
    the frame gap. A capture without the pair gives a fixture without the key. Measured on
    20260920-003751-B: 14 KB run-length, 21 KB as two plain lists; a (value, slope, run)
    encoding would be 203 bytes, and was not taken for the same one-decoder reason as the
    timers.

AN UNREAD HP (`truth.hp_unread`, an entity's `hp_unread_frames`)
    The live reader keeps a unit's hitpoints pair only when 0 <= hp <= max_hp; otherwise
    it writes hp = max_hp = -1 for that frame. Two
    states fail the test: an OVERHEAL (an Evo Bat, an Evo Witch or an Evo PEKKA healed above
    its max: ob12, 181,820 Bat_EV1 frames on 1,446 bats, 32,660 on 155 Evo Witches, 963 on 8
    Evo PEKKAs; 20261009-161848 key 94 reads 102, then -1 on 2230-2235, then 31 after a
    109 hit, so it stood at 140), and a unit's DEATH FRAME below 0 (a single -1 on its last
    frame: 11 units). No capture holds the value (the reader writes max_hp -1 too). The hp
    column keeps HP_UNREAD on such a frame (null
    would read as absent: harness.rs decodes a row only when x, y, hp, path_n and state are
    all present), the fixture says what it means in `truth.hp_unread`, and every entity with
    such frames counts them in `hp_unread_frames`. A harness must not score that hp. This
    tool reads it as no hp (`hp_unread`): a unit that goes from a read hp to -1 and is seen
    again later was healed, not killed, so it is no victim of a cost-only cast and no kill
    bounding a spell's level; a -1 on a unit's last frame stays a kill.

A SHIELD (`truth.shield`; an entity's `max_shield`, `shield` and `max_shield_changes`)
    The live reader writes a unit's shield pair (shield, max_shield) only on a shielded unit, and
    only when 0 <= shield <= max_shield and max_shield > 0; a failed read drops both fields for
    that frame. A unit whose rows carry a max_shield above 0 on a selected frame gets `max_shield`
    (its first read) and `shield`: the shield hitpoints left after the frame's tick, run-length
    encoded like an entity column over its t0/n frames, null on a frame the unit was absent from
    or whose pair was not read. A max_shield that changes is listed in `max_shield_changes` as
    [tick, max_shield]. Measured on four captures (10-24 to 11-03, 120 shielded units): the pair
    is on every row of a shielded unit and on no other entity; max_shield never changes; the
    shield stays at 0 after its break; hp does not include it; a Hero Knight starts at 0 and
    fills in one tick on its ability. An entity without the keys has no recorded shield: ABSENT,
    not 0. The column is not in TRUTH_COLUMNS (every row holds those), so a capture without
    shields gives the fixture it gave before, byte for byte; no script reading uses it, and the
    harness scores it on its own axis, never in hp.

A LEVEL CHANGE (an entity's `max_hp_changes`)
    A unit's level and max_hp can change mid-life, and the capture shows it on every frame:
    the Royal Chef's pancake (tower troop ChefTower) takes one troop of its side up one
    level with its hp scaled to the new max, hp' = floor(hp x max' / max) (70 of the 73
    level-ups seen on consecutive frames; the other 3 share the tick with a hit or a second
    pancake). ob12: 77 of the 78 level changes in the 14 Chef battles are +1 on the Chef's
    side, about every 450 to 650 ticks from about tick 620; none in 20 battles without a
    Chef. The Hero Tombstone's press turns the tombstone itself into a 6,748-hp unit (kind
    13 -> 15, max_hp 846 -> 6,748, 20261011-233805 key 37 on 1475). `level` and `max_hp`
    stay the entity's first read; each later read frame whose (level, max_hp) differs from
    the one before is [tick, level, max_hp] in `max_hp_changes`. Both are engine mechanics
    (the Chef's cooking under combat.TOWER_TROOP_COOKING, the press as the Hero Tombstone's
    ability), not commands, so no line of the script makes those jumps; the list names
    where each one came from.

THE CLIENT'S GENERATOR (`rng`)
    A capture whose frames carry `rng_state` (the client's battle xorshift32 after the
    frame's tick) gives the fixture `rng` in the form the measured scene fixtures carry it:
    {algorithm, first: [tick, state], changes: [[tick, state], ...]} with frame ticks, so
    the harness syncs its client generator (harness.rs
    `RngColumn`, `scenario_set_client_rng`) and the Skeleton King's soul copies land where
    the client's did. `algorithm` is the header's `rng_algorithm` with its binary prefix
    replaced by "client", else client_xorshift32_v<the header client build>. A live capture's
    states are taken only where its reader read them at the place its build keeps the
    generator (`rng_unread`, RNG_OFF_BY_BUILD): the 16.635 client moved it from +0xA0 to
    +0xA4, where +0xA0 became a clock, so a 16.635 capture whose start event does not name
    rng_off 0xa4 gets no `rng`, and `rng_unread` says why.

AN ABILITY PRESS
    A press of a champion's or hero's button is a row of kind "ability" (the harness's
    KIND_ABILITY: `card` the base card, `form` "hero" for a hero form, issued at tick - 1
    as a deploy), read off the capture for both sides (`ability_presses`): an elixir drop
    no deploy or cast row explains, of the ability's `mana_cost`, with a unit of that
    side's champion or hero alive; an ability with a cast hold must also show it (its unit
    enters behaviour state 10, CAST_STATE, from one frame before the drop to
    PRESS_ONSET_TICKS after it, or its own unit appears). Measured on the live replay set
    (2026-10-09, 603 fixtures): 902 state-10 onsets of champions and heroes, 896 on the
    frame their side's pool fell by exactly the ability's cost; the Little Prince's
    ChampionGuard 17 ticks after the drop on 579 of 604; our own press receipts at the
    drop's tick for 795 of 797. A hero's flag holds its form's button (the Hero Goblins'
    `flag_spawns` unit, GoblinHero_Flag_Building, a spawn), and the form's own units hold
    none, as in the engine: read off the goblins, dead before their flag stands, no flag
    press was ever written (live ob10: 14 pressed flags, each in state 10 from its drop's
    frame).

PLAYABILITY
    Unplayable, with the reason in the fixture and the manifest: a deploy card whose id
    the id table (Supercell's global ids: class x 1_000_000 + the row index of the
    card's spells_*.csv in the 15.535 files -- 26 characters, 27 buildings, 28 spells,
    203 hero forms whose rows are the base cards' with a `_hero` suffix) does not
    resolve; a deploy card the ENGINE cannot load, when a card
    census is present (data/derived/replay/<the table's census file>: card_census.json for
    15.535.29, card_census-160635007-20261103.json for the ledger's default, written by
    `cargo run --example replay_parity -- --census` under that table; the engine's loader is the only
    authority on that list, so it is not re-derived here); a tapped deploy whose entity
    is an unknown object (above); a capture that starts mid-battle with non-tower
    entities already on the board; a capture with no frames; a battle of a game mode that
    buffs every unit (GAME MODE).

GAME MODE
    The capture's header names no game mode, so the fixture's `battle_rates` measures what a
    mode changes, on the frame pairs one tick apart. `unit_rate_percent`: the modal step of
    `attack_progress_ms` of entities attacking on both frames, over 50, in percent (null under
    20 steps); `attack_steps` the counts behind it. 100 on a ladder battle. 130 under the Rage
    modes' global buff RageModeRage (game_modes.csv GlobalBuff; HitSpeed, Speed and SpawnSpeed
    multipliers 130), which the engine does not apply: 20261006-172724, -173137 and -173334
    step 65 on 7,943 of 9,345, 2,381 of 2,493 and 8,927 of 9,695 one-tick steps and 50 on
    none (every ladder battle's modal step is 50), walk 1.29-1.32x the same unit's ladder
    step (a Hog Rider 155 a tick, 119 on ladder), and space a Witch's Skeletons 107-109
    ticks, not 140; deploys still take 19-20 ticks and the load and event timers still count
    down 50 a tick. Such a battle is unplayable. `global_buff` names the
    buff when the rate is a known one. `elixir_per_tick`: [first tick, elixir_raw a tick] per
    regeneration section, i.e. floor(5,000,000 / the battle timeline's ElixirFullBarMS):
    178, 357, 537 on Default (28000, 14000, 9300 ms), 240, 473, 714 on RageMode (20750,
    10550, 7000), 537 throughout on TripleElixir, 1,250 on 7xElixir. The engine plays no
    elixir (deploys are spawned), so the elixir sections are recorded, not refused.

    Needs data/derived/cards.json; data/derived/mechanic_register.json
    (tools/mechanic_register.py) is read for the family labels and only warned about
    when absent.

NAMES
    The fixture names the seats A, B, ... in sort order over the whole run
    (tools/capture_names.py) and drops the file prefix and suffix, so `capture` is
    "20260920-003751-B" and the `placements` list the same stamps; the fixture file is
    <capture>.replay.json. A folder carrying one capture under several names contributes
    it once, and a run refuses to write two fixtures to one path.
"""

from __future__ import annotations

import argparse
import csv
import glob
import gzip
import json
import math
import os
import re
import statistics
import sys
from collections import Counter, defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from capture_names import SEAT_TAG, folder_captures, folder_seats  # noqa: E402

LIVE = os.environ.get("ROYALELIVE_REPORTS")
RAW = os.path.join(ROOT, "data", "raw", "cr-15.535.29", "csv_logic")
CARDS = os.path.join(ROOT, "data", "derived", "cards.json")
REGISTER = os.path.join(ROOT, "data", "derived", "mechanic_register.json")
#: The committed measurement of the client's summon formations (tools/make_formation_fixture.py; tests/formations.rs
#: holds the engine to it). This tool reads it only for the nominal offsets of a recovered tile (RECOVERED TILE).
FORMATIONS = os.path.join(ROOT, "crates", "royalesim", "tests", "fixtures", "formations", "measured.json")
#: The card table FORMATIONS was measured on (a TABLES key): its 2026-09 captures ran client 16.402 before the
#: 2026-10-06 update. A ring is scaled from that table's SummonRadius to the one a fixture is made against
#: (`scaled_nominal_offsets`).
FORMATIONS_TABLE = "160402017"
OUT_DEFAULT = os.path.join(ROOT, "data", "derived", "replay")
CENSUS = "card_census.json"
#: The `--table` CARDS, RAW and CENSUS are set for (`select_table`).
TABLE = "15.535.29"

#: THE CARD TABLES A FIXTURE CAN BE MADE AGAINST (calibration cards.CARD_TABLE), by `--table`: the derived card file,
#: the raw pack whose csv names every client card id (the 160402017 base pack: the 2026-10-06 update folder is a toml
#: overlay without the spells csv), and the census file `replay_parity --census` writes under that table's arm
#: (harness.rs `census_file`). One switch sets all three, so they cannot disagree.
TABLES = {
    "15.535.29": ("cards.json", "cr-15.535.29", "card_census.json"),
    # The 16.402 client as installed, before its 2026-10-06 update (content 16.402.2): a capture recorded before it.
    "160402017": ("cards-160402017.json", "cr-160402017", "card_census-160402017.json"),
    # The 16.635 client (build 160635007, the 2026-11-03 Play update) with its content 16.635.8: its own install pack
    # names every card id (the update folder's spells_evolved.csv has the same rows, two flags cleared).
    "160635007-20261103": ("cards-160635007-20261103.json", "cr-160635007", "card_census-160635007-20261103.json"),
    # The 17.456 client (build 172612006): its own install pack names every card id (its card CSVs are named *_base.csv,
    # `id_file`; their rows are the 16.635 pack's with the Barbarian King appended).
    "172612006": ("cards-172612006.json", "cr-172612006", "card_census-172612006.json"),
    # The same client with its Season 90 content (2026-12-07): the same install pack names every card id (the
    # 17.456 table's, a card new to that content appended).
    "172612006-20261207": ("cards-172612006-20261207.json", "cr-172612006", "card_census-172612006-20261207.json"),
}


#: THE TABLES RoyaleSim 0.1.65 REMOVED (src/removed_arms.rs REMOVED_CARD_TABLES), by the `--table` key they had: the
#: engine refuses a battle on either, so no fixture is made on one (tools/extract_cards.py still makes their files).
REMOVED_TABLES = {
    "160402017-20261006": "the 16.402 client with its 2026-10-06 content update (16.402.19, 16.402.21)",
    "160402017-20261019": "the 16.402 client with its 2026-10-19 Season 88 mid-season update (16.402.22)",
}


def select_table(name: str) -> None:
    """Point CARDS, RAW and CENSUS at table `name` (a TABLES key). A removed table (REMOVED_TABLES) is refused by
    name."""
    global CARDS, RAW, CENSUS, TABLE
    if name in REMOVED_TABLES:
        raise SystemExit(f"--table {name}: {REMOVED_TABLES[name]} was removed in RoyaleSim 0.1.65, and the engine "
                         f"refuses a battle on it; the ledger's table is --table {ledger_table()}")
    cards, raw, census = TABLES[name]
    TABLE = name
    CARDS = os.path.join(ROOT, "data", "derived", cards)
    RAW = os.path.join(ROOT, "data", "raw", raw, "csv_logic")
    CENSUS = census


#: THE LEDGER'S cards.CARD_TABLE VALUES, by the TABLES key of their table (`ledger_table`). A value missing here is a
#: table no fixture can be made against.
LEDGER_TABLES = {
    "client15535": "15.535.29",
    "client160402017": "160402017",
    "client160635007_20261103": "160635007-20261103",
    "client172612006": "172612006",
    "client172612006_20261207": "172612006-20261207",
}


def ledger_table(path: str | None = None) -> str:
    """The TABLES key of the table the ledger ships (data/calibration.json cards.CARD_TABLE, or the ledger at `path`):
    what a Battle and `replay_parity` run with no override, so `--table`'s default, whose census `replay_parity
    --census` writes (harness.rs `census_file`)."""
    with open(path or os.path.join(ROOT, "data", "calibration.json"), encoding="utf-8") as fh:
        value = json.load(fh)["cards"]["CARD_TABLE"]["value"]
    if value not in LEDGER_TABLES:
        raise SystemExit(f"the ledger's cards.CARD_TABLE {value!r} is no table a fixture is made on (LEDGER_TABLES)")
    return LEDGER_TABLES[value]


def fixture_table(path: str) -> str | None:
    """The TABLES key of the card file the fixture at `path` was made on: its `cards_json_fnv1a64` is that file's hash.
    None when the fixture does not read, or no card file here has that hash (the file has changed since)."""
    try:
        with open(path, encoding="utf-8") as fh:
            want = json.load(fh).get("cards_json_fnv1a64")
    except (OSError, ValueError, AttributeError):
        return None
    for name, (cards, _, _) in TABLES.items():
        p = os.path.join(ROOT, "data", "derived", cards)
        if want and os.path.isfile(p):
            with open(p, "rb") as fh:
                if fnv1a64(fh.read()) == want:
                    return name
    return None

#: THE 16.402 CLIENT'S 2026-10-06 UPDATE'S CONTENT (a capture header's `client.content_version`, which the live reader
#: writes from that update on): 16.402.19, and the later stamps of that client (16.402.21, the 2026-10-19 update's
#: 16.402.22). Their tables were removed in RoyaleSim 0.1.65 (REMOVED_TABLES), so no table here fits such a capture.
UPDATE_20261006_CONTENT = (16, 402, 19)
#: THE 16.635 CLIENT'S CONTENT (the 2026-11-03 Play update, build 160635007), and every stamp its table is known to fit:
#: the update's 16.635.8 and the install pack's 16.635.1. They share the base card values. The update releases
#: the Evo Giant and the Evo Mirror, which this table includes. Captures on the install pack precede those releases.
CONTENTS_20261103 = {(16, 635, 1), (16, 635, 8)}
#: The tables of the 160402017 client (16.402), which no 16.635 capture fits: its install-time one, since RoyaleSim
#: 0.1.65 removed the updated ones (REMOVED_TABLES).
TABLES_16402 = ("160402017",)
#: THE 17.456 CLIENT'S TABLES (build 172612006), and the one content both carry: the 2026-12-10 update's 17.456.261210
#: (RoyaleSim 0.1.70). Each follows the client's newest content in place, so an older stamp is a capture played on
#: other numbers (the P.E.K.K.A.'s hitpoints, the Bowler's speed and more moved on 2026-12-10).
TABLES_17456 = ("172612006", "172612006-20261207")
CONTENTS_17456 = {(17, 456, 261210)}
#: The 17.456 contents before CONTENTS_17456, and the last release whose 17.456 tables carried each: the 2026-12-03
#: update's 17.456.261209 (to 2026-12-10). The install pack's 17.456.261204 and the 2026-12-01 17.456.261206 fit none.
CONTENTS_17456_REPLACED = {(17, 456, 261209): "0.1.69"}


def content_refusal(table: str, content: str | None) -> str | None:
    """Why a capture recorded on client content `content` (its header's stamp; None for a capture made before the
    stamp, i.e. before the 2026-10-06 update) does not fit card table `table`, or None when it does. The table must be
    the game the capture was played on: a stamp is per capture, since a device takes a content update when its game
    starts, so no date decides it. The 15.535.29 table takes any capture (the 16.402 corpus is measured on it); the
    16.402 install-time table takes only a capture with no stamp, a 16.402 stamp from the 2026-10-06 update on fitting
    no table here since RoyaleSim 0.1.65 (REMOVED_TABLES); the 16.635 table takes its own stamps (CONTENTS_20261103);
    both 17.456 tables take only the content they carry (CONTENTS_17456), and a capture on an earlier 17.456 content
    is sent to the last release that carried it (CONTENTS_17456_REPLACED)."""
    if table in TABLES_17456:
        return content_refusal_17456(content)
    if table not in (*TABLES_16402, "160635007-20261103"):
        return None
    if content is None:
        if table == "160635007-20261103":
            return ("the capture has no content stamp, which every 16.635 capture carries: it was recorded on the "
                    "16.402 client before its 2026-10-06 update, so make it with --table 160402017")
        return None
    try:
        v = tuple(int(x) for x in content.split("."))
    except ValueError:
        return f"the capture's content stamp {content!r} is not a version"
    if table == "160635007-20261103":
        if v not in CONTENTS_20261103:
            known = ", ".join(".".join(map(str, c)) for c in sorted(CONTENTS_20261103))
            return (f"the capture's content {content} is not one the 16.635 table is known to fit ({known}): an older "
                    "client's capture takes its own table, a later content update needs its own")
        return None
    if v[:2] == (16, 635):
        return (f"the capture's content {content} is the 16.635 client's: make it with --table 160635007-20261103"
                if v in CONTENTS_20261103 else
                f"the capture's content {content} is the 16.635 client's, which no 16.402 table fits")
    if v[:2] == UPDATE_20261006_CONTENT[:2] and v >= UPDATE_20261006_CONTENT:
        return (f"the capture's content {content} is the 16.402 client's 2026-10-06 update's or later, whose tables "
                "RoyaleSim 0.1.65 removed: no table here fits it")
    return (f"the capture's content {content} is not the 16.402 install-time table's, which takes only a capture with "
            "no content stamp")


def content_refusal_17456(content: str | None) -> str | None:
    """`content_refusal` on either 17.456 table (TABLES_17456): None for a stamp in CONTENTS_17456, else why not."""
    known = ", ".join(".".join(map(str, c)) for c in sorted(CONTENTS_17456))
    if content is None:
        return ("the capture has no content stamp, which every 17.456 capture carries: it was recorded on the 16.402 "
                "client before its 2026-10-06 update, so make it with --table 160402017")
    try:
        v = tuple(int(x) for x in content.split("."))
    except ValueError:
        return f"the capture's content stamp {content!r} is not a version"
    if v in CONTENTS_17456:
        return None
    if v in CONTENTS_17456_REPLACED:
        return (f"the capture was recorded on {content}, before the 17.456 tables moved to {known} (2026-12-10): "
                f"replay it on RoyaleSim {CONTENTS_17456_REPLACED[v]}")
    if v in CONTENTS_20261103:
        return f"the capture's content {content} is the 16.635 client's: make it with --table 160635007-20261103"
    if v[:2] == (17, 456):
        return (f"the capture's content {content} is not one the 17.456 tables are known to fit ({known}): an earlier "
                "content is played on other numbers, a later content update needs its own")
    return f"the capture's content {content} is not the 17.456 client's, whose tables take only {known}"


FORMAT = "replay-fixture-1"
#: The recording's five-digit tag at the end of a capture or placement-log file name
#: (`...-NNNNN.jsonl`): one tag per seat of a battle, the same on that seat's capture and log.
SEAT_FILE_TAG = re.compile(r"-(\d{5})(?=\.)")
#: One elixir in the capture's `elixir_raw` units (module doc, ELIXIR).
ELIXIR_UNIT = 10_000
#: The most elixir a side regenerates in one tick (triple elixir: one elixir per ~0.93 s), so a
#: drop measured across a frame gap is still recognised as a card's cost.
ELIXIR_REGEN_MAX_PER_TICK = 540
#: THE BATTLE'S RATES (module doc, GAME MODE). An attacking unit's `attack_progress_ms` grows this much on a one-tick
#: step at 100 % (one tick is 50 ms; module doc, ATTACK TIMERS).
ATTACK_STEP_AT_100 = 50
#: The fewest one-tick attack steps that measure a battle's unit rate; with fewer, `unit_rate_percent` is null. A
#: ladder battle's steps are 50 on 83 % or more of them (20261007-130902 the least), a Rage battle's 65 on 85 % or more.
UNIT_RATE_MIN_STEPS = 20
#: The global buff a game mode lays on every unit, by the unit rate it gives: game_modes.csv's GlobalBuff column names
#: RageModeRage on the Rage modes (Rage_Ladder, Rage_Friendly, the RampUpElixirRageJacks modes, ...), and its
#: character_buffs row is HitSpeedMultiplier, SpeedMultiplier and SpawnSpeedMultiplier 130.
GLOBAL_BUFF_BY_UNIT_RATE = {130: "RageModeRage"}
#: An elixir section is at least this many one-tick rises of one size, give or take ELIXIR_STEP_SLACK.
ELIXIR_SECTION_MIN_STEPS = 20
ELIXIR_STEP_SLACK = 2
#: A one-tick rise above this is a grant (an Elixir Collector's, an Elixir Golem's), not regeneration: the largest
#: regeneration step is the 7xElixir timeline's 1,250.
ELIXIR_REGEN_STEP_MAX = 2000
#: How far after its tap a cast's elixir drop is looked for, ticks: a stale log tick put one
#: 167 ticks before its cast (181741).
CAST_DROP_WINDOW = 400
#: The one convention the harness plays (replay_parity/harness.rs DEPLOY_TICK_CONVENTION).
DEPLOY_TICK_CONVENTION = "first_effect_frame"
CAPTURE_SUFFIX = ".native.oracle.jsonl.gz"
# Native arena size in millitiles (18 x 32 tiles); only used to rotate a capture whose
# side 0 sits at the top, which no capture of the corpus does.
NATIVE_W, NATIVE_H = 18_000, 32_000
#: The grid the game publishes `path_nodes` on: half-tile cells, 500 native on a side.
#: Derived rather than written down so a change to the arena cannot leave these stale.
CELL_NATIVE = 500
CELL_COLS, CELL_ROWS = NATIVE_W // CELL_NATIVE, NATIVE_H // CELL_NATIVE
# Entity kinds in the captures: 12 building deploying/inactive, 13 building up, 14 troop
# deploying, 15 troop active. Towers carry card_id -1.
KIND_TROOP_DEPLOYING = 14
# Spell cards are class 28 of Supercell's global ids (class x 1_000_000 + row); the id
# table is the row order of the 15.535 spells_*.csv files per class.
SPELL_CLASS = 28
EVO_CLASS = 13
HERO_CLASS = 203
ID_CLASSES = {  # base classes first: a reader that keeps the first id per name keeps the base card's
    26: "spells_characters.csv",
    27: "spells_buildings.csv",
    28: "spells_other.csv",
    EVO_CLASS: "spells_evolved.csv",
    HERO_CLASS: "spells_hero_form.csv",
}
# the suffix a form's row adds to its base card's name, per form class
FORM_SUFFIX = {EVO_CLASS: "_EV1", HERO_CLASS: "_hero"}
# A DEPLOY'S FORM. A play's units carry its form's own card id: an evolved play's are of class 13
# (the spells_evolved.csv row: Skeletons_EV1 13000010, Musketeer_EV1 13000014, Cannon_EV1 13000096,
# measured on client 15.535.29 in scripted scenes), a hero play's of class 203 (the
# spells_hero_form.csv row: 203000014 on every play of a hero-form slot in five battles on client
# 16.402, and 203000038 the hero Ice Golem on 15.535.29), and a base play's the plain card id. So a
# deploy is published with `form` "ev1", "hero" or "base" read off its units' class, and
# `form_row` the form's row. No evolved play is recorded on client 16.402 yet; the fixture's
# `forms_read` says how each form is read.
FORMS_READ = {
    "ev1": "the units' card id is of class 13 (measured on client 15.535.29)",
    "hero": "the units' card id is of class 203",
    "base": "the units carry the plain card id (class 26, 27 or 28)",
}
# Tap window: a group first seen in [tap + TAP_MIN, tap + TAP_MAX] belongs to that tap
# (measured latency 23-38 ticks over the corpus; the game also refuses the
# odd tap right after tick 150, which then matches nothing).
TAP_MIN, TAP_MAX = 5, 80
# An hp that matches no object of the card exactly takes the nearest object only within
# this relative error: the 16.402 balance deltas the corpus carries against the 15.535
# cards.json are 1.2 % (Ice Spirit 84 vs 85) and 6.6 % (Ice Golem 480 vs 514); the
# smallest hp that is a DIFFERENT object is 49 % off (the Goblin Drill's surfaced
# building 1313 against its dig troop 2560). Beyond it the entity is `unknown_object`.
NEAREST_MAX_ERROR_PERCENT = 10
#: A tile's side in native units: a troop tap snaps to the centre of one (calibration placement.TAP_SNAP).
TILE_NATIVE = 1000
#: The arena's width, native: a ground ring tapped left of its middle is laid a unit lower in x (`laid_tile`).
ARENA_W_NATIVE = 18000
#: A measured formation group gives nominal offsets only when its members' mean offset from its tap is within this on
#: both axes. That leaves out a group laid a tile away from its logged tap (a tap the game moved off a tower) and a
#: group with a clamped member: neither is a formation around its logged tile.
NOMINAL_CENTRED_NATIVE = 60
#: How far a creation point minus a nominal offset may sit from a tile centre, and a member from a nominal offset,
#: native per axis. The measured offsets are first-frame positions after the first tick's contact push, so two siblings
#: that overlap at creation stand a few units off their ring (the Minions' 577 ring, 2 apart).
RECOVER_TOLERANCE = 3
#: A TAP FAR OFF ITS GROUP (module doc, RECOVERED TILE): how far, native on either axis, a tapped group whose members
#: recover no tile may stand (its first-frame centroid against its tap plus the mean nominal offset) before the tap is
#: taken for one the game did not play there. Past what a tower's relocation moves a group: the committed sample's
#: cycled Skeletons, tapped on the king's footprint, stand 945 below their tap, which the engine's relocation law
#: answers from the tap. Live ob12: 6,583 of 6,605 tap_tile plays stand within 800 of their tap; of the 14 off it
#: that have nominal offsets (8 Royal Recruits have none), 11 recover their tile and 3 recover none, 5,705 to 13,079
#: off (20261007-014738 t2335, 20261009-195106 t3354, 20261011-215918 t1415).
TAP_OFF_NATIVE = 2500
#: How far one tick's contact push can move a unit on one axis, native: move16402.rs `collision_mean` scales a push
#: longer than 150 to length 150 through a truncating isqrt (so up to about 151 long), and neither axis of it passes
#: 150. A single first seen late is played on its tile's laid point only when its first frame's creation point lies
#: within this many units per missed tick of it on each axis, a box that also admits points no push reaches (its
#: corners lie 212 off a tick; module doc, LATE SINGLE).
LATE_SINGLE_PUSH_PER_TICK = 150
# Spell casts: the effects stream lists every projectile OBJECT on every frame it
# exists (a Fireball 15 frames, a Log's airborne object then its rolling object, Arrows
# 9-30 objects on one tick). A cast is the run of objects of one (side, card) with no
# gap longer than this many ticks between sightings: the Log's airborne -> rolling
# handoff is 2 ticks, the captures' frame gaps run to 12, and a second cast of the same
# card by the same side needs the card cycled back (seconds).
CAST_GAP_TICKS = 20
#: How far from its tunnel's last recorded position a morphed spawn-pathfind deploy may surface. The tunnel ends
#: within one step of its goal cell (300 for the Goblin Drill), whose cell holds the destination, but a missed frame
#: can leave the last recorded position a step or two further back. The bound only keeps another spawn of that side
#: from being paired.
TUNNEL_SURFACE_MAX = 2000
#: How far an effect cast's first frame may sit from its caster's elixir drop, ticks: the drop
#: lands on the first projectile frame, and a frame gap can put the sighting a tick or two off.
EFFECT_DROP_SLACK = 3
#: Milliseconds per game tick (cards.json times / TICK_MS = ticks).
TICK_MS = 50
#: THE BATTLE'S OWN ELIXIR RATE (`battle_regen`): the one-tick rise below the cap that a stretch of this many ticks
#: shows most often, on at least this many frames.
REGEN_STRETCH_TICKS, REGEN_MIN_FRAMES = 600, 5
#: A UNIT'S RELEASE (`released_by_unit`): how far from a unit of its side that carries its card id a flying effect
#: object may leave, native. Measured on the 2026-10 live set: a Clone copy's shot leaves 400-1,200 from the copy's
#: centre, the Heal Spirit's jump and the Barbarian Barrel barbarian's roll from the unit's own point.
RELEASE_REACH = 1500
#: The Barbarian Barrel's airborne object (BarbLogProjectile): created MinDistance 3000 short of
#: the landing on the caster's forward axis, moving 360 a tick. Where a capture missed its first
#: frame it is first seen a step or more in, and the cast tick is that many steps earlier.
BARBLOG_AIRBORNE_START, BARBLOG_AIRBORNE_STEP = 3000, 360
#: Two seats' captures of one battle carry stamps at most this many seconds apart (placement_files_for's rule for a
#: battle's logs): 20260918-164951/164953 and 20260920-004657/004658 are one battle each (PAIR DATING).
BATTLE_STAMP_SECONDS = 10
#: How far apart two seats may date the same deploy for their rows to be matched, ticks (PAIR DATING). On the
#: 16.402 corpus no row with a window of two or more ticks matches two partner rows within this.
PAIR_MATCH_TICKS = 3
#: The per-entity truth columns, in the order `truth.columns` lists them and every row holds
#: them. The attack timers (module doc, ATTACK TIMERS) follow the seven the harness reads.
TRUTH_COLUMNS = (
    "x",
    "y",
    "hp",
    "target",
    "path_n",
    "state",
    "path_cells",
    "attack_progress_ms",
    "attack_load_timer_ms",
    "event_timer_ms",
    "attack_component_valid",
)
#: AN UNREAD HP (module doc): the hp (and max_hp) the live reader writes for a frame whose hitpoints pair fails its
#: 0 <= hp <= max_hp check.
HP_UNREAD = -1
#: A row in `per_tick_rows` may carry, after the TRUTH_COLUMNS, the frame's raw (level, max_hp) (A LEVEL CHANGE); the
#: truth columns written are the first len(TRUTH_COLUMNS).
ROW_LEVEL, ROW_MAX_HP = len(TRUTH_COLUMNS), len(TRUTH_COLUMNS) + 1
#: A SHIELD (module doc): the frame's raw (shield, max_shield) in a `per_tick_rows` row, after (level, max_hp); both
#: None where the capture's row carries no max_shield above 0 (the live reader writes the pair only then).
ROW_SHIELD, ROW_MAX_SHIELD = len(TRUTH_COLUMNS) + 2, len(TRUTH_COLUMNS) + 3


def shield_pair(e: dict) -> tuple:
    """A SHIELD (module doc): the capture row's (shield, max_shield); (None, None) without a max_shield above 0, and the
    shield None when it is not an int (the pair not read)."""

    def is_int(v) -> bool:
        return isinstance(v, int) and not isinstance(v, bool)

    ms, s = e.get("max_shield"), e.get("shield")
    if not is_int(ms) or ms <= 0:
        return None, None
    return (s if is_int(s) else None), ms


def hp_unread(per_tick_rows: list, key: int, i: int) -> bool:
    """AN UNREAD HP (module doc): `key`'s hp on frame i is the reader's HP_UNREAD and the unit is on a later frame, so
    the -1 is a value the reader could not read (an overheal), not a death."""
    r = per_tick_rows[i].get(key)
    if r is None or r[TRUTH_COLUMNS.index("hp")] >= 0:
        return False
    return any(key in rows for rows in per_tick_rows[i + 1:])


# ---------------------------------------------------------------------------
# id table


def id_file(f: str) -> str:
    """The path of ID_CLASSES file `f` in RAW: `f` itself, or, where the pack has no such file, its *_base.csv (the
    17.456 pack's name for its card CSVs, the same columns: tools/extract_cards.py SOURCES_17456)."""
    path = os.path.join(RAW, f)
    base = os.path.join(RAW, f[: -len(".csv")] + "_base.csv")
    return base if not os.path.exists(path) and os.path.exists(base) else path


def missing_id_files() -> list[str]:
    """The ID_CLASSES files absent from RAW. The 15.535.29 pack is not committed, so a checkout
    or worktree without it has none of them."""
    return [id_file(f) for f in ID_CLASSES.values() if not os.path.exists(id_file(f))]


def load_id_table() -> dict[int, str]:
    """Supercell global id -> card name: class x 1_000_000 + the row index of the card in
    its 15.535 spells_*.csv (ID_CLASSES); a hero-form row names its base card.

    Refuses when a class file is absent. An absent file would read as a class with no ids, so
    every tap of that class would go unresolved and the output would silently lose them."""
    missing = missing_id_files()
    if missing:
        raise SystemExit(
            "the 15.535.29 pack is absent or incomplete, so card ids cannot be resolved: missing "
            + ", ".join(missing)
        )
    table: dict[int, str] = {}
    for cls, f in ID_CLASSES.items():
        path = id_file(f)
        with open(path, encoding="utf-8-sig") as fh:
            rows = [r[0].strip() for r in list(csv.reader(fh))[2:] if r and r[0].strip()]
        for ix, name in enumerate(rows):
            suffix = FORM_SUFFIX.get(cls)
            base = name[: -len(suffix)] if suffix and name.endswith(suffix) else name
            table.setdefault(cls * 1_000_000 + ix, base)
    return table


def load_form_rows() -> dict[int, str]:
    """The form row's name (spells_evolved.csv Musketeer_EV1, spells_hero_form.csv Musketeer_hero) by its
    class-13 or class-203 card id, counting rows as `load_id_table` does. Refuses when a file is absent."""
    rows: dict[int, str] = {}
    for cls in FORM_SUFFIX:
        path = id_file(ID_CLASSES[cls])
        if not os.path.exists(path):
            raise SystemExit(f"the 15.535.29 pack lacks {path}: deploy forms cannot be read")
        with open(path, encoding="utf-8-sig") as fh:
            names = [r[0].strip() for r in list(csv.reader(fh))[2:] if r and r[0].strip()]
        rows.update({cls * 1_000_000 + ix: name for ix, name in enumerate(names)})
    return rows


def deploy_form(card_id: int, form_rows: dict[int, str], base_name: str | None = None) -> dict:
    """The `form` and `form_row` of a deploy whose units carry `card_id` (A DEPLOY'S FORM): "ev1" for
    class 13, "hero" for class 203, "base" for a plain card id (its row is the card itself); {} for a
    form id with no row, which is not guessed."""
    cls = card_id // 1_000_000
    if cls in FORM_SUFFIX:
        if card_id not in form_rows:
            return {}
        return {"form": "ev1" if cls == EVO_CLASS else "hero", "form_row": form_rows[card_id]}
    return {"form": "base", "form_row": base_name} if base_name else {}


def base_ids(id_table: dict[int, str], card_names: set[str]) -> dict[str, int]:
    """Card name -> its base card id (class 26, 27 or 28). A form's id (class 13 evolved, 203 hero) names the
    same card and is never its base id: a tap log records the base id, and a play of any form answers it."""
    return {
        name: cid
        for cid, name in sorted(id_table.items(), reverse=True)
        if name in card_names and cid // 1_000_000 not in FORM_SUFFIX
    }


def display_names(cards: list[dict]) -> dict[str, str]:
    """cards.json's names and display names, squashed (no spaces) and lower-cased -> the card's name. A key two
    cards share is left out, so it can only fail to match, never match the wrong card."""
    seen: dict[str, set[str]] = {}
    for c in cards:
        for label in (c["name"], c.get("display_name")):
            if label:
                seen.setdefault(label.replace(" ", "").lower(), set()).add(c["name"])
    return {k: next(iter(v)) for k, v in seen.items() if len(v) == 1}


def canon_name(name: str, card_names: set[str], display: dict[str, str] | None = None) -> str:
    """A placements-log card name (display or internal) -> the cards.json name.

    The logs write the name the client showed. cards.json keys the internal name and keeps a display name
    beside it (`display`, from `display_names`). Taken in order: the name itself, the name without spaces, then
    a display or internal name that differs only in spaces and case, then the same with a plural "s" added.
    Without the last two, 48 records of the 96 placement logs of 2026-09-18/20 matched no card, so their taps
    carried no tick or point into a fixture: "Ice Spirit" (IceSpirits, display "Ice Spirits"; 28), "Ice Golem"
    (IceGolemite; 9), "Wall Breakers" (Wallbreakers; 2), "Executioner" (AxeMan; 2), "Furnace" (FirespiritHut;
    2), "ElixirCollector" ("Elixir Collector"; 2), "Guards" (SkeletonWarriors), "Night Witch" (DarkWitch) and
    "The Log" (Log). Still unmatched, because cards.json names them otherwise: "Giant Snowball" (19),
    "Barbarian Barrel" (2), "HealSpirit" (2), "Magic Archer" (1). A name that matches nothing is returned as
    it is."""
    if name in card_names:
        return name
    squashed = name.replace(" ", "")
    if squashed in card_names:
        return squashed
    for key in (squashed.lower(), squashed.lower() + "s"):
        if display and key in display:
            return display[key]
    return name


def public_name(raw: str, seats: dict[str, str]) -> str:
    """A capture or placements-log file name as the fixture records it (module doc, NAMES)."""
    name = SEAT_TAG.sub(lambda m: "-" + seats[m.group(1)], os.path.basename(raw))
    for suffix in (CAPTURE_SUFFIX, ".jsonl"):
        name = name.removesuffix(suffix)
    for prefix in ("frames-auto-", "frames-", "placements-"):
        name = name.removeprefix(prefix)
    return name


def capture_named(name: str, reports: str | None) -> str | None:
    """The capture in `reports` whose fixture name is `name` (`20260920-003751-B`; module
    doc, NAMES), or None when the folder has none. The seat letters are the whole folder's,
    as in every run. Two captures under one name is an error, not a choice."""
    if not reports or not os.path.isdir(reports):
        return None
    paths = folder_captures(reports, CAPTURE_SUFFIX)
    seats = folder_seats(reports, CAPTURE_SUFFIX, paths)
    hits = [p for p in paths if public_name(p, seats) == name]
    if len(hits) > 1:
        raise SystemExit(f"{reports} holds {len(hits)} captures named {name}: {hits}")
    return hits[0] if hits else None


# ---------------------------------------------------------------------------
# card objects and ladders (tools/make_live_levels_fixture.py's resolution)


def reachable_units(doc: dict, card: dict) -> dict[str, int]:
    """name -> base hitpoints of every object of `card` with hitpoints. An object no other table holds is looked up in
    the record's own (`form_units`: the Hero Musketeer's MusketeerTurret is in its hero form's alone)."""
    units = doc["units"]
    own_table = form_units(card)
    projectiles = doc.get("projectiles") or {}
    areas = doc.get("area_effect_objects") or {}
    out: dict[str, int] = {}
    if card.get("hitpoints") is not None:
        out[card.get("summon_character") or card["name"]] = card["hitpoints"]

    def graph_units(rec: dict) -> list:
        # an action graph's character spawns ("CharacterType:<unit>"): the Evo Skeleton Army's Spectral, the Evo Goblin
        # Giant's Goblin, the Suspicious Bush's death area's BushGoblins
        return [
            s.split(":", 1)[1] for s in (rec.get("action_graph") or {}).get("spawns") or []
            if isinstance(s, str) and s.startswith("CharacterType:")
        ]

    def area_units(area: dict) -> list:
        # an area's own spawn, its schedule's character entries and its graph's
        entries = (area.get("schedule") or {}).get("entries") or []
        return [area.get("spawn_character")] + [
            e.get("spawn") for e in entries if e.get("spawn_type") == "CharacterType"
        ] + graph_units(area)

    def released(rec: dict) -> list:
        # what a record's own blocks put down: its death spawn and spawners, its death projectile's release (the
        # Phoenix's PhoenixFireball -> PhoenixEgg), its death area's units (the Suspicious Bush's
        # SuspiciousBush_DummyAEO -> BushGoblin) and its action graph's
        names = [(rec.get(k) or {}).get("character") for k in ("death_spawn", "spawner", "interval_spawner")]
        dp = rec.get("death_spawn_projectile")
        dp = projectiles.get(dp) if isinstance(dp, str) else dp
        if isinstance(dp, dict):
            nxt = dp.get("spawn_projectile")
            nxt = projectiles.get(nxt) if isinstance(nxt, str) else nxt
            names += [dp.get("spawn_character"), (nxt or {}).get("spawn_character")]
        da = rec.get("death_area_effect")
        da = areas.get(da) if isinstance(da, str) else da
        if isinstance(da, dict):
            names += area_units(da)
        return names + graph_units(rec)

    def add(name, depth=0):
        u = (units.get(name) or own_table.get(name)) if isinstance(name, str) else None
        if u is None:
            return
        if u.get("hitpoints") is not None:
            out.setdefault(name, u["hitpoints"])
        if depth < 2:
            for n in released(u):
                add(n, depth + 1)

    spell = card.get("spell") or {}
    proj = card.get("projectile") or {}
    # a spell's area that puts units down: its own spawn, and its action graph's (the 16.402 Graveyard's skeletons are
    # its schedule's ActionSpawnToLocation entries; read as no object, each was a Graveyard cast of its own)
    area = spell.get("area_effect_object") or {}
    spell_area_units = [area.get("spawn_character")]
    schedule = (area.get("schedule") or {}).get("entries") or []
    spell_area_units += [e.get("spawn") for e in schedule if e.get("spawn_type") == "CharacterType"]
    for ref in (
        card.get("summon_character"),
        (card.get("second_summon") or {}).get("character"),
        (card.get("spawner") or {}).get("character"),
        (card.get("death_spawn") or {}).get("character"),
        (spell.get("spawn") or {}).get("character"),
        # A SPELL SUMMON'S UNIT (the Heal card's HealSpirit, 84 base on the Common ladder): unread, every spirit was
        # "no_object" with no unit
        (spell.get("summon") or {}).get("character"),
        proj.get("spawn_character"),
        (proj.get("spawn_projectile") or {}).get("spawn_character"),
        # the building a tunnel leaves (the Goblin Drill's), with its own spawner and death spawn below it
        (card.get("spawn_pathfind") or {}).get("morph"),
        # the unit the card's ability button puts down (the Little Prince's ChampionGuard, 625 on the Common ladder):
        # a spawned unit, never a deploy summon. Unread, each guard was an unknown object (56% off the Prince's own
        # hp), never paired: 631 groups in the live set (2026-10-09)
        ((card.get("ability") or {}).get("effect") or {}).get("unit"),
        # the Hero Ice Wizard's cube (its ice_cube effect keeps its unit under `cube`, 104 base on the Common ladder):
        # unread, each of the 25 cubes of the 2026-10 live set was an unknown object
        (((card.get("ability") or {}).get("effect") or {}).get("cube") or {}).get("unit"),
        # the unit an evolution's mirrored decoy drops (the Evo Goblin Barrel's GoblinDummy, AN EVOLVED MIRROR CAST):
        # read as the play's, not an unknown object
        (card.get("evo_mirror") or {}).get("unit"),
        *spell_area_units,
        # the record's own blocks, as a unit's (an evolution's row holds blocks its unit row lacks: the Evo Goblin
        # Giant's interval spawner of Goblins under half its hitpoints)
        *released(card),
        # the units a form's own mechanic puts down (engine card.rs `unit_refs` EvoUnit): the Evo Royal Ghost's pair,
        # the Evo Skeleton Army's General and Spectral, the Evo Lumberjack's ghost
        (card.get("evo_ghost") or {}).get("left"),
        (card.get("evo_ghost") or {}).get("right"),
        (card.get("evo_army") or {}).get("general"),
        (card.get("evo_army") or {}).get("spectral"),
        (card.get("evo_rage_ghost") or {}).get("ghost"),
        # the Hero Dark Prince's mount (its button's dismount: `unit` the walking row, `mount` the mount it leaves)
        ((card.get("ability") or {}).get("effect") or {}).get("mount"),
    ):
        add(ref)
    return out


def form_units(card: dict) -> dict:
    """A form record's own objects (a hero form's `tables.units`), by name. Only these hold some of a form's objects:
    the Hero Musketeer's turret (MusketeerTurret, 600 base on the Common ladder) is in no other table, so its ability's
    unit was found nowhere and every turret was an unknown object, which the harness skips (live, 2026-10-10: all 67
    turrets of 25 fixtures, level 11 at 1536; read as the card's, 20 of 20 pair with the engine's on the press + 4,
    Parity)."""
    return (card.get("tables") or {}).get("units") or {}


def own_units(card: dict) -> set[str]:
    """The objects a DEPLOY of `card` puts on the board: its summon and second summon."""
    out = {card.get("summon_character") or card["name"]}
    second = (card.get("second_summon") or {}).get("character")
    if second:
        out.add(second)
    return out


def ladder_percent(doc: dict, card: dict, unit: str, level: int):
    """The percent `unit` of `card` stands at on `level`. A ladder runs on past its rarity's count (rarities.csv lists
    more multipliers than LevelCount: Common's 450 at 17 after 409 at 16; cards.json `unused_tail`), as the engine's
    does (card.rs `level_multiplier`, RarityRow::tail): live, 62 level-17 objects of 11 battles stood at 450 % of their
    base, and read off a ladder that ended at 16 each was "no_object", a deploy summon (their Lava Pups, golemites and
    eggs played as cards)."""
    ls = card["level_scaling"]
    if unit == (card.get("summon_character") or card["name"]) and card.get("hitpoints") is not None:
        base_level = ls.get("base_level", doc["rarities"][ls["rarity"]]["relative_level"] + 1)
        table = ls["multiplier_percent_by_level"]
        # the card's own ladder is a rarity's (16.402: the Common one, `ladder_rarity`); its tail is that rarity's
        tail = next(
            (r.get("unused_tail") or [] for r in doc["rarities"].values() if r["multiplier_percent_by_level"] == table),
            [],
        )
    else:
        r = doc["rarities"][(doc["units"].get(unit) or form_units(card)[unit])["rarity"]]
        base_level = r["relative_level"] + 1
        table = r["multiplier_percent_by_level"]
        tail = r.get("unused_tail") or []
    ix = level - base_level
    table = [*table, *tail]
    return table[ix] if 0 <= ix < len(table) else None


def classify_unit(
    doc: dict, card: dict | None, level: int, max_hp: int
) -> tuple[str | None, bool, str]:
    """(object name, is a deploy summon, how the hp matched: exact | nearest | no_card |
    no_object | unknown_object). `unknown_object`: no object of the card comes within
    NEAREST_MAX_ERROR_PERCENT of the hp (the nearest and its error are in the string):
    the game put something on the board under this card's id that cards.json does not
    derive from the card (an action-graph spawner's emission, a form the loader has no
    object for) -- truth only, never a deploy. `no_object` (no object of the card has
    hitpoints) is a deploy summon for a troop or a building, and truth only for a spell."""
    if card is None:
        return None, True, "no_card"
    # The card and its forms (an evolution's or a hero form's record, `form_of` the card): a deploy of a form is
    # its own record's objects (the Evo Bats' Bat_EV1, 48 base where the Bat is 32), each on its record's ladder.
    forms = [r for k in ("evolutions", "hero_forms") for r in doc.get(k) or [] if r.get("form_of") == card["name"]]
    rows = [card, *forms]
    own = set().union(*(own_units(r) for r in rows))
    best = None
    candidates = [(row, unit, base) for row in rows for unit, base in reachable_units(doc, row).items()]
    for row, unit, base in candidates:
        pct = ladder_percent(doc, row, unit, level)
        if pct is None:
            continue
        hp = base * pct // 100
        if hp == max_hp:
            return unit, unit in own, "exact"
        err = abs(hp - max_hp) * 100 // max(max_hp, 1)
        if best is None or err < best[0]:
            best = (err, unit, hp)
    # A SOUL COPY: a soul summon's units (the Skeleton King's SkeletonKingSkeleton) are copies, each at the copy
    # hitpoints at every level (calibration spells.CLONE_HITPOINTS; engine state.rs make_copy), off every ladder
    for row in rows:
        eff = (row.get("ability") or {}).get("effect") or {}
        if eff.get("kind") == "soul_summon" and eff.get("unit") and max_hp == copy_hitpoints():
            return eff["unit"], False, "soul copy"
    if best is None:
        # a spell is cast, never summoned: an object of its id that no record derives is truth only
        return None, card.get("kind") != "spell", "no_object"
    err, unit, hp = best
    if err > NEAREST_MAX_ERROR_PERCENT:
        return None, False, f"unknown_object (nearest {unit} {hp} at level {level}, {err}% off)"
    return unit, unit in own, "nearest"


_COPY_HP: list[int] = []


def copy_hitpoints() -> int:
    """A copy's hitpoints (calibration spells.CLONE_HITPOINTS), read once."""
    if not _COPY_HP:
        with open(CALIBRATION, encoding="utf-8") as fh:
            _COPY_HP.append(json.load(fh)["spells"]["CLONE_HITPOINTS"]["value"]["hitpoints"])
    return _COPY_HP[0]


CARDLESS_UNIT = "cardless_unit"


def buff_spawn_unit(doc: dict, level: int, max_hp: int) -> str | None:
    """The buff death spawn whose hitpoints at `level`, on its rarity's ladder, are `max_hp`; None when none or two."""
    units = doc.get("units") or {}
    names = sorted({(b.get("death_spawn") or {}).get("character") for b in (doc.get("buffs") or {}).values()} - {None})
    hits = []
    for n in names:
        u = units.get(n) or {}
        r = (doc.get("rarities") or {}).get(u.get("rarity")) or {}
        table, base = r.get("multiplier_percent_by_level") or [], u.get("hitpoints")
        ix = level - (r.get("relative_level", 0) + 1)
        if base is not None and 0 <= ix < len(table) and base * table[ix] // 100 == max_hp:
            hits.append(n)
    return hits[0] if len(hits) == 1 else None


def fnv1a64(data: bytes) -> str:
    """FNV-1a 64 as 16 hex digits (the harness computes the same, `harness.rs fnv1a64`)."""
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


# ---------------------------------------------------------------------------
# capture reading


def read_capture(path: str):
    header = None
    frames = []
    with gzip.open(path, "rt", encoding="utf-8") as fh:
        for line in fh:
            d = json.loads(line)
            if d.get("record") == "header":
                header = d
            elif d.get("record") == "frame":
                frames.append(d["state"])
    return header, frames


#: `relabel_late_reads`: a walking unit's step into a frame this many times its step out of it votes that the frame was
#: read a tick late; units that step less than LATE_READ_MIN_STEP on either leg do not vote. A frame is relabelled when
#: at least LATE_READ_MIN_VOTES units, and LATE_READ_SHARE of the voters, vote so.
LATE_READ_RATIO = 1.6
LATE_READ_MIN_STEP = 20
LATE_READ_MIN_VOTES = 3
LATE_READ_SHARE = 0.6


def relabel_late_reads(frames: list[dict]) -> list[list[int]]:
    """A FRAME READ A TICK LATE is relabelled to the tick its contents show; returns [[label, new tick], ...].

    A capture can read a frame after the next tick's update has begun, so the frame carries tick t's label and tick
    t + 1's positions (and any unit that tick creates). It shows as a frame one tick after the one before it whose
    walking units have moved two ticks' worth, followed by a frame two ticks later whose units have moved one tick's
    worth; a correctly labelled frame there gives the reverse (about 1 : 2). 20260918-134739-B, frame 253 of frames
    252, 253, 255: its Skeletons and Goblins stepped 178-363 into it and 89-161 out of it, and its Ice Golem, first
    seen on it, is created on 254 by the battle's other seat and by its own deploy clock. Over the 16.402 corpus 12 of
    the 5,776 frames with that spacing are flagged. The frame keeps its contents and takes tick + 1, which the next
    frame (two ticks on) leaves free."""
    out: list[list[int]] = []
    for i in range(1, len(frames) - 1):
        t0, t1, t2 = frames[i - 1]["tick"], frames[i]["tick"], frames[i + 1]["tick"]
        if t1 - t0 != 1 or t2 - t1 != 2:
            continue
        pts = [{e.get("id"): (e["x"], e["y"]) for e in (frames[j].get("entities") or [])} for j in (i - 1, i, i + 1)]
        votes = late = 0
        for k in set(pts[0]) & set(pts[1]) & set(pts[2]):
            s_in, s_out = math.dist(pts[0][k], pts[1][k]), math.dist(pts[1][k], pts[2][k])
            if s_in < LATE_READ_MIN_STEP or s_out < LATE_READ_MIN_STEP:
                continue
            votes += 1
            late += s_in >= LATE_READ_RATIO * s_out
        if late >= LATE_READ_MIN_VOTES and late >= LATE_READ_SHARE * votes:
            frames[i]["tick"] = t1 + 1
            out.append([t1, t1 + 1])
    return out


def dedupe(frames):
    """First frame per tick wins; frames must come in non-decreasing tick order."""
    out, seen, dup, back = [], set(), 0, 0
    last = -1
    for f in frames:
        t = f["tick"]
        if t in seen:
            dup += 1
            continue
        if t < last:
            back += 1
            continue
        seen.add(t)
        out.append(f)
        last = t
    return out, dup, back


#: A key that starts at most this many ticks after another of the same side, card and
#: kind ended is the same unit re-keyed (merge_rekeyed), if the rest also agrees.
REKEY_MAX_TICKS = 2
#: ... and within this distance PER ELAPSED TICK, native: one unit step (a Skeleton moves 90
#: a tick) with room; a dropped frame between the two keys doubles it (010218-A.b1: 178 over
#: 2 ticks), still far short of where a spawner puts a new unit.
REKEY_STEP_PER_TICK = 100


#: A truth unit seen again after a gap farther than this (native per elapsed tick) from where it was last seen is
#: another unit under the same key: no walk, charge, dash, knockback or hook-drag step comes near it (the Fisherman's
#: drag, the fastest, takes 510 a tick; the reused key of 005517-A jumped 1,307 a tick). A gap is a tick the key is not
#: seen on (a frame without it, or a frame the capture missed).
REUSE_REACH_PER_TICK = 1000


def split_reused_keys(ents: dict, per_tick_rows: list, ticks: list[int]) -> list[list[int]]:
    """Split a truth key that names TWO units. The capture can hand a new unit the key of one that is gone:
    20260920-005517-A's key 22, a Tombstone's Skeleton last seen on 938 at (13690, 8449), is seen again on 953 at
    (12457, 28019), 19,609 away, a fresh Skeleton beside a Tombstone at the other end of the arena. One entity then
    reads as a unit that died in the engine and lives on in the truth. A key seen again after a gap farther than
    REUSE_REACH_PER_TICK per elapsed tick from its last point is split there: the later rows move to a new key (above
    every key in use), the new entity takes the old one's side, card, kind, level and max hp with no creation point,
    and every target naming the old key from that frame on names the new one. Returns [old key, new key, tick] per
    split; the fixture records them."""
    splits: list[list[int]] = []
    next_key = max(ents) + 1 if ents else 1
    todo = sorted(ents.values(), key=lambda e: e["key"])
    while todo:
        e = todo.pop(0)
        last = None
        for fi in range(e["first_index"], e["last_index"] + 1):
            r = per_tick_rows[fi].get(e["key"])
            if r is None:
                continue
            if last is not None and ticks[fi] - ticks[last] > 1:
                ra = per_tick_rows[last][e["key"]]
                if math.hypot(r[0] - ra[0], r[1] - ra[1]) > REUSE_REACH_PER_TICK * (ticks[fi] - ticks[last]):
                    nk = next_key
                    next_key += 1
                    frames = 0
                    for fj in range(fi, e["last_index"] + 1):
                        row = per_tick_rows[fj].pop(e["key"], None)
                        if row is not None:
                            per_tick_rows[fj][nk] = row
                            frames += 1
                    new = dict(e, key=nk, first_index=fi, frames=frames, x0=r[0], y0=r[1], c0=None,
                               states=[x for x in e.get("states", []) if x[0] >= fi],
                               positions=[x for x in e.get("positions", []) if x[0] >= fi])
                    e["last_index"] = last
                    e["frames"] -= frames
                    e["states"] = [x for x in e.get("states", []) if x[0] < fi]
                    e["positions"] = [x for x in e.get("positions", []) if x[0] < fi]
                    ents[nk] = new
                    for fj in range(fi, len(per_tick_rows)):
                        for k2, row in per_tick_rows[fj].items():
                            if row[3] == e["key"]:
                                per_tick_rows[fj][k2] = (*row[:3], nk, *row[4:])
                    splits.append([e["key"], nk, ticks[fi]])
                    todo.append(new)
                    break
            last = fi
    return splits


def merge_rekeyed(ents: dict, per_tick_rows: list, ticks: list[int]) -> list[list[int]]:
    """Fold a truth unit the capture gave a NEW KEY mid-life back into one entity.

    Key B is key A re-keyed when B starts 1..REKEY_MAX_TICKS ticks after A's last frame,
    on the same side with the same card, kind and max hp, within REKEY_STEP_PER_TICK per
    elapsed tick of A's
    last position, with A's last hp and A's last behaviour state -- the last is what a
    fresh emission beside a dying unit cannot match -- and A is the ONLY such key. B's
    rows move under A's key, every target that named B names A, and B is gone. Returns
    [kept key, merged key, tick] per merge; the fixture records them.
    """
    merges: list[list[int]] = []
    for b in sorted(list(ents.values()), key=lambda e: (e["first_index"], e["key"])):
        if b["key"] not in ents or b["first_index"] == 0:
            continue
        rb = per_tick_rows[b["first_index"]].get(b["key"])
        if rb is None:
            continue
        found = []
        for a in ents.values():
            if a is b or a["last_index"] >= b["first_index"]:
                continue
            same = ("side", "card_id", "kind_first", "max_hp")
            if any(a[f] != b[f] for f in same):
                continue
            gap = ticks[b["first_index"]] - ticks[a["last_index"]]
            if not 1 <= gap <= REKEY_MAX_TICKS:
                continue
            ra = per_tick_rows[a["last_index"]].get(a["key"])
            if ra is None or ra[2] != rb[2] or ra[5] != rb[5]:
                continue
            if math.hypot(ra[0] - rb[0], ra[1] - rb[1]) > REKEY_STEP_PER_TICK * gap:
                continue
            found.append(a)
        if len(found) != 1:
            continue
        a = found[0]
        for fi in range(b["first_index"], b["last_index"] + 1):
            row = per_tick_rows[fi].pop(b["key"], None)
            if row is not None:
                per_tick_rows[fi][a["key"]] = row
        a["last_index"] = b["last_index"]
        a["frames"] += b["frames"]
        a.setdefault("states", []).extend(b.get("states", []))
        a.setdefault("positions", []).extend(b.get("positions", []))
        del ents[b["key"]]
        merges.append([a["key"], b["key"], ticks[b["first_index"]]])
    if merges:
        remap = {bk: ak for ak, bk, _ in merges}
        for rows in per_tick_rows:
            for k, row in rows.items():
                if row[3] in remap:
                    rows[k] = (*row[:3], remap[row[3]], *row[4:])
    return merges


#: THE CONVERTER'S RE-KEY (module doc, A FRAME GAP RE-KEYS THE BOARD): the converter keys an entity by its (pointer,
#: card) track and gives the track a new key when it was last seen more than 20 ticks before (its guard against a freed
#: pointer taken by a new unit). A capture frame gap longer than that re-keys every entity on the board at once, the
#: crown towers too. A unit seen again after the gap is rejoined when it stands within its reach of its last point:
#: its walk speed (twice it for a charger) x REJOIN_SPEED_SLACK over the gap (crowds push: a skeleton of speed 90 made
#: 100 a tick across one), plus REJOIN_BURST_NATIVE (one knockback), plus REJOIN_DASH_NATIVE for a unit that dashes or
#: jumps. A card -1 unit (a crown tower, a buff's death spawn) walks at most REJOIN_FALLBACK_SPEED, the table's fastest
#: walk. Live, ob10: 29 such gaps of 21 to 121 ticks in 27 captures; 290 of their 291 survivors rejoin (the nearest at
#: 0.73 of its reach), and the one refused is a freed pointer reused 11,596 away (1.17 x its reach).
REJOIN_SPEED_SLACK = 1.3
REJOIN_BURST_NATIVE = 1000
REJOIN_DASH_NATIVE = 8000
REJOIN_FALLBACK_SPEED = 120


def rejoin_reach(doc: dict, card: dict | None, level: int, max_hp: int, gap: int) -> int:
    """How far, native, a unit of `card` (at `level`, `max_hp`) can stand from its last point after `gap` ticks unseen
    (THE CONVERTER'S RE-KEY above)."""
    unit = classify_unit(doc, card, level, max_hp)[0] if card is not None else None
    u = (doc.get("units") or {}).get(unit) or {}
    if not u and card is not None and unit == (card.get("summon_character") or card.get("name")):
        u = card
    speed = u.get("speed") if u.get("speed") is not None else REJOIN_FALLBACK_SPEED
    if u.get("charge"):
        speed *= 2
    burst = REJOIN_BURST_NATIVE + (REJOIN_DASH_NATIVE if (u.get("dash") or u.get("jump")) else 0)
    return int(speed * REJOIN_SPEED_SLACK * gap) + burst


def rejoin_gap_rekeys(ents: dict, per_tick_rows: list, ticks: list[int], reach) -> list[list[int]]:
    """Fold a unit the converter RE-KEYED ACROSS A FRAME GAP back into one entity (THE CONVERTER'S RE-KEY above).

    Key B is key A re-keyed when B is first seen on the frame after A's last, under A's pointer (`ptr`, the capture's
    id) and card id, with A's side, level and max hp, within `reach(A, gap)` of A's last point. No hp or state test: a
    unit can be healed or change state inside the gap (live: 1 of 291 healed, 34 of 335 changed state). B's rows move
    under A's key, so a crown tower keeps the first frame's key (the harness finds a tower by it), every target that
    named B names A, and B is gone. Returns [kept key, merged key, tick] per rejoin; the fixture records them."""
    out: list[list[int]] = []
    last_on: dict[int, list[dict]] = defaultdict(list)
    for a in ents.values():
        last_on[a["last_index"]].append(a)
    for b in sorted(list(ents.values()), key=lambda e: (e["first_index"], e["key"])):
        fi = b["first_index"]
        if fi == 0 or b["key"] not in ents or b.get("ptr") is None:
            continue
        a = next(
            (x for x in last_on.get(fi - 1, []) if x is not b and x["key"] in ents and x.get("ptr") == b["ptr"]
             and x["card_id"] == b["card_id"]),
            None,
        )
        if a is None or any(a[f] != b[f] for f in ("side", "level", "max_hp")):
            continue
        ra, rb = per_tick_rows[fi - 1].get(a["key"]), per_tick_rows[fi].get(b["key"])
        if ra is None or rb is None:
            continue
        if math.hypot(ra[0] - rb[0], ra[1] - rb[1]) > reach(a, ticks[fi] - ticks[fi - 1]):
            continue
        for fj in range(fi, b["last_index"] + 1):
            row = per_tick_rows[fj].pop(b["key"], None)
            if row is not None:
                per_tick_rows[fj][a["key"]] = row
        last_on[a["last_index"]].remove(a)
        a["last_index"] = b["last_index"]
        last_on[a["last_index"]].append(a)
        a["frames"] += b["frames"]
        a.setdefault("states", []).extend(b.get("states", []))
        a.setdefault("positions", []).extend(b.get("positions", []))
        del ents[b["key"]]
        out.append([a["key"], b["key"], ticks[fi]])
    if out:
        remap = {bk: ak for ak, bk, _ in out}
        for rows in per_tick_rows:
            for k, row in rows.items():
                if row[3] in remap:
                    rows[k] = (*row[:3], remap[row[3]], *row[4:])
    return out


def spawn_tick_bounds(ticks: list[int], first_index: int) -> tuple[int, int]:
    """(previous frame tick + 1, first-seen tick): where the spawn can lie."""
    lo = ticks[first_index - 1] + 1 if first_index > 0 else ticks[first_index]
    return lo, ticks[first_index]


def first_step_spawn_tick(
    ticks: list[int], positions: list[tuple[int, int, int]], d: int
) -> int | None:
    """The spawn tick the FIRST STEP pins, or None: a single unit steps first on spawn
    + DeployTime / 50 (movement.DEPLOY_TIMING; 432 of 432 gap-free single-unit spawns
    of the corpus that stepped at all), so when the first frame off the spawn
    point (t_m) follows a seen frame still on it (t_m - 1), the spawn is t_m - d. When
    frames were missed between the last frame on the point and t_m, the steps taken
    by t_m are counted from the unit's own per-tick displacement on the NEXT seen
    frame (a fresh walk is straight and uniform): k steps within a quarter step of
    k x that displacement, 1 <= k <= the gap, put the first step at t_m - (k - 1). Not
    read for formation members: the game's separation pushes them off their point
    while they still deploy. `positions` = [(frame index, x, y), ...] for the member."""
    if d < 1 or not positions:
        return None
    _, x0, y0 = positions[0]
    for k in range(1, len(positions)):
        fi, x, y = positions[k]
        if (x, y) == (x0, y0):
            continue
        pfi = positions[k - 1][0]
        gap = ticks[fi] - ticks[pfi]
        if gap == 1:
            return ticks[fi] - d
        if k + 1 >= len(positions):
            return None
        nfi, nx, ny = positions[k + 1]
        dt = ticks[nfi] - ticks[fi]
        if not 1 <= dt <= 3:
            return None
        per_tick = math.hypot(nx - x, ny - y) / dt
        d0 = math.hypot(x - x0, y - y0)
        if per_tick <= 0:
            return None
        steps = round(d0 / per_tick)
        if 1 <= steps <= gap and abs(d0 - steps * per_tick) <= per_tick / 4:
            return ticks[fi] - (steps - 1) - d
        return None
    return None


def refine_spawn_tick(
    ticks: list[int],
    first_index: int,
    states: list[tuple[int, int]],
    deploy_ms: int | None,
    tick_ms: int = 50,
    positions: list[tuple[int, int, int]] | None = None,
    tap_tick: int | None = None,
) -> tuple[int, int, str]:
    """(spawn tick, first-seen tick, evidence) from the frame gap, the deploy-end
    transition and -- for a single unit, `positions` given -- the first step.
    `states` = [(frame index, behavior_state), ...] for one member. `tap_tick`: the
    play's logged tap, which lets a unit first seen out of its deploy end its deploy on
    its first frame after a gap shorter than its deploy (module doc, A UNIT FIRST SEEN
    OUT OF ITS DEPLOY)."""
    lo, hi = spawn_tick_bounds(ticks, first_index)
    if lo == hi:
        return hi, hi, "exact"
    d = (deploy_ms or 0) // tick_ms
    if d >= 1 and states and states[0][1] == 4:
        tr = next((k for k, (_, st) in enumerate(states) if st != 4), None)
        if tr is not None and tr > 0:
            t0, t1 = ticks[states[tr - 1][0]], ticks[states[tr][0]]
            a, b = t0 + 1 - (d - 1), t1 - (d - 1)
            lo2, hi2 = max(lo, a), min(hi, b)
            if lo2 <= hi2:
                if lo2 == hi2:
                    return hi2, hi, "exact (deploy-end transition)"
                step = first_step_spawn_tick(ticks, positions or [], d)
                if step is not None and lo2 <= step <= hi2:
                    return step, hi, f"exact (first step, in the transition range [{lo2}, {hi2}])"
                return lo2, hi, f"range [{lo2}, {hi2}] (deploy-end transition), earliest used"
            return (
                hi,
                hi,
                f"first-seen tick: the deploy-end transition [{a}, {b}] contradicts the frame gap"
                f" [{lo}, {hi}]",
            )
    if d >= 1 and states and states[0][1] not in (4, STATE_STAGGER_WAIT):
        # A UNIT FIRST SEEN OUT OF ITS DEPLOY (module doc): its deploy ends on its first frame, where it stands
        if hi - d >= lo:
            return hi - d, hi, f"range [{lo}, {hi}] (frame gap), first seen out of its deploy: its deploy ends on {hi}"
        if tap_tick is not None and tap_tick <= hi - d:
            # a gap shorter than its deploy: the frames before it did not show it, as its tap says
            return hi - d, hi, (
                f"range [{lo}, {hi}] (frame gap), first seen out of its deploy after frames that did not show it"
                f" (tapped on {tap_tick}): its deploy ends on {hi}"
            )
    return lo, hi, f"range [{lo}, {hi}] (frame gap, no transition seen), earliest used"


#: The behavior_state of a summon member still waiting out its deploy stagger (entity kind 12); it
#: turns 4 when its own deploy starts.
STATE_STAGGER_WAIT = 11


def deploy_end(ticks: list[int], states: list[tuple[int, int]]) -> tuple[int, int] | None:
    """(t0, t1) of one member's deploy-end transition, or None when the capture does not show it:
    t0 the last frame of its first behavior_state-4 run, t1 the frame after it."""
    for k in range(1, len(states)):
        if states[k - 1][1] == 4 and states[k][1] != 4:
            return ticks[states[k - 1][0]], ticks[states[k][0]]
    return None


def shown_late_spawn(
    ticks: list[int],
    first_index: int,
    member_states: list[list[tuple[int, int]]],
    deploy_ms: int | None,
    stagger_ms: int | None = None,
    tick_ms: int = 50,
) -> tuple[int, str] | None:
    """(spawn tick, evidence) when the capture showed a deploy group LATE, else None.

    A capture can show a group some ticks after the tick its own deploy timers say it was
    spawned. The frame gap then bounds when the capture first SHOWED the group, not when it
    was spawned, and the deploy-end transition is the only clock left. Client 16.402, both
    seats of 20260920-010218: side 1's Goblins (tapped on 545) are first shown on 572 by
    seat B, with no frame missed, and on 577 by seat A (576 missed). Seat A shows their
    deploys end on 588, 592, 596 and 600: 19 ticks after a spawn on 569, plus the card's
    200 ms stagger per member. Seat B shows the same ends, the first across a missed frame
    (587, then 589).

    The group's first deploy end (a member first seen in state 4) gives the spawn range
    [t0 + 1 - (d - 1), t1 - (d - 1)], as in refine_spawn_tick. Only when that range lies
    wholly BEFORE the frame gap's range was the group shown late. The other members narrow
    a range left by a missed frame: in the order their deploys end, member r ends
    r x stagger ticks after the first. They are used only where every one of them agrees.
    """
    d = (deploy_ms or 0) // tick_ms
    if d < 1:
        return None
    lo, hi = spawn_tick_bounds(ticks, first_index)
    ends = []
    for states in member_states:
        if not states or states[0][1] not in (4, STATE_STAGGER_WAIT):
            continue
        end = deploy_end(ticks, states)
        if end is not None:
            ends.append((end[1], end[0], states[0][1]))
    if not ends:
        return None
    ends.sort()
    t1, t0, first_state = ends[0]
    if first_state != 4:
        return None
    a, b = t0 + 1 - (d - 1), t1 - (d - 1)
    if b >= lo:
        return None
    s = (stagger_ms or 0) // tick_ms
    na, nb = a, b
    for r, (u1, u0, _) in enumerate(ends):
        na, nb = max(na, u0 + 1 - (d - 1) - r * s), min(nb, u1 - (d - 1) - r * s)
    if na <= nb:
        a, b = na, nb
    shown = f"the capture shows the group from {hi}, {hi - b} tick(s) after it"
    if a == b:
        return b, f"exact (deploy-end transition; {shown})"
    return b, f"range [{a}, {b}] (deploy-end transition; {shown}), latest used"


def path_cell(index: int, rotate: bool) -> list:
    """One published `path_nodes` index as a `[col, row]` cell, rotated with the arena.

    Module level and not a closure because NO CAPTURE IN THE CORPUS ROTATES -- 0 of 75 on
    2026-09-22 -- so this branch cannot be validated against data and a unit test is the only
    instrument there is. The property the test pins is the one that makes the cells agree with
    the positions: a cell centre is at `500c + 250`, and `pos_of` maps it to
    `NATIVE_W - 500c - 250 = 500(CELL_COLS-1-c) + 250`, which is exactly the centre of the
    mirrored cell. The identity is therefore exact for centres, with no boundary case.
    """
    col, row = index % CELL_COLS, index // CELL_COLS
    if rotate:
        col, row = CELL_COLS - 1 - col, CELL_ROWS - 1 - row
    return [col, row]


def arena_point(x: int, y: int, rotate: bool) -> list[int]:
    """A native point in the fixture's frame: itself, or turned 180 degrees about the arena's
    centre when the capture is rotated (module doc, THE SIDE CONVENTION). Every published
    position goes through here, entity and spell alike, so the two cannot disagree."""
    return [NATIVE_W - x, NATIVE_H - y] if rotate else [x, y]


def attack_timers(e: dict) -> tuple:
    """The entity's four attack-timer columns (module doc, ATTACK TIMERS); a field the
    capture lacks is null. The validity flag is published as 0/1."""
    valid = e.get("attack_component_valid")
    return (
        e.get("attack_progress_ms"),
        e.get("attack_load_timer_ms"),
        e.get("event_timer_ms"),
        None if valid is None else int(bool(valid)),
    )


def elixir_columns(frames: list[dict]) -> dict | None:
    """`truth.elixir_raw` over these frames (module doc, ELIXIR), or None when no frame
    carries `elixir_raw`. The capture's pair is indexed by its own sides, and the fixture
    keeps the capture's sides even when it turns the arena (module doc, THE SIDE
    CONVENTION), so it needs no transform."""
    if not any("elixir_raw" in f for f in frames):
        return None
    out = {}
    for s in (0, 1):
        vals = []
        for f in frames:
            pair = f.get("elixir_raw")
            v = pair[s] if isinstance(pair, list) and len(pair) == 2 else None
            vals.append(v if isinstance(v, int) and not isinstance(v, bool) else None)
        out[str(s)] = rle(vals)
    return out


def battle_rates(frames: list[dict]) -> dict:
    """THE BATTLE'S RATES (module doc, GAME MODE), measured on the pairs of frames one tick apart: the units' rate
    (`attack_progress_ms` steps of entities in behavior_state 2 on both frames, buildings and troops) and the elixir
    regeneration per tick by section (one-tick rises below the cap, of either side, that are not grants)."""
    steps: Counter = Counter()
    runs: list[list[int]] = []  # [first tick, rise, count]
    for i in range(1, len(frames)):
        a, b = frames[i - 1], frames[i]
        if b["tick"] - a["tick"] != 1:
            continue
        before = {e["generation_key"]: e for e in a.get("entities") or []}
        for e in b.get("entities") or []:
            p = before.get(e["generation_key"])
            if p is None or p.get("behavior_state") != 2 or e.get("behavior_state") != 2:
                continue
            p0, p1 = p.get("attack_progress_ms"), e.get("attack_progress_ms")
            if isinstance(p0, int) and isinstance(p1, int) and 0 < p1 - p0 <= 4 * ATTACK_STEP_AT_100:
                steps[p1 - p0] += 1
        pa, pb = a.get("elixir_raw"), b.get("elixir_raw")
        if not (isinstance(pa, list) and isinstance(pb, list) and len(pa) == len(pb) == 2):
            continue
        for s in (0, 1):
            if not (isinstance(pa[s], int) and isinstance(pb[s], int)):
                continue
            d = pb[s] - pa[s]
            if not 0 < d <= ELIXIR_REGEN_STEP_MAX or pb[s] >= 10 * ELIXIR_UNIT:
                continue
            if runs and abs(runs[-1][1] - d) <= ELIXIR_STEP_SLACK:
                runs[-1][2] += 1
            else:
                runs.append([b["tick"], d, 1])
    sections: list[list[int]] = []
    for tick, d, n in runs:
        if n >= ELIXIR_SECTION_MIN_STEPS and not (sections and abs(sections[-1][1] - d) <= ELIXIR_STEP_SLACK):
            sections.append([tick, d])
    n = sum(steps.values())
    modal = steps.most_common(1)[0][0] if steps else None
    rate = round(100 * modal / ATTACK_STEP_AT_100) if modal is not None and n >= UNIT_RATE_MIN_STEPS else None
    return {
        "unit_rate_percent": rate,
        "attack_steps": {"modal": modal, "modal_count": steps[modal] if modal is not None else 0,
                         f"at_{ATTACK_STEP_AT_100}": steps[ATTACK_STEP_AT_100], "all": n},
        "global_buff": GLOBAL_BUFF_BY_UNIT_RATE.get(rate) if rate not in (None, 100) else None,
        "elixir_per_tick": sections,
    }


def snap_troop_tap(native: list) -> list:
    """A troop tap's native point as the game places it. A log's `requested` tile is almost
    always a tile centre (x.5 -> ...500); one on a tile BOUNDARY on x (9.0 -> 9000, the centre
    line) goes to the tile on its right, +x (a troop tapped at x = 9000 stands at 9500 in the
    recordings; a spell breaks the same tie the other way, which is why this is for troops).
    Measured on 240 troop taps of the corpus, one of which is on the boundary: 002736's Royal
    Hogs at (9000, 12500), which started ~500 left of where the game put them."""
    x, y = int(native[0]), int(native[1])
    if x % 1000 == 0:
        x += 500
    return [x, y]


def nominal_offsets(doc: dict) -> dict[tuple[str, int], list[tuple[int, int]]]:
    """(card, side) -> the member offsets from the tap that a formation measurement shows (FORMATIONS' format).

    Read from its `tap_tile` groups whose members stand centred on the tap (NOMINAL_CENTRED_NATIVE), both lanes pooled.
    Each side also takes the other side's offsets turned a half-turn: the ring is one ring in its owner's frame, less
    the one-unit ground deploy point (formation.GROUND_DEPLOY_POINT). In the committed measurement side 0's Skeletons
    stand at (-1, 807) and (+-699, -403) from their tap and side 1's at (-1, -808) and (+-699, 402)."""
    out: dict[tuple[str, int], set[tuple[int, int]]] = defaultdict(set)
    for g in doc.get("groups", []):
        offs = [tuple(m["offset"]) for m in g.get("members", [])]
        if g.get("source") != "tap_tile" or not offs:
            continue
        reach = NOMINAL_CENTRED_NATIVE * len(offs)
        if abs(sum(o[0] for o in offs)) > reach or abs(sum(o[1] for o in offs)) > reach:
            continue
        for ox, oy in offs:
            out[(g["card"], g["side"])].add((ox, oy))
            out[(g["card"], 1 - g["side"])].add((-ox, -oy))
    return {k: sorted(v) for k, v in out.items()}


def layout_offsets(card: dict, side: int, x: int) -> list[tuple[int, int]]:
    """A TWO-PART PLAY'S offsets from its tap, from the card's own layout (module doc, RECOVERED TILE): a card with one
    first summon and one second summon at a SummonRadius and SummonWidth (the Goblinstein: its Doctor 3500 behind its
    Monster and 1000 toward the centre line) lays the first on the tap and the second behind it in its owner's frame
    (side 1's turned a half-turn), toward the arena's centre line from the first summon's point `x`. [] for every
    other card."""
    second = card.get("second_summon") or {}
    r, w = card.get("summon_radius_milli"), card.get("summon_width_milli")
    if card.get("count") != 1 or second.get("count") != 1 or not r or not w:
        return []
    behind = -r if side == 0 else r
    toward = abs(w) if x < ARENA_W_NATIVE // 2 else -abs(w)
    return [(0, 0), (toward, behind)]


def load_nominal_offsets(path: str = FORMATIONS) -> dict[tuple[str, int], list[tuple[int, int]]]:
    """nominal_offsets() of the committed formation measurement. Refuses when it is absent: without it every group with
    no tap would silently stay at its centroid."""
    if not os.path.exists(path):
        raise SystemExit(
            f"{path} is absent, so no deploy group can be placed on its recovered tile"
            " (python tools/make_formation_fixture.py writes it)"
        )
    with open(path, encoding="utf-8") as fh:
        return nominal_offsets(json.load(fh))


def scaled_nominal_offsets(
    nominal: dict[tuple[str, int], list[tuple[int, int]]], cards_by_name: dict, measured_cards: dict | None = None
) -> dict[tuple[str, int], list[tuple[int, int]]]:
    """`nominal` with each card's offsets scaled from the SummonRadius of the table the measurement ran
    (FORMATIONS_TABLE; `measured_cards` = its cards by name) to the one in `cards_by_name` (module doc, RECOVERED
    TILE: A RING MEASURED ON ANOTHER TABLE). A card whose radius is the same, or unknown on either table, keeps its
    offsets."""
    if measured_cards is None:
        path = os.path.join(ROOT, "data", "derived", TABLES[FORMATIONS_TABLE][0])
        measured_cards = {}
        if os.path.exists(path):
            with open(path, encoding="utf-8") as fh:
                measured_cards = {c["name"]: c for c in json.load(fh).get("cards") or []}
    out = {}
    for (card, side), offs in nominal.items():
        r0 = (measured_cards.get(card) or {}).get("summon_radius_milli")
        r1 = (cards_by_name.get(card) or {}).get("summon_radius_milli")
        if r0 and r1 and r0 != r1:
            offs = sorted({(round(ox * r1 / r0), round(oy * r1 / r0)) for ox, oy in offs})
        out[(card, side)] = offs
    return out


def recovered_tile(
    points: list[tuple[int, int]], offsets: list[tuple[int, int]]
) -> tuple[list[int] | None, str]:
    """The tile centre a deploy group's members agree it was laid around, and why; or None and why not (module doc,
    RECOVERED TILE).

    `points` are the members' creation points, `offsets` the card's nominal offsets for the side. A candidate is a tile
    centre that a point minus an offset lands on, within RECOVER_TOLERANCE on both axes. Per candidate, a member is ON
    it when its offset from the centre matches a nominal offset on both axes, and CLAMPED when on one axis only (the
    game's clamps each move a member along one axis). The candidate with the most members on it is taken when no other
    candidate has as many, and either two or more members are on it, or one is and every other member is clamped."""
    n = len(points)
    if not offsets:
        return None, "no nominal offsets for this card and side"
    tol = RECOVER_TOLERANCE

    def centre(v: int) -> int | None:
        c = (v // TILE_NATIVE) * TILE_NATIVE + TILE_NATIVE // 2
        return c if abs(v - c) <= tol else None

    candidates = set()
    for x, y in points:
        for ox, oy in offsets:
            cx, cy = centre(x - ox), centre(y - oy)
            if cx is not None and cy is not None:
                candidates.add((cx, cy))
    if not candidates:
        return None, "no member's creation point is a nominal offset from a tile centre"
    scored = []
    for cx, cy in candidates:
        on = clamped = 0
        for x, y in points:
            dx, dy = x - cx, y - cy
            if any(abs(dx - ox) <= tol and abs(dy - oy) <= tol for ox, oy in offsets):
                on += 1
            elif any(abs(dx - ox) <= tol or abs(dy - oy) <= tol for ox, oy in offsets):
                clamped += 1
        scored.append((on, clamped, (cx, cy)))
    scored.sort(key=lambda s: (-s[0], -s[1], s[2]))
    on, clamped, (cx, cy) = scored[0]
    tied = [s[2] for s in scored if s[0] == on]
    tie = ""
    if len(tied) > 1:
        # A TIE IS BROKEN BY THE TAP POINT (module doc): a member laid on the tap's own point (a zero offset) was never
        # clamped, so the tied candidate it stands on is the one
        on_tap = []
        if any(abs(ox) <= tol and abs(oy) <= tol for ox, oy in offsets):
            on_tap = [s for s in scored if s[0] == on and any(abs(x - s[2][0]) <= tol and abs(y - s[2][1]) <= tol
                                                              for x, y in points)]
        if len(on_tap) != 1:
            return None, f"{len(tied)} tile centres tie with {on} of {n} members on a nominal offset: {sorted(tied)}"
        on, clamped, (cx, cy) = on_tap[0]
        tie = f"; {len(tied)} tile centres tied, a member stands on this one's tap point"
    if on >= 2 or (on == 1 and clamped == n - 1):
        return [cx, cy], f"{on} of {n} members on a nominal offset from it, {clamped} clamped on one axis{tie}"
    return None, f"the best tile centre ({cx}, {cy}) has {on} of {n} members on a nominal offset, {clamped} on one axis"


def members_tile(
    members: list[dict], name: str, side: int, nominal: dict, cards_by_name: dict
) -> tuple[list[int] | None, str]:
    """The tile a deploy group's members agree it was laid around, read at their creation points (`c0`), and why; or
    None and why not (module doc, RECOVERED TILE): the card's nominal offsets for the side, else a two-part play's own
    layout (`layout_offsets`, from its first summon's point), else its ring's laid point (`laid_tile`)."""
    points = [tuple(e["c0"]) for e in members]
    card_row = cards_by_name.get(name) or {}
    offsets = nominal.get((name, side))
    if not offsets:
        # a two-part play the measurement lacks: its card's layout, from its first summon's point
        first = [e for e in members if e.get("unit") == card_row.get("summon_character")]
        offsets = layout_offsets(card_row, side, first[0]["c0"][0]) if len(first) == 1 else []
    tile, why = recovered_tile(points, offsets)
    if tile is not None and not nominal.get((name, side)):
        why += " (the card's layout: no measured group)"
    if tile is None and why == "no nominal offsets for this card and side":
        tile, laid_why = laid_tile(points, side, bool(card_row.get("flying_height")))
        why += "; " + laid_why
    return tile, why


def tap_offset(
    members: list[dict], name: str, side: int, nominal: dict, cards_by_name: dict, tap: list, centroid: tuple
) -> tuple[int, int] | None:
    """How far a tapped group's first-frame `centroid` stands from where its tap would centre it: the tap plus the mean
    of the card's nominal offsets (or of a two-part play's layout); None for a card with neither (a line, the Royal
    Recruits, whose centroid the game's own clamp moves off the tap)."""
    card_row = cards_by_name.get(name) or {}
    offsets = nominal.get((name, side))
    if not offsets:
        first = [e for e in members if e.get("unit") == card_row.get("summon_character")]
        offsets = layout_offsets(card_row, side, first[0]["x0"]) if len(first) == 1 else []
    if not offsets:
        return None
    mx = sum(o[0] for o in offsets) / len(offsets)
    my = sum(o[1] for o in offsets) / len(offsets)
    return int(centroid[0] - tap[0] - mx), int(centroid[1] - tap[1] - my)


def laid_tile(points: list[tuple[int, int]], side: int, flying: bool) -> tuple[list[int] | None, str]:
    """The tile centre a group's ring was laid around, read from its members' creation points, and why; or None and
    why not (module doc, RECOVERED TILE, its last paragraph). The exact mean of `points` is the ring's laid point; a
    ground ring's laid point is its tile centre one native unit lower in x on the arena's left half and in y for side 1
    (formation.GROUND_DEPLOY_POINT), a flying ring's the tile centre. The tile is taken when the mean sits within
    RECOVER_TOLERANCE of its laid point on both axes."""
    n = len(points)
    mx, my = sum(p[0] for p in points) / n, sum(p[1] for p in points) / n
    half = ARENA_W_NATIVE // 2
    for tx in {int(mx // TILE_NATIVE) * TILE_NATIVE + TILE_NATIVE // 2 + d for d in (-TILE_NATIVE, 0, TILE_NATIVE)}:
        for ty in {int(my // TILE_NATIVE) * TILE_NATIVE + TILE_NATIVE // 2 + d for d in (-TILE_NATIVE, 0, TILE_NATIVE)}:
            lx = tx - (1 if tx < half and not flying else 0)
            ly = ty - (1 if side == 1 and not flying else 0)
            if abs(mx - lx) <= RECOVER_TOLERANCE and abs(my - ly) <= RECOVER_TOLERANCE:
                return [tx, ty], f"the members' mean ({mx:g}, {my:g}) is the laid point ({lx}, {ly}) of this tile"
    return None, f"the members' mean ({mx:g}, {my:g}) is no tile centre's laid point"


def late_single_point(c0: tuple[int, int], side: int, flying: bool, late_ticks: int) -> tuple[list[int] | None, str]:
    """The laid point a single unit first seen `late_ticks` after its creation tick was created on, read from its first
    frame's creation point `c0`, and why; or None and why not (module doc, LATE SINGLE). The point is the laid point of
    the tile `c0` lies in: the tile centre one native unit lower in x on the arena's left half and in y for side 1 for a
    ground unit (formation.GROUND_DEPLOY_POINT), the tile centre for a flyer. It is taken when `c0` lies within
    LATE_SINGLE_PUSH_PER_TICK x `late_ticks` of it on both axes."""
    tx = int(c0[0]) // TILE_NATIVE * TILE_NATIVE + TILE_NATIVE // 2
    ty = int(c0[1]) // TILE_NATIVE * TILE_NATIVE + TILE_NATIVE // 2
    lx = tx - (1 if tx < ARENA_W_NATIVE // 2 and not flying else 0)
    ly = ty - (1 if side == 1 and not flying else 0)
    reach = LATE_SINGLE_PUSH_PER_TICK * max(1, late_ticks)
    dx, dy = int(c0[0]) - lx, int(c0[1]) - ly
    where = f"({c0[0]}, {c0[1]}) is ({dx}, {dy}) off"
    if abs(dx) <= reach and abs(dy) <= reach:
        why = f"created {late_ticks} tick(s) before its first frame; its creation point there {where} the laid point"
        return [lx, ly], f"{why} ({lx}, {ly}) of its tile"
    return None, f"its first frame's creation point {where} its tile's laid point ({lx}, {ly}), beyond {reach}"


def first_cast_drop(
    frame_ticks: list, elixir: list, tap_tick: int, cost: int, skip: set, regen: int = ELIXIR_REGEN_MAX_PER_TICK
) -> int | None:
    """The first frame tick at or after `tap_tick`, inside CAST_DROP_WINDOW ticks, on which one
    side's `elixir` (per frame, aligned with `frame_ticks`; None where the capture has none) falls
    by `cost` elixir -- within what the frame gap could regenerate at `regen` a tick (`battle_regen`) -- on a tick
    not in `skip` (frames a matched deploy already explains, drops an earlier cast claimed); None if none."""
    for i in range(1, len(frame_ticks)):
        tk = frame_ticks[i]
        if tk < tap_tick:
            continue
        if tk > tap_tick + CAST_DROP_WINDOW:
            break
        a, b = elixir[i - 1], elixir[i]
        if a is None or b is None or tk in skip:
            continue
        gap = tk - frame_ticks[i - 1]
        if abs((a - b) - cost * ELIXIR_UNIT) <= regen * gap + ELIXIR_UNIT // 10:
            return tk
    return None


def battle_regen(frame_ticks: list, elixir_by_side: dict) -> int:
    """THE BATTLE'S OWN ELIXIR RATE, raw per tick: the largest of the one-tick rises below the cap that each
    REGEN_STRETCH_TICKS stretch shows most often (on at least REGEN_MIN_FRAMES frames), never below
    ELIXIR_REGEN_MAX_PER_TICK. A special mode regenerates faster than triple elixir: 20261002-172509-A rises 1,250
    a tick from its first frame (an elixir every 8 ticks), so a Log cast across a two-tick frame gap falls by 17,500,
    outside the triple-elixir tolerance (2 x 540 + 1,000), and 8 of the 2026-10 live battles lost their casts so."""
    by: dict[int, Counter] = defaultdict(Counter)
    for col in elixir_by_side.values():
        for i in range(1, len(frame_ticks)):
            a, b = col[i - 1], col[i]
            if frame_ticks[i] - frame_ticks[i - 1] != 1 or a is None or b is None:
                continue
            if a < b < 10 * ELIXIR_UNIT:
                by[frame_ticks[i] // REGEN_STRETCH_TICKS][b - a] += 1
    modal = [c.most_common(1)[0] for c in by.values()]
    return max([ELIXIR_REGEN_MAX_PER_TICK] + [r for r, n in modal if n >= REGEN_MIN_FRAMES])


def evo_mirror_cast(cast: dict, ents: dict, ticks: list[int], evo: dict | None) -> tuple | None:
    """AN EVOLVED MIRROR CAST (module doc): ((x, y) of the real object's target, why) when the cast's first frame shows
    two of its objects whose targets mirror about the arena's centre line and the card's evolution throws a decoy
    (`evo_mirror`); None otherwise. The real object is the one the card's own units (not the decoy's) land under."""
    if not evo or not evo.get("evo_mirror"):
        return None
    tracks = cast.get("tracks") or []
    first = [t for t in tracks if tracks and t["first"] == tracks[0]["first"]]
    if len(first) != 2:
        return None
    (x1, y1), (x2, y2) = first[0]["target"], first[1]["target"]
    if abs(x1 + x2 - ARENA_W_NATIVE) > MIRROR_TOLERANCE or abs(y1 - y2) > MIRROR_TOLERANCE:
        return None
    decoy = evo["evo_mirror"].get("unit")

    def lands(pt) -> bool:
        return any(
            e["side"] == cast["side"] and e["card_id"] == cast["card_id"] and e.get("unit") not in (None, decoy)
            and 0 <= ticks[e["first_index"]] - first[0]["first"] <= MIRROR_LANDING_TICKS
            and math.dist((e["x0"], e["y0"]), pt) <= MIRROR_LANDING_REACH
            for e in ents.values()
        )

    real = [t for t in first if lands(t["target"])]
    if len(real) == 1:
        return tuple(real[0]["target"]), (
            f"an evolved mirror cast: its own units land under {list(real[0]['target'])}, its decoy's at the mirror"
        )
    return tuple(first[0]["target"]), "an evolved mirror cast: no unit tells its decoy apart; the object listed first"


#: AN EVOLVED ROLL CAST (module doc): how far from the flight's target its ball's first point may stand, native (the
#: live set: 0 off on 49 of 49 two-object Snowball casts).
ROLL_LAUNCH_TOLERANCE = 3
#: A ROLL HITS A VICTIM AS IT REACHES IT (`hit_span`): how far ahead of the ball's centre (its speed a tick from its
#: first sighting) a victim stands on the frame its drop shows, native, [from, to); a crown tower's body reaches
#: further. The live set (ob12), the drops that fit a level on a victim in the ball's band inside its frames: 771 of 956
#: Log drops on troops stand 600 to 1800 ahead (715 of them 800 to 1400), 1,896 of 2,246 Barbarian Barrel ones, and 323
#: of the Log's 324 tower drops 1200 to 2000; the rest spread over the whole line (other units' hits and kills).
ROLL_LEAD = (600, 1800)
ROLL_TOWER_LEAD_EXTRA = 400
#: The ball's hit and capture fall this many ticks after its first point, its flight's arrival (card.rs
#: CAPTURE_DELAY_TICKS, measured on 15.535.29; live ob12: each of the 42 evolved casts with a drop that fits a level
#: has one on the flight's last sighting + 3, or on the next frame present behind a gap; 7 casts show no fitting drop).
CAPTURE_DELAY_TICKS = 2


def evo_roll_cast(cast: dict, evo: dict | None, base: dict | None) -> str | None:
    """AN EVOLVED ROLL CAST (module doc): why, when the card's evolution lands a capturing roll (`evo_capture`: its
    flight's projectile spawns a rolling one, which the base card's does not) and the cast shows that ball: a second
    object first seen after the flight's last sighting, no later than its arrival frame, standing on the flight's
    target. None otherwise (a base cast is one object)."""
    if not evo or not evo.get("evo_capture"):
        return None
    if not (evo.get("projectile") or {}).get("spawn_projectile"):
        return None
    if ((base or {}).get("projectile") or {}).get("spawn_projectile"):
        return None
    tracks = cast.get("tracks") or []
    if len(tracks) != 2:
        return None
    flight, ball = tracks
    if flight.get("arrival") is None or not flight["last_seen"] < ball["first"] <= flight["arrival"]:
        return None
    if math.dist(ball["launch"], flight["target"]) > ROLL_LAUNCH_TOLERANCE:
        return None
    return (
        f"an evolved roll cast: its ball first seen on {ball['first']} at the flight's target"
        f" {list(flight['target'])}, rolling to {list(ball['target'])}"
    )


def flag_spawns(ents: dict, ticks: list[int], doc: dict) -> int:
    """A HERO'S FLAG SPAWNS (module doc): marks each unit of a flag's card first seen on the flag's point plus one of
    its spawn offsets (its owner's frame), while the flag stands, as the flag's spawn. Returns how many."""
    n = 0
    for h in doc.get("hero_forms") or []:
        eff = (h.get("ability") or {}).get("effect") or {}
        if eff.get("kind") != "flag_spawns" or not eff.get("unit"):
            continue
        for f in [e for e in ents.values() if e.get("unit") == eff["unit"]]:
            sign = 1 if f["side"] == 0 else -1
            for e in ents.values():
                if e is f or e["side"] != f["side"] or e["card_id"] != f["card_id"] or e.get("role") != "summon":
                    continue
                if not ticks[f["first_index"]] <= ticks[e["first_index"]] <= ticks[f["last_index"]] + 1:
                    continue
                for s in eff.get("spawns") or []:
                    ox, oy = sign * s["dx_milli"], sign * s["dy_milli"]
                    near = abs(e["x0"] - f["x0"] - ox), abs(e["y0"] - f["y0"] - oy)
                    if max(near) <= FLAG_SPAWN_TOLERANCE:
                        e["role"], e["unit"] = "spawned", s["unit"]
                        e["deploy_summon"], e["hp_match"] = False, "flag spawn"
                        n += 1
                        break
    return n


#: How far a hatchling's first point may sit from its egg's last, native (live ob10: 17 Phoenix hatchlings, 1050 to
#: 1171, each about 1100 toward the enemy).
HATCH_REACH = 1500


def hatched_spawns(ents: dict, per_tick_rows: list[dict], doc: dict) -> int:
    """A SPAWNED OBJECT'S HATCHLING (module doc): a spawned object whose spawner has a limit (the Phoenix's PhoenixEgg:
    one PhoenixNoRespawn, then it goes) puts its unit down on its own last frame. PhoenixNoRespawn has the Phoenix's
    411 base, so read by its hitpoints each hatched Phoenix was a deploy summon, a Phoenix play nobody made (live ob10:
    17 of 17, each on its egg's last frame or the next, 1050 to 1171 from it). A deploy-summon entity of the object's
    side and card id first shown on the object's last frame or the next one, within HATCH_REACH of the object's last
    point, whose hitpoints at its level are the spawner unit's, is that unit: role "spawned". Returns how many."""
    units = doc["units"]
    cards_by_name = {c["name"]: c for c in doc.get("cards") or []}
    n = 0
    for p in ents.values():
        sp = (units.get(p.get("unit") or "") or {}).get("spawner") or {}
        child = sp.get("character")
        base = (units.get(child or "") or {}).get("hitpoints")
        last = per_tick_rows[p["last_index"]].get(p["key"])
        if p.get("role") != "spawned" or sp.get("limit") is None or base is None or last is None:
            continue
        for e in ents.values():
            if e.get("role") != "summon" or e["side"] != p["side"] or e["card_id"] != p["card_id"]:
                continue
            if not 0 <= e["first_index"] - p["last_index"] <= 1:
                continue
            if math.dist((e["x0"], e["y0"]), last[:2]) > HATCH_REACH:
                continue
            card = cards_by_name.get(e.get("card") or "")
            pct = ladder_percent(doc, card, child, e["level"]) if card else None
            if pct is None or base * pct // 100 != e["max_hp"]:
                continue
            e["role"], e["unit"], e["deploy_summon"] = "spawned", child, False
            e["hp_match"] = f"hatched from {p['unit']} {p['key']}"
            n += 1
    return n


def display_twins(ents: dict, per_tick_rows: list[dict], doc: dict) -> int:
    """A HERO'S DISPLAY TWIN (module doc): the Hero Ice Wizard's floating ice (its hero form's `display_attached`) is a
    second object under the hero's card id with the hero's hitpoints, made with the hero, sitting on it and gone with
    it, never damaged (live, the 2026-10 set: 96 of 96). Display only: the engine has no object for it. Each pair of a
    hero's deploy group (its members by key) holds one; the twin is the undamaged one, or with both undamaged the one
    that first stood behind the other (toward its own king: 79 of 96 by 150), else the later key. Marks each twin role
    "display" (the harness pairs it with nothing) and returns how many. The pair's members carry the name their
    hitpoints match, the hero row's or its base card's (both 269 base for the Hero Ice Wizard; live, ob9: every twin
    read as an IceWizard), so either name is the hero's."""
    cards_by_name = {c["name"]: c for c in doc.get("cards") or []}
    heroes: set[str] = set()
    for h in doc.get("hero_forms") or []:
        if not ((h.get("ability") or {}).get("effect") or {}).get("display_attached"):
            continue
        base = cards_by_name.get(h.get("form_of") or "") or {}
        heroes |= {h.get("summon_character") or h["name"], base.get("summon_character") or base.get("name")}
    heroes.discard(None)
    if not heroes:
        return 0
    groups: dict[tuple, list[dict]] = defaultdict(list)
    for e in ents.values():
        if e.get("role") == "summon" and e.get("unit") in heroes:
            groups[(e["side"], e["card_id"], e["first_index"])].append(e)

    def undamaged(e: dict) -> bool:
        return all(
            (row := per_tick_rows[fi].get(e["key"])) is None or row[2] >= e["max_hp"]
            for fi in range(e["first_index"], e["last_index"] + 1)
        )

    n = 0
    for members in groups.values():
        members.sort(key=lambda e: e["key"])
        for a, b in zip(members[0::2], members[1::2], strict=False):
            clean = [e for e in (a, b) if undamaged(e)]
            if len(clean) == 1:
                twin = clean[0]
            else:
                behind = -1 if a["side"] == 0 else 1
                twin = b if (b["y0"] - a["y0"]) * behind > 0 else a if (a["y0"] - b["y0"]) * behind > 0 else b
            twin["role"], twin["deploy_summon"], twin["hp_match"] = "display", False, "display twin"
            n += 1
    return n


def effect_leads(card: dict | None) -> list[int]:
    """AN EFFECT THAT SHOWS ITS CAST LATE: the ticks from a cast to the first object the effects stream can show of
    it. [0] for a spell whose objects are its own. A spell whose area effect spawns the projectile the stream lists
    (cards.json `spell.area_effect_object.projectile`: Lightning, Royal Delivery) shows it on the effect's first hit,
    `hit_speed_offset_ms` after the cast, or one `hit_speed_ms` later for each hit that found no target, while the
    effect lives. Measured on the 2026-10 live set: of 65 Lightning casts with no tap the caster's elixir drops 10
    ticks before the first strike on 62 and 20 on 3 (each with no strike on the first hit); of 85 Royal Deliveries,
    40 ticks before the box on all 85.

    A CAPTURE THAT LISTS AREA OBJECTS (an effect with `area` true: the live reader's, header `areas_in_effects`) shows
    the effect itself first, on its drop's own frame and at the cast point, and its strikes after it: the dating takes
    no lead for such a cast (`spell_casts` `first_area`). Live, over the 634 ob5 captures: the Royal Delivery's crate 40
    ticks after its area (91 casts; 39 on 4), the Lightning's bolts 10, 20 and 30 ticks after (75; 10 and 20 on 30, 10
    on 6); the opponent's area is on the payment the header names (opponent_plays evidence "area") on 63 of 65
    Lightnings and 90 of 93 Royal Deliveries. Dated by the lead, each such cast looked for its drop 10 or 40 ticks
    before the area and found none (live 20261008-005831: three Lightnings, each "not played")."""
    ae = ((card or {}).get("spell") or {}).get("area_effect_object") or {}
    if not ae.get("projectile") or ae.get("hit_speed_offset_ms") is None:
        return [0]
    step, life = ae.get("hit_speed_ms") or 0, ae.get("life_duration_ms") or 0
    leads = [ae["hit_speed_offset_ms"]]
    while step > 0 and leads[-1] + step <= life:
        leads.append(leads[-1] + step)
    return [ms // TICK_MS for ms in leads]


#: A single-strike area's unit is first shown this many ticks after its strike object (the Royal Delivery's recruit,
#: the tick after its crate: live, Parity's ob13 census).
STRIKE_UNIT_AFTER_TICKS = 1
#: ... looked for within this many ticks after the strike's lead.
STRIKE_UNIT_SLACK = 10


def area_strike_tick(
    cast: dict, ents: dict, ticks: list[int], side: int, cid: int, leads: list[int]
) -> tuple[int, str] | None:
    """AN AREA FIRST SEEN AFTER A FRAME GAP (module doc): the cast tick a single-strike area's witnesses pin, with
    why; None when the area strikes more than once (a Lightning's bolts come 10, 20 or 30 ticks after), nothing
    witnesses it, or the witnesses leave more than one tick. Each sighting bounds the cast: the area's own first frame
    to (previous frame, first frame], its strike object's (the Royal Delivery's crate, `leads`[0] after the cast) and
    its unit's (the recruit, STRIKE_UNIT_AFTER_TICKS after that) the same window shifted back by their lead; the
    cast is the one tick all of them leave."""
    if len(leads) != 1 or leads[0] <= 0:
        return None
    lead = leads[0]
    fi = cast["first_index"]
    first = ticks[fi]
    previous = {t: (ticks[i - 1] if i > 0 else None) for i, t in enumerate(ticks)}
    lo, hi = (ticks[fi - 1] + 1 if fi > 0 else first), first
    why: list[str] = []

    def witness(f: int, after: int, what: str) -> None:
        nonlocal lo, hi
        p = previous.get(f)
        a, b = (p + 1 if p is not None else f) - after, f - after
        lo, hi = max(lo, a), min(hi, b)
        why.append(f"its {what} first seen on {f}" + ("" if p == f - 1 else f" (after {p})") + f": cast in [{a}, {b}]")

    for tr in cast.get("tracks") or []:
        f = tr.get("first")
        if f is not None and f > first and f in previous:
            witness(f, lead, "strike object")
            break
    for e in sorted(ents.values(), key=lambda e: e["first_index"]):
        f = ticks[e["first_index"]]
        if e["side"] == side and e["card_id"] == cid and first < f <= first + lead + STRIKE_UNIT_SLACK:
            witness(f, lead + STRIKE_UNIT_AFTER_TICKS, "unit")
            break
    if not why or lo != hi:
        return None
    return lo, "; ".join(why)


def released_by_unit(frames: list[dict], fi: int, side: int, cid: int) -> str | None:
    """How an effect object first seen on frames[fi] is A UNIT'S RELEASE, not a cast; None when it is not. A unit
    carries the card id of the play that made it, and what it launches carries that id too: the Heal Spirit (card Heal)
    jumps as a Heal object, a Clone copy shoots Clone objects, the Barbarian Barrel's barbarian rolls a BarbLog. So an
    object that flies (its launch point is not its target) from within RELEASE_REACH of a unit of its side carrying its
    card id, on the frame before or its own, is that unit's. A cast's object leaves the caster's king, rolls from its
    landing, or stands where it strikes (a Lightning bolt, a Royal Delivery's box). 2026-10 live set: 59 such objects
    (Heal 30, Clone 26, BarbLog 3), each with no drop of its card's cost; none of the 189 other dropped objects is
    one."""
    if fi == 0:
        return None
    units = [
        e for j in (fi - 1, fi) for e in frames[j].get("entities") or []
        if e.get("side") == side and e.get("card_id") == cid
    ]
    for o in frames[fi].get("effects") or []:
        if o.get("card_id") != cid or o.get("side") != side:
            continue
        launch = (o.get("x2", o["x"]), o.get("y2", o["y"]))
        if launch == projectile_target(o):
            continue
        for u in units:
            off = math.dist((u["x"], u["y"]), launch)
            if off <= RELEASE_REACH:
                return f"launched {off:.0f} from its side's unit at ({u['x']}, {u['y']}) that carries its card id"
    return None


def rle(values) -> list:
    """[v0, run0, v1, run1, ...]."""
    out: list = []
    for v in values:
        if out and out[-2] == v:
            out[-1] += 1
        else:
            out.extend([v, 1])
    return out


# ---------------------------------------------------------------------------
# placements


def placement_files_for(capture: str, reports_dir: str) -> list[str]:
    """Both sides' placement logs of the battle this capture recorded: same stamp, either
    seat; a twin recorded a couple of seconds later has a stamp within 10 s."""
    base = os.path.basename(capture)
    if not base.startswith("frames-"):
        return []
    stamp = SEAT_TAG.sub("", base)[len("frames-") :].split(".")[0]
    stamp = stamp[len("auto-") :] if stamp.startswith("auto-") else stamp
    if len(stamp) < 15:
        return []
    day, hms = stamp[:8], stamp[9:15]
    want = int(hms[:2]) * 3600 + int(hms[2:4]) * 60 + int(hms[4:6])
    out = []
    for f in sorted(glob.glob(os.path.join(reports_dir, f"placements-{day}-*.jsonl"))):
        s = os.path.basename(f)[len("placements-") + 9 :][:6]
        if not s.isdigit():
            continue
        have = int(s[:2]) * 3600 + int(s[2:4]) * 60 + int(s[4:6])
        if abs(have - want) <= 10:
            out.append(f)
    return out


def read_placements(
    paths: list[str],
    card_names: set[str],
    name_to_id: dict[str, int],
    spell_names: set[str] | None = None,
    default_sides: dict[str, int] | None = None,
    display: dict[str, str] | None = None,
):
    """-> (taps, decks): taps = [{side, card, id, tick, native, kind, cycled}],
    decks = {side: [ids]}.

    A tap is a CAST when its card is a spell (`spell_names`), whatever the record says: the
    log's `actual` field reads "cast" on three records in the whole corpus, and a scripted
    cycle play (`{"cycled": "Rage", ...}`) carries none, so classing by `actual` alone made
    every cycled spell a troop deploy that matched no unit group and was dropped. Without
    `spell_names` the record's own `actual` decides, as before (make_spell_impact_fixture).

    A log with no `local_side_native` record takes `default_sides[its file-name tag]` (the
    capture's side for its own tag, the other side for the other seat's): half the logs of
    2026-09-18/19 carry none, and without it every cycled play in them had no side and was
    skipped."""
    taps, decks = [], {}
    for p in paths:
        tag = SEAT_FILE_TAG.search(os.path.basename(p))
        side = (default_sides or {}).get(tag.group(1)) if tag else None
        with open(p, encoding="utf-8") as fh:
            recs = [json.loads(line) for line in fh if line.strip()]
        for r in recs:
            if "local_side_native" in r:
                side = r["local_side_native"]
        for r in recs:
            if "deck" in r and side is not None:
                decks[side] = [int(x) for x in r["deck"]]
        for r in recs:
            card = r.get("card") or r.get("cycled")
            if not card:
                continue
            s = r.get("side", side)
            if s is None:
                continue
            tile = r.get("requested") or r.get("tile")
            native = None
            if isinstance(tile, list) and len(tile) == 2:
                sx, sy = float(tile[0]), float(tile[1])
                nx, ny = (18.0 - sx, sy) if s == 0 else (sx, 32.0 - sy)
                native = [round(nx * 1000), round(ny * 1000)]
            name = canon_name(card, card_names, display)
            taps.append(
                {
                    "side": s,
                    "card": name,
                    "id": name_to_id.get(name),
                    "tick": int(r["tick"]),
                    "native": native,
                    "kind": "cast"
                    if r.get("actual") == "cast" or (spell_names is not None and name in spell_names)
                    else "deploy",
                    "cycled": "cycled" in r,
                }
            )
    taps.sort(key=lambda t: (t["tick"], t["side"], t["card"]))
    return taps, decks


# ---------------------------------------------------------------------------
# spell casts


def projectile_target(eff: dict) -> tuple[int, int]:
    """The point an effects-stream object flies to (`projectile_x/y`, else where it is)."""
    return eff.get("projectile_x", eff["x"]), eff.get("projectile_y", eff["y"])


def launch_tick(frame: dict, side: int, cid: int) -> tuple[int, str] | None:
    """(ticks already flown, evidence) for a cast whose first sighting is `frame`, when its object left from its
    caster's king tower (a Fireball, a Rocket, a Snowball: every such cast the corpus sees on its launch tick stands one
    step from the king, its previous point on the king's centre) and is already past its first step: its point is a
    whole number k of steps (point minus previous point) from the king, on the line from it, so it was launched on the
    first frame's tick minus k plus 1. None for every other object (a volley, a roll, a strike, one seen on its launch
    tick). 20260920-071744-B: a Fireball first seen on 475, after the frames of 473 and 474 were lost, on (9678, 27335)
    with its previous point (9452, 27890): 1798 from the king (9000, 29000), three steps of 599, launched on 473, the
    tick the other seat's capture first shows it."""
    effs = [e for e in frame.get("effects") or [] if e.get("card_id") == cid and e.get("side") == side]
    kings = [(e["x"], e["y"]) for e in frame.get("entities") or [] if e.get("kind") == 12 and e.get("side") == side]
    if len(effs) != 1 or len(kings) != 1 or effs[0].get("x2") is None:
        return None
    e, (kx, ky) = effs[0], kings[0]
    sx, sy = e["x"] - e["x2"], e["y"] - e["y2"]
    step = math.hypot(sx, sy)
    if step == 0 or (e["x2"], e["y2"]) == (kx, ky):
        return None
    k = math.hypot(e["x"] - kx, e["y"] - ky) / step
    # on the line from the king: the previous point is k - 1 steps out along the same heading
    ok = round(k) >= 2 and abs(k - round(k)) < LAUNCH_STEP_TOLERANCE and math.hypot(
        kx + sx * (round(k) - 1) - e["x2"], ky + sy * (round(k) - 1) - e["y2"]) <= LAUNCH_POINT_TOLERANCE * round(k)
    if not ok:
        return None
    return round(k), (f"{round(k)} steps of {step:.0f} from its caster's king ({kx}, {ky}) on its first frame, so"
                      f" launched {round(k) - 1} ticks earlier")


def spell_casts(frames: list[dict], rotate: bool = False) -> list[dict]:
    """The casts in the `effects` stream: one per run of class-28 objects of one (side,
    card) with no gap over CAST_GAP_TICKS between sightings (CAST_GAP_TICKS), and of an
    evolved spell's class-13 area objects alike (AN EVOLVED SPELL'S AREA). Each:
    side, card_id, first_index, last_index, frames (sightings), objects (distinct
    object ids over the run), aim = the mean of the projectile targets
    (`projectile_x/y`, else x/y) of the objects on the FIRST frame -- one object's own
    target for a point spell (Fireball: the tap exactly), the airborne object's
    landing for a rolling one (the Log: where the roll starts, which the game may have
    clamped to the caster's territory), the pattern's centre for a volley (Arrows) --
    and aim_rule saying which; `tracks`, one record per object, and `departures`
    (module doc, SPELL OBJECTS).

    `rotate` puts every point in the fixture's frame (`arena_point`); sides are kept (module
    doc, THE SIDE CONVENTION). The aim is the mean taken IN that frame, so one battle gives
    one fixture whichever way up the capture recorded it (a mean taken before the turn
    would round the other way)."""
    open_casts: dict[tuple, dict] = {}
    out: list[dict] = []
    for fi, f in enumerate(frames):
        tick = f["tick"]
        by_key: dict[tuple, list[dict]] = defaultdict(list)
        for eff in f.get("effects") or []:
            cid = eff.get("card_id", -1)
            if cid < 0 or not (
                cid // 1_000_000 == SPELL_CLASS or (cid // 1_000_000 == EVO_CLASS and eff.get("area"))
            ):
                continue
            by_key[(eff["side"], cid)].append(eff)
        for key, effs in by_key.items():
            c = open_casts.get(key)
            if c is not None and tick - c["last_tick"] > CAST_GAP_TICKS:
                out.append(c)
                c = None
            if c is None:
                pts = [arena_point(*projectile_target(e), rotate) for e in effs]
                c = open_casts[key] = {
                    "side": key[0],
                    "card_id": key[1],
                    "first_index": fi,
                    "last_index": fi,
                    "last_tick": tick,
                    "frames": 0,
                    "ids": {},
                    "aim": [
                        sum(x for x, _ in pts) // len(pts),
                        sum(y for _, y in pts) // len(pts),
                    ],
                    "aim_rule": "the object's projectile target"
                    if len(pts) == 1
                    else f"mean of {len(pts)} objects' projectile targets on the first frame",
                    # the cast's area object is its first sighting (`effect_leads`: A CAPTURE THAT LISTS AREA OBJECTS)
                    "first_area": any(e.get("area") for e in effs),
                }
            c["last_index"] = fi
            c["last_tick"] = tick
            c["frames"] += 1
            for e in effs:
                track = c["ids"].get(str(e.get("id")))
                if track is None:
                    track = c["ids"][str(e.get("id"))] = {
                        "first_index": fi,
                        "launch": (e.get("x2", e["x"]), e.get("y2", e["y"])),
                        "target": projectile_target(e),
                        "depart_index": None,
                    }
                if track["depart_index"] is None and (e["x"], e["y"]) != track["launch"]:
                    track["depart_index"] = fi
                track["last_index"] = fi
                track["end"] = (e["x"], e["y"])
    out.extend(open_casts.values())
    for c in out:
        tracks = [
            object_record(t, frames, rotate)
            for t in sorted(c.pop("ids").values(), key=lambda t: t["first_index"])
        ]
        c["objects"] = len(tracks)
        c["tracks"] = tracks
        c["departures"] = departures(tracks)
        c.pop("last_tick")
    out.sort(key=lambda c: (c["first_index"], c["side"], c["card_id"]))
    return out


def evo_area_casts(casts: list[dict], id_table: dict[int, str], cards_by_name: dict, ticks: list[int]) -> list[dict]:
    """AN EVOLVED SPELL'S AREA (module doc): the casts of `spell_casts` to play. A run of an evolved spell's class-13
    area objects is its card's cast in that form, unless a class-28 run of the same card and side lies within
    CAST_GAP_TICKS of it: then it is that cast's area (an Evo Snowball's, an Evo Goblin Barrel's), kept on the
    projectile cast as `evo_area` and no cast of its own. A class-13 run of a card that is no spell is no cast; one
    the id table does not name stays, for the cast loop to report."""
    plain = [c for c in casts if c["card_id"] // 1_000_000 == SPELL_CLASS]
    out = []
    for c in casts:
        name = id_table.get(c["card_id"])
        if c["card_id"] // 1_000_000 != EVO_CLASS or name is None:
            out.append(c)
            continue
        if (cards_by_name.get(name) or {}).get("kind") != "spell":
            continue
        lo, hi = ticks[c["first_index"]], ticks[c["last_index"]]
        host = next(
            (
                p for p in plain
                if p["side"] == c["side"] and id_table.get(p["card_id"]) == name
                and ticks[p["first_index"]] - CAST_GAP_TICKS <= hi and lo <= ticks[p["last_index"]] + CAST_GAP_TICKS
            ),
            None,
        )
        if host is None:
            out.append(c)
        elif "evo_area" not in host:
            host["evo_area"] = {"card_id": c["card_id"], "first_seen": lo, "objects": c["objects"]}
    return out


#: `launch_tick`: how far from a whole number of steps, and how far per step off the king's line, a first sighting may
#: stand and still be dated by its steps (the corpus's gap-seen king-launched casts stand on whole steps to 0.01).
LAUNCH_STEP_TOLERANCE = 0.05
LAUNCH_POINT_TOLERANCE = 3
#: How far past a damaging spell's radius a victim's centre may stand and still be read as hit (a unit's own radius).
SPELL_VICTIM_MARGIN = 1500
#: AN EVOLVED MIRROR CAST (module doc): how far off the centre line's mirror two targets may be, how long after the cast
#: its units may land, and how far from a target they may first stand (a barrel's goblins: 700 from its point).
MIRROR_TOLERANCE = 2
MIRROR_LANDING_TICKS = 120
MIRROR_LANDING_REACH = 1500
#: A HERO'S FLAG SPAWNS (module doc): how far off a flag's spawn offset its unit may first stand.
FLAG_SPAWN_TOLERANCE = 60
#: How much farther than a spell's own reach a crown tower's centre may stand and still be hit by it (a tower's body).
TOWER_REACH_MARGIN = 2000
#: How many frames after a spell row's tick its first hit is looked for.
SPELL_HIT_WINDOW = 120
#: How much more than its damage a victim may lose on the hit frame (a building's decay tick, a concurrent chip).
SPELL_HIT_SLACK = 2
#: A PULSING SPELL'S LEVEL (spell_levels_from_damage): how many ticks off its buff's HitFrequency two pulses on one
#: victim may fall and still be one train (live Poison, a victim's consecutive pulses: 3,137 20 ticks apart, 37 at 19
#: and 33 at 21, a frame read a tick late or early).
SPELL_PULSE_TOLERANCE = 1
#: The capture's building kinds (module doc: 12 deploying or inactive, 13 up); a pulse takes the buff's
#: BuildingDamagePercent on one (state.rs, the Earthquake's 350).
BUILDING_KINDS = (12, 13)


#: How far from a living member of its group an Evo Skeletons copy may first stand (module doc, EVO COPIES): the
#: client makes it a tile from its hitter (spawner.EVO_COPY_POINT), and both may move a step before the frame shows it.
EVO_COPY_REACH = 2000


def born_out_of_deploy(e: dict) -> bool:
    """An entity first shown out of any deploy (its first behavior_state neither 4 nor STATE_STAGGER_WAIT), as an Evo
    Skeleton's copy is born (module doc, EVO COPIES); a play's units are first shown deploying."""
    return (e.get("states") or [(0, 4)])[0][1] not in (4, STATE_STAGGER_WAIT)


def evo_copy_of(members: list[dict], group_keys: set[int], before: dict[int, tuple]) -> str | None:
    """How a group born out of its deploy is its living group's copies (module doc, EVO COPIES), whatever its size: each
    member first standing within EVO_COPY_REACH of a living member (`before`: the frame before's rows, x, y, hp first)
    of `group_keys`; None when it is not."""
    near = []
    for e in members:
        best = min(
            (math.dist((e["x0"], e["y0"]), r[:2]) for k in group_keys if (r := before.get(k)) is not None and r[2] > 0),
            default=None,
        )
        if best is None or best > EVO_COPY_REACH:
            return None
        near.append(round(best))
    return f"{len(members)} copies of a living group (each {near} from its nearest living member)"


#: THE TOWER TROOPS a princess tower slot can hold (module doc, THE TOWER TROOP): the table's rows.
TOWER_TROOPS = ("PrincessTower", "DaggerDuchess", "Cannoneer", "ChefTower")
#: The globals the engine reads its tower ladder from (state.rs GLOBALS_CSV) and the ledger that caps it.
GLOBALS_2018 = os.path.join(ROOT, "data", "raw", "retroroyale-2018", "csv_logic", "globals.csv")
CALIBRATION = os.path.join(ROOT, "data", "calibration.json")


def princess_tower_percent(level: int) -> int:
    """The princess tower's hitpoint multiplier at `level`, as the engine computes it (state.rs
    `tower_multiplier_percent`): 100 at level 1, then each level compounded by its percent, floored."""
    with open(GLOBALS_2018, encoding="utf-8", newline="") as fh:
        rows = list(csv.reader(fh))
    head = rows[0]
    number = {r[head.index("Name")]: r[head.index("NumberValue")] for r in rows[2:] if len(r) == len(head)}
    rate = int(number["HITPOINT_INCREASE_PERCENT_PER_TOWER_LEVEL"])
    after = int(number["HITPOINT_INCREASE_PERCENT_PER_TOWER_LEVEL_AFTER_TOURNAMENTCAP"])
    with open(CALIBRATION, encoding="utf-8") as fh:
        cap = json.load(fh)["combat"]["TOWER_HITPOINT_LADDER"]["value"]["cap_level"]
    p = 100
    for lv in range(2, level + 1):
        p = p * (100 + (rate if lv <= cap else after)) // 100
    return p


def tower_troops(towers: list[dict], doc: dict) -> dict[str, str | None]:
    """Per side, the tower troop its princess towers hold (module doc, THE TOWER TROOP), or None."""
    bases = {t["name"]: t["hitpoints"] for t in doc.get("towers") or [] if t["name"] in TOWER_TROOPS}
    bases.update({n: u["hitpoints"] for n in TOWER_TROOPS if (u := doc["units"].get(n)) and u.get("hitpoints")})
    out: dict[str, str | None] = {}
    for side in (0, 1):
        names = set()
        for t in towers:
            if t["side"] != side or t.get("slot") not in (1, 2) or not t.get("level"):
                continue
            pct = princess_tower_percent(t["level"])
            fit = [n for n, b in bases.items() if b * pct // 100 == t["max_hp"]]
            names.add(fit[0] if len(fit) == 1 else None)
        out[str(side)] = names.pop() if len(names) == 1 else None
    return out


#: A PULSING SPELL FIRST SEEN AFTER A FRAME GAP (module doc): the ticks from a cast's elixir drop to its first pulse,
#: on the current client's tables (Oracle's REQUEST 33, 2026-10-10: Poison 25, the Earthquake 19; Parity's r63 census
#: of 161 live Poisons, the client's pulses on the drop + 25).
PULSE_AFTER_DROP = {"Poison": 25, "Earthquake": 19}
#: ...and the least pulses the one cast tick inside the gap must explain.
PULSE_DATING_MIN = 2
#: AN AREA SHOWN AFTER ITS DROP (module doc): how far before an area's first frame its elixir drop may be.
AREA_DROP_LOOKBACK = 12
#: A COST-ONLY SPELL (module doc): the frames from its drop on which its damage is looked for.
COST_ONLY_HIT_FRAMES = 4
#: THE CAST'S TILE (module doc, A COST-ONLY SPELL): the arena's height, native (its width is ARENA_W_NATIVE); every
#: spell's point is a tile centre (placement.TAP_SNAP = client16402_tile_centre), so the fit tries those alone.
ARENA_H_NATIVE = 32000
#: spells.CROWN_TOWER_SPELL_REACH = client_square_1000_strict (spell.rs CROWN_SQUARE_HALF_MILLI): an area reaches a
#: crown tower when its point is strictly nearer than its radius to the tower's square of this half-side, native.
CROWN_SQUARE_HALF_NATIVE = 1000
#: The behaviour states a unit cannot be reached in, so that an area which left it untouched says nothing of the
#: area's point (STATE_STAGGER_WAIT: formation.STAGGER_WAIT, no area reaches a member waiting out its stagger; 3: a
#: dash, during which a dash-immune unit takes no hit).
UNREACHABLE_STATES = (3, 11)
#: A PRESS THE SPELL'S DAMAGE OVERRULES (module doc, A COST-ONLY SPELL): how far from the side's level mode the spell's
#: read level may be, and how many victims (a crown tower counts) its damage must show, for a payment the live reader
#: logged as an "ability" press to be read as the spell.
CONTESTED_LEVEL_SLACK = 1
CONTESTED_MIN_VICTIMS = 2


def instant_spell(card: dict) -> bool:
    """A spell whose cast leaves no object a capture shows (A COST-ONLY SPELL): no projectile, and an area that lives at
    most one tick (the Zap's lives one millisecond)."""
    if card.get("kind") != "spell" or card.get("projectile"):
        return False
    sp = card.get("spell") or {}
    ae = sp.get("area_effect_object") or {}
    if sp.get("first_projectile") or ae.get("projectile") or not ae:
        return False
    life = ae.get("life_duration_ms")
    return life is not None and life <= TICK_MS


def instant_crown_hit_at(doc: dict, card: dict, level: int) -> int | None:
    """What an instant spell's area takes off a crown tower at `level`: its own TowerDamage (the area's
    `tower_damage`), on the card's ladder (`scaled_at`), as the engine's SpellHit `tower_damage` (spell.rs
    `tower_damage_of`). The Zap's 19 is 48 at level 11 and 77 at 16 (live 20261009-164822 t1102, 20261008-064926 t745).
    None for an area without one."""
    ae = (card.get("spell") or {}).get("area_effect_object") or {}
    return scaled_at(doc, card, ae.get("tower_damage"), level)


def decay_slack(doc: dict, e: dict, ticks_between: int) -> int:
    """A BUILDING'S DECAY ON THE HIT FRAME (module doc, A COST-ONLY SPELL): the most a building `e` loses to its own
    lifetime decay over `ticks_between` ticks, its max hp over its lifetime's ticks rounded up; 0 for a unit with no
    lifetime. Live 20261017-015724 t2092: our level-16 Cannon (1316 hp over 30 s) loses 2 or 3 a tick and took 309 on
    the Zap's frame, its level-16 306 and 3 of decay."""
    u = (doc.get("units") or {}).get(e.get("unit") or "") or {}
    life = u.get("lifetime_ms")
    if u.get("source_table") != "buildings" or not life or (e.get("max_hp") or 0) <= 0:
        return 0
    return -(-e["max_hp"] * ticks_between * TICK_MS // life)


def area_body(doc: dict, e: dict) -> tuple[bool, int]:
    """How an area reaches entity `e` in the engine (spell.rs `impact`): (square, size). A crown tower is a square of
    half-side CROWN_SQUARE_HALF_NATIVE (spells.CROWN_TOWER_SPELL_REACH), an ordinary building a square of half-side its
    collision radius (spells.BUILDING_SPELL_REACH = client_square_radius_strict), both reached strictly; a troop is a
    disc of its collision radius, reached edge-inclusive (spells.AOE_HIT_TEST = edge_inclusive)."""
    if e.get("role") == "tower":
        return True, CROWN_SQUARE_HALF_NATIVE
    u = (doc.get("units") or {}).get(e.get("unit") or "") or {}
    return u.get("source_table") == "buildings", u.get("collision_radius_milli") or 0


def area_reaches(point: tuple[int, int], at: tuple[int, int], body: tuple[bool, int], radius: int) -> bool:
    """Whether an area of `radius` at `point` reaches a body (`area_body`) standing at `at`, as the engine tests it."""
    square, size = body
    dx, dy = abs(point[0] - at[0]), abs(point[1] - at[1])
    if square:
        dx, dy = max(dx - size, 0), max(dy - size, 0)
        return dx * dx + dy * dy < radius * radius
    return dx * dx + dy * dy <= (radius + size) * (radius + size)


def cast_tile(hits: list, spared: list, radius: int, summed: list = ()) -> tuple[list[int], int, int, int]:
    """THE CAST'S TILE (module doc, A COST-ONLY SPELL): the tile centre whose area reaches the most of `hits`, then the
    fewest of `spared`, then the most of `summed` (A HIT SUMMED WITH ANOTHER), then the one nearest the centroid of the
    hits and of the summed units those best tiles reach (a crown tower's centre counts only when nothing else was hit;
    a summed unit no best tile reaches took no part of the area and pulls nothing), then the lowest (x, y). `hits`,
    `spared` and `summed` are [(position, area_body)]. Returns (point, hits reached, spared reached, summed reached)."""
    cands = []
    for x in range(TILE_NATIVE // 2, ARENA_W_NATIVE, TILE_NATIVE):
        for y in range(TILE_NATIVE // 2, ARENA_H_NATIVE, TILE_NATIVE):
            h = sum(area_reaches((x, y), p, b, radius) for p, b in hits)
            if not h:
                continue
            s = sum(area_reaches((x, y), p, b, radius) for p, b in spared)
            a = sum(area_reaches((x, y), p, b, radius) for p, b in summed)
            cands.append(((-h, s, -a), x, y))
    top = min((c[0] for c in cands), default=None)
    tiles = [(x, y) for k, x, y in cands if k == top]
    took = list(hits) + [(p, b) for p, b in summed if any(area_reaches(t, p, b, radius) for t in tiles)]
    own = [p for p, b in took if b != (True, CROWN_SQUARE_HALF_NATIVE)] or [p for p, _ in took]
    cx, cy = sum(p[0] for p in own) / len(own), sum(p[1] for p in own) / len(own)
    if not tiles:
        # no tile reaches a victim (an area of no radius): the centroid's own tile
        tile = [int(cx) // TILE_NATIVE * TILE_NATIVE + TILE_NATIVE // 2, int(cy) // TILE_NATIVE * TILE_NATIVE
                + TILE_NATIVE // 2]
        return tile, 0, 0, 0
    best = min(((x - cx) ** 2 + (y - cy) ** 2, x, y) for x, y in tiles)
    return [best[1], best[2]], -top[0], top[1], -top[2]


def held_press_at(
    ents: dict, per_tick_rows: list, i0: int, side: int, cost: int, doc: dict, cards_by_name: dict
) -> bool:
    """Whether a hero or a champion of `side` whose ability costs `cost` and holds a cast (`cast_ms` > 0) enters
    CAST_STATE on drop frame `i0` or a frame beside it (AN ABILITY PRESS: on the drop's own frame in 896 of 902
    confirmed presses, one frame before on 4): a press the capture shows, which no spell's damage overrules."""
    hero_rows = {r["form_of"]: r for r in doc.get("hero_forms") or [] if r.get("form_of")}
    ist = TRUTH_COLUMNS.index("state")
    for e in ents.values():
        card = cards_by_name.get(e.get("card") or "")
        if e["side"] != side or card is None or e.get("role") not in ("summon", "spawned"):
            continue
        row = hero_rows.get(card["name"]) if e["card_id"] // 1_000_000 == HERO_CLASS else card
        ab = (row or {}).get("ability") or {}
        if ab.get("mana_cost") != cost or not ab.get("cast_ms"):
            continue
        for j in range(max(i0 - 1, 1), min(i0 + 2, len(per_tick_rows))):
            r, q = per_tick_rows[j].get(e["key"]), per_tick_rows[j - 1].get(e["key"])
            if r is not None and r[ist] == CAST_STATE and (q is None or q[ist] != CAST_STATE):
                return True
    return False


def press_unseen(
    ents: dict, per_tick_rows: list, ticks: list[int], i0: int, side: int, cost: int, doc: dict, cards_by_name: dict,
    next_payment: int | None = None,
) -> bool:
    """A PRESS THAT SHOWS NOTHING OF ITSELF (module doc, A PRESS THE SPELL'S DAMAGE OVERRULES): whether no press of
    `cost` by `side` on drop frame `i0` is what the capture shows. Every hero or champion of that side alive on the
    frame before the drop whose ability costs `cost` holds a cast (`cast_ms` > 0; one without could press unseen), and
    none shows a press as `ability_presses` reads one: its unit entering CAST_STATE from one frame before the drop to
    PRESS_ONSET_TICKS after it, or its ability's own unit first seen within PRESS_ONSET_TICKS, either before the
    side's next payment of that cost (`next_payment`, its tick), which a later press is read off."""
    hero_rows = {r["form_of"]: r for r in doc.get("hero_forms") or [] if r.get("form_of")}
    ist = TRUTH_COLUMNS.index("state")
    until = ticks[i0] + PRESS_ONSET_TICKS
    if next_payment is not None:
        until = min(until, next_payment - 1)
    for e in ents.values():
        card = cards_by_name.get(e.get("card") or "")
        if e["side"] != side or card is None or e.get("role") not in ("summon", "spawned"):
            continue
        if not e.get("first_index", 0) <= i0 - 1 <= e.get("last_index", len(ticks) - 1):
            continue
        row = hero_rows.get(card["name"]) if e["card_id"] // 1_000_000 == HERO_CLASS else card
        ab = (row or {}).get("ability") or {}
        if ab.get("mana_cost") != cost:
            continue
        if not ab.get("cast_ms"):
            return False
        for j in range(max(i0 - 1, 1), len(per_tick_rows)):
            if ticks[j] > until:
                break
            r, q = per_tick_rows[j].get(e["key"]), per_tick_rows[j - 1].get(e["key"])
            if r is not None and r[ist] == CAST_STATE and (q is None or q[ist] != CAST_STATE):
                return False
        unit = (ab.get("effect") or {}).get("unit")
        if unit and any(
            o["side"] == side and o.get("unit") == unit and ticks[i0] <= ticks[o["first_index"]] <= until
            for o in ents.values() if "first_index" in o
        ):
            return False
    return True


def cost_only_casts(
    header: dict | None,
    deploys: list[dict],
    doc: dict,
    cards_by_name: dict,
    name_to_id: dict[str, int],
    ents: dict,
    per_tick_rows: list,
    ticks: list[int],
    unresolved: list[dict],
) -> list[dict]:
    """The casts a live capture's header gives away that no object shows (module doc, A COST-ONLY SPELL)."""
    plays = (header or {}).get("opponent_plays") or []
    reveal = (header or {}).get("reveal") or {}
    if not plays or not reveal:
        return []
    ix, iy, ihp, ist = (TRUTH_COLUMNS.index(c) for c in ("x", "y", "hp", "state"))
    index_of = {t: i for i, t in enumerate(ticks)}
    out = []
    for p in plays:
        if (
            p.get("evidence") not in ("elixir", "ability")
            or p.get("side") not in (0, 1)
            or not isinstance(p.get("cost"), int)
        ):
            continue
        side, tick, cost = p["side"], p["tick"], p["cost"]
        # A PRESS THE SPELL'S DAMAGE OVERRULES: the live reader logs any payment of a hero's or a champion's ability
        # cost as a press while one is up; such a payment is the spell only on the stronger evidence below
        contested = p["evidence"] == "ability"
        if any(
            d["side"] == side and any(t is not None and abs(t - tick) <= 1 for t in (d["tick"], d.get("first_seen")))
            for d in deploys + out
        ):
            continue
        fits = sorted({
            n for n in reveal.get(str(side)) or []
            if (c := cards_by_name.get(n)) and c.get("elixir") == cost and instant_spell(c)
        })
        if len(fits) != 1:
            continue
        name = fits[0]
        # A CAST FIRST SEEN AFTER A FRAME GAP: a row of this card first seen after missed frames explains a payment on
        # the frame before them
        if any(
            d["side"] == side and d["card"] == name and (j := index_of.get(d["first_seen"])) and ticks[j - 1] <= tick
            for d in deploys + out
            if d.get("first_seen") is not None and d["first_seen"] > tick
        ):
            continue
        card = cards_by_name[name]
        i0 = index_of.get(tick)
        if i0 is None or i0 == 0:
            continue
        if contested and held_press_at(ents, per_tick_rows, i0, side, cost, doc, cards_by_name):
            continue
        levels = [lv for lv in playable_levels(doc, card) if spell_damage_at(doc, card, lv) is not None]
        # every foe: a crown tower (card id -1) is aimed by too (A CROWN TOWER IS A VICTIM TOO); the level votes stay
        # the card-id units'
        foes = [e for e in ents.values() if e["side"] != side]
        best = None
        for i in range(i0, min(i0 + COST_ONLY_HIT_FRAMES, len(per_tick_rows))):
            hit = []
            for e in foes:
                a, b = per_tick_rows[i - 1].get(e["key"]), per_tick_rows[i].get(e["key"])
                if a is None or a[ihp] <= 0:
                    continue
                if hp_unread(per_tick_rows, e["key"], i):
                    continue  # AN UNREAD HP: healed above its max, not killed
                took = a[ihp] - (b[ihp] if b is not None and b[ihp] > 0 else 0)
                killed = b is None or b[ihp] <= 0
                # where it stood when the area struck: the hit frame (the engine's area strikes after the tick's move)
                at = (b[ix], b[iy]) if b is not None else (a[ix], a[iy])
                # A BUILDING'S DECAY ON THE HIT FRAME: a building may also lose its decay over the frame
                slack = SPELL_HIT_SLACK + decay_slack(doc, e, ticks[i] - ticks[i - 1])
                hit.append((at, took, killed, e, b, slack))
            votes = {}
            for lv in levels:
                dmg = spell_damage_at(doc, card, lv)
                ok = [
                    h for h in hit
                    if h[3]["card_id"] >= 0
                    and ((dmg <= h[1] <= dmg + h[5]) or (h[2] and h[1] <= dmg + h[5]))
                ]
                if ok:
                    votes[lv] = ok
            if votes:
                best = (i, votes, hit)
                break
        if best is None:
            if not contested:
                why = f"a cost-only {name} (elixir drop of {cost}) with no victim to aim it: not played"
                unresolved.append({"tick": tick, "side": side, "card": name, "why": why})
            continue
        i, votes, hit = best

        def crowned(lv, hit=hit, card=card):
            # A CROWN TOWER IS A VICTIM TOO: one that took the area's own crown hit at that level
            # (`instant_crown_hit_at`); it votes with the units for that level (live 20261007-153404 t982: two kills
            # fit 13 to 17, the tower's 64 is level 14's)
            crown = instant_crown_hit_at(doc, card, lv)
            return [
                h for h in hit
                if h[3].get("role") == "tower" and crown is not None
                and ((crown <= h[1] <= crown + SPELL_HIT_SLACK) or (h[2] and h[1] <= crown + SPELL_HIT_SLACK))
            ]

        votes = {lv: v + crowned(lv) for lv, v in votes.items()}
        top = max(len(v) for v in votes.values())
        side_lv = [d["level"] for d in deploys if d["side"] == side and d.get("level") is not None]
        mode = Counter(side_lv).most_common(1)[0][0] if side_lv else None
        level = min((lv for lv, v in votes.items() if len(v) == top),
                    key=lambda lv: (abs(lv - mode) if mode is not None else 0, lv))
        dmg, crown = spell_damage_at(doc, card, level), instant_crown_hit_at(doc, card, level)
        victims = votes[level]
        # A PRESS THAT SHOWS NOTHING OF ITSELF: one victim that took the damage exactly (a kill fits many levels)
        # proves the spell where no press the payment could be shows
        alone = (
            contested and len(victims) < CONTESTED_MIN_VICTIMS and any(not h[2] for h in victims)
            and press_unseen(ents, per_tick_rows, ticks, i0, side, cost, doc, cards_by_name, min(
                (q["tick"] for q in plays if q.get("side") == side and q.get("cost") == cost and q["tick"] > tick),
                default=None,
            ))
        )
        if contested and (
            mode is None or abs(level - mode) > CONTESTED_LEVEL_SLACK
            or (len(victims) < CONTESTED_MIN_VICTIMS and not alone)
        ):
            continue  # left to the press (`ability_presses`)
        # THE UNITS IT SPARED: every other foe it could have reached that lost less than its damage there and lived
        spared = [
            h for h in hit
            if not h[2] and h[1] < (crown if h[3].get("role") == "tower" else dmg)
            and (h[3].get("role") != "tower" or crown is not None)
            and h[3].get("role") not in ("display", "unknown", "unknown_object")
            and h[4][ist] not in UNREACHABLE_STATES
            and not ((doc.get("units") or {}).get(h[3].get("unit") or "") or {}).get("shield_hitpoints")
        ]
        # A HIT SUMMED WITH ANOTHER: a unit that lost more than the damage and its slack took the area and another hit
        # on that frame; it reads no level, and the tile should reach it (not one in a state no area reaches)
        summed = [
            h for h in hit
            if h[3]["card_id"] >= 0 and h[1] > dmg + h[5]
            and h[3].get("role") not in ("display", "unknown", "unknown_object")
            and not (h[4] is not None and h[4][ist] in UNREACHABLE_STATES)
        ]
        radius = (card.get("spell") or {}).get("radius_milli") or card.get("area_damage_radius_milli") or 0
        pos, reached, overreached, summed_reached = cast_tile(
            [(h[0], area_body(doc, h[3])) for h in victims], [(h[0], area_body(doc, h[3])) for h in spared], radius,
            [(h[0], area_body(doc, h[3])) for h in summed],
        )
        if contested and reached < len(victims):
            continue
        n_towers = sum(1 for h in victims if h[3].get("role") == "tower")
        how = (
            f"the payment the live reader logged as a {p.get('card') or 'hero'} press"
            + (", which shows nothing of itself" if alone else "") + "; "
        ) if contested else ""
        out.append(
            {
                # dated on its damage's frame: the engine lands an instant area on its row's tick (r73: 33 of 33)
                "tick": ticks[i],
                "first_seen": tick,
                "tick_evidence": (
                    f"its damage on {ticks[i]}; {how}the caster's elixir drop of {cost} on {tick}"
                    " (header opponent_plays: nothing readable)"
                ),
                "side": side,
                "card": name,
                "card_id": name_to_id.get(name, cards_by_name[name].get("id", -1)),
                "kind": "spell",
                "level": level,
                "level_source": "damage",
                "level_evidence": (
                    f"cost-only cast: {len(victims) - n_towers} victims took its level-{level} damage on {ticks[i]}"
                    + (f", {n_towers} crown towers its crown hit {crown}" if n_towers else "")
                ),
                "count": 0,
                "keys": [],
                "pos": pos,
                "source": "cost_only",
                "aim": (
                    f"the tile centre reaching {reached} of the {len(victims)} units its damage hit"
                    f" and {overreached} of the {len(spared)} it spared"
                    + (f", and {summed_reached} of the {len(summed)} that took it with another hit" if summed else "")
                ),
            }
        )
    return out


#: How many ticks after a cast its spawned units may first be seen (A SPELL'S LEVEL FROM ITS SPAWN): a Goblin
#: Barrel's goblins land about 57 ticks after the cast from across the arena, a Barbarian Log's Barbarian about 31.
SPELL_SPAWN_WINDOW = 200
#: How near a cast row already there must be to a scheduled cast read off its spawns to stand for it (A SCHEDULED
#: SPELL'S CAST).
SCHEDULE_CAST_SLACK = 20


def spawn_schedule(card: dict) -> list[dict]:
    """A spell area's unit spawns, by delay (A SCHEDULED SPELL'S CAST): its schedule's CharacterType entries."""
    area = (card.get("spell") or {}).get("area_effect_object") or {}
    entries = [e for e in (area.get("schedule") or {}).get("entries") or [] if e.get("spawn_type") == "CharacterType"]
    return sorted(entries, key=lambda e: e.get("delay_ms") or 0)


#: A SPELL SUMMON'S CAST: how many ticks before its unit's spawn tick a cast row of its card on its side may stand and
#: still be that cast (a tapped Heal's row sits on its spirit's first frame: 4 of 4 in ob10).
SUMMON_CAST_SLACK = 3


def summon_casts(
    spawned_groups: list[dict], ents: dict, ticks: list[int], cards_by_name: dict, deploys: list[dict], doc: dict
) -> list[dict]:
    """A SPELL SUMMON'S CAST (module doc): a spell card that deploys a unit (cards.json `spell.summon`: the Heal card's
    HealSpirit) shows no object for its cast, only its unit, born deploying under the card's id. One row per spawned
    group of that unit first seen deploying that no cast row of the card on its side stands for (a tapped cast's,
    within SUMMON_CAST_SLACK before its spawn tick to its first frame): dated as a deploy group is (`refine_spawn_tick`
    on the unit's own DeployTime), at its creation point's tile centre, its level the unit's (`spawn_keys`). Live, ob10:
    53 spirits, 4 with a tapped row; all 53 first seen in state 4, 49 of them 19 frames deploying from a gap-free first
    frame, and 52 on a drop of the card's cost (the other across a 121-tick gap)."""
    out = []
    for g in spawned_groups:
        card = cards_by_name.get(g["card"]) or {}
        unit = ((card.get("spell") or {}).get("summon") or {}).get("character")
        if card.get("kind") != "spell" or not unit or g["unit"] != unit:
            continue
        members = sorted((ents[k] for k in g["keys"] if k in ents), key=lambda e: e["key"])
        if not members or any((e.get("states") or [(0, None)])[0][1] not in (4, STATE_STAGGER_WAIT) for e in members):
            continue
        e = members[0]
        fi = e["first_index"]
        deploy_ms = ((doc.get("units") or {}).get(unit) or {}).get("deploy_time_ms")
        tick, first_seen, evidence = refine_spawn_tick(
            ticks, fi, e.get("states", []), deploy_ms, positions=e.get("positions", []) if len(members) == 1 else None
        )
        if any(
            d["kind"] == "spell" and d["side"] == g["side"] and d["card"] == g["card"]
            and tick - SUMMON_CAST_SLACK <= d["tick"] <= first_seen
            for d in deploys + out
        ):
            continue
        pts = [tuple(m["c0"]) if m.get("c0") is not None else (m["x0"], m["y0"]) for m in members]
        cx, cy = sum(x for x, _ in pts) // len(pts), sum(y for _, y in pts) // len(pts)
        out.append(
            {
                "tick": tick,
                "first_seen": first_seen,
                "tick_evidence": f"its {unit}'s spawn ({evidence})",
                "side": g["side"],
                "card": g["card"],
                "card_id": g["card_id"],
                "kind": "spell",
                "level": None,
                "count": 0,
                "keys": [],
                # the tile its unit was created on (a spell row is snapped to its tile and its unit laid as a troop's)
                "pos": [
                    cx // TILE_NATIVE * TILE_NATIVE + TILE_NATIVE // 2,
                    cy // TILE_NATIVE * TILE_NATIVE + TILE_NATIVE // 2,
                ],
                "source": "summon",
                "spawn_keys": [m["key"] for m in members],
                "_after": ticks[fi - 1] if fi > 0 else first_seen - 1,
            }
        )
    return out


def schedule_casts(
    spawned_groups: list[dict], ents: dict, ticks: list[int], cards_by_name: dict, deploys: list[dict]
) -> list[dict]:
    """The casts a scheduled spell's spawns give away (module doc, A SCHEDULED SPELL'S CAST): one row per cast no cast
    row of the card on its side already stands for."""
    members: dict[tuple, list[dict]] = defaultdict(list)
    for g in spawned_groups:
        card = cards_by_name.get(g["card"]) or {}
        if card.get("kind") == "spell" and spawn_schedule(card):
            members[(g["side"], g["card"])].extend(ents[k] for k in g["keys"] if k in ents)
    def point(e):
        return tuple(e["c0"]) if e.get("c0") is not None else (e["x0"], e["y0"])

    out = []
    for (side, name), es in sorted(members.items()):
        card = cards_by_name[name]
        entries = spawn_schedule(card)
        life = ((card["spell"]["area_effect_object"].get("life_duration_ms") or 0) + 49) // 50
        es.sort(key=lambda e: (e["first_index"], e["key"]))
        while es:
            start = ticks[es[0]["first_index"]]
            cast = [e for e in es if ticks[e["first_index"]] <= start + life]
            es = es[len(cast):]
            pairs = list(zip(cast, entries, strict=False))  # a cast cut short by the battle's end shows fewer
            tick = min(ticks[e["first_index"]] - (en.get("delay_ms") or 0) // 50 for e, en in pairs)
            xs = [point(e)[0] for e, en in pairs if (en.get("x") or {}).get("offset_milli") == 0]
            ys = [point(e)[1] for e, en in pairs if (en.get("y") or {}).get("offset_milli") == 0]
            if not xs or not ys:
                continue
            if any(
                d["kind"] == "spell" and d["side"] == side and d["card"] == name
                and abs(d["tick"] - tick) <= SCHEDULE_CAST_SLACK
                for d in deploys
            ):
                continue
            out.append(
                {
                    "tick": tick,
                    "first_seen": ticks[cast[0]["first_index"]],
                    "tick_evidence": f"its first {len(pairs)} spawns less their schedule delays",
                    "side": side,
                    "card": name,
                    "card_id": cast[0]["card_id"],
                    "kind": "spell",
                    "level": None,
                    "count": 0,
                    "keys": [],
                    "pos": [int(statistics.median(xs)), int(statistics.median(ys))],
                    "source": "schedule",
                    "spawn_keys": [e["key"] for e in cast],
                }
            )
    return out


def spell_levels_from_spawn(deploys: list[dict], spawned_groups: list[dict], ents: dict) -> None:
    """A spell's level off the units it put down (module doc, A SPELL'S LEVEL FROM ITS SPAWN)."""
    claimed: set[int] = set()
    for d in sorted((d for d in deploys if d["kind"] == "spell"), key=lambda d: d["tick"]):
        if d.get("spawn_keys"):
            levels = [ents[k]["level"] for k in d.pop("spawn_keys") if k in ents]
        else:
            group = next(
                (
                    g for i, g in enumerate(spawned_groups)
                    if i not in claimed and g["side"] == d["side"] and g["card"] == d["card"]
                    and d["tick"] <= g["tick"] <= d["tick"] + SPELL_SPAWN_WINDOW
                ),
                None,
            )
            if group is None:
                continue
            claimed.add(spawned_groups.index(group))
            levels = [ents[k]["level"] for k in group["keys"] if k in ents]
        if not levels:
            continue
        level = Counter(levels).most_common(1)[0][0]
        if level != d.get("level"):
            note = f"its spawn's level {level} (was {d.get('level')}, {d.get('level_source')})"
            d["level_evidence"] = f"{d['level_evidence']}; {note}" if d.get("level_evidence") else note
            d["level"], d["level_source"] = level, "spawn"


def mirror_spawns(deploys: list[dict], spawned_groups: list[dict], ents: dict, doc: dict, cards_by_name: dict) -> int:
    """A MIRRORED SPELL'S UNITS (module doc): the units a Mirror cast of a spell puts down carry the Mirror's id, which
    the Mirror card derives no object for (`no_object`). Each Mirror row of a spell (`kind` mirror, no keys,
    `mirrored` a spell), in tick order, takes the earliest unclaimed group of its side under its id with no object,
    first seen within SPELL_SPAWN_WINDOW ticks after it, when every member reads as an object of the copied card
    (`classify_unit`: the Goblin Barrel's BarrelGoblin). The members and the group are renamed that card, and the row
    takes their level (`level_source` spawn), as a cast does from its spawn. Returns the groups renamed."""
    claimed: set[int] = set()
    renamed = 0
    for d in sorted((d for d in deploys if d["kind"] == "mirror" and not d.get("keys")), key=lambda d: d["tick"]):
        copied = cards_by_name.get((d.get("mirrored") or {}).get("card")) or {}
        if copied.get("kind") != "spell":
            continue
        gi = next(
            (
                i for i, g in enumerate(spawned_groups)
                if i not in claimed and g["side"] == d["side"] and g["card_id"] == d["card_id"]
                and g["hp_match"] == "no_object" and d["tick"] <= g["tick"] <= d["tick"] + SPELL_SPAWN_WINDOW
            ),
            None,
        )
        if gi is None:
            continue
        g = spawned_groups[gi]
        members = [ents[k] for k in g["keys"] if k in ents]
        reads = [classify_unit(doc, copied, e["level"], e["max_hp"]) for e in members]
        if not members or any(how not in ("exact", "nearest") for _, _, how in reads):
            continue
        claimed.add(gi)
        for e, (unit, _, how) in zip(members, reads, strict=True):
            e["card"], e["unit"], e["hp_match"], e["role"] = copied["name"], unit, how, "spawned"
        g["card"], g["unit"], g["role"] = copied["name"], reads[0][0], "spawned"
        g["hp_match"] = Counter(how for _, _, how in reads).most_common(1)[0][0]
        g["mirror_of"] = f"the units of the Mirror cast at {d['tick']}, a copy of {copied['name']}"
        level = Counter(e["level"] for e in members).most_common(1)[0][0]
        if level != d.get("level"):
            note = f"its spawn's level {level} (was {d.get('level')}, {d.get('level_source')})"
            d["level_evidence"] = f"{d['level_evidence']}; {note}" if d.get("level_evidence") else note
        d["level"], d["level_source"] = level, "spawn"
        renamed += 1
    return renamed


def spell_damage_at(doc: dict, card: dict, level: int) -> int | None:
    """A damaging spell's hit on a troop or a building at a unified level, scaled as the engine scales it (card.rs
    `level_multiplier`: the ladder entered at level_scaling.base_level, truncating division). A spell with no damage of
    its own whose area strikes with a projectile (`area_strike`: the Lightning's bolt, 413 at its base; the Royal
    Delivery's crate, 150) hits with that projectile's. None for a card with neither, and for a level its ladder does
    not have."""
    base = card.get("damage")
    if base is None:
        base = area_strike(card).get("damage")
    return scaled_at(doc, card, base, level)


def area_strike(card: dict) -> dict:
    """The projectile a spell's area effect strikes with (cards.json `spell.area_effect_object.projectile`: the
    Lightning's bolt, the Royal Delivery's crate), or {}. Its hits come `effect_leads` after the cast."""
    return ((card.get("spell") or {}).get("area_effect_object") or {}).get("projectile") or {}


def spell_pulse_at(doc: dict, card: dict, level: int, building: bool) -> int | None:
    """One pulse of a spell whose area's buff deals damage over time, at a unified level, as the engine deals it
    (status.rs `pulse_amount`, calibration status.BUFF_PULSE_AMOUNT scaled_per_second_times_frequency: the level-scaled
    DamagePerSecond's HitFrequency share, truncated; state.rs: times the buff's BuildingDamagePercent on a building,
    truncated). Poison, 36 a second at 1000 ms: 83 at level 10, 92 at 11, 111 at 13. The Earthquake, 32 at 1000 ms and
    350 % on a building: 81 on a troop and 283 on a building at 11. None for a card whose area does not pulse twice in
    its life (a train needs two pulses: the Tornado's 550 ms in a 1050 ms area), and for a level its ladder lacks."""
    area = (card.get("spell") or {}).get("area_effect_object") or {}
    buff = area.get("buff") or {}
    dps, every = buff.get("damage_per_second"), buff.get("hit_frequency_ms")
    if not dps or not every or every <= 0 or (area.get("life_duration_ms") or 0) < 2 * every:
        return None
    per_second = scaled_at(doc, card, dps, level)
    if per_second is None:
        return None
    pulse = per_second * every // 1000
    if building and buff.get("building_damage_percent"):
        pulse = pulse * buff["building_damage_percent"] // 100
    return pulse


def scaled_at(doc: dict, card: dict, base: int | None, level: int) -> int | None:
    """`base` at a unified level on `card`'s ladder (`spell_damage_at`); None for no base, or a level it lacks."""
    ls = card.get("level_scaling")
    if not base or not ls:
        return None
    first = ls.get("base_level", doc["rarities"][ls["rarity"]]["relative_level"] + 1)
    # the ladder continued one level past its count (card.rs LEVELS_PAST_COUNT: the rarity's unused_tail)
    ladder = doc["rarities"][ls.get("ladder_rarity") or ls["rarity"]]
    table = ls["multiplier_percent_by_level"] + ladder.get("unused_tail", [])[:LEVELS_PAST_COUNT]
    step = level - first
    return base * table[step] // 100 if 0 <= step < len(table) else None


#: The levels past a rarity's count a card is played at (card.rs LEVELS_PAST_COUNT): the live max-level cards' 17.
LEVELS_PAST_COUNT = 1


def spell_tower_damage_at(doc: dict, card: dict, level: int) -> int | None:
    """What a projectile spell's hit takes off a crown tower at `level`: its damage less the part its crown share
    (cards.json `crown_tower_damage_percent`) removes, floored as the engine floors it (`damage - floor(damage x (100 -
    share) / 100)`). Measured on the 2026-10 live set (Parity, r64): a Fireball at 11 takes 159 off a tower (690 at
    23 %; rounding to nearest gives 158), a Rocket at 16 546 three times. None for a spell with no projectile (a Zap's
    tower hit is its own TowerDamage) or no share."""
    # the card's own projectile, else the one its area strikes with (`area_strike`: the Lightning's bolt, 25 %)
    strike = card if card.get("projectile") else area_strike(card)
    pct = strike.get("crown_tower_damage_percent")
    dmg = spell_damage_at(doc, card, level)
    if not strike or pct is None or dmg is None:
        return None
    return dmg - dmg * (100 - pct) // 100


def playable_levels(doc: dict, card: dict) -> range:
    """The unified levels a card can be played at: its CARD rarity's ladder (card.rs `level_multiplier`: the local
    level, level - relative_level, in 1..=level_count + LEVELS_PAST_COUNT). A Log is a Legendary, 9 to 17, though its
    damage scales on the Common ladder from 1: a hit that only a level-8 Log could land is not a Log's. The whole
    ladder for a card whose rarity the table does not list."""
    r = doc["rarities"].get(card.get("rarity") or "")
    if not r:
        return range(1, 17 + LEVELS_PAST_COUNT)
    return range(r["relative_level"] + 1, r["relative_level"] + r["level_count"] + LEVELS_PAST_COUNT + 1)


def strike_pulses_at(doc: dict, card: dict, level: int) -> list[int]:
    """A LASER BALL'S PULSES (the Void, DarkMagic: cards.json `strike_area` of kind laser_ball): what one strike deals
    a character at a unified level, one value per count tier (the tier's buff, lasting one pulse: its level-scaled
    DamagePerSecond's HitFrequency share, truncated, as status.rs `pulse_amount` deals it). DarkMagic at 15: 1011 on a
    lone victim, 429 on two to four, 223 on more; at 16 1112, 472, 245. [] for a card with no laser ball, or a level
    its ladder lacks."""
    sa = ((card.get("spell") or {}).get("area_effect_object") or {}).get("strike_area") or {}
    if sa.get("kind") != "laser_ball":
        return []
    out = []
    for tier in sa.get("tiers") or []:
        b = tier.get("buff") or {}
        per_second = scaled_at(doc, card, b.get("damage_per_second"), level)
        if per_second is None or not b.get("hit_frequency_ms"):
            return []
        out.append(per_second * b["hit_frequency_ms"] // 1000)
    return out


def pulse_period_ticks(card: dict) -> int:
    """The ticks between two pulses on one victim: the area buff's HitFrequency (Poison, the Earthquake: 20), else a
    laser ball's strike HitFrequency (DarkMagic: 1000 ms, 20); 0 for neither."""
    area = (card.get("spell") or {}).get("area_effect_object") or {}
    every = (area.get("buff") or {}).get("hit_frequency_ms") or (area.get("strike_area") or {}).get("hit_frequency_ms")
    return (every or 0) // TICK_MS


def spell_pulse_votes(d: dict, doc: dict, card: dict, ents: dict, per_tick_rows: list, ticks: list, i0: int) -> Counter:
    """A PULSING SPELL'S LEVEL (spell_levels_from_damage): per playable level, how many drops inside SPELL_HIT_WINDOW
    frames from `i0`, on enemies that are not towers, stood within the area's radius + SPELL_VICTIM_MARGIN of the cast
    point and lived, are that level's pulse (`spell_pulse_at`, up to SPELL_HIT_SLACK more; a laser ball's: any of its
    tiers', `strike_pulses_at`) on a victim that takes such a pulse again one HitFrequency (SPELL_PULSE_TOLERANCE)
    before or after."""
    ix, iy, ihp = (TRUTH_COLUMNS.index(c) for c in ("x", "y", "hp"))
    area = card["spell"]["area_effect_object"]
    every = pulse_period_ticks(card)
    reach = (area.get("radius_milli") or 0) + SPELL_VICTIM_MARGIN
    foes = [e for e in ents.values() if e["side"] != d["side"] and e["card_id"] >= 0]
    drops: dict[int, list[tuple[int, int]]] = defaultdict(list)
    for i in range(max(i0, 1), min(i0 + SPELL_HIT_WINDOW, len(per_tick_rows))):
        for e in foes:
            a, b = per_tick_rows[i - 1].get(e["key"]), per_tick_rows[i].get(e["key"])
            if a is None or b is None or b[ihp] <= 0 or a[ihp] <= b[ihp]:
                continue
            if math.dist((a[ix], a[iy]), d["pos"]) <= reach:
                drops[e["key"]].append((ticks[i], a[ihp] - b[ihp]))
    votes: Counter = Counter()
    for key, seen in drops.items():
        building = ents[key].get("kind_first") in BUILDING_KINDS
        for lv in playable_levels(doc, card):
            pulse = spell_pulse_at(doc, card, lv, building)
            pulses = [pulse] if pulse is not None else strike_pulses_at(doc, card, lv)
            at = [t for t, x in seen if any(p <= x <= p + SPELL_HIT_SLACK for p in pulses)]
            votes[lv] += sum(1 for t in at if any(abs(abs(t - u) - every) <= SPELL_PULSE_TOLERANCE for u in at))
    return +votes


def pulse_dates(
    deploys: list[dict], doc: dict, cards_by_name: dict, ents: dict, per_tick_rows: list, ticks: list, table: str
) -> bool:
    """A PULSING SPELL FIRST SEEN AFTER A FRAME GAP (module doc): such a Poison or Earthquake row takes the one cast
    tick inside the gap its pulse train fits. True when a row moved."""
    if table == "15.535.29":
        return False
    ix, iy, ihp = (TRUTH_COLUMNS.index(c) for c in ("x", "y", "hp"))
    index_of = {t: i for i, t in enumerate(ticks)}
    moved = False
    for d in deploys:
        first = PULSE_AFTER_DROP.get(d["card"])
        if first is None or d["kind"] != "spell" or d.get("level") is None or d.get("first_seen") != d["tick"]:
            continue
        i0 = index_of.get(d["tick"])
        if not i0 or ticks[i0] - ticks[i0 - 1] <= 1:
            continue
        card = cards_by_name.get(d["card"]) or {}
        area = (card.get("spell") or {}).get("area_effect_object") or {}
        every = ((area.get("buff") or {}).get("hit_frequency_ms") or 0) // TICK_MS
        if every <= 0:
            continue
        reach = (area.get("radius_milli") or 0) + SPELL_VICTIM_MARGIN
        foes = [e for e in ents.values() if e["side"] != d["side"] and e["card_id"] >= 0]
        # each pulse a victim shows: (the frame before it, its own frame)
        seen = []
        for i in range(i0, min(i0 + SPELL_HIT_WINDOW, len(per_tick_rows))):
            for e in foes:
                a, b = per_tick_rows[i - 1].get(e["key"]), per_tick_rows[i].get(e["key"])
                if a is None or b is None or b[ihp] <= 0 or a[ihp] <= b[ihp]:
                    continue
                if math.dist((a[ix], a[iy]), d["pos"]) > reach:
                    continue
                pulse = spell_pulse_at(doc, card, d["level"], e.get("kind_first") in BUILDING_KINDS)
                if pulse is not None and pulse <= a[ihp] - b[ihp] <= pulse + SPELL_HIT_SLACK:
                    seen.append((ticks[i - 1], ticks[i]))
        span = ticks[i0] - ticks[i0 - 1]
        fits = {
            t: sum(1 for lo, hi in seen if any(lo < t + first + every * k <= hi for k in range(SPELL_HIT_WINDOW)))
            for t in range(ticks[i0 - 1] + 1, ticks[i0] + 1)
        }
        top = max(fits.values())
        best = [t for t, n in fits.items() if n == top]
        if top < PULSE_DATING_MIN or len(best) != 1 or best[0] == d["tick"]:
            continue
        d["tick_evidence"] = (
            f"its pulse train: {top} of the {len(seen)} pulses its victims show fall on {best[0]} + {first} +"
            f" {every}k (first frame {d['tick']}, after a frame gap of {span})"
        )
        d["tick"], d["timing"] = best[0], "pulse_train"
        moved = True
    return moved


def hit_span(d: dict, card: dict, evo: dict | None) -> tuple | None:
    """A SPELL'S HIT FRAMES (module doc): (first tick, last tick, path start, path end, roll) over which a cast the
    effects stream shows hits, read off its objects: a projectile spell (a Fireball, a Rocket, a Snowball, an Arrows
    volley) on its first wave's landings, from the first object's last sighting + 1 (the drop shows on the next
    frame present) to the last landing of the objects departing with it, around its point; an evolved roll
    (`evo_roll_cast`) on its ball's capture, CAPTURE_DELAY_TICKS after the flight's landing, roll_speed a tick along
    the ball's line; a rolling spell (the Log, the Barbarian Barrel: its projectile spawns one with a range) along
    its ball's line, from the ball's first sighting to its arrival, each victim on the frames its ball reaches it
    (`roll`: the ball's speed a tick and its first sighting; ROLL_LEAD). () when the objects never land inside the
    capture; None for every other cast (no objects, an area, a strike), which keeps the first drop after its tick."""
    objs = d.get("objects") or []
    if d.get("source") != "effect" or not objs:
        return None
    proj = card.get("projectile") or {}
    if (proj.get("spawn_projectile") or {}).get("projectile_range_milli"):
        ball = next(
            (o for o in objs[1:] if math.dist(o["launch"], objs[0]["target"]) <= ROLL_LAUNCH_TOLERANCE), None
        )
        if ball is None:
            return None
        end = ball["arrival"] if ball.get("arrival") is not None else ball["last_seen"]
        speed = proj["spawn_projectile"].get("speed") or 0
        roll = (speed, ball["first"]) if speed > 0 else None
        return ball["first"], end, tuple(ball["launch"]), tuple(ball["target"]), roll
    if d.get("form") == "ev1" and (evo or {}).get("evo_capture") and len(objs) == 2:
        flight, ball = objs
        if flight.get("arrival") is None:
            return ()
        h = flight["last_seen"] + 1 + CAPTURE_DELAY_TICKS
        (x0, y0), (x1, y1) = ball["launch"], ball["target"]
        k = min(1.0, evo["evo_capture"]["roll_speed"] * CAPTURE_DELAY_TICKS / (math.dist((x0, y0), (x1, y1)) or 1))
        p = (round(x0 + (x1 - x0) * k), round(y0 + (y1 - y0) * k))
        return h, h, p, p, None
    if not proj.get("damage") or proj.get("spawn_projectile"):
        return None
    first = [o for o in objs if o.get("depart") == objs[0].get("depart")] or objs[:1]
    lands = [o["last_seen"] + 1 for o in first if o.get("arrival") is not None]
    if not lands:
        return ()
    p = tuple(d["pos"])
    return min(lands), max(lands), p, p, None


def path_dist(p: tuple, a: tuple, b: tuple) -> float:
    """How far point `p` stands from the segment a-b (a point when a == b)."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = dx * dx + dy * dy
    t = 0.0 if n == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / n))
    return math.dist(p, (a[0] + t * dx, a[1] + t * dy))


def spell_levels_from_damage(
    deploys: list[dict], doc: dict, cards_by_name: dict, ents: dict, per_tick_rows: list, ticks: list
) -> None:
    """A damaging spell's LEVEL, read off what its first hit took. A capture records no level for a cast, so a spell
    row takes its side's mode (`level_source` "side mode"). That is wrong where a side levels its spells apart from its
    troops: 20260918-112751's side-0 Fireball of tick 583 took 357 from a Goblin Hut on 607 (358 with the hut's decay
    tick), its ladder's level 4, where the side mode 3 plays 325. The spell's HIT is the first frame, from its row's
    tick on, on which an enemy that is not a tower (card id >= 0) and stood within the spell's radius +
    SPELL_VICTIM_MARGIN of its point loses at least the spell's least damage and lives. A level fits when every such
    drop is its damage at that level up to SPELL_HIT_SLACK more, and, where the hit KILLS an enemy in reach (it is gone
    or at 0 on the hit's frame, its last hp at least the least damage), the damage up to SPELL_HIT_SLACK more covers
    that last hp (item 58: 20260918-115249.b1's side-0 Fireballs of t2074 and t3183 kill a 358-hp Goblin Hut, its
    decay tick included, and a 351-hp Musketeer, where the side mode's level 3 lands 326; level 4's 357 covers both,
    and at level 4 the report reaches the bar). A kill another hit shares the tick with reads as the spell's alone.
    Only the levels the card can be played at are tried (`playable_levels`): a Log is a Legendary, so a drop that only
    its level 8 lands (live 20261007-005625-A read Logs at 2, 6 and 8, and the harness dropped each row as a level the
    card does not have) is no Log hit. One fitting level replaces the side mode
    (`level_source` "damage"); several are settled by the one nearest the side mode; none keep the side mode. The drops
    are in `level_evidence` either way.

    A PULSING SPELL'S LEVEL: a spell whose area's buff deals damage over time (Poison, the Earthquake: `spell_pulse_at`)
    has no `damage`, so no hit of it was read and every cast kept the side mode; live, our Poison at the side mode 12
    dealt level 11's 92 a pulse and at 14 level 13's 111. Nor is its first drop its hit: its first pulse falls 25 ticks
    after the elixir drop and other damage lands before it (the first-drop rule fits no level on 243 of the 637 live
    casts). Its PULSE TRAINS vote instead (`spell_pulse_votes`): a drop inside the window on an enemy within the area's
    radius + SPELL_VICTIM_MARGIN that a level's pulse explains (up to SPELL_HIT_SLACK more) votes for that level when
    the same victim takes that pulse again one HitFrequency (SPELL_PULSE_TOLERANCE) before or after; the most votes
    win, a tie the one nearest the side mode, and an unread cast takes its card level (below). Live, 248 fixtures: 584
    of 637 Poison casts read off their trains, no cast's votes split, and 597 change level (12 -> 11 on 285, 12 -> 10
    on 6, 14 -> 13 on 306, by train or card level); the Earthquake reads 9, 11 and 12 in different battles (troops 67,
    81, 89 a pulse; buildings 234, 283, 311 and their decay tick), and 11 of its 27 casts change. A LASER BALL
    (DarkMagic: its area strikes every 1000 ms with the buff of the tier its victims' count falls in,
    `strike_pulses_at`) has neither, so it was never read; its strikes vote as trains do, a drop that is any tier's
    pulse at a level (live 20261008-041851-A t1472: 429 twice on a Giant Buffer, level 15's two-to-four tier, where the
    side mode 16 deals 472; live ob12, 6 of 14 casts read, 3 off the side mode).

    A cast the effects stream shows is read on its HIT FRAMES (module doc, `hit_span`), every one of them voting.

    ONE LEVEL PER CARD PER SIDE: a card has one level in a battle, so a read cast its side's other reads of the card
    outvote (one level holds more reads than any other) takes that level (`level_source` "card level"). A cast whose
    hit is not read (no drop inside the window, or none any level fits) takes
    the level its side's other casts of the same card were read at (`level_source` "card level"; the most read, the
    one nearest the side mode on a tie, then the lowest), and the side mode only when none was read. 20260918-112751's
    side 0 cast three Fireballs: the first two read level 4, and the third (tick 3032) fell to the side mode 3; at 4 the
    fixture gains 1,186 unit-ticks within 250 and 1,130 hp exact (parity, round 9 item 39). It is the one card in the 73
    fixtures cast at two levels by one side."""
    ix, iy, ihp = (TRUTH_COLUMNS.index(c) for c in ("x", "y", "hp"))
    index_of = {t: i for i, t in enumerate(ticks)}
    read: dict[tuple, Counter] = defaultdict(Counter)
    read_rows: set[int] = set()
    ambiguous: dict[int, list[int]] = {}
    evo_by_card = {r["form_of"]: r for r in doc.get("evolutions") or [] if r.get("form_of")}
    for d in deploys:
        if d["kind"] != "spell" or d.get("level_source") != "side mode" or d.get("level") is None:
            continue
        card = cards_by_name.get(d["card"]) or {}
        pulsing = spell_pulse_at(doc, card, d["level"], False) is not None or bool(
            strike_pulses_at(doc, card, d["level"])
        )
        if not pulsing and spell_damage_at(doc, card, d["level"]) is None:
            continue
        reach = (card.get("area_damage_radius_milli") or (card.get("projectile") or {}).get("radius_milli") or 0)
        if not reach and area_strike(card):
            # a spell whose area strikes with a projectile hits anywhere in its area (the Lightning's bolts, 3500) or
            # where its projectile splashes (the Royal Delivery's crate, 3000)
            area = card["spell"]["area_effect_object"]
            reach = area_strike(card).get("radius_milli") or area.get("radius_milli") or 0
        reach += SPELL_VICTIM_MARGIN
        i0 = index_of.get(d["tick"])
        if i0 is None and d.get("source") == "effect":
            # a cast dated before its first sighting (`launch_tick`): its hit is looked for from that sighting on
            i0 = index_of.get(d.get("first_seen"))
        if i0 is None:
            continue
        if pulsing:
            # A PULSING SPELL'S LEVEL: its pulse trains vote (`spell_pulse_votes`); the most votes win
            votes = spell_pulse_votes(d, doc, card, ents, per_tick_rows, ticks, i0)
            fits = [lv for lv, n in votes.items() if n == max(votes.values())]
            d["level_evidence"] = (
                f"pulse trains: level votes {dict(sorted(votes.items()))}; fitting levels {sorted(fits)}"
                if votes else "no pulse train on an enemy within its reach inside the window"
            )
            if fits:
                best = min(fits, key=lambda lv: (abs(lv - d["level"]), lv))
                read[(d["side"], d["card"])][best] += 1
                read_rows.add(id(d))
                if best != d["level"]:
                    d["level"], d["level_source"] = best, "damage"
            continue
        foes = [e for e in ents.values() if e["side"] != d["side"] and e["card_id"] >= 0]
        # A CROWN TOWER IS A VICTIM TOO (`spell_tower_damage_at`): a spell that only hit a tower read no level, and 17
        # of 25 tower hits of Rockets and Fireballs read on the side mode missed the level (Parity, r64)
        towers = [e for e in ents.values() if e["side"] != d["side"] and e["card_id"] < 0]
        # a drop below the spell's least damage is not its hit (a building's decay tick, a troop's chip); both the least
        # damage and the fitting levels are over the levels the card can be played at (`playable_levels`)
        playable = playable_levels(doc, card)
        least = min((x for lv in playable if (x := spell_damage_at(doc, card, lv)) is not None), default=None)
        if least is None:
            continue
        least_tower = min(
            (x for lv in playable if (x := spell_tower_damage_at(doc, card, lv)) is not None), default=None
        )

        def before(key, i):
            # the victim's last frame present before frame i (a frame that lost the entity does not hide the drop)
            for j in range(i - 1, max(i - 4, -1), -1):
                r = per_tick_rows[j].get(key)
                if r is not None:
                    return r
            return None

        # A SPELL'S HIT FRAMES (`hit_span`): a cast the effects stream shows is read where and when its objects land
        span = hit_span(d, card, evo_by_card.get(d["card"]))
        if span == ():
            d["level_evidence"] = "its objects never land inside the capture"
            continue
        if span is not None:
            lo, hi, pa, pb, roll = span
            i_lo = next((j for j, t in enumerate(ticks) if t >= lo), len(ticks))
            i_hi = next((j for j, t in enumerate(ticks) if t >= hi), len(ticks) - 1)
            frames_read = range(max(i_lo, 1), min(i_hi + 1, len(per_tick_rows)))
        else:
            pa = pb = tuple(d["pos"])
            roll = None
            # a spell whose area strikes later (`effect_leads`: the Lightning's first bolt 10 ticks after its cast, the
            # Royal Delivery's crate 40) is looked for from that strike on, so no earlier drop passes for it
            lead = effect_leads(card)[0]
            if lead:
                i0 = next((j for j in range(i0, len(ticks)) if ticks[j] >= d["tick"] + lead), len(ticks))
            frames_read = range(max(i0, 1), min(i0 + SPELL_HIT_WINDOW, len(per_tick_rows)))

        def reached(p, i, tower, pa=pa, pb=pb, roll=roll):
            # A ROLL HITS A VICTIM AS IT REACHES IT: the victim stands ROLL_LEAD ahead of the ball's centre on the
            # drop's frame (the ball `speed` a tick from its first sighting on its launch, to its line's end)
            if roll is None:
                return True
            speed, first = roll
            n = math.dist(pa, pb) or 1
            along = ((p[0] - pa[0]) * (pb[0] - pa[0]) + (p[1] - pa[1]) * (pb[1] - pa[1])) / n
            lead = along - min(speed * (ticks[i] - first), n)
            return ROLL_LEAD[0] <= lead < ROLL_LEAD[1] + (ROLL_TOWER_LEAD_EXTRA if tower else 0)

        def frame_hit(i, pa=pa, pb=pb, reach=reach, foes=foes, towers=towers, least=least, least_tower=least_tower):
            drops, kills, tower_drops = [], [], []
            if least_tower is not None:
                for e in towers:
                    a, b = before(e["key"], i), per_tick_rows[i].get(e["key"])
                    if a is None or b is None or a[ihp] <= 0 or b[ihp] <= 0:
                        continue
                    near = path_dist((a[ix], a[iy]), pa, pb) <= reach + TOWER_REACH_MARGIN
                    if near and a[ihp] - b[ihp] >= least_tower and reached((a[ix], a[iy]), i, True):
                        tower_drops.append(a[ihp] - b[ihp])
            for e in foes:
                a, b = before(e["key"], i), per_tick_rows[i].get(e["key"])
                if a is None or a[ihp] <= 0 or path_dist((a[ix], a[iy]), pa, pb) > reach:
                    continue
                if not reached((a[ix], a[iy]), i, False):
                    continue
                if hp_unread(per_tick_rows, e["key"], i):
                    continue  # AN UNREAD HP: healed above its max, not killed
                # A KILL BOUNDS THE LEVEL (item 58): an enemy in reach whose last hp is at least the spell's least
                # damage and that is gone (or at 0) on the hit's frame took at least that much.
                if b is None or b[ihp] <= 0:
                    if a[ihp] >= least:
                        kills.append(a[ihp])
                    continue
                if a[ihp] - b[ihp] >= least:
                    drops.append(a[ihp] - b[ihp])
            if drops or kills or tower_drops:
                return ticks[i], sorted(drops), sorted(kills), sorted(tower_drops)
            return None

        def fitting(hit, with_towers, card=card, playable=playable):
            return [
                lv for lv in playable
                if (dmg := spell_damage_at(doc, card, lv)) is not None
                and all(dmg <= x <= dmg + SPELL_HIT_SLACK for x in hit[1])
                and all(dmg + SPELL_HIT_SLACK >= k for k in hit[2])
                and (not with_towers or all(spell_tower_damage_at(doc, card, lv) == t for t in hit[3]))
            ]

        def fits_of(hit):
            # a tower's drop is the crown share exactly; one that another hit shares the frame with fits no level, and
            # the troops' drops decide alone
            fits = fitting(hit, True) if (hit[1] or hit[2]) or hit[3] else []
            if not fits and hit[3] and (hit[1] or hit[2]):
                fits = fitting(hit, False)
            return fits

        def note_of(hit, fits):
            kill_note = f"; kills of last hp {hit[2]}" if hit[2] else ""
            tower_note = f"; crown towers took {hit[3]}" if hit[3] else ""
            return f"hit on {hit[0]}: drops {hit[1]}{kill_note}{tower_note}; fitting levels {fits}"

        if span is None:
            # the first frame with a drop is the hit
            hit = next((h for i in frames_read if (h := frame_hit(i)) is not None), None)
            if hit is None:
                d["level_evidence"] = "no enemy within its reach lost hp inside the window"
                continue
            fits = fits_of(hit)
            d["level_evidence"] = note_of(hit, fits)
        else:
            # every hit frame of the span reads; a frame one level fits votes for it, the most votes win (a tie is no
            # read); with no such frame, the levels every frame's kills allow
            hits = [h for i in frames_read if (h := frame_hit(i)) is not None]
            if not hits:
                d["level_evidence"] = f"no enemy within its reach lost hp on its hit frames {lo}..{hi}"
                continue
            per_hit = [fits_of(h) for h in hits]
            votes = Counter(f[0] for f in per_hit if len(f) == 1)
            if votes:
                fits = sorted(lv for lv, n in votes.items() if n == max(votes.values()))
            else:
                bounded = [set(f) for f in per_hit if f]
                fits = sorted(set.intersection(*bounded)) if bounded else []
            d["level_evidence"] = "; ".join(note_of(h, f) for h, f in zip(hits[:4], per_hit[:4], strict=False)) + (
                f"; ... {len(hits)} hit frames" if len(hits) > 4 else ""
            ) + (f"; votes {dict(sorted(votes.items()))}" if len(hits) > 1 else "") + f"; read {fits}"
        if len(fits) > 1:
            # AN AMBIGUOUS HIT (kills bound a level only from below) is no read: the cast takes its side's read level
            # of the card where that is one of its fits (live 20261008-051029: Rockets whose kills fit 13 to 17 beside
            # three tower hits of 546, level 16 exactly)
            ambiguous[id(d)] = fits
            if d["level"] not in fits:
                d["level"], d["level_source"] = min(fits, key=lambda lv: (abs(lv - d["level"]), lv)), "damage"
        elif fits:
            best = fits[0]
            read[(d["side"], d["card"])][best] += 1
            read_rows.add(id(d))
            if best != d["level"]:
                d["level"] = best
                d["level_source"] = "damage"
    # one level per card per side: a read cast its side's other reads of the card outvote (one level holds more reads
    # than any other) takes that level, a coincidence of one victim's drop (live 20261008-174111-A side 1: Snowballs
    # read 11, 11, 11 and, off a Hog Rider's 288 = 179 + another hit, 16)
    for d in deploys:
        if d["kind"] != "spell" or id(d) not in read_rows:
            continue
        levels = read[(d["side"], d["card"])]
        (top, n), *rest = levels.most_common()
        if top == d["level"] or (rest and rest[0][1] == n):
            continue
        note = f"outvoted by the side's read casts of {d['card']}: levels {dict(sorted(levels.items()))}"
        d["level_evidence"] = f"{d['level_evidence']}; {note}" if d.get("level_evidence") else note
        d["level"], d["level_source"] = top, "card level"
    # an unread cast takes its side's read level of that card (an ambiguous one only when that level is one of its own
    # fits)
    for d in deploys:
        if d["kind"] != "spell" or id(d) in read_rows:
            continue
        if d.get("level_source") != "side mode" and id(d) not in ambiguous:
            continue
        levels = read.get((d["side"], d["card"]))
        if not levels:
            continue
        top = max(levels.values())
        level = min((lv for lv, n in levels.items() if n == top), key=lambda lv: (abs(lv - d["level"]), lv))
        if id(d) in ambiguous and level not in ambiguous[id(d)]:
            continue
        note = f"the side's read casts of {d['card']}: levels {dict(sorted(levels.items()))}"
        d["level_evidence"] = f"{d['level_evidence']}; {note}" if d.get("level_evidence") else note
        d["level"] = level
        d["level_source"] = "card level"


def tunnel_destinations(deploys: list[dict], ents: dict, per_tick_rows: list, cards_by_name: dict) -> None:
    """Give every deploy of a card that travels underground (`spawn_pathfind` in cards.json: the Miner, the Goblin
    Drill) its DESTINATION, the point it surfaces at, which the harness must play instead of `pos` (the tunnel's
    first frame, next to the owner's King). Measured on the client 16.402 corpus (083112):
    - no morph (the Miner): the SAME entity jumps to the destination and turns state 4 on the tick its tunnel ends,
      so the destination is its first state-4 position after its state-6 frames;
    - a morph (the Goblin Drill): the tunnel unit vanishes and the building appears on the next frame at the
      destination, so the destination is the first position of the entity of its side that first appears on the
      tunnel's last frame + 1 (+ 2 across a frame gap), the nearest to the tunnel's last position within
      TUNNEL_SURFACE_MAX.
    A deploy whose surfacing is not in the frames keeps no destination and says why in `destination_evidence`."""
    ix, iy, ist = (TRUTH_COLUMNS.index(c) for c in ("x", "y", "state"))
    by_key = {e["key"]: e for e in ents.values()}
    for d in deploys:
        sp = (cards_by_name.get(d.get("card")) or {}).get("spawn_pathfind")
        if not sp or not d.get("keys"):
            continue
        e = by_key.get(d["keys"][0])
        if e is None:
            continue
        rows = [(i, per_tick_rows[i].get(e["key"])) for i in range(e["first_index"], e["last_index"] + 1)]
        rows = [(i, r) for i, r in rows if r is not None]
        if not sp.get("morph"):
            dug = False
            for i, r in rows:
                dug = dug or r[ist] == 6
                if dug and r[ist] == 4:
                    d["destination"] = [r[ix], r[iy]]
                    d["destination_evidence"] = f"the unit's first state-4 frame after its tunnel, index {i}"
                    break
            else:
                if rows and rows[0][1][ist] == 4:
                    # the whole tunnel fell inside a frame gap: first seen already surfaced (083112-A, a 1-tick trip)
                    d["destination"] = [rows[0][1][ix], rows[0][1][iy]]
                    d["destination_evidence"] = "first seen already surfaced (state 4): the tunnel fell in a frame gap"
                else:
                    d["destination_evidence"] = "the unit never surfaced (state 6 -> 4) inside the frames"
            continue
        if not rows:
            continue
        last_i, last = rows[-1]
        best = None
        for o in ents.values():
            if o["side"] != e["side"] or o["key"] == e["key"] or o["first_index"] not in (last_i + 1, last_i + 2):
                continue
            r = per_tick_rows[o["first_index"]].get(o["key"])
            if r is None:
                continue
            dist = math.dist((r[ix], r[iy]), (last[ix], last[iy]))
            if dist <= TUNNEL_SURFACE_MAX and (best is None or dist < best[0]):
                best = (dist, o, r)
        if best is None:
            d["destination_evidence"] = "no entity of its side appeared next to the tunnel's last frame"
            continue
        d["destination"] = [best[2][ix], best[2][iy]]
        d["destination_evidence"] = (
            f"the {sp['morph']} entity (key {best[1]['key']}) that appeared on the frame after the tunnel's last,"
            f" {round(best[0])} from its last position"
        )


def tunnel_spawn_ticks(
    deploys: list[dict], ents: dict, ticks: list[int], towers: list[dict], cards_by_name: dict
) -> None:
    """Give every deploy of a card that travels underground the tick of its tunnel's FIRST frame, counted in tunnel
    steps from its owner's King. Measured on the client 16.402 corpus (083112, the seat that saw each first frame):
    a tunnel's first frame stands two SpawnPathfindSpeed steps out from its King's centre (the Goblin Drill 565 and
    596 for 600, the Miner 1245 for 1300), each tick after it one step more, so a first frame seen n steps out
    was the tunnel's first frame n - 2 ticks earlier. A Miner first seen already surfaced (state 4) shows its last
    tunnel point as its x2, y2, one tick before. The deploy-end and frame-gap rules do not reach this: a Miner's
    deploy timer starts when it SURFACES, and a frame gap leaves a range the latest end of which is a step late
    (083112-A: the Drills of 250 and 1487 are 249 and 1486 on the seat that saw them; the Miner of 1204 is 1203).
    The count is used only when the distance is within a quarter step of a whole number of steps (a straight
    start), and only when it moves the tick; `tick_evidence` then says so."""
    kings = {}
    for t in towers:
        if t.get("slot") == 0:
            kings[t["side"]] = (t["x"], t["y"])
    by_key = {e["key"]: e for e in ents.values()}
    for d in deploys:
        sp = (cards_by_name.get(d.get("card")) or {}).get("spawn_pathfind")
        if not sp or not d.get("keys") or not sp.get("speed"):
            continue
        e = by_key.get(d["keys"][0])
        king = kings.get(d.get("side"))
        if e is None or king is None or not e.get("states"):
            continue
        speed = sp["speed"]
        first_state = e["states"][0][1]
        t_first = ticks[e["first_index"]]
        if first_state == 6:
            p, t_p, seen = (e["x0"], e["y0"]), t_first, "first seen under ground"
        elif first_state == 4 and e.get("c0") is not None and tuple(e["c0"]) != (e["x0"], e["y0"]):
            p, t_p, seen = tuple(e["c0"]), t_first - 1, "first seen surfaced, its last tunnel point one tick before"
        else:
            continue
        dist = math.dist(p, king)
        n = round(dist / speed)
        if n < 2 or abs(dist - n * speed) > speed / 4:
            continue
        tick = t_p - (n - 2)
        if tick == d["tick"]:
            continue
        d["tick_evidence"] = (
            f"tunnel count: {seen} at tick {t_p}, {round(dist)} from its King = {n} steps of {speed},"
            f" so its first frame (two steps out) is {tick} (was {d['tick']}: {d['tick_evidence']})"
        )
        d["tick"] = tick


def mirror_plays(deploys: list[dict], decks: dict, id_table: dict) -> None:
    """Publish a MIRROR play as a Mirror. The Mirror card replays its side's last card one level up (for that card's
    cost + 1), and the capture shows only the copy. Measured on the client 16.402 corpus, 090204 t805: an ElixirGolem
    at level 12, right after the side's level-11 ElixirGolem, in a deck holding Mirror. A side's deploy is a Mirror
    play when its deck holds Mirror, it repeats the side's previous play, and its level is one above that card's level
    in the side's other deploys. The row becomes card Mirror, kind "mirror", with `mirrored` naming the copy; its
    keys, position and level (the copy's) are kept."""
    mirror_id = next((cid for cid, n in id_table.items() if n == "Mirror"), None)
    if mirror_id is None:
        return
    for side in (0, 1):
        if mirror_id not in (decks.get(side) or []):
            continue
        mine = [d for d in deploys if d["side"] == side]
        for k in range(1, len(mine)):
            prev, d = mine[k - 1], mine[k]
            if d["kind"] == "spell" or d["card"] != prev["card"] or d["level"] is None:
                continue
            others = [x["level"] for x in mine if x is not d and x["card"] == d["card"] and x["level"] is not None]
            base = Counter(others).most_common(1)[0][0] if others else None
            if base is None or d["level"] != base + 1:
                continue
            d["mirrored"] = {"card": d["card"], "card_id": d["card_id"]}
            d["mirror_evidence"] = (
                f"{d['card']} at level {d['level']}, one above the side's {d['card']} level {base}, right after"
                f" its {prev['card']} at {prev['tick']}, in a deck holding Mirror"
            )
            d["card"], d["card_id"], d["kind"] = "Mirror", mirror_id, "mirror"


def object_record(track: dict, frames: list[dict], rotate: bool) -> dict:
    """One spell object as the fixture publishes it (module doc, SPELL OBJECTS): ticks as
    the capture has them, every point through `arena_point`."""
    last = track["last_index"]
    depart = track["depart_index"]
    return {
        "first": frames[track["first_index"]]["tick"],
        "launch": arena_point(*track["launch"], rotate),
        "depart": frames[depart]["tick"] if depart is not None else None,
        "target": arena_point(*track["target"], rotate),
        "last_seen": frames[last]["tick"],
        "end": arena_point(*track["end"], rotate),
        "arrival": frames[last + 1]["tick"] if last + 1 < len(frames) else None,
    }


def departures(records: list[dict]) -> list[list]:
    """[[depart tick, objects], ...] in tick order; objects never seen moving count under
    null, last."""
    n = Counter(r["depart"] for r in records)
    return [[t, n[t]] for t in sorted(n, key=lambda t: (t is None, t or 0))]


# ---------------------------------------------------------------------------
# pair dating (module doc, PAIR DATING)


def capture_stamp(path: str) -> tuple[str, int] | None:
    """(day, second of the day) a capture's file name was stamped with, or None for a name without a stamp."""
    base = os.path.basename(path)
    if not base.startswith("frames-"):
        return None
    # The stamp follows any name prefix (frames-auto-, frames-liveplay-): its first YYYYMMDD-HHMMSS.
    m = re.search(r"(\d{8})-(\d{6})", SEAT_TAG.sub("", base)[len("frames-") :].split(".")[0])
    if m is None:
        return None
    hms = m.group(2)
    return m.group(1), int(hms[:2]) * 3600 + int(hms[2:4]) * 60 + int(hms[4:6])


def battle_partners(capture: str, pool: list[str]) -> list[str]:
    """The captures in `pool` that recorded the battle of `capture` from the OTHER seat: another seat tag, a stamp
    within BATTLE_STAMP_SECONDS (the rule placement_files_for pairs a battle's logs by), and every part of a capture
    split into parts (.b1, .b2). A capture without a seat tag has no partner."""
    tag, stamp = SEAT_TAG.search(os.path.basename(capture)), capture_stamp(capture)
    if tag is None or stamp is None:
        return []
    # A LIVE capture (frames-liveplay-) is its battle's only seat: our client on the ladder, the opponent a stranger.
    # Another live capture stamped within seconds is another account's battle, never the other seat of this one.
    if os.path.basename(capture).startswith("frames-liveplay-"):
        return []
    out = []
    for p in pool:
        t2, s2 = SEAT_TAG.search(os.path.basename(p)), capture_stamp(p)
        if t2 is None or s2 is None or t2.group(1) == tag.group(1):
            continue
        if s2[0] == stamp[0] and abs(s2[1] - stamp[1]) <= BATTLE_STAMP_SECONDS:
            out.append(p)
    return sorted(out)


def deploy_window(d: dict, index: dict[int, int], ticks: list[int]) -> tuple[int, int] | None:
    """(lo, hi): the ticks a deploy row could have appeared on, given the capture's frames: (the frame before its
    first sighting, its first sighting]. A row with no sighting of its own (a cast dated by its elixir drop) is
    sighted on its tick. A row dated OUTSIDE that window by other evidence (a group shown late, a tunnel's steps, a
    Barbarian Barrel's flight) has the one tick it was dated on. None for a row first seen on the capture's first
    frame, or off its frames. `index` maps each of `ticks` to its position."""
    seen = d["first_seen"] if d.get("first_seen") is not None else d["tick"]
    i = index.get(seen)
    if not i:
        return None
    lo, hi = ticks[i - 1] + 1, ticks[i]
    if not lo <= d["tick"] <= hi:
        return d["tick"], d["tick"]
    return lo, hi


def seat_offer(deploys: list[dict], ticks: list[int]) -> list[dict]:
    """What a capture's rows give the battle's other seat: each row's card, side, tick and window (`deploy_window`),
    for every row that has a window. `ticks` are the capture's frame ticks (a stride-1 fixture's `truth.ticks`)."""
    index = {t: i for i, t in enumerate(ticks)}
    out = []
    for d in deploys:
        w = deploy_window(d, index, ticks)
        if w is not None:
            out.append({"card": d["card"], "side": d["side"], "tick": d["tick"], "window": w})
    return out


def pair_date(deploys: list[dict], ticks: list[int], partners: list[tuple[str, list[dict]]]) -> int:
    """Date a row by the battle's other seat: a row whose window (`deploy_window`) holds several ticks, matched to
    exactly one row of the partners' offers (`seat_offer`: the same card and side, dated within PAIR_MATCH_TICKS),
    takes the one tick the two windows share, and `tick_evidence` becomes "exact (pair-dated with ...)", keeping what
    the capture alone gave. A row whose windows share two ticks or none, or with no partner row, keeps its tick.
    `partners` = [(the partner fixture's name, its offer), ...]. Returns the number of rows that moved."""
    index = {t: i for i, t in enumerate(ticks)}
    moved = 0
    for d in deploys:
        w = deploy_window(d, index, ticks)
        if w is None or w[0] == w[1]:
            continue
        match = [
            (name, r)
            for name, offer in partners
            for r in offer
            if r["card"] == d["card"] and r["side"] == d["side"] and abs(r["tick"] - d["tick"]) <= PAIR_MATCH_TICKS
        ]
        if len(match) != 1:
            continue
        name, r = match[0]
        lo, hi = max(w[0], r["window"][0]), min(w[1], r["window"][1])
        if lo != hi:
            continue
        # "exact" first, as for every other pinned row: readers take a row whose evidence starts so as dated to the tick
        d["tick_evidence"] = (
            f"exact (pair-dated with {name}: its window [{r['window'][0]}, {r['window'][1]}] and this row's"
            f" [{w[0]}, {w[1]}] share only {lo}; this capture alone gave {d['tick']}: {d['tick_evidence']})"
        )
        if lo != d["tick"]:
            d["tick"] = lo
            moved += 1
    return moved


# ---------------------------------------------------------------------------
# the fixture


#: AN ABILITY PRESS (module doc, AN ABILITY PRESS): the behaviour state of a champion or hero in its ability's cast
#: hold.
CAST_STATE = 10
#: How long after its elixir leaves the pool a pressed hero may enter its cast hold, ticks: on the drop's own frame in
#: 896 of the live set's 902 confirmed presses (2026-10-09), 8 and 14 ticks later behind a hit in progress, 90 ticks
#: later under a Freeze (20261008-031035, press 3363, both Princes held until 3453); one frame BEFORE the drop on 4.
PRESS_ONSET_TICKS = 120


def ability_presses(
    deploys: list[dict],
    claimed: set,
    ents: dict,
    per_tick_rows: list,
    ticks: list[int],
    elixir_by_side: dict[int, list],
    doc: dict,
    cards_by_name: dict,
    name_to_id: dict[str, int],
) -> list[dict]:
    """THE ABILITY PRESSES (kind "ability", the harness's KIND_ABILITY), read off the capture for both sides alike: one
    row per elixir drop that no deploy or cast row explains, whose amount is the ability cost (`mana_cost`) of a
    champion or hero of that side alive on the frame before the drop's. An ability with a cast hold (`cast_ms` > 0:
    the Little Prince, the hero Wizard, the hero Bowler) must also show its press: its unit enters CAST_STATE from one
    frame before the drop until PRESS_ONSET_TICKS after it (and before the side's next drop of that cost), or the
    ability's own unit appears within PRESS_ONSET_TICKS (a Prince whose last frame was the press's still put its guard
    down: 20261007-181010, 5193). One without a cast hold (the Golden Knight's dash, held until a target is in reach)
    is read off the drop alone. The row's tick is the drop's frame, as a deploy's is the frame its cost leaves the pool;
    the harness issues it a tick earlier, as a deploy. Our own tap log is not read: its press receipts are these drops
    (795 of 797 at the same tick, 2026-10-09), and the capture also holds the presses no tap of ours made."""
    hero_rows = {r["form_of"]: r for r in doc.get("hero_forms") or [] if r.get("form_of")}
    explained = {(d["side"], t) for d in deploys for t in (d["tick"], d.get("first_seen")) if t is not None}
    explained |= set(claimed)
    buttons = []
    # A FLAG HOLDS ITS FORM'S BUTTON (module doc, AN ABILITY PRESS: the Hero Goblins' `flag_spawns` unit,
    # GoblinHero_Flag_Building), whatever its role, and the form's own units hold none, as the engine's (state.rs
    # `holds`). Read as the units', no press of a flag was ever written (ob10: 14 flags pressed, each in cast state 10
    # from its drop's frame for 9 frames).
    flag_rows = {
        eff["unit"]: r for r in doc.get("hero_forms") or []
        if (eff := (r.get("ability") or {}).get("effect") or {}).get("kind") == "flag_spawns" and eff.get("unit")
    }
    for e in ents.values():
        card = cards_by_name.get(e.get("card") or "")
        if card is None:
            continue
        hero = e["card_id"] // 1_000_000 == HERO_CLASS
        if hero and e.get("unit") in flag_rows and flag_rows[e["unit"]].get("form_of") == card["name"]:
            row = flag_rows[e["unit"]]
            if (row.get("ability") or {}).get("mana_cost"):
                buttons.append((e, card, row, row["ability"]))
            continue
        if e.get("role") != "summon":
            continue
        row = hero_rows.get(card["name"]) if hero else card
        if hero and row in flag_rows.values():
            continue
        ability = (row or {}).get("ability")
        if ability and ability.get("mana_cost"):
            buttons.append((e, card, row if hero else None, ability))

    def state(e, i):
        r = per_tick_rows[i].get(e["key"]) if 0 <= i < len(per_tick_rows) else None
        return r[5] if r is not None else None

    out = []
    for side in (0, 1):
        pool = elixir_by_side.get(side) or []
        # the side's regeneration per tick: ELIXIR_REGEN_MAX_PER_TICK is triple elixir's, and an event's pool gains up
        # to 1,250 a tick (20261008-155251), which put a 1-cost press 2,500 off its cost after a frame gap
        steps = sorted(
            (pool[k] - pool[k - 1]) / (ticks[k] - ticks[k - 1])
            for k in range(1, len(pool))
            if pool[k] is not None and pool[k - 1] is not None and 0 < pool[k] - pool[k - 1] < ELIXIR_UNIT // 2
        )
        regen = max(ELIXIR_REGEN_MAX_PER_TICK, steps[len(steps) * 95 // 100] if steps else 0)
        drops = [
            i
            for i in range(1, len(pool))
            if pool[i] is not None
            and pool[i - 1] is not None
            and pool[i - 1] - pool[i] > ELIXIR_UNIT // 2
            and (side, ticks[i]) not in explained
        ]

        def pays(i, cost, pool=pool, regen=regen):
            tolerance = regen * (ticks[i] - ticks[i - 1]) + ELIXIR_UNIT // 10
            return abs((pool[i - 1] - pool[i]) - cost * ELIXIR_UNIT) <= tolerance

        for n, i in enumerate(drops):
            gap = ticks[i] - ticks[i - 1]
            found = []
            for e, card, hero_row, ab in buttons:
                # pressed on the tick before the drop's frame: alive on the frame before it
                alive = e["first_index"] <= i - 1 <= e["last_index"]
                if e["side"] != side or not alive or not pays(i, ab["mana_cost"]):
                    continue
                if not ab.get("cast_ms"):
                    found.append((PRESS_ONSET_TICKS + 1, -e["first_index"], e, card, hero_row, ab,
                                  f"elixir drop of {ab['mana_cost']}; no cast hold"))
                    continue
                later = [j for j in drops[n + 1:] if pays(j, ab["mana_cost"])]
                until = min(ticks[i] + PRESS_ONSET_TICKS, ticks[later[0]] - 1 if later else ticks[-1])
                onset = next(
                    (j for j in range(i - 1, e["last_index"] + 1)
                     if ticks[j] <= until and state(e, j) == CAST_STATE and state(e, j - 1) != CAST_STATE),
                    None,
                )
                if onset is not None:
                    why = f"elixir drop of {ab['mana_cost']}; cast state {CAST_STATE} at {ticks[onset] - ticks[i]:+d}"
                    found.append((max(ticks[onset] - ticks[i], 0), -e["first_index"], e, card, hero_row, ab, why))
                    continue
                unit = (ab.get("effect") or {}).get("unit")
                put = next(
                    (o for o in ents.values() if unit and o["side"] == side and o.get("unit") == unit
                     and 0 <= ticks[o["first_index"]] - ticks[i] <= PRESS_ONSET_TICKS),
                    None,
                )
                if put is not None:
                    after = ticks[put["first_index"]] - ticks[i]
                    why = f"elixir drop of {ab['mana_cost']}; its {unit} at +{after}"
                    found.append((after, -e["first_index"], e, card, hero_row, ab, why))
            if not found:
                continue
            found.sort(key=lambda c: (c[0], c[1]))
            _, _, e, card, hero_row, ab, why = found[0]
            out.append(
                {
                    "tick": ticks[i],
                    "first_seen": ticks[i],
                    "tick_evidence": "exact" if gap == 1 else "frame_gap",
                    "first_seen_gap": gap,
                    "side": side,
                    "card": card["name"],
                    "card_id": name_to_id.get(card["name"], e["card_id"]),
                    "kind": "ability",
                    "level": e["level"],
                    "count": 0,
                    "keys": [e["key"]],
                    "pos": [0, 0],
                    "source": "ability_press",
                    "form": "hero" if hero_row else "base",
                    "form_row": hero_row["name"] if hero_row else card["name"],
                    "press": {"ability": ab.get("name"), "cost": ab["mana_cost"], "evidence": why},
                }
            )
    return out


def build(
    capture: str,
    placements: list[str],
    stride: int,
    until_tick: int | None,
    census: dict | None,
    id_table: dict[int, str],
    doc: dict,
    register: dict,
    name_to_id: dict[str, int],
    card_names: set[str],
    seats: dict[str, str] | None = None,
    nominal: dict[tuple[str, int], list[tuple[int, int]]] | None = None,
    form_rows: dict[int, str] | None = None,
    partners: list[tuple[str, list[dict]]] | None = None,
) -> dict:
    # the nominal offsets of a recovered tile (RECOVERED TILE): the committed measurement unless the caller hands some
    if nominal is None:
        nominal = load_nominal_offsets()
    # the evolved and hero rows (A DEPLOY'S FORM); without the 15.535 pack no deploy's form is read
    if form_rows is None and not missing_id_files():
        form_rows = load_form_rows()
    header, raw_frames = read_capture(capture)
    frames, dup, back = dedupe(raw_frames)
    # a frame read a tick late takes the tick its contents show (relabel_late_reads)
    late = relabel_late_reads(frames)
    if until_tick is not None:
        frames = [f for f in frames if f["tick"] <= until_tick]
    reasons: list[str] = []
    # The seat map is the captures FOLDER's, so a capture's letter does not depend on which
    # placement logs happen to sit beside it, nor on which captures this run was handed.
    if seats is None:
        seats = folder_seats(
            os.path.dirname(os.path.abspath(capture)), CAPTURE_SUFFIX, [capture, *placements]
        )
    fx: dict = {
        "format": FORMAT,
        # What a deploy's `tick` means (DEPLOY POSITION AND TICK above: the tick the entities
        # came to exist); the replay harness refuses a fixture that does not say.
        "deploy_tick_convention": DEPLOY_TICK_CONVENTION,
        "generated_by": "tools/make_replay_fixture.py",
        "cards_json_fnv1a64": doc.get("_fnv1a64"),
        "capture": public_name(capture, seats),
        "placements": [public_name(p, seats) for p in placements],
        "frame": {
            "blue_native_side": 0,
            "transform": "identity",
            "native_per_tile": 1000,
            "subtiles_per_native": 18,
        },
        "truth_stride": stride,
        "frames_total": len(raw_frames),
        "frames_duplicate": dup,
        "frames_out_of_order": back,
    }
    if late:
        fx["frames_relabelled_late"] = late
    client = (header or {}).get("client")
    why = content_refusal(TABLE, client.get("content_version") if isinstance(client, dict) else None)
    if why:
        fx["playable"] = False
        fx["unplayable_reasons"] = [f"card table {TABLE}: {why}"]
        return fx
    if not frames:
        fx["playable"] = False
        fx["unplayable_reasons"] = ["no frames"]
        return fx
    # -- THE BATTLE'S RATES (module doc, GAME MODE): a mode that buffs every unit is a battle the engine cannot play
    rates = battle_rates(frames)
    fx["battle_rates"] = rates
    if rates["unit_rate_percent"] not in (None, 100):
        att = rates["attack_steps"]
        reasons.append(
            f"game mode: every unit runs at {rates['unit_rate_percent']} % (attack_progress_ms grows {att['modal']} a"
            f" tick on {att['modal_count']} of {att['all']} one-tick steps, {att[f'at_{ATTACK_STEP_AT_100}']} at"
            f" {ATTACK_STEP_AT_100}; global buff {rates['global_buff'] or 'not recognised'}), and the engine has no"
            " game-mode buff"
        )

    # -- side convention: side 0 must defend low y; else turn the capture's positions back,
    # keeping its sides (module doc, THE SIDE CONVENTION)
    towers_hdr = (header or {}).get("towers") or []
    king0 = [t for t in towers_hdr if t["side"] == 0]
    king1 = [t for t in towers_hdr if t["side"] == 1]
    rotate = bool(king0 and king1) and min(t["y"] for t in king0) > min(t["y"] for t in king1)
    if rotate:
        fx["frame"] = {
            "blue_native_side": 0,
            "transform": "rotate180: (W - x, H - y), sides kept",
            "native_per_tile": 1000,
            "subtiles_per_native": 18,
        }

    def pos_of(x, y):
        return tuple(arena_point(x, y, rotate))

    def cells_of(nodes):
        """The published path as [col, row] cells, GOAL-FIRST, in the fixture's frame.

        `path_nodes` is a flat list of indices on the CELL_COLS x CELL_ROWS grid the game
        publishes paths on. It must be rotated with the positions or the two disagree: a
        fixture that flips the arena and not the path would read as a pathfinder defect on
        every rotated battle, which is the most expensive way for this to be wrong.
        """
        return [path_cell(n, rotate) for n in nodes or []]

    # -- entities across frames
    ticks = [f["tick"] for f in frames]
    ents: dict[int, dict] = {}
    per_tick_rows: list[dict[int, tuple]] = []
    for fi, f in enumerate(frames):
        ptr_to_key = {e["id"]: e["generation_key"] for e in f["entities"]}
        rows = {}
        for e in f["entities"]:
            k = e["generation_key"]
            x, y = pos_of(e["x"], e["y"])
            tgt = ptr_to_key.get(e.get("target") or "", -1) if e.get("target") else -1
            nodes = e.get("path_nodes") or []
            # in TRUTH_COLUMNS order
            rows[k] = (
                x,
                y,
                e["hp"],
                tgt,
                len(nodes),
                e["behavior_state"],
                cells_of(nodes),
                *attack_timers(e),
                # not truth columns: the frame's raw level and max_hp (A LEVEL CHANGE), and its shield pair (A SHIELD)
                e["level"],
                e["max_hp"],
                *shield_pair(e),
            )
            rec = ents.get(k)
            if rec is None:
                rec = ents[k] = {
                    "key": k,
                    "side": e["side"],
                    "card_id": e["card_id"],
                    "level": e["level"],
                    "max_hp": e["max_hp"],
                    "kind_first": e["kind"],
                    "ptr": e.get("id"),
                    "first_index": fi,
                    "last_index": fi,
                    "frames": 0,
                    "x0": x,
                    "y0": y,
                    # the CREATION POINT (RECOVERED TILE): where the entity stood before its first frame's movement
                    "c0": pos_of(e["x2"], e["y2"]) if e.get("x2") is not None and e.get("y2") is not None else None,
                }
            rec["last_index"] = fi
            rec["frames"] += 1
            if len(rec.setdefault("states", [])) < 400:
                rec["states"].append((fi, e["behavior_state"]))
                rec.setdefault("positions", []).append((fi, x, y))
        per_tick_rows.append(rows)

    # -- a key the capture reused for another unit is two entities (split_reused_keys)
    reused = split_reused_keys(ents, per_tick_rows, ticks)
    if reused:
        fx["truth_split_keys"] = reused
    # -- a unit the capture re-keyed mid-life is one entity (merge_rekeyed)
    rekeyed = merge_rekeyed(ents, per_tick_rows, ticks)
    if rekeyed:
        fx["truth_rekeyed"] = rekeyed
    # -- a unit the converter re-keyed across a long frame gap is one entity (rejoin_gap_rekeys)
    cards_by_name = {c["name"]: c for c in doc["cards"]}
    # the measured rings at this table's SummonRadius (module doc, RECOVERED TILE: A RING MEASURED ON ANOTHER TABLE)
    nominal = scaled_nominal_offsets(nominal, cards_by_name)

    def reach(a: dict, gap: int) -> int:
        return rejoin_reach(doc, cards_by_name.get(id_table.get(a["card_id"])), a["level"], a["max_hp"], gap)

    rejoined = rejoin_gap_rekeys(ents, per_tick_rows, ticks, reach)
    if rejoined:
        fx["truth_rejoined"] = rejoined

    # -- mid-battle start
    first_non_tower = [e for e in ents.values() if e["first_index"] == 0 and e["card_id"] >= 0]
    if ticks[0] > 0 and first_non_tower:
        reasons.append(
            f"capture starts mid-battle: first frame is tick {ticks[0]} with"
            f" {len(first_non_tower)} non-tower entities on the board"
        )

    # -- towers: the six at the first frame, by (side, position) -> engine slot
    towers = []
    for e in ents.values():
        if e["card_id"] != -1 or e["first_index"] != 0:
            continue
        x0, y0 = e["x0"], e["y0"]
        hp0 = per_tick_rows[0][e["key"]][2]
        towers.append(
            {
                "key": e["key"],
                "side": e["side"],
                "x": x0,
                "y": y0,
                "hp": hp0,
                "max_hp": e["max_hp"],
                "level": e["level"],
                "kind_first": e["kind_first"],
            }
        )
    for t in towers:
        same = [u for u in towers if u["side"] == t["side"]]
        king = max(same, key=lambda u: u["max_hp"])
        if t is king:
            t["slot"] = 0
        else:
            t["slot"] = (
                1 if t["x"] < king["x"] else 2
            )  # engine lanes: 1 = low x (engine-left), 2 = high x
    towers.sort(key=lambda t: (t["side"], t["slot"]))
    if len(towers) != 6:
        reasons.append(f"first frame holds {len(towers)} towers, not 6")
    tower_level = {}
    for s in (0, 1):
        lv = [t["level"] for t in towers if t["side"] == s]
        tower_level[s] = Counter(lv).most_common(1)[0][0] if lv else None

    # -- classification of every non-tower entity
    unknown_ids: set[int] = set()
    tower_keys = {t["key"] for t in towers}
    tower_at = {(t["side"], t["x"], t["y"]): t for t in towers}
    for e in ents.values():
        if e["card_id"] < 0:
            on = tower_at.get((e["side"], e["x0"], e["y0"]))
            if e["key"] in tower_keys or (on is not None and on["max_hp"] == e["max_hp"]):
                e["role"] = "tower"
                e["tower_slot"] = (on or {}).get("slot")
                continue
            # A BUFF'S DEATH SPAWN (module doc): the Mother Witch's hog, the Goblin Curse's goblin
            e["card"], e["role"], e["deploy_summon"], e["hp_match"] = CARDLESS_UNIT, "spawned", False, "cardless"
            e["unit"] = buff_spawn_unit(doc, e["level"], e["max_hp"])
            continue
        name = id_table.get(e["card_id"])
        e["card"] = name
        if name is None:
            unknown_ids.add(e["card_id"])
            e["role"] = "unknown"
            e["unit"], e["deploy_summon"], e["hp_match"] = None, True, "no_card"
            continue
        unit, is_own, how = classify_unit(doc, cards_by_name.get(name), e["level"], e["max_hp"])
        e["unit"], e["deploy_summon"], e["hp_match"] = unit, is_own, how
        if how.startswith("unknown_object"):
            e["role"] = "unknown_object"
        else:
            e["role"] = "summon" if is_own else "spawned"
    for cid in sorted(unknown_ids):
        reasons.append(f"card id {cid} is not in the id table")
    # a hero's flag puts its own units down (module doc, A HERO'S FLAG SPAWNS)
    flag_spawns(ents, ticks, doc)
    # a spawned object's hatchling is a spawn, not a play (A SPAWNED OBJECT'S HATCHLING: the Phoenix's egg)
    hatched_spawns(ents, per_tick_rows, doc)
    # a hero's floating ice is display only (module doc, A HERO'S DISPLAY TWIN)
    display_twins(ents, per_tick_rows, doc)

    # -- deploy groups: (side, card_id, first frame index) of deploy summons
    groups: dict[tuple, list[dict]] = defaultdict(list)
    for e in ents.values():
        if e["role"] == "summon":
            groups[(e["side"], e["card_id"], e["first_index"])].append(e)
    # the taps are already in the game's frame (the log's own rule): not turned with the capture
    spell_names = {n for n, c in cards_by_name.items() if c.get("kind") == "spell"}
    # the side of a log that does not record its own (read_placements): this capture's file-name
    # tag is its header's local side, the other seat's tag the other side
    own_tag = SEAT_FILE_TAG.search(os.path.basename(capture))
    own_side = (header or {}).get("local_side_native")
    default_sides: dict[str, int] = {}
    if own_tag and own_side in (0, 1):
        for pf in placements:
            m = SEAT_FILE_TAG.search(os.path.basename(pf))
            if m:
                default_sides[m.group(1)] = own_side if m.group(1) == own_tag.group(1) else 1 - own_side
    taps, decks = read_placements(
        placements, card_names, name_to_id, spell_names, default_sides, display_names(doc["cards"])
    )
    used_taps: set[int] = set()
    deploys = []
    latencies = []
    # the sides a placement log covers (module doc, AN UNLOGGED SIDE'S TROOP)
    logged_sides = {t["side"] for t in taps}
    # an Evo Skeletons group's own copies (module doc, EVO COPIES): the keys of each (side, id)'s duplicating groups
    evolutions = {r["name"]: r for r in doc.get("evolutions") or []}
    duplicating: dict[tuple, set[int]] = defaultdict(set)
    copies_of: dict[tuple, str] = {}
    for (side, cid, fi), members in sorted(
        groups.items(), key=lambda kv: (kv[0][2], kv[0][0], kv[0][1])
    ):
        members.sort(key=lambda e: e["key"])
        name0 = members[0]["card"]
        card0 = cards_by_name.get(name0) or {}
        tap_ix = None
        for ix, t in enumerate(taps):
            if ix in used_taps or t["kind"] != "deploy" or t["side"] != side or t["id"] != name_to_id.get(name0, cid):
                continue
            if t["tick"] + TAP_MIN <= ticks[fi] <= t["tick"] + TAP_MAX:
                tap_ix = ix
                break
        late = shown_late_spawn(
            ticks,
            fi,
            [e.get("states", []) for e in members],
            card0.get("deploy_time_ms"),
            card0.get("summon_deploy_delay_ms"),
        )
        if late is not None:
            (tick, evidence), first_seen = late, ticks[fi]
        else:
            tick, first_seen, evidence = refine_spawn_tick(
                ticks,
                fi,
                members[0].get("states", []),
                card0.get("deploy_time_ms"),
                positions=members[0].get("positions", []) if len(members) == 1 else None,
                # a tunnel's first frames are under ground, not out of its deploy (tunnel_spawn_ticks times it)
                tap_tick=taps[tap_ix]["tick"] if tap_ix is not None and not card0.get("spawn_pathfind") else None,
            )
        cx = sum(e["x0"] for e in members) // len(members)
        cy = sum(e["y0"] for e in members) // len(members)
        name = members[0]["card"]
        card = cards_by_name.get(name) or {}
        form = deploy_form(cid, form_rows, name) if form_rows is not None else {}
        evo = evolutions.get(form.get("form_row")) if form.get("form") == "ev1" else None
        if evo and evo.get("evo_duplication"):
            why = None
            deploy_ticks = (evo.get("deploy_time_ms") or 0) // 50
            if fi > 0 and ticks[fi] - ticks[fi - 1] < deploy_ticks and all(born_out_of_deploy(e) for e in members):
                # a copy is born out of its deploy and a play deploying: a group first shown so, on a frame its deploy
                # could not have ended in, is no play whatever its size, and a tap of the card in its window is not
                # its own (a base Skeletons play's, shown some ticks later). A hitter is a member born out of its
                # deploy (a copy) or one that has finished it: a play's members first shown on two frames are not
                # each other's copies
                ready = {
                    k for k in duplicating[(side, cid)]
                    if born_out_of_deploy(ents[k]) or ticks[ents[k]["first_index"]] + deploy_ticks <= ticks[fi]
                }
                why = evo_copy_of(members, ready, per_tick_rows[fi - 1])
            duplicating[(side, cid)].update(e["key"] for e in members)
            if why:
                for e in members:
                    e["role"] = "spawned"
                copies_of[(side, cid, fi)] = why
                continue
        d = {
            "tick": tick,
            "first_seen": first_seen,
            "tick_evidence": evidence,
            "side": side,
            "card": name,
            "card_id": cid,
            "kind": card.get("kind", "troop"),
            "level": Counter(e["level"] for e in members).most_common(1)[0][0],
            "count": len(members),
            "keys": [e["key"] for e in members],
            "centroid": [cx, cy],
            "first_seen_gap": ticks[fi] - ticks[fi - 1] if fi > 0 else 0,
            "hp_match": Counter(e["hp_match"] for e in members).most_common(1)[0][0],
            "families": sorted(
                (register.get("cards", {}).get(name) or {}).get("families", {}).keys()
            ),
            **form,
        }
        if tap_ix is not None:
            t = taps[tap_ix]
            used_taps.add(tap_ix)
            latencies.append(first_seen - t["tick"])
            d["tap"] = {
                "tick": t["tick"],
                "native": t["native"],
                "cycled": t["cycled"],
            }
            if t["native"] and len(members) > 1:
                d["pos"], d["source"] = snap_troop_tap(t["native"]), "tap_tile"
                # THE MEMBERS' TILE OF A TAPPED GROUP (module doc, RECOVERED TILE): recorded, the row kept on its tap
                if all(e.get("c0") is not None for e in members):
                    tile, why = members_tile(members, name, side, nominal, cards_by_name)
                    if tile is not None and tile != d["pos"]:
                        d["members_tile"], d["recovery"] = tile, f"{why}; not the tap's tile {d['pos']}"
                    elif tile is None:
                        # A TAP FAR OFF ITS GROUP (module doc, RECOVERED TILE): its centroid's tile is the members'
                        off = tap_offset(members, name, side, nominal, cards_by_name, d["pos"], (cx, cy))
                        if (
                            off is not None
                            and max(abs(off[0]), abs(off[1])) >= TAP_OFF_NATIVE
                            and all((e.get("states") or [(0, None)])[0][1] in (4, STATE_STAGGER_WAIT) for e in members)
                            and cx % 1000
                            and cy % 1000
                        ):
                            d["members_tile"] = [cx // 1000 * 1000 + 500, cy // 1000 * 1000 + 500]
                            d["recovery"] = (
                                f"{why}; the centroid ({cx}, {cy}) stands {off} off where the tap's tile {d['pos']}"
                                " would centre the group: its own tile"
                            )
        if "pos" not in d:
            d["pos"], d["source"] = [cx, cy], "centroid"
            if len(members) > 1:
                # the tile the members agree the game laid them around (module doc, RECOVERED TILE)
                if all(e.get("c0") is not None for e in members):
                    tile, d["recovery"] = members_tile(members, name, side, nominal, cards_by_name)
                    if tile is not None:
                        d["pos"], d["source"] = tile, "recovered_tile"
                else:
                    d["recovery"] = "the capture gives no creation point for every member"
            elif (
                first_seen == tick
                and (d["first_seen_gap"] == 1 or evidence.startswith("exact"))
                and members[0].get("c0") is not None
                and list(members[0]["c0"]) != [cx, cy]
                and (members[0].get("states") or [(0, None)])[0][1] in (4, STATE_STAGGER_WAIT)
                and not card.get("spawn_pathfind")
            ):
                # a single unit the capture saw deploying on its creation tick and pushed on it: played where it was
                # created (module doc, CREATION POINT)
                d["pos"], d["source"] = list(members[0]["c0"]), "creation_point"
            elif (
                first_seen > tick
                and members[0].get("c0") is not None
                and (members[0].get("states") or [(0, None)])[0][1] in (4, STATE_STAGGER_WAIT)
                and not card.get("spawn_pathfind")
                and card.get("kind", "troop") == "troop"
            ):
                # a single unit created before its first frame, pushed on the ticks the capture missed: played on its
                # tile's laid point (module doc, LATE SINGLE)
                flying = bool(card.get("flying_height"))
                laid, why = late_single_point(tuple(members[0]["c0"]), side, flying, first_seen - tick)
                if laid is not None and laid != [cx, cy]:
                    d["pos"], d["source"], d["recovery"] = laid, "laid_point", why
        if (
            d["source"] == "centroid"
            and d["kind"] == "troop"
            and side not in logged_sides
            and all((e.get("states") or [(0, None)])[0][1] in (4, STATE_STAGGER_WAIT) for e in members)
            and cx % 1000
            and cy % 1000
        ):
            # a side with no tap: the centroid's tile centre (module doc, AN UNLOGGED SIDE'S TROOP)
            d["pos"], d["source"] = [cx // 1000 * 1000 + 500, cy // 1000 * 1000 + 500], "tile_centre"
        deploys.append(d)

    # spawned and unknown-object groups: truth only, cross-checked against the taps.
    # An unknown-object group that COINCIDES with a deploy tap of its card is a deploy
    # the engine cannot reproduce (the game put an object cards.json does not derive
    # from the card): the fixture is unplayable from that tick (a prefix cut).
    spawned_groups = []
    sp: dict[tuple, list[dict]] = defaultdict(list)
    for e in ents.values():
        if e["role"] in ("spawned", "unknown_object"):
            sp[(e["side"], e["card_id"], e["first_index"])].append(e)
    for (side, cid, fi), members in sorted(
        sp.items(), key=lambda kv: (kv[0][2], kv[0][0], kv[0][1])
    ):
        tick = ticks[fi]
        # a tap a deploy group already answered is not this group's (the Goblin
        # Drill's surfaced building and Goblins follow its tap inside the window)
        coincides = [
            t
            for ix, t in enumerate(taps)
            if ix not in used_taps
            and t["kind"] == "deploy"
            and t["side"] == side
            and t["id"] == name_to_id.get(members[0]["card"], cid)
            and t["tick"] + TAP_MIN <= tick <= t["tick"] + TAP_MAX
        ]
        name = members[0]["card"]
        role = members[0]["role"]
        hp_match = Counter(e["hp_match"] for e in members).most_common(1)[0][0]
        spawned_groups.append(
            {
                "tick": tick,
                "side": side,
                "card": name,
                "card_id": cid,
                "role": role,
                "unit": members[0]["unit"],
                "count": len(members),
                "keys": sorted(e["key"] for e in members),
                "hp_match": hp_match,
                "coincides_with_a_tap": bool(coincides),
                **({"copy_of": copies_of[(side, cid, fi)]} if (side, cid, fi) in copies_of else {}),
            }
        )
        if role == "unknown_object" and coincides:
            reasons.append(
                f"{name}: deployed at tick {tick} as an object cards.json does not derive from"
                f" the card ({hp_match}; hp {members[0]['max_hp']})"
            )

    # THE CASTER'S ELIXIR (module doc, ELIXIR), per frame and side: it labels an entity-less cast and backs
    # an effect cast (below).
    elixir_by_side: dict[int, list] = {0: [], 1: []}
    for f in frames:
        pair = f.get("elixir_raw")
        for es in (0, 1):
            v = pair[es] if isinstance(pair, list) and len(pair) == 2 else None
            elixir_by_side[es].append(v if isinstance(v, int) and not isinstance(v, bool) else None)
    has_elixir = any(v is not None for col in elixir_by_side.values() for v in col)
    frame_ticks = [f["tick"] for f in frames]
    regen = battle_regen(frame_ticks, elixir_by_side)
    # a unit deploy's cost leaves the pool on the frame the capture first SHOWS the group: `first_seen`, later
    # than `tick` after a frame gap or where the group was shown late (shown_late_spawn)
    explained = {(d["side"], t) for d in deploys for t in (d["tick"], d["first_seen"])}
    claimed: set[tuple[int, int]] = set()
    unresolved = []

    def cast_drop(side: int, tap_tick: int, cost: int, latest: int | None = None, seen: bool = False) -> int | None:
        # `seen`: the cast's own objects are on the frame, so a unit deploy on that tick does not explain the
        # drop away; only another cast's claim does
        skip = {tk for (s2, tk) in (claimed if seen else explained | claimed) if s2 == side}
        tk = first_cast_drop(frame_ticks, elixir_by_side.get(side) or [], tap_tick, cost, skip, regen)
        if tk is None or (latest is not None and tk > latest):
            return None
        claimed.add((side, tk))
        return tk

    # -- spells: from the effects stream, else from taps with the measured latency
    evo_by_card = {r["form_of"]: r for r in doc.get("evolutions") or [] if r.get("form_of")}
    for cast in evo_area_casts(spell_casts(frames, rotate), id_table, cards_by_name, ticks):
        cid, fi = cast["card_id"], cast["first_index"]
        name = id_table.get(cid)
        if name is None:
            unknown_ids.add(cid)
            reasons.append(f"spell id {cid} is not in the id table")
            continue
        # AN EVOLVED SPELL'S AREA: its objects carry the evolved id; a tap log records the card's base id
        evo_area = cid // 1_000_000 == EVO_CLASS
        tap_id = name_to_id.get(name, cid) if evo_area else cid
        ax, ay = cast["aim"]  # already in the fixture's frame
        # AN EVOLVED MIRROR CAST (module doc): the real object's target, not the mean with its decoy's
        evo_row = evo_by_card.get(name)
        mirror = evo_mirror_cast(cast, ents, ticks, evo_row)
        if mirror is not None:
            (ax, ay), mirror_why = mirror
        # AN EVOLVED ROLL CAST (module doc): its ball, a second object on the flight's target, says the evolution
        roll_why = evo_roll_cast(cast, evo_row, cards_by_name.get(name)) if mirror is None else None
        tick = ticks[fi]
        side = cast["side"]
        # A KING-LAUNCHED CAST FIRST SEEN AFTER A FRAME GAP is dated by the steps it has flown (`launch_tick`).
        flown = launch_tick(frames[fi], side, cid) if fi > 0 and ticks[fi] - ticks[fi - 1] > 1 else None
        if flown is not None and ticks[fi - 1] < tick - flown[0] + 1 < tick:
            tick = tick - flown[0] + 1
        else:
            flown = None
        # AN AREA FIRST SEEN AFTER A FRAME GAP is dated by its strike (`area_strike_tick`), when that falls in the gap
        struck = None
        if cast.get("first_area") and flown is None and fi > 0 and ticks[fi] - ticks[fi - 1] > 1:
            struck = area_strike_tick(cast, ents, ticks, side, cid, effect_leads(cards_by_name.get(name)))
            if struck is not None and ticks[fi - 1] < struck[0] < tick:
                tick = struck[0]
            else:
                struck = None
        tap_ix = None
        for ix, t in enumerate(taps):
            if ix in used_taps or t["kind"] != "cast" or t["side"] != side or t["id"] != tap_id:
                continue
            if t["tick"] + TAP_MIN <= tick <= t["tick"] + TAP_MAX:
                tap_ix = ix
                break
        d = {
            "tick": tick,
            "first_seen": ticks[fi],
            "tick_evidence": (
                "first frame of its area object" if cast.get("first_area") else "first frame of the projectile"
            )
            + (
                f" (frame gap {ticks[fi] - ticks[fi - 1]})"
                if fi > 0 and ticks[fi] - ticks[fi - 1] > 1
                else ""
            )
            + (f"; {flown[1]}" if flown is not None else "")
            + (f"; {struck[1]}" if struck is not None else ""),
            "side": side,
            "card": name,
            "card_id": cid,
            "kind": "spell",
            "level": None,
            "count": 0,
            "keys": [],
            "pos": [ax, ay],
            "source": "effect",
            "aim": cast["aim_rule"],
            "cast_objects": cast["objects"],
            "cast_frames": cast["frames"],
            "cast_last_tick": ticks[cast["last_index"]],
            "objects": cast["tracks"],
            "departures": cast["departures"],
            "first_seen_gap": ticks[fi] - ticks[fi - 1] if fi > 0 else 0,
            "families": sorted(
                (register.get("cards", {}).get(name) or {}).get("families", {}).keys()
            ),
        }
        if mirror is not None:
            d["form"], d["form_row"], d["aim"] = "ev1", evo_row["name"], mirror_why
        elif roll_why is not None:
            d["form"], d["form_row"], d["form_evidence"] = "ev1", evo_row["name"], roll_why
        elif evo_area or cast.get("evo_area"):
            # AN EVOLVED SPELL'S AREA says the evolution: the cast's own objects, or the area kept on its projectile
            area = cast if evo_area else cast["evo_area"]
            form = deploy_form(area["card_id"], form_rows, name) if form_rows is not None else {}
            if form.get("form") == "ev1":
                d.update(form)
                d["form_evidence"] = (
                    f"its evolved area object{'s' if area['objects'] > 1 else ''} (id {area['card_id']}, "
                    f"{area['objects']} object{'s' if area['objects'] > 1 else ''}) from "
                    f"{ticks[fi] if evo_area else area['first_seen']}"
                )
        # AN EFFECT CAST IS BACKED BY ITS CASTER'S ELIXIR. On every corpus cast the cost leaves the pool
        # on the first projectile frame (94 of 98 effect casts, within EFFECT_DROP_SLACK). The other
        # four are two cases: (a) the drop is EARLIER, at the tap -- Lightning is an invisible area whose
        # objects first appear at its strike, 10 ticks after the cast (070448: drop 2982, first object
        # 2992 on the struck target) -- so the cast takes the drop's tick and the tap's point; (b) there is
        # NO drop -- the spell object is a unit's release, not a cast (090204: the Heal Spirit's
        # kamikaze projectile at 1589, card 28000016) -- so it is not played.
        cost = (cards_by_name.get(name) or {}).get("elixir")
        # A UNIT'S RELEASE is not a cast (`released_by_unit`), whatever the elixir did meanwhile.
        released = released_by_unit(frames, fi, side, cid)
        if released:
            unresolved.append(
                {
                    "tick": tick,
                    "side": side,
                    "card": name,
                    "why": f"a {name} object {released}: released by a unit, not cast",
                }
            )
            continue
        # A MIRROR PLAY's objects carry the Mirror's id: it copies its side's last play, for that card's cost plus its
        # own (2026-10 live set: 9 of 9 Mirror objects fall on a drop of the previous card's cost + 1). A copy that is a
        # unit has its own deploy row on the object's frame (061817 t629: a Mega Knight, drop 8): that row is the Mirror
        # play and the object is its own. A copied spell is this row, cast as the card it copies (`mirrored`).
        mirror_of = None
        if ((cards_by_name.get(name) or {}).get("spell") or {}).get("mirror") and isinstance(cost, int):
            lo = ticks[fi - 1] if fi else tick - 1
            shown = {id(x): x["first_seen"] if x.get("first_seen") is not None else x["tick"] for x in deploys}
            mine = sorted((x for x in deploys if x["side"] == side and shown[id(x)] <= lo), key=lambda x: x["tick"])
            if mine and isinstance((cards_by_name.get(mine[-1]["card"]) or {}).get("elixir"), int):
                mirror_of = mine[-1]
                cost += cards_by_name[mirror_of["card"]]["elixir"]
                twin = next(
                    (
                        x for x in deploys
                        if x["side"] == side and x["kind"] not in ("spell", "mirror") and x["card"] == mirror_of["card"]
                        and lo < shown[id(x)] <= ticks[fi]
                    ),
                    None,
                )
                if twin is not None and (
                    not has_elixir
                    or cast_drop(side, lo + 1, cost, ticks[fi] + EFFECT_DROP_SLACK, seen=True) is not None
                ):
                    if tap_ix is not None:
                        used_taps.add(tap_ix)
                    twin["mirrored"] = {"card": twin["card"], "card_id": twin["card_id"]}
                    twin["mirror_evidence"] = (
                        f"a Mirror object on its first frame {ticks[fi]}, and a drop of {cost} (its {twin['card']}"
                        f" + 1): a copy of the side's {mirror_of['card']} at {mirror_of['tick']}"
                    )
                    twin["card"], twin["card_id"], twin["kind"] = name, cid, "mirror"
                    continue
                d["kind"] = "mirror"
                d["mirrored"] = {"card": mirror_of["card"], "card_id": mirror_of["card_id"]}
                d["mirror_evidence"] = (
                    f"copies the side's {mirror_of['card']} at {mirror_of['tick']}, for {cost} elixir"
                )
                d["_mirror_of"] = mirror_of
        played = cards_by_name.get(mirror_of["card"] if mirror_of else name)
        # a cast first seen as its area object shows on its drop's frame, whatever its strikes' lead (`effect_leads`)
        leads = [0] if cast.get("first_area") else effect_leads(played)
        if has_elixir and isinstance(cost, int):
            if leads == [0]:
                # the slack runs from the first frame that shows the object, which a launch dating (`flown`) may
                # put several ticks after `tick` (080246: a Fireball dated 3513, first seen 3519 after a 7-tick gap)
                drop = cast_drop(side, tick - EFFECT_DROP_SLACK, cost, ticks[fi] + EFFECT_DROP_SLACK, seen=True)
                if drop is None and not (played or {}).get("projectile"):
                    # AN AREA SHOWN AFTER ITS DROP (module doc): a Rage's area exists 8 to 10 ticks after its cast
                    drop = cast_drop(side, tick - AREA_DROP_LOOKBACK, cost, tick - EFFECT_DROP_SLACK - 1)
                    if drop is not None:
                        d["tick"] = drop
                        d["timing"] = "elixir_drop"
                        d["tick_evidence"] = (
                            f"elixir drop of {cost} on side {side} at {drop}, {tick - drop} ticks before its area's"
                            f" first frame {tick}"
                        )
            else:
                # AN EFFECT THAT SHOWS ITS CAST LATE (`effect_leads`): its drop is looked for only where its hits
                # put the cast, on a frame no unit deploy explains (a drop on the first object's frame is another
                # play's: 150503 t3759, a Royal Delivery's box on a Knight's drop, its own 40 ticks before)
                drop = None
                for lead in leads:
                    drop = cast_drop(side, tick - lead - EFFECT_DROP_SLACK, cost, tick - lead + EFFECT_DROP_SLACK)
                    if drop is not None:
                        break
                if drop is not None:
                    d["tick"] = drop
                    d["timing"] = "elixir_drop"
                    d["tick_evidence"] = (
                        f"elixir drop of {cost} on side {side} at {drop}, {tick - drop} ticks before its first object"
                        f" on {tick} (its area effect's hits come {', '.join(map(str, leads))} ticks after the cast)"
                    )
                    ae = ((played or {}).get("spell") or {}).get("area_effect_object") or {}
                    if tap_ix is not None:
                        d["pos"] = list(taps[tap_ix]["native"])
                    elif ae.get("hit_biggest_targets") and cast["tracks"]:
                        # its bolts stand on what they strike, not on the cast point: the mean of every strike's point
                        pts = [t["target"] for t in cast["tracks"]]
                        d["pos"] = [sum(p[0] for p in pts) // len(pts), sum(p[1] for p in pts) // len(pts)]
                        d["source"] = "strike_mean"
                        d["aim"] = f"mean of the {len(pts)} strike points (estimated; no tap)"
            if drop is None and tap_ix is not None:
                drop = cast_drop(side, taps[tap_ix]["tick"], cost, tick)
                if drop is not None:
                    d["tick"] = drop
                    d["pos"] = list(taps[tap_ix]["native"])
                    d["timing"] = "elixir_drop"
                    d["tick_evidence"] = (
                        f"elixir drop of {cost} on side {side} at {drop}; the first object is seen on"
                        f" {tick}, so the cast is played at its tap"
                    )
            if drop is None:
                unresolved.append(
                    {
                        "tick": tick,
                        "side": side,
                        "card": name,
                        "why": f"a {name} object with no elixir drop of its cost ({cost}) on its side where"
                        " its cast would be: not played",
                    }
                )
                continue
        # THE BARBARIAN BARREL'S TICK is its airborne object's creation, which a missed first frame
        # hides: first seen `steps` 360-steps in, it was cast `steps` ticks earlier.
        if name == "BarbLog" and cast["tracks"]:
            launch = cast["tracks"][0]["launch"]
            done = BARBLOG_AIRBORNE_START - round(math.dist(launch, (ax, ay)))
            steps = round(done / BARBLOG_AIRBORNE_STEP)
            if steps > 0 and abs(done - steps * BARBLOG_AIRBORNE_STEP) <= 1:
                d["tick"] = tick - steps
                d["tick_evidence"] = (
                    f"first airborne frame {tick}, its object already {done} in from the start"
                    f" {BARBLOG_AIRBORNE_START} short of the landing: cast {steps} tick(s) earlier"
                )
        if tap_ix is not None:
            used_taps.add(tap_ix)
            latencies.append(tick - taps[tap_ix]["tick"])
            d["tap"] = {
                "tick": taps[tap_ix]["tick"],
                "native": taps[tap_ix]["native"],
            }
        deploys.append(d)
    median_latency = int(statistics.median(latencies)) if latencies else None
    # AN ENTITY-LESS CAST IS LABELLED BY THE CASTER'S ELIXIR, not by tap + latency: a cast's
    # cost leaves the pool on its first effect frame (a Fireball's elixir drops on its first
    # projectile frame; a Rage bottle appears on its elixir drop), and a placement log's tick can
    # be stale (181741: one tick repeated on three lines written seconds apart, a Rage labelled
    # 182 that the elixir puts at 324). The first frame at or after the tap, inside
    # CAST_DROP_WINDOW ticks, on which the caster's elixir falls by the card's cost (less what
    # the frame gap could regenerate), on a frame no matched deploy of that side already
    # explains, each drop claimed once. A capture without elixir keeps tap + median latency.
    explained |= {(d["side"], d["tick"]) for d in deploys}

    for ix, t in enumerate(taps):
        if ix in used_taps or t["kind"] != "cast":
            continue
        if until_tick is not None and t["tick"] > until_tick:
            # past a --until-tick cut: not this fixture's, and not worth an unresolved line
            continue
        deck = decks.get(t["side"])
        if deck and t["id"] is not None and t["id"] not in deck:
            # 005517: a side-1 "Rage" from a placements line whose player's deck has no Rage.
            unresolved.append(
                {
                    "tick": t["tick"],
                    "side": t["side"],
                    "card": t["card"],
                    "why": "the card is not in the caster's recorded deck",
                }
            )
            continue
        if t["id"] is None or (median_latency is None and not has_elixir) or not t["native"]:
            unresolved.append(
                {
                    "tick": t["tick"],
                    "side": t["side"],
                    "card": t["card"],
                    "why": "no projectile in the effects stream and no latency measurement on"
                    " this capture"
                    if median_latency is None
                    else "no projectile in the effects stream and no id / position",
                }
            )
            continue
        if has_elixir and frame_ticks and not frame_ticks[0] <= t["tick"] <= frame_ticks[-1]:
            # a placements log covers the whole battle; a capture split into parts (.b1, .b2)
            # covers one stretch of it, and a tap outside that stretch is not this fixture's
            unresolved.append(
                {
                    "tick": t["tick"],
                    "side": t["side"],
                    "card": t["card"],
                    "why": "the tap is outside this capture's frames",
                }
            )
            continue
        name = id_table.get(t["id"])
        if has_elixir:
            cost = (cards_by_name.get(name) or {}).get("elixir")
            est = cast_drop(t["side"], t["tick"], cost) if isinstance(cost, int) else None
            if est is None:
                unresolved.append(
                    {
                        "tick": t["tick"],
                        "side": t["side"],
                        "card": t["card"],
                        "why": f"no elixir drop of its cost ({cost}) on the caster's side within"
                        f" {CAST_DROP_WINDOW} ticks of the tap",
                    }
                )
                continue
            evidence = f"elixir drop of {cost} on side {t['side']} at {est} (tap tick {t['tick']})"
            timing = "elixir_drop"
        else:
            est = t["tick"] + median_latency
            evidence, timing = f"tap tick {t['tick']} + median latency {median_latency}", "estimated"
        if until_tick is not None and est > until_tick:
            continue
        deploys.append(
            {
                "tick": est,
                "first_seen": None,
                "tick_evidence": evidence,
                "side": t["side"],
                "card": name,
                "card_id": t["id"],
                "kind": "spell",
                "level": None,
                "count": 0,
                "keys": [],
                "pos": list(t["native"]),
                "source": "tap_tile",
                "timing": timing,
                "tap": {
                    "tick": t["tick"],
                    "native": t["native"],
                },
                "families": sorted(
                    (register.get("cards", {}).get(name) or {}).get("families", {}).keys()
                ),
            }
        )
    # a spell that deploys a unit, read off its unit (module doc, A SPELL SUMMON'S CAST); its drop is claimed, so that
    # no ability press reads it (a Golden Knight alive beside a Heal: 20261008-072337 t1452, 20261011-205052 t3879)
    for d in summon_casts(spawned_groups, ents, ticks, cards_by_name, deploys, doc):
        after = d.pop("_after")
        cost = (cards_by_name.get(d["card"]) or {}).get("elixir")
        drop = (
            cast_drop(d["side"], after + 1, cost, d["first_seen"], seen=True)
            if has_elixir and isinstance(cost, int)
            else None
        )
        if drop is not None:
            d["tick_evidence"] += f"; its side's elixir drop of {cost} on {drop}"
            d["timing"] = "elixir_drop"
        d["families"] = sorted((register.get("cards", {}).get(d["card"]) or {}).get("families", {}).keys())
        deploys.append(d)
    # the casts no object shows, off a live capture's header (module doc, A COST-ONLY SPELL)
    deploys.extend(
        cost_only_casts(header, deploys, doc, cards_by_name, name_to_id, ents, per_tick_rows, ticks, unresolved)
    )
    # a scheduled spell's casts read off its spawns (module doc, A SCHEDULED SPELL'S CAST)
    deploys.extend(schedule_casts(spawned_groups, ents, ticks, cards_by_name, deploys))
    deploys.sort(key=lambda d: (d["tick"], d["side"], d["card_id"]))
    mirror_plays(deploys, decks, id_table)
    # spells at the level of the side's units (a cast carries no level in the captures)
    for s in (0, 1):
        lv = [d["level"] for d in deploys if d["side"] == s and d["level"] is not None]
        side_level = Counter(lv).most_common(1)[0][0] if lv else tower_level.get(s)
        for d in deploys:
            if d["side"] == s and d["level"] is None:
                d["level"] = side_level
                d["level_source"] = "side mode"
    spell_levels_from_damage(deploys, doc, cards_by_name, ents, per_tick_rows, ticks)
    # a pulsing spell first seen after a frame gap, dated by its train at its read level (module doc)
    if pulse_dates(deploys, doc, cards_by_name, ents, per_tick_rows, ticks, TABLE):
        deploys.sort(key=lambda d: (d["tick"], d["side"], d["card_id"]))
    spell_levels_from_spawn(deploys, spawned_groups, ents)
    # a Mirror cast of a spell: its units, under the Mirror's id, are the copied card's (module doc, A MIRRORED SPELL'S
    # UNITS), and its level theirs
    mirror_spawns(deploys, spawned_groups, ents, doc, cards_by_name)
    for d in deploys:
        src = d.pop("_mirror_of", None)
        if src is not None and src.get("level") is not None and d.get("level_source") != "spawn":
            d["level"], d["level_source"] = src["level"] + 1, "mirrored row + 1"
    tunnel_destinations(deploys, ents, per_tick_rows, cards_by_name)
    tunnel_spawn_ticks(deploys, ents, ticks, towers, cards_by_name)
    # the battle's other seat dates the rows its own frames pin (module doc, PAIR DATING); after every other tick
    # rule, and before the decks read the play order
    if partners and pair_date(deploys, ticks, partners):
        deploys.sort(key=lambda d: (d["tick"], d["side"], d["card_id"]))

    # -- decks and levels per side
    script_decks = {}
    card_levels = {}
    for s in (0, 1):
        used = []
        for d in deploys:
            if d["side"] == s and d["card"] not in used:
                used.append(d["card"])
        recorded = [id_table.get(cid) for cid in decks.get(s, [])]
        recorded = [n for n in recorded if n]
        padding = [n for n in recorded if n not in used]
        script_decks[str(s)] = {"deploy_order": used, "recorded": recorded, "padding": padding}
        lv = Counter()
        per_card: dict[str, Counter] = defaultdict(Counter)
        for d in deploys:
            if d["side"] == s and d["level"] is not None and d["kind"] != "spell":
                lv[d["level"]] += d["count"]
                per_card[d["card"]][d["level"]] += d["count"]
        mode = lv.most_common(1)[0][0] if lv else tower_level.get(s)
        card_levels[str(s)] = {
            "mode": mode,
            "per_card": {c: cnt.most_common(1)[0][0] for c, cnt in sorted(per_card.items())},
        }

    # -- ability presses (module doc, AN ABILITY PRESS)
    if has_elixir:
        presses = ability_presses(
            deploys, claimed, ents, per_tick_rows, ticks, elixir_by_side, doc, cards_by_name, name_to_id
        )
        if presses:
            deploys.extend(presses)
            deploys.sort(key=lambda d: (d["tick"], d["side"], d["card_id"]))

    # -- engine loadability (the census, when present)
    if census is not None:
        loadable = set(census.get("loadable", []))
        rejected = census.get("rejected", {})
        for name in sorted({d["card"] for d in deploys if d["card"]}):
            if name not in loadable:
                reasons.append(f"{name}: {rejected.get(name, 'not in the engine card set')}")
        have = census.get("cards_json_fnv1a64")
        if have != doc.get("_fnv1a64"):
            fx["census"] = (
                f"STALE: built against cards.json {have}, this run reads {doc.get('_fnv1a64')}"
                " (cargo run --example replay_parity -- --census)"
            )
    else:
        fx["census"] = (
            "absent: engine loadability not checked here"
            " (cargo run --example replay_parity -- --census)"
        )

    # -- truth: RLE per entity column over its contiguous frame run
    sel = list(range(0, len(frames), max(stride, 1)))
    sel_set = set(sel)
    truth_ticks = [ticks[i] for i in sel]
    truth_entities = []
    for e in sorted(ents.values(), key=lambda e: e["key"]):
        idx = [i for i in range(e["first_index"], e["last_index"] + 1) if i in sel_set]
        if not idx:
            continue
        cols: list[list] = [[] for _ in TRUTH_COLUMNS]
        gaps = 0
        unread = 0
        changes: list[list[int]] = []
        last_read = (e["level"], e["max_hp"])
        # A SHIELD: the shield left per frame (null where absent or not read), the first max_shield read, its changes.
        shields: list = []
        max_shield, last_ms, ms_changes = None, None, []
        for i in idx:
            row = per_tick_rows[i].get(e["key"])
            if row is None:
                gaps += 1
                row = (None,) * len(TRUTH_COLUMNS)
            elif e["max_hp"] >= 0 and row[2] < 0:
                unread += 1  # AN UNREAD HP
            elif len(row) > ROW_MAX_HP and row[ROW_MAX_HP] >= 0 and (row[ROW_LEVEL], row[ROW_MAX_HP]) != last_read:
                last_read = (row[ROW_LEVEL], row[ROW_MAX_HP])
                changes.append([ticks[i], *last_read])  # A LEVEL CHANGE
            for c, v in enumerate(row[: len(TRUTH_COLUMNS)]):
                cols[c].append(v)
            ms = row[ROW_MAX_SHIELD] if len(row) > ROW_MAX_SHIELD else None
            shields.append(row[ROW_SHIELD] if ms is not None else None)
            if ms is not None:
                if max_shield is None:
                    max_shield = ms
                elif ms != last_ms:
                    ms_changes.append([ticks[i], ms])
                last_ms = ms
        rec = {
            "key": e["key"],
            "side": e["side"],
            "card_id": e["card_id"],
            "card": e.get("card")
            if e["role"] != "tower"
            else (
                "KingTower"
                if any(t["key"] == e["key"] and t["slot"] == 0 for t in towers) or e.get("tower_slot") == 0
                else "PrincessTower"
            ),
            "role": e["role"],
            "unit": e.get("unit"),
            "level": e["level"],
            "max_hp": e["max_hp"],
            "t0": sel.index(idx[0]),
            "n": len(idx),
            "absent_frames": gaps,
        }
        if unread:
            rec["hp_unread_frames"] = unread
        if changes:
            rec["max_hp_changes"] = changes
        rec.update({name: rle(cols[c]) for c, name in enumerate(TRUTH_COLUMNS)})
        # A SHIELD: on a unit whose rows carry a max_shield above 0 on a selected frame; after the columns.
        if max_shield is not None:
            rec["max_shield"] = max_shield
            rec["shield"] = rle(shields)
            if ms_changes:
                rec["max_shield_changes"] = ms_changes
        truth_entities.append(rec)
    truth = {
        "columns": list(TRUTH_COLUMNS),
        "encoding": "per entity, each column run-length encoded as [value, run, ...]"
        " over its frames from index t0 for n frames of `ticks`; a null value is a"
        " frame the entity was absent from inside its run; alive = present. `elixir_raw`,"
        " when present, is per side the same encoding over all of `ticks` (10000 = one elixir)",
        "ticks": truth_ticks,
        "entities": truth_entities,
    }
    if any(r.get("hp_unread_frames") for r in truth_entities):
        truth["hp_unread"] = {
            "value": HP_UNREAD,
            "meaning": "an hp of -1 on an entity whose max_hp is >= 0 is a frame the reader could not read (the unit's"
            " hp was above its max_hp, an overheal, or below 0 on its death frame): not a value, not to be scored",
        }
    elixir = elixir_columns([frames[i] for i in sel])
    if elixir is not None:
        truth["elixir_raw"] = elixir
    if any("shield" in r for r in truth_entities):
        truth["shield"] = {
            "meaning": "on an entity whose capture rows carry a max_shield above 0 (the reader writes the pair on a"
            " shielded unit only): `max_shield` (its first read) and `shield`, the shield hitpoints left after the"
            " frame's tick, run-length encoded like an entity column over its t0/n frames; null on a frame the entity"
            " was absent from or whose pair the reader did not read. An entity without the keys has no recorded"
            " shield: absent, not 0. Never part of hp",
        }

    fx.update(
        {
            "playable": not reasons,
            "unplayable_reasons": reasons,
            "local_side_native": (header or {}).get("local_side_native"),
            "ticks": {"first": ticks[0], "last": ticks[-1], "frames": len(frames)},
            "tap_latency_ticks": {"median": median_latency, "samples": sorted(latencies)},
            "towers": [
                {k: t[k] for k in ("slot", "side", "x", "y", "hp", "max_hp", "level")}
                for t in towers
            ],
            "tower_level": {str(s): tower_level[s] for s in (0, 1)},
            "tower_troops": tower_troops(towers, doc),
            "card_levels": card_levels,
            "decks": script_decks,
            "forms_read": FORMS_READ if form_rows is not None else {},
            "deploys": deploys,
            "spawned_groups": spawned_groups,
            "unresolved": unresolved,
            "truth": truth,
        }
    )
    # -- THE CLIENT'S GENERATOR (module doc): the battle xorshift32's state after each frame, where the capture has it
    # and its reader read it where the client keeps it (`rng_unread`)
    rng_why = rng_unread(header)
    rng = None if rng_why else client_rng_column(header, frames)
    if rng is not None:
        fx["rng"] = rng
    elif rng_why and any(f.get("rng_state") is not None for f in frames):
        fx["rng_unread"] = rng_why
    return fx


#: THE CLIENT'S GENERATOR'S PLACE in its object, per client build, as the live reader's start event names it
#: (`rng_off`). The 16.635 client moved the state from +0xA0 to +0xA4, and +0xA0 became a millisecond clock, fixed per
#: battle (2026-11-03: its generator is the 16.402 client's xorshift32, byte for byte; 50 battles read at +0xA0 showed
#: no change). A build not listed keeps +0xA0, the offset a start event without rng_off read.
RNG_OFF_BY_BUILD = {"160635007": 0xA4}
RNG_OFF_DEFAULT = 0xA0


def rng_unread(header: dict | None) -> str | None:
    """THE CLIENT'S GENERATOR, NOT READ (module doc): why a live capture's rng_state is not the generator's state, or
    None. A live reader's capture (header source live_reader) is trusted only when its start event (header
    live_start) names the offset its build keeps the state at (RNG_OFF_BY_BUILD), no rng_off reading as +0xA0: every
    16.635 capture before the reader took its build's offset read the clock instead. Any other capture: None."""
    h = header or {}
    if h.get("source") != "live_reader":
        return None
    build = str((h.get("client") or {}).get("build") or "")
    want = RNG_OFF_BY_BUILD.get(build, RNG_OFF_DEFAULT)
    raw = (h.get("live_start") or {}).get("rng_off")
    try:
        got = RNG_OFF_DEFAULT if raw is None else int(str(raw), 16)
    except ValueError:
        got = None
    if got == want:
        return None
    read = "no rng_off (+0xa0)" if raw is None else f"rng_off {raw}"
    return f"the reader read the generator at {read}, where build {build or '?'} keeps it at {want:#x}: not its state"


def client_rng_column(header: dict | None, frames: list[dict]) -> dict | None:
    """THE CLIENT'S GENERATOR (module doc): the fixture's `rng` from the frames' `rng_state` (the state after the
    frame's tick), in the scene fixtures' form: its first value and every frame tick it changes on. None
    when no frame carries one."""
    states = [(int(f["tick"]), int(f["rng_state"]) % 2**32) for f in frames if f.get("rng_state") is not None]
    if not states:
        return None
    alg = str((header or {}).get("rng_algorithm") or "")
    client = (header or {}).get("client")
    if "_" in alg:
        alg = "client" + alg[alg.index("_"):]
    elif isinstance(client, dict) and client.get("build"):
        alg = f"client_xorshift32_v{client['build']}"
    out = {
        "algorithm": alg or "client_xorshift32_unknown",
        "first": list(states[0]),
        "changes": [[t, v] for (t, v), (_, p) in zip(states[1:], states, strict=False) if v != p],
        "note": "uint32 state after the frame's tick (frame ticks, not the issued+1 labels)",
    }
    # The place the states were read at, for a build whose generator moved (RNG_OFF_BY_BUILD), once a live capture's
    # start event names it (`rng_unread`): the harness reads such a build's column only with it, so a column made before
    # this check (the 16.635 client's clock) is never taken for the generator.
    build = str(client.get("build") or "") if isinstance(client, dict) else ""
    if build in RNG_OFF_BY_BUILD and (header or {}).get("source") == "live_reader" and rng_unread(header) is None:
        out["place"] = f"{RNG_OFF_BY_BUILD[build]:#x}"
    return out


def fixture_text(fx: dict) -> str:
    return json.dumps(fx, separators=(",", ":")) + "\n"


def comparable(fx: dict) -> dict:
    """The fixture without the fields that describe the RUN rather than the battle."""
    return {k: v for k, v in fx.items() if k != "census"}


def write_fixture(fx: dict, out_dir: str, written: dict[str, str] | None = None) -> str:
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, fx["capture"] + ".replay.json")
    # Two captures on one path would leave one battle's fixture holding the other's
    # content and list the same file twice in the manifest.
    if written is not None and path in written:
        raise SystemExit(f"{path} was already written from {written[path]}; this run would overwrite it")
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(fixture_text(fx))
    if written is not None:
        written[path] = fx["capture"]
    return path


def load_census(out_dir: str) -> dict | None:
    """The engine's census from --out, else from the default output dir."""
    for d in (out_dir, OUT_DEFAULT):
        p = os.path.join(d, CENSUS)
        if os.path.exists(p):
            with open(p, encoding="utf-8") as fh:
                return json.load(fh)
    return None


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument(
        "capture",
        nargs="?",
        help="a *.native.oracle.jsonl.gz capture, or its fixture name (20260920-003751-B)"
        " looked up in --reports",
    )
    ap.add_argument(
        "--placements",
        nargs="*",
        default=None,
        help="placement logs (default: the same-stamp files beside the capture)",
    )
    ap.add_argument("--out", default=OUT_DEFAULT)
    ap.add_argument(
        "--table",
        choices=sorted({*TABLES, *REMOVED_TABLES}),
        default=None,
        help="the card table (calibration cards.CARD_TABLE): its card file, id pack and census together."
        " Default: the ledger's (data/calibration.json cards.CARD_TABLE, the table replay_parity runs and"
        " censuses); with --check, the table the fixture was made on",
    )
    ap.add_argument("--truth-stride", type=int, default=1)
    ap.add_argument(
        "--until-tick",
        type=int,
        default=None,
        help="drop frames after this tick (a trimmed sample)",
    )
    ap.add_argument(
        "--all", action="store_true", help="every capture in --reports, plus the manifest"
    )
    ap.add_argument(
        "--reports", default=LIVE, help="the captures folder (default: ROYALELIVE_REPORTS)"
    )
    ap.add_argument(
        "--check",
        metavar="FIXTURE",
        default=None,
        help="compare with this existing fixture instead of writing (exit 1 if it differs)",
    )
    args = ap.parse_args()
    table = args.table
    if table is None and args.check:
        table = fixture_table(args.check)
        if table is None:
            print(f"note: {args.check} names no card file here; checking it on the ledger's table", file=sys.stderr)
    select_table(table or ledger_table())
    if not args.capture and not args.all:
        ap.error("a capture or --all")
    if args.check and args.all:
        ap.error("--check takes one capture, not --all")
    if args.all and not args.reports:
        ap.error("--all needs --reports or ROYALELIVE_REPORTS set to the captures folder")
    if args.capture and not os.path.isfile(args.capture):
        found = capture_named(args.capture, args.reports)
        if found is None:
            ap.error(
                f"{args.capture} is neither a capture file nor the name of one in"
                f" {args.reports or '--reports (unset, and ROYALELIVE_REPORTS is not set)'}"
            )
        args.capture = found
    with open(CARDS, "rb") as fh:
        raw = fh.read()
    doc = json.loads(raw.decode("utf-8"))
    doc["_fnv1a64"] = fnv1a64(raw)
    if os.path.exists(REGISTER):
        with open(REGISTER, encoding="utf-8") as fh:
            register = json.load(fh)
    else:
        register = {}
        print(
            f"warning: {REGISTER} missing (python tools/mechanic_register.py):"
            " no mechanic families",
            file=sys.stderr,
        )
    id_table = load_id_table()
    card_names = {c["name"] for c in doc["cards"]}
    # the base class id per card name (a hero-form id, class 203, names the same card)
    name_to_id = base_ids(id_table, card_names)
    census = load_census(args.out)
    nominal = load_nominal_offsets()
    captures = (
        [args.capture]
        if args.capture
        else folder_captures(args.reports, CAPTURE_SUFFIX)
    )
    jobs = [
        (
            cap,
            args.placements
            if args.placements is not None
            else placement_files_for(cap, os.path.dirname(os.path.abspath(cap))),
        )
        for cap in captures
    ]
    # the other seat's captures of each job's battle, from the job's own folder (PAIR DATING)
    folders: dict[str, list[str]] = {}
    partners_of: dict[str, list[str]] = {}
    for cap, _ in jobs:
        folder = os.path.dirname(os.path.abspath(cap))
        if folder not in folders:
            folders[folder] = folder_captures(folder, CAPTURE_SUFFIX)
        partners_of[cap] = battle_partners(cap, folders[folder])
    # ONE seat map for the run, the captures folder's (tools/capture_names.py folder_seats),
    # so a capture's letter is the same whether it is built alone, with --all, or by another
    # maker. The jobs' own names go in too, in case a capture was handed in from elsewhere.
    pool = [c for c, _ in jobs] + [p for _, ps in jobs for p in ps] + [p for ps in partners_of.values() for p in ps]
    seats = folder_seats(args.reports, CAPTURE_SUFFIX, pool)
    offers: dict[str, list[dict]] = {}

    def offer_of(partner: str) -> list[dict]:
        # a partner's rows as it dates them ALONE (no pair dating of its own), from its whole capture and its own
        # logs, at stride 1 so that its truth ticks are its frames; once per capture per run
        if partner not in offers:
            pfx = build(
                partner,
                placement_files_for(partner, os.path.dirname(os.path.abspath(partner))),
                1,
                None,
                census,
                id_table,
                doc,
                register,
                name_to_id,
                card_names,
                seats,
                nominal,
            )
            offers[partner] = seat_offer(pfx.get("deploys", []), pfx["truth"]["ticks"] if "truth" in pfx else [])
        return offers[partner]

    manifest = []
    written: dict[str, str] = {}
    for cap, placements in jobs:
        fx = build(
            cap,
            placements,
            args.truth_stride,
            args.until_tick,
            census,
            id_table,
            doc,
            register,
            name_to_id,
            card_names,
            seats,
            nominal,
            partners=[(public_name(p, seats), offer_of(p)) for p in partners_of[cap]],
        )
        if args.check:
            with open(args.check, encoding="utf-8") as fh:
                have = json.load(fh)
            if comparable(have) != comparable(fx):
                print(f"STALE: {args.check} differs from what this capture builds")
                return 1
            print(f"{args.check} is current")
            return 0
        path = write_fixture(fx, args.out, written)
        size = os.path.getsize(path)
        row = {
            "capture": fx["capture"],
            "fixture": os.path.basename(path),
            "playable": fx["playable"],
            "reasons": fx["unplayable_reasons"],
            "deploys": len(fx.get("deploys", [])),
            "spawned_groups": len(fx.get("spawned_groups", [])),
            "ticks": fx.get("ticks"),
            "frames_duplicate": fx["frames_duplicate"],
            "bytes": size,
        }
        manifest.append(row)
        status = (
            "playable" if fx["playable"] else "UNPLAYABLE " + "; ".join(fx["unplayable_reasons"])
        )
        print(
            f"{row['fixture']}: {row['deploys']} deploys, {row['spawned_groups']} spawned groups,"
            f" {size // 1024} KB -- {status}"
        )
    if args.all:
        mpath = os.path.join(args.out, "manifest.json")
        census_state = "absent"
        if census is not None:
            census_state = (
                "present"
                if census.get("cards_json_fnv1a64") == doc["_fnv1a64"]
                else f"STALE (built against cards.json {census.get('cards_json_fnv1a64')})"
            )
        with open(mpath, "w", encoding="utf-8", newline="\n") as fh:
            json.dump(
                {
                    "generated_by": "tools/make_replay_fixture.py --all",
                    "cards_json_fnv1a64": doc["_fnv1a64"],
                    "census": census_state,
                    "run_captures": [os.path.basename(c) for c, _ in jobs],
                    "playable": sum(1 for r in manifest if r["playable"]),
                    "unplayable": sum(1 for r in manifest if not r["playable"]),
                    "captures": manifest,
                },
                fh,
                indent=1,
            )
            fh.write("\n")
        print(
            f"manifest: {mpath}"
            f" ({sum(1 for r in manifest if r['playable'])} playable / {len(manifest)})"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
