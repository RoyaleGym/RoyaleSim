"""THE CLIENT'S 0-BASED LEVEL INDEXES, from Python (the levels dimension's findings F2, F3 and F4).

Every `*LevelIndex` column of the client's rows counts from 0 -- the rarities' own `TournamentLevelIndex` is 10 for
Common, which is unified level 11 -- and two rules read one:

* the Evo Electro Giant's de-level (`characters/electro_giant_ev1.toml`, the debuff's `character_level >= 1`) floors on
  the victim OBJECT's 0-based index, so on unified level 1 whatever the card's rarity: a level-11 champion (index 10)
  drops like any other unit. The engine stopped at the CARD rarity's first level instead, so a tournament-level champion
  was never de-leveled at all.
* the Evo P.E.K.K.A.'s kill-heal victim (`characters/pekka_ev1.toml`, `HitpointsLevelIndex` 10) is sized at unified
  level 11, and by its hitpoints PLUS its shield (`as_int(#victim_hp, 0) + as_int(#victim_shield_hp, 0)`).

Pinned here: the derived block's own figures, the two behaviours through the API on the 16.635 table, and the Champion
card's ladder, which the de-level reads below the card's playable range. Both scenes put their units down with
`unit_spawns` (a record by its own name at the side's level) rather than playing them, so the units stand where the
scene wants them from tick 0; the engine's own rules for each are crates/royalesim/tests/level_index.rs's.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
ROOT = Path(__file__).resolve().parents[1]
TABLE = "cards-160635007-20261103.json"
KEY = "cards.CARD_TABLE"
OVER = {KEY: json.dumps("client160635007_20261103")}
FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Bomber", "Skeletons", "Zap"]


def table() -> dict:
    return json.loads((ROOT / "data" / "derived" / TABLE).read_text(encoding="utf-8"))


def record(rows: list[dict], name: str) -> dict:
    return next(r for r in rows if r["name"] == name)


def new(blue: list[str], red: list[str], spawns: list[tuple], forms: list[list[int]] | None = None,
        evo_counts: list[list[int]] | None = None) -> tuple[object, dict]:
    """A level-11 battle on the 16.635 table, `spawns` standing on the board: (record, team, x, y, hp, form)."""
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=OVER, level=11, tower_level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    unit_spawns = [(name, team, x * SUB, y * SUB, hp, -1, form) for name, team, x, y, hp, form in spawns]
    b.reset(3, [[ids[n] for n in blue], [ids[n] for n in red]], 0, 100, [10000, 10000], None, [],
            forms=forms, evo_counts=evo_counts, levels=[[11] * 8, [11] * 8], unit_spawns=unit_spawns)
    return b, ids


def entities(b) -> list[dict]:
    return [dict(zip(royalesim.ENTITY_FIELDS, row, strict=True))
            for row in json.loads(b.state_json(extra=False))["entities"]]


def play(b, ids: dict, name: str, x: int, y: int, team: int = 0) -> None:
    """Play `name` for `team` at (x, y) milli-tiles, cycling the hand until it is in it."""
    for _ in range(40):
        hand = json.loads(b.state_json(extra=True))["players"][team]["hand"]
        want = ids[name] in hand
        slot, (px, py) = (hand.index(ids[name]), (x, y)) if want else (0, (9000, 10000) if team == 0 else (9000, 22000))
        out = b.step([(team, slot, px * SUB, py * SUB)], 1)
        if out[0][1] == 0:
            if want:
                return
            continue
        b.step([], 50)
    raise AssertionError(f"{name} was never played")


def test_the_kill_heal_block_names_level_11_and_the_shield():
    """`HitpointsLevelIndex` 10 is unified level 11, and the row's select sums the victim's shield in."""
    k = record(table()["evolutions"], "Pekka_EV1")["evo_kill_heal"]
    assert k["level"] == 11, k
    assert k["counts_shield"] is True, k
    assert k["below"] == [990, 1990], k


def test_the_de_level_reads_one_level_while_the_victims_index_is_at_least_1():
    """The block's own reading of `character_level >= 1`, and the ladder the floor is taken on: a Champion's card starts
    at unified level 11, and its OBJECT row (Common, the unified level-1 values) runs from 1, so levels 10, 9 and 8 are
    its own."""
    evo = record(table()["evolutions"], "ElectroGiant_EV1")["evo_delevel_pulse"]
    assert (evo["down_while_level_at_least"], evo["levels_per_hit"]) == (1, 1), evo
    cards = table()["cards"]
    gk = record(cards, "GoldenKnight")
    assert (gk["rarity"], gk["hitpoints"]) == ("Champion", 703), gk
    ladder = gk["level_scaling"]
    assert (ladder["reading"], ladder["base_level"], ladder["ladder_rarity"]) == (
        "object_rarity_local_1", 1, "Common"), ladder
    assert [703 * m // 100 for m in ladder["multiplier_percent_by_level"][7:11]] == [1356, 1490, 1637, 1799], ladder


def test_a_pulse_takes_a_champion_down_from_level_11():
    """The scene: a Golden Knight and an Archer Queen (both Champion cards, whose playable range starts at unified 11)
    stand on the red half; blue plays the Evo Electro Giant at (9000, 9500) and his rings reach them. Each is taken once
    in 160 ticks and drops to 10: 1799 -> 1637 and 1000 -> 911, where the engine stopped at the CARD's first level (a
    Champion's 11) and never dropped either."""
    blue = ["ElectroGiant", *[n for n in FILL if n != "ElectroGiant"][:7]]
    red = ["GoldenKnight", "ArcherQueen", *FILL[:6]]
    spawns = [("GoldenKnight", 1, 8000, 11500, -1, 0), ("ArcherQueen", 1, 9000, 12500, -1, 0),
              ("Knight", 1, 10000, 11500, -1, 0)]
    b, ids = new(blue, red, spawns, forms=[[1] + [0] * 7, [0] * 8], evo_counts=[[1] + [0] * 7, [0] * 8])
    play(b, ids, "ElectroGiant", 9000, 9500)
    seen: dict[str, list[tuple[int, int]]] = {"GoldenKnight": [], "ArcherQueen": [], "Knight": []}
    names = {ids["GoldenKnight"]: "GoldenKnight", ids["ArcherQueen"]: "ArcherQueen", ids["Knight"]: "Knight"}
    for _ in range(160):
        b.step([], 1)
        for r in entities(b):
            name = names.get(r["card_id"])
            if r["team"] == 1 and name and (not seen[name] or seen[name][-1] != (r["level"], r["max_hp"])):
                seen[name].append((r["level"], r["max_hp"]))
    assert seen["GoldenKnight"] == [(11, 1799), (10, 1637)], seen
    assert seen["ArcherQueen"] == [(11, 1000), (10, 911)], seen
    assert seen["Knight"] == [(11, 1766), (10, 1607)], f"a Knight drops as it always did: {seen}"


