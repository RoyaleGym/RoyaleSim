"""The Hero Balloon's throw on client 17.456 (tools/extract_cards.py `throw_effect`): its target indicator moved, and
nothing the engine runs did.

THE LAW. Through client 16.635 the button's seeker plays the indicator on its pick (its per-target action, an effect)
and the thrown projectile stops it on its hit (its OnHitTargetAction holds a tag on what it hit for a moment, a tag
the client's tag list keeps for the indicator alone). Client 17.456 moves the indicator onto the
projectile: the seeker's per-target action is an empty group, the spawner throws an [EXT] of the old projectile that
names only its Base and a new OnStartingAction, and that start is a group, every entry at 0, of the same speed ramp
and an effect that plays the indicator on the projectile's own target; the old projectile loses its OnHitTargetAction.
The pick, the projectile's speed, its homing, the trooper, its landing and the failsafe are the same rows. So the
change is display: the 17.456 rows read into the 16.635 block, value for value, and the engine (card.rs
`AbilityEffect::Throw`, state.rs `throw_pass`) runs it unchanged. The ramp starts with the projectile in both shapes:
an entry at 0 is the group's start (calibration.json actions.SUB_ACTIONS_DELAY), and a group with no SubActionsDelay is
read as every entry at 0, as the reader does everywhere.

THE SCENE. The client 16.635 tables (with the 2026-11-03 update), and a copy of them with the 17.456 shape planted
over the Balloon's rows (`planted`); where the 17.456 tables are in the checkout, those too.

WHAT IS PINNED.
  1. the 16.635 rows give the throw block the committed table carries (its timings, its trooper and its landing);
  2. the 17.456 shape, planted over the 16.635 rows, gives that block value for value;
  3. the 17.456 rows themselves give it (skipped loudly while the 17.456 tables do not load or are absent);
  4. the reader stays fail-closed around the new shape: a start entry after 0, a start group without the indicator or
     with anything but an effect beside the ramp, an [EXT] that sets another column, an on-hit tag beside the empty
     seeker action, a seeker group that runs something, and the old seeker effect with no on-hit tag each stop the
     build, and the plants touch a copy only.

PLANTS. Each shape in (4) is a plant this file lays itself; the reader that accepted it would fail here. (A reader that
dropped the 17.456 shape fails (2) and (3).)

THE TABLES. The raw client tables are not in every checkout. Without them the tests SKIP LOUDLY, naming the
directory: a skip is not a pass.
"""

from __future__ import annotations

import copy
import pathlib
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import extract_cards as ec  # noqa: E402

V16 = "160635007-20261103"
V17 = "172612006"
ABILITY = "BalloonHero_Ability"
SEEKER = "BalloonHero_Ability_Target_Seeker"
SPAWNER = "BalloonHero_Skeletrooper_Spawner"
PROJECTILE = "BalloonHero_Skeletrooper_Projectile"
RAMP = "BalloonHero_Skeletrooper_Speed_Up_Interval"
SHOW = "BalloonHero_Ability_Target_Show_Effect"
HIT_TAG = "BalloonHero_Skeletrooper_Remove_Target_Indicator"

# The throw block's timings, trooper and landing on the 16.635 rows (data/derived/cards-160635007-20261103.json).
THROW_16635 = {
    "kind": "throw",
    "radius_milli": 6500,
    "seek_delay_ms": 50,
    "spawn_delay_ms": 50,
    "start_offset_milli": 250,
    "unit": "SkeletonTrooper",
    "unit_deploy_ms": 500,
    "ramp_start_ms": 50,
    "ramp_every_ms": 150,
    "failsafe_start_ms": 50,
    "failsafe_every_ms": 500,
    "landing": {"radius_milli": 2000, "damage": 90, "crown_tower_damage_percent": 100, "tower_damage": 10},
}


def hero_tables(key: str):
    v = ec.VINTAGES[key]
    for d in (v.raw, v.update):
        if d is not None and not d.is_dir():
            pytest.skip(f"{d} is absent: the {key} tables are not in this checkout, so the Hero Balloon's throw was "
                        "NOT checked on them. This is not a pass.")
    return ec.load_tables(v, hero=ec.hero_forms_of(v))


@pytest.fixture(scope="module")
def tables16():
    return hero_tables(V16)


def block(t) -> dict:
    return ec.throw_effect(t, ABILITY, t.abilities[ABILITY]["OnActivationAction"], {})


def refusal(t) -> str:
    """The reason the reader stops on; when it writes a block instead, a text no refusal holds."""
    try:
        got = block(t)
    except SystemExit as e:
        return str(e)
    return f"no refusal: the reader wrote {got!r}"


def put(table, name: str, cols: dict, set_fields: set[str] | None = None, arrays: dict | None = None) -> None:
    """A row of `table` named `name` with the columns `cols`, as the loader keeps one."""
    like = next(iter(table.records.values()))
    table.records[name] = ec.Row(like.columns, cols, schemaless=like.schemaless)
    table.set_fields[name] = set(cols) if set_fields is None else set(set_fields)
    table.arrays[name] = dict(arrays or {})


