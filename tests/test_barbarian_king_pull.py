"""THE BARBARIAN KING'S PULL SPARES SPARKY AND THE EVO INFERNO DRAGON ITS STUN (client 17.456.261210;
tools/extract_cards.py `champion_arc_pull`; crates/royalesim/tests/barbarian_king.rs (5), whose scene pins the count and
the shot ticks).

THE CLIENT ROWS (characters/barbarian_king.toml of the 2026-12-10 content): the pull's OnPullStartAction and
OnLandingAction are BarbarianKing_buff_filter and BarbarianKing_buff_filter_landing, two ActionFilters whose Condition
is `has_data(ZapMachine) || has_data(InfernoDragon_EV1)`. The false branches spawn BarbarianKing_Stun (SpeedMultiplier,
HitSpeedMultiplier and SpawnSpeedMultiplier -100) for 700 and 250 ms, as the pull did before; the true branches spawn
BarbarianKing_Stun_special_no_reset for the same times: SpeedMultiplier and SpawnSpeedMultiplier -100, GameTagsToSet
NO_MOVE, NO_ATTACK, NO_SUMMON, and no HitSpeedMultiplier. That row is no hold under the shipped
status.FULL_STOP_BUFF_IS_STUN, so it lands none of a stun's resets, and its NO_ATTACK stops the attack
(status.NO_ATTACK_BUFF).

WHAT THIS FILE PINS:
  1. the extractor writes the rows into the King's `special_stun` as the 17.456 table carries them, and stops the build
     (SystemExit) on any other filter shape in a stun's place: a Condition that is not `has_data(..) || ..`, a column
     beside the four, a branch that is no stun spawn, a row no character has, two filters naming different rows, a
     spawn that is no stun in a filter's place. Read as no shape, the King would load with no button and nothing
     would say so;
  2. `buff_kinds_json()` names BarbarianKing_Stun_special_no_reset on both 17.456 tables and on no older one;
  3. through the API on the 17.456 table under that client's arms: one pull takes a Knight, a Sparky loaded in full and
     an Evo Inferno Dragon. The Knight's stun reads 14 ticks on the pull's start S and 5 on its landing S + 13
     (status.ARC_PULL_CLOCK = client172612006_first_step_on_start, measured on recordings of that client). The Sparky
     and the dragon are never stunned and carry the special row (700 ms on S, 50 less each tick, 250 on S + 13, gone
     on S + 18); neither swings from S to S + 18 (attack_phase 0), and the Sparky's load (`charge`, its load timer per
     mille of LoadTime) reads 0 on each of those ticks: it keeps its full load, where a stun's recharge would read
     1000. Let go, the Sparky swings from S + 19 and shoots on S + 38 (its load timer back at LoadTime, 1000), and the
     dragon swings from S + 19 and hits on S + 26. (barbarian_king.rs (5) pins the same scene under the shipped clock,
     whose landing is S + 14.)

THE TABLES. The raw client tables are not in every checkout. Without them (1) SKIPS LOUDLY, naming the directory: a
skip is not a pass.
"""

from __future__ import annotations

import copy
import json
import pathlib
import sys

import pytest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import extract_cards as ec  # noqa: E402

royalesim = pytest.importorskip("royalesim")

