"""A SHOT WHOSE ROW SAYS NoDeflect PASSES A DEFLECTING MONK (calibration combat.DEFLECT_ROW_BEHAVIOUR).

Read off the client's rows of clients 16.635 and 17.456 (projectiles DeflectBehaviour); no capture shows a deflecting
Monk against one of these shooters. The Electro Dragon's ElectroDragonProjectile says NoDeflect, as the Electro
Spirit's, the Fire and Ice Spirits' and a few others do: a deflecting Monk's area neither catches the shot nor sends it
back. It lands on him at 35 % (his ShieldBoostMonk, DamageReduction 65, truncated): a level-11 Electro Dragon's 192
takes 67 off him, and the dragon loses nothing. Before, every such shot came back at the dragon for 192. A shot whose
row names no flag (the Musketeer's, the Princess's real arrow) still turns. crates/royalesim/tests/deflect_rows.rs pins
the same through the engine's own API, the spirits' splash and the Princess's arrow with it.
"""

from __future__ import annotations

import json

import pytest

CLIENTS = [None, "17.456"]
BLUE = ["Monk", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap", "Arrows"]
RED = ["ElectroDragon", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap", "Arrows"]
MONK = (9500, 11500)
DRAGON = (9500, 15000)


def run(client: str | None) -> tuple[int, list[int], int, int]:
    """Blue's level-11 Monk and Red's Electro Dragon put down standing on MONK and DRAGON, the Monk pressed on tick 30:
    (the dragon's first hit on him before the press, his losses from the press + 15 to the press + 85, the hp the dragon
    lost from the press to the press + 90, the ticks a shot the deflect sent back flew)."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    spawns = [
        (0, ids["Monk"], MONK[0] * sub, MONK[1] * sub, -1),
        (1, ids["ElectroDragon"], DRAGON[0] * sub, DRAGON[1] * sub, -1),
    ]
    b.reset(3, [[ids[n] for n in BLUE], [ids[n] for n in RED]], 0, 100, [10000, 10000], None, spawns)

    def entities() -> dict[int, dict]:
        rows = json.loads(b.state_json(extra=False))["entities"]
        return {r[0]: dict(zip(royalesim.ENTITY_FIELDS, r, strict=True)) for r in rows}

    def unit(team: int, name: str) -> int:
        return next(u for u, e in entities().items() if e["team"] == team and e["card_id"] == ids[name])

    monk, dragon = unit(0, "Monk"), unit(1, "ElectroDragon")
    bare = 0
    for _ in range(30):
        before = entities()[monk]["hp"]
        b.step([], 1)
        if bare == 0:
            bare = before - entities()[monk]["hp"]
    assert bare > 0, "the scene drifted: the dragon never hit the Monk before the press"
    out = b.step([(0, 4, 0, 0)], 1)
    assert out[0][1] == 0, f"the press was refused: {out}"
    dragon_hp = entities()[dragon]["hp"]
    losses, returned = [], 0
    for t in range(1, 91):
        before = entities()[monk]["hp"]
        b.step([], 1)
        now = entities()
        lost = before - now[monk]["hp"]
        if 15 <= t <= 85 and lost > 0:
            losses.append(lost)
        shots = [
            dict(zip(royalesim.PROJECTILE_FIELDS, r, strict=True))
            for r in json.loads(b.state_json(extra=False))["projectiles"]
        ]
        returned += sum(1 for q in shots if q["team"] == 0 and q["firer_card_id"] == ids["Monk"])
    return bare, losses, dragon_hp - entities()[dragon]["hp"], returned


@pytest.mark.parametrize("client", CLIENTS)
def test_an_electro_dragons_shot_passes_a_deflecting_monk(client):
    bare, losses, dragon_lost, returned = run(client)
    assert bare == 192, "the level-11 Electro Dragon's shot (75 on the ladder)"
    assert len(losses) >= 2, f"the scene drifted: {losses} in the deflect window"
    assert losses == [192 * 35 // 100] * len(losses), "each shot lands on the deflecting Monk at 35 %, 67"
    assert returned == 0, "no shot goes back at the dragon"
    assert dragon_lost == 0, "the dragon loses nothing"