def planted(tables, *edits):
    """A copy of the tables whose actions and projectiles each edit has changed; the original is left alone."""
    t = copy.copy(tables)
    t["actions"] = copy.deepcopy(tables["actions"])
    t["projectiles"] = copy.deepcopy(tables["projectiles"])
    for edit in edits:
        edit(t["actions"], t["projectiles"])
    return t


def shape_17456(acts, pt) -> None:
    """The 17.456 shape over the 16.635 rows (the module note): the seeker's per-target action an empty group, an
    [EXT] of the projectile naming its Base and a start group of the ramp and the indicator at 0, no on-hit tag."""
    put(acts, "PlantNothingPerTarget", {"ClassType": "ActionGroup"}, {"ClassType", "SubActions"})
    acts.records[SEEKER]["Actions"] = "PlantNothingPerTarget"
    put(acts, "PlantProjectileStart", {"ClassType": "ActionGroup", "SubActions": RAMP}, {"ClassType", "SubActions"},
        {"SubActions": [RAMP, SHOW]})
    base = pt.records[PROJECTILE]
    base["OnHitTargetAction"] = None
    pt.set_fields[PROJECTILE].discard("OnHitTargetAction")
    put(pt, "PlantTargetedProjectile",
        {**base, "Base": f"PROJECTILE.{PROJECTILE}", "OnStartingAction": "PlantProjectileStart"},
        {"Base", "OnStartingAction"})
    acts.records[SPAWNER]["SpawnData"] = "PlantTargetedProjectile"


def check_16635(got: dict) -> None:
    for k, want in THROW_16635.items():
        assert got[k] == want, f"{k}: {got[k]!r}, want {want!r}"
    assert len(got["speeds"]) == ec.THROW_SPEED_BLOCKS, got["speeds"]
    assert got["speeds"][:5] == [201, 201, 201, 201, 243], got["speeds"]
    extra = set(got) - set(THROW_16635) - {"speeds"}
    assert not extra, f"fields this test does not pin: {sorted(extra)}"


def test_the_16635_rows_give_the_committed_throw(tables16):
    check_16635(block(tables16))


def test_the_17456_shape_reads_into_the_16635_block(tables16):
    want = block(tables16)
    got = block(planted(tables16, shape_17456))
    assert got == want, "the 17.456 shape reads into another block than the 16.635 rows give"


def test_the_17456_rows_read_into_the_16635_block(tables16):
    try:
        t17 = hero_tables(V17)
    except SystemExit as e:
        pytest.skip(f"the {V17} tables do not load in this checkout yet ({e}), so the Hero Balloon's throw was NOT "
                    "checked on its own rows. This is not a pass.")
    assert block(t17) == block(tables16)


def test_the_reader_refuses_every_other_shape(tables16):
    # the control: the planted shape alone reads
    check_16635(block(planted(tables16, shape_17456)))

    def start_entry_late(acts, pt):
        acts.arrays["PlantProjectileStart"]["SubActionsDelay"] = [0, 50]
        acts.set_fields["PlantProjectileStart"].add("SubActionsDelay")

    def start_without_indicator(acts, pt):
        acts.arrays["PlantProjectileStart"]["SubActions"] = [RAMP]

    def start_with_a_tag(acts, pt):
        acts.arrays["PlantProjectileStart"]["SubActions"] = [RAMP, HIT_TAG]

    def ext_sets_more(acts, pt):
        pt.records["PlantTargetedProjectile"]["Speed"] = 2
        pt.set_fields["PlantTargetedProjectile"].add("Speed")

    def hit_tag_kept(acts, pt):
        for name in (PROJECTILE, "PlantTargetedProjectile"):
            pt.records[name]["OnHitTargetAction"] = HIT_TAG
        pt.set_fields[PROJECTILE].add("OnHitTargetAction")

    def seeker_group_runs(acts, pt):
        acts.records["PlantNothingPerTarget"]["SubActions"] = HIT_TAG

    def old_seeker_no_hit_tag(acts, pt):
        acts.records[SEEKER]["Actions"] = SHOW

    for plant, edit, why in [
        ("a start entry after 0", start_entry_late, "is not a group at 0"),
        ("a start group without the indicator", start_without_indicator, "not the ramp and the indicator"),
        ("a tag beside the ramp in the start group", start_with_a_tag, "not the ramp and the indicator"),
        ("an [EXT] that sets another column", ext_sets_more, "is not an [EXT]"),
        ("an on-hit tag beside the empty seeker action", hit_tag_kept, "OnHitTargetAction beside an empty seeker"),
        ("a seeker group that runs something", seeker_group_runs, "the seeker's per-target action is not an effect"),
        ("the seeker's effect with no on-hit tag", old_seeker_no_hit_tag, "is not an ActionWithDuration"),
    ]:
        got = refusal(planted(tables16, shape_17456, edit))
        assert why in got, f"the reader accepted {plant}: {got}"
    # the plants touched a copy only
    check_16635(block(tables16))