@pytest.mark.parametrize(("victim", "want"),
                         [("Golemite", 320), ("Bowler", 606), ("Knight", 320), ("Knight_hero", 606)])
def test_the_kill_heal_sizes_a_victim_at_level_11_and_counts_its_shield(victim, want):
    """A level-11 Golemite (1039) is over the 990 line, so the second heal (320) lands where its level-10 size (945)
    picks the first (168); a Bowler (2081) is over 1990, the third heal (606), where its level-10 size (1894) picks the
    second (320). A Hero Knight's 1766 hitpoints plus its 512 shield is over 1990, the third heal (606), where its
    hitpoints alone pick the 320. A Knight (1766 / 1607) is over 990 under both readings: 320, the control."""
    assert kill_heal(victim) == want, victim


def kill_heal(victim: str) -> int:
    """What killing a red `victim` heals a level-11 Evo P.E.K.K.A. over the ticks after the kill. The form stands at
    (9000, 12500) on 2000 hitpoints, the victim 1200 ahead of her on 1: her first blow kills it, and the rows' heal
    flies (flight_ms 700) and lands once, 15 ticks on."""
    blue = ["Knight", *[n for n in FILL if n != "Knight"][:7]]
    spawns = [("Pekka_EV1", 0, 9000, 12500, 2000, 0), (victim, 1, 9000, 13700, 1, 0)]
    b, ids = new(blue, FILL, spawns)
    pk = next(r["uid"] for r in entities(b) if r["team"] == 0 and r["card_id"] == ids["Pekka"])
    before, rises = None, []
    for _ in range(260):
        row = next((r for r in entities(b) if r["uid"] == pk), None)
        hp = row["hp"] if row else None
        if before is not None and hp is not None and hp > before:
            rises.append(hp - before)
        before = hp
        b.step([], 1)
    assert rises, f"{victim}: the scene drifted, no heal"
    return rises[0]
