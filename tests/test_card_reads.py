"""`tools/check_card_reads.py`: the gate that catches a card the engine LOADS and
then runs without one of its mechanics.

WHAT THIS FILE IS FOR, AND WHAT IT IS NOT
    The gate's own passes are in the tool. What is here is the discipline around
    them: that the gate still goes RED when the defect it exists for is planted,
    that it goes red for the RIGHT reason, that its two hand-written tables cannot
    quietly rot, and that a checkout without the 15.535 card table, without the
    register and without a built extension module still gets a real answer or a
    loud skip.

    A green run of the gate is not evidence on its own. The evidence is
    `test_each_plant_lands`: five deliberate defects, each aimed at a different
    part of the chain, each of which must turn the gate red while the clean tree
    stays green.
"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys

import pytest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CARDS = os.path.join(ROOT, "data", "derived", "cards.json")
CARDS_2018 = os.path.join(ROOT, "data", "derived", "cards-2018.json")


def _load():
    tool = os.path.join(ROOT, "tools", "check_card_reads.py")
    spec = importlib.util.spec_from_file_location("check_card_reads", tool)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


ccr = _load()


# data/derived/cards.json is GENERATED and gitignored, and which vintage sits there
# depends on what the workspace carries. A clone has only the 2018 tables, so the README's
# install writes the 2018 build (78 cards); a workspace with the modern asset pack writes
# the 15.535 build (144). Several expectations below are per-vintage, and reading the
# vintage off the file is what lets them be checked in both places instead of only in the
# one the author happened to have. Asserting a 15.535 expectation against whatever is on
# disk is how this file came to fail on every clone while passing here.
VERSION_VINTAGE = {"cards-2018.1": "2018", "cards-15535.1": "15.535"}


def table_vintage(path):
    with open(path, encoding="utf-8") as fh:
        version = json.load(fh).get("version")
    assert version in VERSION_VINTAGE, f"{path}: unknown table version {version!r}"
    return VERSION_VINTAGE[version]


@pytest.fixture(scope="module")
def cards():
    if not os.path.exists(CARDS):
        pytest.skip(f"{CARDS} is generated and absent; run tools/extract_cards.py")
    return CARDS


# --- the gate itself -------------------------------------------------------------


def test_the_gate_is_green(cards):
    """No card the engine loads carries a mechanic card.rs never reads, except the
    thin-slice gaps the tool lists by name."""
    r = ccr.run(cards)
    assert r.failures == [], "\n".join(r.failures)


def test_the_2018_table_scores_too():
    """The 2018 card table is the vintage a checkout without the modern bundle runs
    on. The gate has to be green there as well, and on its own slice."""
    if not os.path.exists(CARDS_2018):
        pytest.skip(f"{CARDS_2018} is generated and absent; run tools/extract_cards.py --vintage 2018")
    r = ccr.run(CARDS_2018)
    assert r.failures == [], "\n".join(r.failures)


def test_todays_extractor_builds_the_2018_table(tmp_path):
    """The table the test above reads is generated, so a workspace can hold one an OLDER extractor wrote: the
    suite then passes while the extractor itself cannot build the 2018 table any more (a champion's button reader
    once indexed a 2018 row, a plain dict, as a 15.535 one, and stage 3 crashed where every test was green). Build
    it afresh here, as stage 3 does, and read the build."""
    out = tmp_path / "cards-2018.json"
    r = subprocess.run(
        [sys.executable, os.path.join(ROOT, "tools", "extract_cards.py"), "--vintage", "2018", "--out", str(out)],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    assert r.returncode == 0, r.stdout[-2000:] + r.stderr[-2000:]
    with open(out, encoding="utf-8") as fh:
        assert json.load(fh).get("version") == "cards-2018.1"


# --- the evidence: each plant lands, and lands where it was aimed ----------------

# plant -> a fragment the failure it causes must contain. A plant that reddens the
# gate for some OTHER reason is not evidence for the pass it was aimed at.
PLANT_AIM = {
    "slice_mechanic": "Knight",
    "unread_field": "attached_character",
    "stale_gap": "retire the entry",
    "blind_ledger": "ChargeRange",
    "null_block": "is not on this row",
    "loaded_not_run": "combat.REFLECT_ATTACK",
    "range_row_everywhere": "KNOWN_SLICE_GAPS names projectile.only_enemies",
}


def test_plants_cover_every_plant_in_the_tool():
    assert set(PLANT_AIM) == set(ccr.PLANTS), "a plant was added or removed without an aim here"


@pytest.mark.parametrize("plant", sorted(PLANT_AIM))
def test_each_plant_lands(cards, plant):
    """The gate is green without the plant (test_the_gate_is_green) and red with it,
    with the failure naming what the plant broke."""
    r = ccr.run(cards, plant=plant)
    assert r.failures, f"plant {plant} did not redden the gate: it is certifying nothing"
    assert any(PLANT_AIM[plant] in f for f in r.failures), f"plant {plant} reddened the gate elsewhere: {r.failures}"


# --- the two hand-written tables cannot rot --------------------------------------


def test_the_prologue_table_still_covers_the_extractor(cards):
    """`ast` reads which card-table column becomes which cards.json field out of
    `norm_unit`'s dict literal; nine columns are read outside it and are listed by
    hand. `ccr.load` raises when that list stops covering the function, which is the
    only way a column can go missing from the map and so look unread."""
    ccr.load(cards)  # raises SystemExit with the missing names


def test_every_known_slice_gap_is_still_carried(cards):
    """An entry that no thin-slice card carries any more is a closed gap left open
    on paper. The gate fails on it; this pins that it is the gate's job."""
    r = ccr.run(cards)
    vintage = table_vintage(cards)
    listed = {c for c, (v, _) in ccr.KNOWN_SLICE_GAPS.items() if v in (vintage, "both")}
    assert listed, f"the gaps table lists nothing for the {vintage} table, so this asserts nothing"
    assert listed == r.slice_gaps_seen, (
        f"{vintage} table: listed but not carried: {sorted(listed - r.slice_gaps_seen)}; "
        f"carried but not listed: {sorted(r.slice_gaps_seen - listed)}"
    )


