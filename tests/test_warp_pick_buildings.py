"""THE HERO MEGA MINION'S MARK TAKES WHAT ITS FILTER TAKES (calibration combat.WARP_PICK_FILTER;
crates/royalesim/tests/warp_pick_buildings.rs; tools/extract_cards.py `warp_effect`).

THE CLIENT ROWS (the same in the 16.635 and the 17.456 pack): the mark and the warp read one resolver,
MegaMinion_hero_target_resolver, whose filter default_targets_no_towers matches enemy characters and lists Towers but
not Buildings, so an enemy building may be the mark and a crown tower never; its RESOLVER_STRATEGY_LOWEST_MAX_HP
compares the maximum hitpoints plus the maximum shield. Client 16.635 warped to a Cannon in its recorded battles (2 of
29 presses went to an enemy building), which a mark of enemy troops alone cannot do.

WHAT THIS FILE PINS, through the API on both tables at level 11: with a red Cannon the only enemy but the crown towers,
the hero's button row reads available and its press is taken, and the warp ends on the Cannon's centre with the Cannon
its target; with a red Dark Prince (1200 and a 240 shield) and a red Mini P.E.K.K.A. (1390), the warp goes to the Mini
P.E.K.K.A. The old arm, troops_max_hp, one `calibration_overrides` entry away, is the engine before this change: the
button reads unavailable and the press is refused with only the Cannon standing, and the warp goes to the Dark Prince.
The derived blocks of the two tables carry the filter's reading, and the frozen 16.402 table does not.
"""

from __future__ import annotations

import json
import pathlib

import pytest

royalesim = pytest.importorskip("royalesim")

ROOT = pathlib.Path(__file__).resolve().parent.parent
SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
REASON = {name: i for i, name in enumerate(royalesim.DEPLOY_REASONS)}
TABLES = [(None, "16.635"), ("17.456", "17.456")]
FILES = {
    "16.635": "cards-160635007-20261103.json",
    "17.456": "cards-172612006.json",
    "17.456-20261207": "cards-172612006-20261207.json",
}
FILL = ["Knight", "Archer", "Musketeer", "Minions", "Fireball", "Valkyrie", "Zap"]
KEY = "combat.WARP_PICK_FILTER"
CANNON = (9000, 20000)


def battle(client: str | None, units: list[tuple], arm: str | None = None):
    """A battle on the client's table, blue's deck the Hero Mega Minion and FILL, every level 11, with blue's hero at
    (9000, 9000) and `units` (name, x, y in milli-tiles) put down for red; `arm` overrides combat.WARP_PICK_FILTER."""
    over = {} if client is None else dict(royalesim.client_arms(client))
    if arm is not None:
        over[KEY] = json.dumps(arm)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over or None)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in ["MegaMinion", *FILL]]
    spawns = [("MegaMinion", 0, 9000 * SUB, 9000 * SUB, -1, 11, 2)]
    spawns += [(name, 1, x * SUB, y * SUB, -1, 11, 0) for name, x, y in units]
    b.reset(
        3,
        [deck, deck],
        0,
        100,
        [10000, 10000],
        None,
        [],
        forms=[[2] + [0] * 7, [0] * 8],
        levels=[[11] * 8, [11] * 8],
        tower_levels=[11, 11],
        unit_spawns=spawns,
    )
    return b


def rows(b) -> dict[str, dict]:
    """Every unit but the crown towers, by its unit name (red's) or "hero" (blue's Hero Mega Minion)."""
    names = json.loads(b.unit_types_json())
    out = {}
    for r in json.loads(b.state_json(extra=False))["entities"]:
        row = dict(zip(F, r, strict=True))
        if row["tower_slot"] < 0:
            out["hero" if row["team"] == 0 else names[row["unit_type"]]] = row
    return out


def available(b) -> int:
    return json.loads(b.state_json())["players"][0]["abilities"][0][0]


