"""THE EVO BATTLE RAM'S FOLLOW-UP BUMP ON THE 17.456.261210 TABLES, THROUGH THE API
(crates/royalesim/tests/evo_ram_follow_up.rs runs the same scenes in Rust).

THE CLIENT ROWS (characters/battleram_ev1.toml): from the 2026-12-10 content the evolved ram carries AttackSequence
[0, 1] under AttackSequenceMode None. Its entry 0 runs an ActionSetAttackSequenceIndex to entry 1 on its normal and on
its special (charged) hit alike; entry 1 sets DamageSpecialOverride 112 and nothing else. The base row's Damage is 112
and its DamageSpecial 224, and the form keeps its charge after each hit. So the ram's first hit, either kind, moves it
to entry 1 for good, and every charged hit after it deals 112 in place of 224: 286 in place of 573 at level 11 (the
floor of base x 256 / 100). The 16.635 table's row has no sequence (calibration charge.RAM_FOLLOW_UP_MOMENT =
client17456_first_landed_hit, read off the rows, not measured).

WHAT THIS FILE PINS, blue's evolved Battle Ram (`unit_spawns`, form 1, level 11) with both sides' towers at level 11,
counting every frame a red crown tower loses hitpoints while the ram lives:
  1. put down at (3500, 12500) it charges into the red left princess tower and bumps it three times before the towers
     kill it: on both 17.456 tables its first bump takes 573 and the two later ones 286; on the 16.635 table each takes
     573;
  2. put down 2000 in front of that tower, held at 1 hitpoint, its first hit (not charged) fells the tower and it
     charges at the red king and bumps it three times: on both 17.456 tables each takes 286, on the 16.635 table 573.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap", "Arrows"]
SPECIAL_11, FOLLOW_UP_11 = 224 * 256 // 100, 112 * 256 // 100


def rows(b) -> list[dict]:
    return [dict(zip(F, e, strict=True)) for e in json.loads(b.state_json(extra=False))["entities"]]


def red_towers(b) -> list[dict]:
    """Red's crown towers in engine order: the king (the middle x), then the princess of the smaller x, the other."""
    ts = [r for r in rows(b) if r["team"] == 1 and r["tower_slot"] >= 0]
    xs = sorted(r["x"] for r in ts)
    king = [r for r in ts if r["x"] == xs[1]]
    return king + sorted((r for r in ts if r["x"] != xs[1]), key=lambda r: r["x"])


def bumps(client: str | None, princess_at_one: bool) -> list[tuple[int, int, bool]]:
    """Every frame a red crown tower loses hitpoints while the ram lives: (the tower, engine order, 0 the king; the
    hitpoints it lost; whether the ram's charge read full on the frame before)."""
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in FILL]
    args = dict(levels=[[11] * 8, [11] * 8], tower_levels=[11, 11])
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [], **args)
    hp, at = None, (3500, 12500)
    if princess_at_one:
        # Blue's towers as they stand (its two princesses alike, its king the strongest), red's left princess at 1.
        blue = sorted(r["hp"] for r in rows(b) if r["team"] == 0 and r["tower_slot"] >= 0)
        red = red_towers(b)
        assert len(blue) == 3, f"the scene: blue's towers {blue}"
        assert blue[0] == blue[1] == red[1]["hp"] < blue[2], f"the scene: untouched towers {blue}"
        hp = [[blue[2], blue[0], blue[1]], [red[0]["hp"], 1, red[2]["hp"]]]
        at = (red[1]["x"] // SUB, red[1]["y"] // SUB - 2000)
    spawn = [("BattleRam", 0, at[0] * SUB, at[1] * SUB, -1, 11, 1)]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], hp, [], unit_spawns=spawn, **args)
    (ram,) = [r for r in rows(b) if r["team"] == 0 and r["tower_slot"] < 0]
    uids = [r["uid"] for r in red_towers(b)]
    assert princess_at_one is False or [r["hp"] for r in red_towers(b)][1] == 1, "the scene: the princess at 1"
    last = {r["uid"]: r["hp"] for r in red_towers(b)}
    full = ram["charge"] >= 1000
    out = []
    for _ in range(600):
        b.step([], 1)
        st = rows(b)
        now = {r["uid"]: r["hp"] for r in st if r["uid"] in last}
        out += [(uids.index(u), last[u] - now.get(u, 0), full) for u in uids if now.get(u, 0) < last[u]]
        last = {u: now.get(u, 0) for u in uids}
        me = [r for r in st if r["uid"] == ram["uid"]]
        if not me:
            return out
        full = me[0]["charge"] >= 1000
    raise AssertionError(f"{client}: the ram outlived the scene: {out}")


@pytest.mark.parametrize("client", ["17.456", "17.456-20261207"])
def test_on_the_17456_tables_the_rams_first_bump_takes_573_and_every_later_one_286(client):
    got = bumps(client, princess_at_one=False)
    want = [(1, SPECIAL_11, True), (1, FOLLOW_UP_11, True), (1, FOLLOW_UP_11, True)]
    assert got == want, f"{client}: the ram's three bumps (the tower, hp lost, charged)"


def test_on_the_16635_table_every_bump_takes_573():
    got = bumps(None, princess_at_one=False)
    assert got == [(1, SPECIAL_11, True)] * 3, "16.635: the ram's three bumps (the tower, hp lost, charged)"


@pytest.mark.parametrize("client", ["17.456", "17.456-20261207", None])
def test_a_first_hit_that_is_not_charged_moves_the_ram_to_its_follow_up(client):
    got = bumps(client, princess_at_one=True)
    # The first hit, not charged, fells the princess at 1; then three charged bumps on the king.
    king = SPECIAL_11 if client is None else FOLLOW_UP_11
    assert got == [(1, 1, False)] + [(0, king, True)] * 3, f"{client}: the ram's hits (the tower, hp lost, charged)"
