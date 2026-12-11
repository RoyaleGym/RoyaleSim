"""THE EVO CANNON'S BOMBS DROP THROUGH A FLIGHT AREA ON THE 17.456.261210 TABLES, THROUGH THE API
(crates/royalesim/tests/evo_cannon_drop.rs runs the same barrage in Rust).

THE CLIENT ROWS (characters/cannon_ev1.toml): from the 2026-12-10 content each bomb's area (Cannon_EV1_barrage_aeo_slow,
_fast, _JULIO) lives 2050, 1850 or 1950 ms (1300, 1100 and 1200 before) and starts an ActionGroup (SubActionsDelay
[0, 750]) that puts its crosshair down at once and, 750 ms in, spawns a flight area of its own that lives 1300, 1100 or
1200 ms and whose start drops the shot (ActionCannonProjectileSpawn). The engine lands a dropped bomb the drop's 15
ticks plus the flight's ticks plus 3 after the cannon's first frame (spells.BARRAGE_DROP_LAG = none), an undropped one
its area's ticks plus 3; the bombs' points and the damage buff (102 at level 1, 261 at level 11) do not move.

WHAT THIS FILE PINS, blue's evolved Cannon (level 11) played at (9000, 9500) with five red Golems (level 11) standing
in their deploys under the far row's bombs, from the cannon's first frame f (the frame its nine bombs appear):
  1. on both 17.456 tables the bombs of the slow areas (x 1500, 16500 near; 1000, 17000 far) are gone on f + 44, the
     fast ones (6500, 11500; 9000) on f + 40 and the JULIO ones (5000, 13000) on f + 42, each Golem losing 261 once, on
     its bomb's frame;
  2. on the 16.635 table on f + 29, f + 25 and f + 27, as before the update.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"]
TAP = (9000, 9500)
# Each bomb's x and its area, near row (1500 ahead of the cannon) then far row (8500 ahead).
NEAR = [(1500, "slow"), (6500, "fast"), (11500, "fast"), (16500, "slow")]
FAR = [(1000, "slow"), (5000, "JULIO"), (9000, "fast"), (13000, "JULIO"), (17000, "slow")]
# The cannon's first frame to the landing: the area's clock (the drop's ticks and the flight's, or the area's) + 3.
DROPPED = {"slow": 750 // 50 + 1300 // 50 + 3, "fast": 750 // 50 + 1100 // 50 + 3, "JULIO": 750 // 50 + 1200 // 50 + 3}
UNDROPPED = {"slow": 1300 // 50 + 3, "fast": 1100 // 50 + 3, "JULIO": 1200 // 50 + 3}


def barrage(client: str | None):
    """(each bomb's (x, y, frames after f it is gone) sorted, each far Golem's (x, [(frames after f, hp lost)]))."""
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in ["Cannon", *FILL]]
    spawns = [("Golem", 1, x * SUB, (TAP[1] + 8500) * SUB, -1, 11, 0) for x, _ in FAR]
    b.reset(
        3,
        [deck, deck],
        0,
        100,
        [10000, 10000],
        None,
        [],
        forms=[[1] + [0] * 7, [0] * 8],
        levels=[[11] * 8, [11] * 8],
        tower_levels=[11, 11],
        evo_counts=[[2] + [0] * 7, [0] * 8],
        unit_spawns=spawns,
        unit_deploy_ticks=[60] * len(FAR),
    )
    entities = [dict(zip(F, e, strict=True)) for e in json.loads(b.state_json(extra=False))["entities"]]
    golems = {r["uid"]: r for r in entities if r["team"] == 1 and r["tower_slot"] < 0}
    assert sorted(r["x"] // SUB for r in golems.values()) == [x for x, _ in FAR], "the scene"
    hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
    out = b.step([(0, hand.index(ids["Cannon"]), TAP[0] * SUB, TAP[1] * SUB)], 1)
    assert out[0][1] == royalesim.DEPLOY_REASONS.index("OK"), f"the evolved play: {out}"
    first, up, gone = None, set(), []
    hp = {u: r["hp"] for u, r in golems.items()}
    lost = {r["x"] // SUB: [] for r in golems.values()}
    for i in range(70):
        st = json.loads(b.state_json(extra=False))
        now = {
            (d["x"] // SUB, d["y"] // SUB)
            for d in (dict(zip(royalesim.SPELL_FIELDS, s, strict=True)) for s in st["spells"])
            if d["card_id"] == ids["Cannon"]
        }
        if first is None and now:
            first = i
            assert len(now) == 9, f"{client}: the nine bombs on the cannon's first frame: {sorted(now)}"
        gone += [(x, y, i - first) for x, y in up - now]
        up = now
        for e in st["entities"]:
            r = dict(zip(F, e, strict=True))
            if r["uid"] in hp and r["hp"] != hp[r["uid"]]:
                lost[r["x"] // SUB].append((i - first, hp[r["uid"]] - r["hp"]))
                hp[r["uid"]] = r["hp"]
        b.step([], 1)
    assert first is not None, f"{client}: no barrage"
    assert not up, f"{client}: bombs left 70 frames after the play: {sorted(up)}"
    return sorted(gone), lost


def want(clocks: dict) -> list[tuple[int, int, int]]:
    near = [(x, TAP[1] + 1500, clocks[a]) for x, a in NEAR]
    far = [(x, TAP[1] + 8500, clocks[a]) for x, a in FAR]
    return sorted(near + far)


@pytest.mark.parametrize("client", ["17.456", "17.456-20261207"])
def test_the_17456_bombs_land_44_40_and_42_frames_after_the_cannons_first(client):
    assert (DROPPED["slow"], DROPPED["fast"], DROPPED["JULIO"]) == (44, 40, 42)
    gone, lost = barrage(client)
    assert gone == want(DROPPED), f"{client}: the bombs (x, y, frames after f they are gone)"
    assert lost == {x: [(DROPPED[a], 261)] for x, a in FAR}, f"{client}: the far row's Golems"


def test_the_16635_bombs_land_29_25_and_27_frames_after_the_cannons_first():
    assert (UNDROPPED["slow"], UNDROPPED["fast"], UNDROPPED["JULIO"]) == (29, 25, 27)
    gone, lost = barrage(None)
    assert gone == want(UNDROPPED), "16.635: the bombs (x, y, frames after f they are gone)"
    assert lost == {x: [(UNDROPPED[a], 261)] for x, a in FAR}, "16.635: the far row's Golems"