V17 = "172612006"
KING = "BarbarianKing"
AIR = "BarbarianKing_buff_filter"
LAND = "BarbarianKing_buff_filter_landing"
SPECIAL = "BarbarianKing_Stun_special_no_reset"
SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
BLUE = ["BarbarianKing", "Knight", "Archer", "Musketeer", "Minions", "Fireball", "Valkyrie", "Zap"]
RED = ["Knight", "ZapMachine", "InfernoDragon", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"]
# The scene's points, milli-tiles: the King (held there), and the three red units within the pull's reach of its point
# (9000, 12500); the Sparky out of its reach of the King, the dragon out of its reach and sight of him.
KING_AT = (9000, 10500)
RED_AT = {"Knight": (12000, 11000), "ZapMachine": (6000, 17500), "InfernoDragon_EV1": (12500, 16000)}
PRE_ROLL = 70  # ticks before the press: the Sparky's 3000 ms load runs out


@pytest.fixture(scope="module")
def tables17():
    v = ec.VINTAGES[V17]
    for d in (v.raw, v.update):
        if d is not None and not d.is_dir():
            pytest.skip(
                f"{d} is absent: the {V17} tables are not in this checkout, so the King's pull was NOT read "
                "from its rows. This is not a pass."
            )
    return ec.load_tables(v)


def planted(tables, edit):
    """A copy of the tables whose actions `edit` has changed; the original is left alone."""
    t = copy.copy(tables)
    t["actions"] = copy.deepcopy(tables["actions"])
    edit(t["actions"])
    return t


def refusal(t) -> str:
    """The reason the extractor stops on; when it writes a block instead, a text no refusal holds."""
    try:
        got = ec.champion_arc_pull(t, KING)
    except SystemExit as e:
        return str(e)
    return f"no refusal: the extractor wrote {got and got['effect'].get('special_stun')!r}"


def test_the_extractor_writes_the_rows_and_stops_on_any_other_filter(tables17):
    got = ec.champion_arc_pull(tables17, KING)["effect"]
    table = json.loads((ROOT / "data" / "derived" / "cards-172612006.json").read_text(encoding="utf-8"))
    king = next(c for c in table["cards"] if c["name"] == KING)["ability"]["effect"]
    assert got["special_stun"] == king["special_stun"], "the extractor and the committed table part"
    special = got["special_stun"]
    assert special["if_data"] == ["ZapMachine", "InfernoDragon_EV1"]
    assert (special["air_stun"]["name"], special["air_stun_ms"], special["land_stun_ms"]) == (SPECIAL, 700, 250)
    assert special["air_stun_tags"] == special["land_stun_tags"] == ["NO_ATTACK", "NO_MOVE", "NO_SUMMON"]
    assert (got["air_stun"]["name"], got["air_stun_ms"], got["land_stun_ms"]) == ("BarbarianKing_Stun", 700, 250)

    def condition_and(acts):
        acts.records[AIR]["Condition"] = "has_data(ZapMachine) && has_data(InfernoDragon_EV1)"

    def column_beside(acts):
        acts.set_fields[AIR].add("AbortIfInstigatorDies")

    def branch_no_spawn(acts):
        acts.records[AIR]["OnTrueAction"] = LAND

    def row_unknown(acts):
        acts.records[AIR]["Condition"] = "has_data(ZapMachine) || has_data(NoSuchCharacter)"
        acts.records[LAND]["Condition"] = "has_data(ZapMachine) || has_data(NoSuchCharacter)"

    def rows_differ(acts):
        acts.records[LAND]["Condition"] = "has_data(ZapMachine)"

    def spawn_no_stun(acts):
        # the filter's place taken by its false branch's spawn, with no time: a spawn, but no stun
        acts.records[AIR] = copy.deepcopy(acts.records[f"{AIR}_false"])
        acts.set_fields[AIR] = set(acts.set_fields[f"{AIR}_false"])
        acts.records[AIR]["SpawnTime"] = 0

    for plant, edit, why in [
        ("a Condition joined by &&", condition_and, "is not has_data"),
        ("a column beside the filter's four", column_beside, "is not has_data"),
        ("a branch that is no stun spawn", branch_no_spawn, "is no stun spawn"),
        ("a row no character has", row_unknown, "a row no character"),
        ("two filters naming different rows", rows_differ, "name different rows"),
        ("a spawn that is no stun in a filter's place", spawn_no_stun, "neither a stun spawn nor"),
    ]:
        got_ = refusal(planted(tables17, edit))
        assert why in got_, f"the extractor accepted {plant}: {got_}"
    # the plants touched a copy only
    assert ec.champion_arc_pull(tables17, KING)["effect"]["special_stun"] == special


@pytest.mark.parametrize(
    ("client", "named"), [("17.456", True), ("17.456-20261207", True), (None, False), ("15.535", False)]
)
def test_buff_kinds_name_the_special_row_on_the_17456_tables_only(client, named):
    if client == "15.535":
        over = {"cards.CARD_TABLE": json.dumps("client15535")}
    else:
        over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    kinds = json.loads(b.buff_kinds_json())
    assert (SPECIAL in kinds) is named, kinds


def rows(b) -> list[dict]:
    return [dict(zip(F, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]]


def pull_battle():
    over = royalesim.client_arms("17.456")
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    units = [(KING, 0, *KING_AT)] + [(name, 1, *at) for name, at in RED_AT.items()]
    spawns = [(name, team, x * SUB, y * SUB, -1, 11, 0) for name, team, x, y in units]
    b.reset(
        3,
        [[ids[n] for n in BLUE], [ids[n] for n in RED]],
        0,
        100,
        [10000, 10000],
        None,
        [],
        levels=[[11] * 8, [11] * 8],
        tower_levels=[11, 11],
        unit_spawns=spawns,
    )
    return b


def test_the_pull_holds_sparky_and_the_evo_inferno_dragon_without_a_stun():
    b = pull_battle()
    names = json.loads(b.unit_types_json())

    def by_name() -> dict[str, dict]:
        return {names[r["unit_type"]]: r for r in rows(b) if r["tower_slot"] < 0}

    first = by_name()
    uid = {n: first[n]["uid"] for n in (KING, *RED_AT)}
    spot = {KING: KING_AT, **RED_AT}

    def hold(which) -> None:
        now = {r["uid"]: r for r in rows(b)}
        for n in which:
            r = now[uid[n]]
            dx, dy = spot[n][0] * SUB - r["x"], spot[n][1] * SUB - r["y"]
            if dx or dy:
                assert b.debug_nudge(uid[n], dx, dy), f"the scene drifted: {n} is gone"

    for _ in range(PRE_ROLL):
        hold(spot)
        b.step([], 1)
    sparky0 = {r["uid"]: r for r in rows(b)}[uid["ZapMachine"]]
    assert (sparky0["charge"], sparky0["attack_phase"]) == (0, 0), f"the scene drifted: the Sparky {sparky0}"
    hold(spot)
    assert b.step([(0, 4, 0, 0)], 1)[0][1] == royalesim.DEPLOY_REASONS.index("OK"), "the press"
    frames: list[dict] = []
    started = None
    for _ in range(75):
        hold([KING] if started is not None else spot)
        b.step([], 1)
        now = {r["uid"]: r for r in rows(b)}
        frames.append({n: now.get(uid[n]) for n in RED_AT})
        if started is None and frames[-1]["Knight"]["stun_ticks"] > 0:
            started = len(frames) - 1
    assert started is not None, "the pull never stunned the Knight"

    def at(j: int, n: str) -> dict:
        r = frames[started + j][n]
        assert r is not None, f"the scene drifted: {n} gone on S + {j}"
        return r

    def special_ms(r: dict) -> int | None:
        return next((ms for name, ms in r["buffs"] if name == SPECIAL), None)

    assert (at(0, "Knight")["stun_ticks"], at(13, "Knight")["stun_ticks"]) == (14, 5), "the Knight's stuns"
    assert all(special_ms(at(j, "Knight")) is None for j in range(20)), "the Knight carries the special row"
    for n in ("ZapMachine", "InfernoDragon_EV1"):
        assert [at(j, n)["stun_ticks"] for j in range(25)] == [0] * 25, f"{n} stunned"
        want = [700 - 50 * j for j in range(13)] + [250 - 50 * j for j in range(5)] + [None]
        assert [special_ms(at(j, n)) for j in range(19)] == want, f"{n}'s special row"
        assert [at(j, n)["attack_phase"] for j in range(19)] == [0] * 19, f"{n} swings in the hold"
    assert [at(j, "ZapMachine")["charge"] for j in range(19)] == [0] * 19, "the Sparky's load in the hold"
    sparky = [(at(j, "ZapMachine")["attack_phase"], at(j, "ZapMachine")["charge"]) for j in (19, 37, 38)]
    assert sparky == [(1, 1000), (1, 700), (0, 1000)], "the Sparky's swing from S + 19 and its shot on S + 38"
    assert [at(j, "ZapMachine")["attack_phase"] for j in range(19, 38)] == [1] * 19, "the Sparky's swing"
    dragon = [at(j, "InfernoDragon_EV1")["attack_phase"] for j in range(19, 27)]
    assert dragon == [1] * 7 + [2], "the dragon's swing from S + 19 and its hit on S + 26"