def test_the_gaps_table_says_which_card_tables_show_each_gap():
    for col, (vintages, why) in ccr.KNOWN_SLICE_GAPS.items():
        assert vintages in ("2018", "15.535", "both"), col
        assert len(why) > 40, f"{col}: an entry has to say what the engine does instead"


def test_register_families_called_read_name_what_is_still_unread():
    """Calling a whole family read is the coarsest thing this gate does, so each
    entry has to name the columns the engine reads AND the ones inside that family
    it still does not."""
    for fam, why in ccr.REGISTER_FAMILIES_READ.items():
        assert "unread" in why.lower(), f"{fam}: an entry has to say what is still unread inside the family"
        assert len(why) > 120, fam


def test_loaded_not_run_names_columns_card_rs_loads(cards):
    """An entry for a column the loader does not read at all changes nothing (the chain
    already calls it unread), so a misspelt column would sit in LOADED_NOT_RUN looking like
    a control. Each entry must name a column the extractor carries into a field card.rs reads,
    a column card.rs reads straight out of a unit row's `raw` block, or (a lower-case name)
    a cards.json key card.rs reads."""
    doc, consumed, colmap, _ = ccr.load(cards)
    raw_read = consumed.raw_reads(doc["units"])
    for col in ccr.LOADED_NOT_RUN:
        if ccr.is_cards_json_path(col):
            assert consumed.reads_path(col), f"{col}: a cards.json key card.rs does not read"
            continue
        if col in raw_read:
            continue
        paths = colmap.get(col)
        assert paths, f"{col}: the extractor carries no such column, and card.rs reads it from no `raw` block"
        assert any(consumed.reads_path(p) for p in paths), f"{col}: carried as {sorted(paths)}, and card.rs loads none"