def warp(b) -> tuple[int, dict, str]:
    """Press blue's button and follow the hero to where his warp lands him, the centre of a red unit (before or after
    that unit's own step of the tick): (the press's reason, the rows then, the unit's name). His target names the pick
    on that tick on both tables; on the way there client 17.456 leaves him his own (combat.WARP_WALK_STEP)."""
    out = b.step([(0, 4, 0, 0)], 1)[0]
    if out[1] != REASON["OK"]:
        return out[1], rows(b), ""
    prev = rows(b)
    for _ in range(50):
        b.step([], 1)
        now = rows(b)
        h = (now["hero"]["x"], now["hero"]["y"])
        for name in now:
            if name != "hero" and h in [(r[name]["x"], r[name]["y"]) for r in (prev, now)]:
                return out[1], now, name
        prev = now
    raise AssertionError("the hero never landed on a red unit")


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_a_cannon_the_only_enemy_but_the_crown_towers_is_the_warps_target(client, what):
    b = battle(client, [("Cannon", *CANNON)])
    b.step([], 40)
    assert available(b) == 1, f"{what}: the button row with a Cannon to warp to"
    reason, now, on = warp(b)
    assert (reason, on) == (REASON["OK"], "Cannon"), f"{what}: the press: {royalesim.DEPLOY_REASONS[reason]}"
    cannon, h = now["Cannon"], now["hero"]
    assert (h["x"], h["y"], h["target_uid"]) == (cannon["x"], cannon["y"], cannon["uid"]), (
        f"{what}: on the Cannon's centre"
    )


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_the_old_troops_max_hp_arm_marks_no_building(client, what):
    b = battle(client, [("Cannon", *CANNON)], arm="troops_max_hp")
    assert b.calibration_overrides()[KEY] == '"troops_max_hp"', f"{what}: the override is run"
    b.step([], 40)
    assert available(b) == 0, f"{what}: the button row with only a Cannon"
    reason, _, _ = warp(b)
    assert reason == REASON["ABILITY_NOT_READY"], f"{what}: the press: {royalesim.DEPLOY_REASONS[reason]}"


@pytest.mark.parametrize(("client", "what"), TABLES)
@pytest.mark.parametrize(("arm", "want"), [(None, "MiniPekka"), ("troops_max_hp", "DarkPrince")])
def test_the_rank_adds_the_shield(client, what, arm, want):
    b = battle(client, [("DarkPrince", 6000, 21000), ("MiniPekka", 12000, 21000)], arm=arm)
    first = rows(b)
    figures = {k: (first[k]["max_hp"], first[k]["shield"]) for k in ("DarkPrince", "MiniPekka")}
    assert figures == {"DarkPrince": (1200, 240), "MiniPekka": (1390, 0)}, f"{what}: the level-11 figures"
    b.step([], 40)
    reason, now, on = warp(b)
    assert reason == REASON["OK"], f"{what}: the press"
    assert on == want, f"{what} {arm}: the warp goes to the {want}"
    assert now["hero"]["target_uid"] == now[want]["uid"], f"{what} {arm}: the warp's target is the {want}"


@pytest.mark.parametrize("what", ["16.635", "17.456", "17.456-20261207"])
def test_the_tables_that_follow_the_data_carry_the_marks_filter(what):
    table = json.loads((ROOT / "data" / "derived" / FILES[what]).read_text(encoding="utf-8"))
    forms = {h["name"]: h["ability"] for h in table["hero_forms"]}
    warp_block = forms["MegaMinion_hero"]["effect"]
    assert (warp_block["pick_ignore_buildings"], warp_block["pick_counts_shield"]) == (False, True)


def test_the_frozen_16402_table_carries_no_filter_and_the_ledger_ships_the_new_arm():
    table = json.loads((ROOT / "data" / "derived" / "cards-160402017.json").read_text(encoding="utf-8"))
    forms = {h["name"]: h["ability"] for h in table["hero_forms"]}
    assert "pick_ignore_buildings" not in forms["MegaMinion_hero"]["effect"]
    assert "pick_counts_shield" not in forms["MegaMinion_hero"]["effect"]
    ledger = json.loads((ROOT / "data" / "calibration.json").read_text(encoding="utf-8"))
    entry = ledger["combat"]["WARP_PICK_FILTER"]
    assert entry["value"] == "client16635_buildings_and_shield"
    assert entry["candidates"] == ["client16635_buildings_and_shield", "troops_max_hp"]