def test_an_arm_the_gate_cannot_read_is_refused():
    """A key missing from calibration.json is not an arm that is off. Calling it off would
    report a column the engine may run; calling it on would hide one it does not."""
    with pytest.raises(SystemExit):
        ccr.switched_off({})


def test_provenance_entries_each_carry_a_reason():
    for key, why in ccr.PROVENANCE.items():
        assert len(why) > 20, f"{key}: an exemption with no reason is a hole"


# --- what a thin checkout gets ---------------------------------------------------


def test_it_runs_with_no_extension_module_and_says_so(cards, monkeypatch):
    """No built `royalesim`: the engine's own catalogue is out of reach, so the gate
    scores every card in the file and NAMES the fallback. It must not go quiet."""
    monkeypatch.setitem(sys.modules, "royalesim", None)  # an import of None raises
    r = ccr.run(cards)
    assert any("SKIPPED the engine's own catalogue" in n for n in r.notes)
    assert r.failures == [], "\n".join(r.failures)


def test_it_runs_with_no_mechanic_register_and_says_so(cards, monkeypatch, tmp_path):
    """The register is generated from the card-table bundle and gitignored, so a
    fresh clone has none. The gate must still score passes A to C and say out loud
    that D did not run."""
    monkeypatch.setattr(ccr, "REGISTER", tmp_path / "nothing.json")
    r = ccr.run(cards)
    assert any("SKIPPED the register pass" in n for n in r.notes)
    assert r.failures == [], "\n".join(r.failures)


def test_the_register_pass_never_fails(cards, monkeypatch):
    """Pass D matches FAMILY names, which is coarser than the rest of the gate: a
    family can hold both read and unread fields. It reports and never fails, so a
    coarse instrument cannot redden a tree on its own."""
    if not os.path.exists(os.path.join(ROOT, "data", "derived", "mechanic_register.json")):
        pytest.skip("mechanic_register.json is generated and absent")
    doc, consumed, colmap, register = ccr.load(cards)
    for entry in register["cards"].values():
        entry["families"] = dict(entry["families"], warp=["Warp"], tether=["Tether"])
    r = ccr.check(doc, consumed, colmap, only=[], register=register)
    assert r.failures == [], "a family the engine does not run must not fail the gate"
    assert any("warp" in (v.get("register_families") or []) for v in r.per_card.values())


# --- the command line ------------------------------------------------------------


def test_the_command_line_exits_zero_when_green(cards):
    out = subprocess.run(
        [sys.executable, os.path.join(ROOT, "tools", "check_card_reads.py"), "--cards", cards],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    assert out.returncode == 0, out.stdout[-4000:] + out.stderr[-2000:]
    assert out.stdout.rstrip().endswith("GREEN")


def test_the_command_line_exits_one_under_a_plant(cards):
    out = subprocess.run(
        [sys.executable, os.path.join(ROOT, "tools", "check_card_reads.py"), "--cards", cards, "--all-plants"],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    assert out.returncode == 0, "every plant should land: " + out.stdout[-4000:]
    assert "DID NOT LAND" not in out.stdout


# --- what the gate reports, as data ----------------------------------------------


def test_the_report_names_the_cards_the_mechanics_doc_calls_out(cards):
    """docs/mechanics.md lists mechanics the engine does not run. The gate has to
    find them on the cards that carry them, or it is looking in the wrong place.

    The Golden Knight's DashDamage is the case the gate once missed: its dash starts
    only from its Ability, so the column rides in `triggered_dash` while its `dash`
    is null, and the loader reads `dash` on the Bandit and the Mega Knight. A gate
    that asked only whether the loader reads `dash.damage` anywhere called it read."""
    r = ccr.run(cards)
    # The Electro Giant's reflect is LOADED since 2026-09-25 and run only under
    # combat.REFLECT_ATTACK = client_reflect_stun; the gate sees it through LOADED_NOT_RUN
    # while calibration.json ships another value. The flip turns this entry red ON PURPOSE:
    # rewrite docs/mechanics.md's Electro Giant row, then point the entry at
    # ReflectAttackCrownTowerDamage, which no value runs.
    # The Inferno Dragon's ramp (combat.VARIABLE_DAMAGE) and the Mortar's MinimumRange
    # (targeting.MINIMUM_RANGE) left this list at the loader2 flip, which ships both: the gate
    # no longer reports them on the 15.535 table, and docs/mechanics.md lists them as modelled.
    # The Monk stays under every value: its two damages come with no times, so no
    # `variable_damage` block is written for it. The 2018 table carries no ramp columns at all,
    # so on it the Inferno Dragon's VariableDamage2 is unread under every value too.
    want = {
        "GoldenKnight": "DashDamage",
        "Monk": "VariableDamage2",
    }
    if table_vintage(cards) == "2018":
        want["InfernoDragon"] = "VariableDamage2"
    # Four of these are cards the 2018 table predates, so on a clone the population is
    # Mortar and whatever else that vintage ships. Narrow to what the table under test
    # actually carries, and say so, rather than reporting an absent card as a gate that
    # failed to look.
    with open(cards, encoding="utf-8") as fh:
        carried = {c["name"] for c in json.load(fh)["cards"]}
    want = {k: v for k, v in want.items() if k in carried}
    assert want, f"the {table_vintage(cards)} table carries none of these, so this test looks at nothing"
    missing = {}
    for card, column in want.items():
        entry = r.per_card.get(card)
        if entry is None or not any(k == column or k.endswith(column) for k in entry["keys"]):
            missing[card] = column
    seen = {k: v["keys"] for k, v in r.per_card.items()}
    assert not missing, f"the gate did not see these: {missing}; report keys: {seen}"


def test_the_thin_slice_report_is_small_and_the_catalogue_report_is_not(cards):
    """The shape the whole exercise is about: the slice is nearly covered and the
    catalogue is not, so a deck drawn from the catalogue is likely to hold a card
    the engine runs as a plainer card."""
    r = ccr.run(cards)
    with open(cards, encoding="utf-8") as fh:
        doc = json.load(fh)
    slice_names = set(doc["thin_slice"])
    flagged = set(r.per_card)
    vintage = table_vintage(cards)
    outside = flagged - slice_names
    # KEYED BY VINTAGE, because the number IS the specification and a shape claim is not.
    #
    # This asserted `len(outside) > len(slice_names)` for an hour, which is true of both
    # tables and satisfied by a huge range of broken ones: if half the flags went missing and
    # 74 fell to 30, it still exceeds an 18-card slice and the test passes. So it could not
    # see the defect it exists for.
    #
    # The tell was in the file rather than the run: the measured pair sat in a COMMENT while
    # the assertion said something weaker. Nobody records a number they believe is
    # irrelevant. Viser's test for the difference -- can you state the derivation WITHOUT
    # referring to the observed value? -- is what this failed, and the four vintage-derived
    # expectations elsewhere in this file pass it.
    #
    # The population then moved under it inside the hour: the owner ruled the derived 15.535
    # table may be committed, so a clone went from 40 to 74, and the adaptive version would
    # have passed silently through exactly the change it existed to notice.
    # A COUNT IS ONLY CHECKABLE ON THE CONFIGURATION IT WAS TAKEN ON, and the vintage is
    # only half of that configuration. The register pass contributes flags and skips loudly
    # when `mechanic_register.json` is absent, so the same table gives 74 with it and 72
    # without. CI measured 72 and the pin said 74; the pin was right and its key was one
    # dimension short.
    #
    # WHY THIS SKIPS RATHER THAN PINNING 72 AS WELL. Generating the register on a runner is
    # the stronger repair and is not available: `tools/mechanic_register.py` reads
    # `data/raw/cr-15.535.29/`, the asset pack that is permanently excluded. And re-pinning
    # to the degraded number would make this gate agree with whatever configuration happens
    # to run it -- which is the exact property removed from this test an hour before CI
    # found this, for the exact reason stated four lines above.
    if any("SKIPPED the register pass" in n for n in r.notes):
        pytest.skip(
            "SKIPPED, NOT PASSED: the catalogue-gap pin was measured with the register pass "
            "RUNNING, and data/derived/mechanic_register.json is absent here, so its flags "
            "are missing and this population is not the pinned one. The register is generated "
            "by tools/mechanic_register.py from data/raw/cr-15.535.29/, the decoded asset "
            "pack, which a CLONE NEVER HAS -- so this is permanently local coverage rather "
            "than a setup step somebody forgot. Do NOT re-pin to the degraded number."
        )
    # 74 -> 75 on 2026-09-23: TORNADO. Implementing AttractPercentage made the card
    # loadable, so it joins the report and it is not in the thin slice. Verified as the
    # WHOLE delta rather than assumed, which is what this assertion's own message demands:
    # the outside set is 75, Tornado is in it, and removing Tornado gives exactly 74 with
    # the register pass running. A card becoming loadable moves this population by
    # construction, so a future one moves it again -- check the delta is that card before
    # re-pinning, because the same +1 is also what a flag going missing somewhere else
    # would look like.
    # NOT MOVED on 2026-09-26, when card.rs began loading the BANDIT's dash block: like the
    # Electro Giant below, it stays in this population through LOADED_NOT_RUN, because its
    # dash runs only under combat.DASH_ATTACK = client_dash. Without that table it left it
    # (75 -> 74) while still walking in like a plain melee unit.
    # NOT MOVED on 2026-09-25, when card.rs began loading the ELECTRO GIANT's five reflect
    # columns: he stays in this population through LOADED_NOT_RUN. Four of the columns run only
    # under combat.REFLECT_ATTACK = client_reflect_stun, and ReflectAttackCrownTowerDamage runs
    # under no value, so the flip does not move this pin either. Without that table he left it
    # (75 -> 74) while still playing as a plain giant.
    # 75 -> 74 on 2026-09-26: THE BANDIT (Assassin), when combat.DASH_ATTACK shipped client_dash: its dash
    # columns now run (LOADED_NOT_RUN reads the shipped value), and they were its only unread ones. The WHOLE
    # delta: the outside sets before and after the flip differ by Assassin alone. The Mega Knight and the
    # Electro Giant stay (the jump's push and the deploy blow; ReflectAttackCrownTowerDamage).
    # NOT MOVED on 2026-09-26, when card.rs began loading twenty-odd more columns and keys
    # behind calibration arms that ship off (the ramp, the hook, the recoil, the minimum range,
    # hovering, the death projectile, the spawn and deploy areas, the range projectile's
    # columns, the raw-read MultipleProjectiles / MultipleTargets / CustomFirstProjectile): every
    # one is in LOADED_NOT_RUN, so the same cards stay flagged with the same slice gaps (75 on the
    # table before the eight-key flip).
    # Measured with the engine catalogue stood in by crates/royalesim/tests/loadable_census.rs's
    # LOADABLE_15535 (no built module) and the register present. Retiring the three projectile
    # slice gaps instead, as the loader reading their fields suggested, took that 75 to 72: the Baby
    # Dragon's gaps, the Mega Minion, the Skeleton Dragons and the mounted Merge Maiden left the
    # report while the shipped engine still never read those columns for them.
    # 74 -> 79 on 2026-09-26: sim/loader2 makes seven rows load (Rage, Heal, Lightning, BarbLog, GoblinHut,
    # Ghost, WarmSpell), and five of them join the outside set with what they carry unread: BarbLog
    # (projectile.radius_y_milli), Ghost (AllowAreaDmgWhenInvisible, AttachedCharacter, BuffWhenNotAttacking*,
    # HideTimeMs, Hovering), GoblinHut (DeployDelay, IsBuilding, OnStartingAction, SpawnInterval, SpawnNumber,
    # SpawnPauseTime, projectile.only_enemies), Heal and Lightning (register entries only). Rage and WarmSpell
    # load fully read. None left. Measured against 72ed062's outside set with each build's own module.
    # 79 -> 78 at the loader2 flip: the Inferno Dragon leaves, its ramp columns now run under
    # combat.VARIABLE_DAMAGE = client16402_attack_progress_stages (the Inferno Tower keeps other
    # unread columns and stays). None joined. Measured against the pre-flip set with each build.
    # NOT MOVED by flip wave 2 (eight keys): measured on the 126992a module's catalogue with the ledger before and
    # after, 78 both, the same cards.
    # 78 -> 86 on 2026-09-26, the b2+b3 loader batch. Nine cards load; eight join the report, none of them in the
    # thin slice: THE MINER AND THE GOBLIN DRILL (the underground walk; the Miner for WalkingSpeedTweakPercentage and
    # touchdown_limited_deploy, the Drill for IgnoreClone and touchdown_limited_deploy), THE ELIXIR COLLECTOR
    # (IsBuilding), THE FURNACE (its OnStartingAction), THE ELIXIR GOLEM (IgnoreBuff, IgnoreResurrect; its spawn
    # chain and its elixir on death), THE RAM RIDER (its attached rider: SpawnAttachMaxRotation, IgnoreBuff,
    # IgnoreResurrect, the bola's splash flags), THE THREE MUSKETEERS (DeployDelay, the projectile's only_enemies)
    # and THE SPIRIT EMPRESS (named by the register pass alone). The Mirror loads and carries nothing unread. The
    # WHOLE delta, measured with a stand-in catalogue (the 126992a module's catalogue plus the nine rows, register
    # present): 78 without them, 86 with them, the eight added cards exactly these and none removed.
    # 86 -> 84 when the default catalogue left out the cards that travel under ground (py.rs `card_names=None`): this
    # population is that catalogue, so the Miner and the Goblin Drill left it. The 86 above was measured with a
    # stand-in that still held them.
    # 84 -> 86 when the Mother Witch, the Royal Delivery and the Goblin Curse load: the Mother Witch joins with
    # projectile.only_enemies, the Royal Delivery by the register pass alone (deflect), and the Goblin Curse loads fully
    # read. None left. The WHOLE delta, measured with a stand-in catalogue (loadable_census.rs's LOADABLE_15535 without
    # the towers, the Mirror, the Miner and the Goblin Drill) and a register regenerated from this tree, without a
    # module built from it.
    # 86 -> 87 when GiantBuffer loads (the Rune Giant's enchant): it joins with Ability (its ability, whose CastTime
    # does not stop him on client 15.535.29, calibration enchant.ON_BUFF_PAUSE) and OnStartingAction, which the loader
    # reads through the extractor's `enchant_friends` block, a link the chain does not follow (the Goblin Hut's
    # controller is the same case). The WHOLE delta: the outside sets with and without GiantBuffer in the catalogue
    # (the same stand-in) differ by GiantBuffer alone.
    # 87 -> 90 when the Cannon Cart, the Goblin Demolisher and the Ronin load: THE CANNON CART with DeployDelay,
    # IgnoreResurrect, OnStartingAction and the projectile's only_enemies; THE GOBLIN DEMOLISHER with
    # DeathSpawnProjectile (its blast runs only under spawner.DEATH_SPAWN_PROJECTILE = client_projectile),
    # OnStartingAction and the projectile's aoe_to_ground and only_enemies; THE RONIN with OnStartingAction. None
    # left. Measured with the same stand-in, the three added cards exactly these.
    # The gate's loaded set is every card the engine loads (`loaded_catalogue`: the default plus every card row
    # a catalogue that names it alone builds with), so the cards the default catalogue leaves out (the Mirror, the
    # Miner, the Goblin Drill) are scored too. The stand-in figures above left the Miner and the Goblin Drill out.
    # 90 -> 92 with that widening: the Miner and the Goblin Drill, scored again. Measured on the merged next build's
    # module (not a stand-in).
    # 92 -> 95 when the Skeleton Barrel, the Suspicious Bush, the Lumberjack, the Goblin Giant, the Clone, the Vines
    # and the Void load (the Graveyard loads fully read). THE SKELETON BARREL joins with DeathPushBack and
    # DeathSpawnMinRadius (its container's, and the card row's DeathPushBack is read only for a container under
    # knockback.DEATH_PUSHBACK's then-shipped containers_ladder), DeployDelay, FlyDirectPaths, IgnoreResurrect,
    # IsBuilding,
    # OnStartingAction (its balloon pops, read as cosmetic) and SpawnConstPriority. THE GOBLIN GIANT with
    # DeathInheritIgnoreList, DeathSpawnDeployTime and DeathSpawnRadius (its own row's, which the measured dismount
    # does not read), DeployDelay, IgnoreResurrect and the projectile's only_enemies; THE LUMBERJACK with
    # DeployDelay and WalkingSpeedTweakPercentage (measured on client 15.535.29: its steps are 119 to 120 at Speed
    # 120, so the column changes nothing seen); THE SUSPICIOUS BUSH with AllowAreaDmgWhenInvisible,
    # BuffWhenNotAttacking and IgnoreResurrect, as the Ghost. The loader now reads IgnoreClone and the buff columns
    # Clone and NotCloned, so the register pass calls the whole clone_mirror family read (it names families, not
    # columns): the Merge Maiden leaves, its one gap having been that family (MirrorUsesRootSpell); the Goblin Drill
    # and the chess Recruits lose IgnoreClone and stay for their other keys; the Clone, the Vines and the Void join
    # with nothing unread. Each window measured its own delta with a stand-in catalogue (loadable_census.rs's
    # LOADABLE_15535 without the towers) and the register present: +1 for the barrel, +3 for the four, -1 for the
    # three; merged, 95, to be confirmed on the built module.
    # NOT MOVED at the 2026-09-27 flip of combat.RANGE_PROJECTILE to straight_to_range: the range rows' range keys
    # run now, so the Executioner (AxeMan), the Bowler, the Elite Archer, the Hunter and the Super Archer lose them
    # and stay flagged for others; the gate's RANGE_ROW_ONLY keeps every other row's projectile keys unread, as the
    # engine leaves them. Read per key, the flip took 92 to 87: the Mega Minion, the mounted Merge Maiden, the
    # Skeleton Dragons, the Witch Mother and the Sparky left the report while nothing reads those keys for them.
    # Measured with the installed module's catalogue, the ledger before and after the flip.
    # The wave-2 figure above was measured before this flip; the merged 95 is confirmed on the built module.
    # 95 -> 94 when card.rs began reading OverrideAttackFinishTime off the row (CardDef::override_attack_finish, the
    # Hero Valkyrie's patch): MINISPARKYS leave, their only flag. The WHOLE delta: the outside sets before and after
    # differ by MiniSparkys alone. The Electro Dragon, the Princess and the Bowler lose the key and stay for others.
    # 94 -> 95 with the Minion Giant, a card appended from a later client's table (data/client_additions): its one
    # flag is projectile.only_enemies (its shot's OnlyEnemies, unread).
    # 95 -> 98 when the Boss Bandit, the Little Prince and Goblinstein began to load (r19): the three new flags,
    # each for columns of its row the engine does not read (its Ability among them, read by the champion builders).
    # 98 -> 97 when the loader reads IgnoreResurrect (card.rs `CardDef::ignore_resurrect`, the Skeleton King's souls):
    # THE ELIXIR GOLEM leaves, its only flag. The Battle Ram, the Goblin Giant, the Golem, the Lava Hound, the Cannon
    # Cart, the Ram Rider, the Skeleton Barrel and the Suspicious Bush lose the key and stay for others. The WHOLE
    # delta, measured with one installed module on the parent's tree and on this one: the Elixir Golem alone, and the
    # 2018 table's set unchanged.
    # 97 -> 105 on 2026-10-09 (0.1.24): THE EVENT CARDS. The r57 batch made the 15.535.29 table's event rows load, and
    # eight of them join this population with what they carry unread (GlobalLightning, GoblinPartyRocket,
    # GoblinRocketSilo, SuperEliteArcher, SuperHogRider, SuperLavaHound, SuperMiniPekka, SuperWitch; GlobalClone reads
    # whole). The WHOLE delta: the outside sets of 0.1.23 (6e880ec) and of 0.1.24's head, each with its own module and
    # register, differ by those eight added and none removed.
    # 105 -> 107 on 2026-10-10 (0.1.28): THE SIGHT CLIP. The extractor carries each row's SightClipSide as
    # `sight_clip_side_milli`, which no engine code reads yet (a KNOWN_SLICE_GAPS entry for the slice's Giant and Hog
    # Rider). The Ice Golem and the Super Ice Golemite join with that key alone; the other cards that carry it were in
    # the set already. The WHOLE delta: the outside sets of the committed table before the key and after it, each run
    # by the same module, differ by those two added and none removed.
    # 107 -> 105 (parity r65, targeting.BUILDING_SCAN_X_CUT = client_sight_clip_side): card.rs reads
    # sight_clip_side_milli (CardDef::sight_clip_side), so the Ice Golem and the Super Ice Golemite, outside by that key
    # alone, are in again.
    outside_by_vintage = {"2018": 40, "15.535": 105}
    want = outside_by_vintage.get(vintage)
    assert want is not None, f"no catalogue-gap count recorded for the {vintage} table"
    assert len(outside) == want, (
        f"{vintage} table with the register pass running: {len(outside)} cards flagged "
        f"outside the thin slice, and this population was {want}. A number here is a real "
        "change in what the gate sees -- re-read the gate before updating it."
    )
    # And the shape, kept beside it: if a third table ever appears this says which of the two
    # readings is wrong rather than only that they disagree.
    assert len(outside) > len(slice_names), (
        f"the catalogue report is suspiciously short: {len(outside)} outside a "
        f"{len(slice_names)}-card slice"
    )
    assert flagged & slice_names, "the slice gaps are listed by name in the tool; they should still be reported"


def test_no_entry_ships_an_explicit_zero_angle_shift():
    """`spawn_angle_shift_deg` is the one field the engine reads 0 as BLANK, because a
    blank column and a shipped 0 arrive as the same value once the loader defaults it
    (`card.rs`, `unwrap_or(0)`). That reading is a claim about the TABLE, not about the
    engine, and it is only safe while no entry ships an explicit 0: the day one does, a
    card meaning "no shift" and a card meaning "0 degrees" stop being distinguishable,
    and the ring law that branches on it lays that card out in the wrong frame without
    anything going red.
    """
    with open(CARDS, encoding="utf-8") as fh:
        doc = json.load(fh)
    entries = [(c["name"], c.get("spawn_angle_shift_deg")) for c in doc["cards"]]
    entries += [(n, u.get("spawn_angle_shift_deg")) for n, u in doc["units"].items()]
    zeros = [n for n, v in entries if v == 0]
    assert not zeros, f"explicit 0 ships for {zeros}, so blank and 0 can no longer be told apart"
    # Non-vacuity: a column nothing sets would pass the assertion above while watching
    # nothing at all.
    somebody_sets_one = [n for n, v in entries if v not in (None, 0)]
    assert somebody_sets_one, "nothing sets a shift, so this is watching an empty column"
    assert any(v is None for _, v in entries), "nothing leaves it blank, so blank-versus-0 means nothing here"
