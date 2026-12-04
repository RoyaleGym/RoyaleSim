"""THE EVO GIANT SNOWBALL'S HIT ON A CROWN TOWER IS ITS HIT BUFF'S OWN FIGURE (tools/extract_cards.py `capture_block`).

The ball's roll hangs snowball_spell_ev1_hit: one hit (HitFrequency -1) of 70 at level 1 that sets
CrownTowerDamagePerHit 18 (on the 17.456 table its Damage block's TowerDamage 18, the figure the card's stats show as
its tower damage). On the committed 16.635 and 17.456 tables (data/derived/cards-160635007-20261103.json,
cards-172612006.json) the evolution's evo_capture carries it as `crown_hit`, and a crown tower takes it level-scaled,
46 at level 11 (floor(18 x 256 / 100)), in place of the roll's crown-tower percent (CrownTowerDamagePercent -75,
inherited from SnowballSpell: 25 % of 179, 45). Client 16.402 showed crown towers taking 46 from the ball, which no
level's 25 % gives (crates/royalesim/tests/evo_snowball.rs
`the_balls_hit_takes_its_buffs_own_crown_tower_figure_off_a_crown_tower` runs the battle at levels 11 and 16).
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

DERIVED = Path(__file__).resolve().parent.parent / "data" / "derived"
TABLES = [(None, "cards-160635007-20261103.json"), ("17.456", "cards-172612006.json")]
FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"]


def capture(file_name: str) -> dict:
    doc = json.loads((DERIVED / file_name).read_text(encoding="utf-8"))
    [evo] = [e for e in doc["evolutions"] if e["name"] == "Snowball_EV1"]
    return evo["evo_capture"]


@pytest.mark.parametrize(("client", "file_name"), TABLES)
def test_the_roll_carries_its_hit_buffs_crown_figure(client, file_name):
    cap = capture(file_name)
    assert (cap["damage"], cap["crown_tower_damage_percent"], cap["crown_hit"]) == (70, 25, 18)
    buff = cap["hit_buff"]
    assert buff["name"] == "snowball_spell_ev1_hit"
    assert buff["crown_tower_damage_per_hit"] is None, "the buff lands the slow alone: the hit carries the figure"


def tower_drops(client: str | None) -> list[int]:
    """Both sides at level 11 on `client`'s table: the evolved Snowball (its form charged) played at (3500, 22000),
    whose ball rolls 4000 up over red's left princess tower (3500, 25500); that tower's hitpoint drops over 120
    ticks."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in ["Snowball", *FILL]]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [], forms=[[1] + [0] * 7, [0] * 8],
            evo_counts=[[2] + [0] * 7, [0] * 8])
    f = royalesim.ENTITY_FIELDS

    def entities() -> list[dict]:
        return [dict(zip(f, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]]

    [tower] = [e for e in entities() if e["team"] == 1 and (e["x"], e["y"]) == (3500 * sub, 25500 * sub)]
    for _ in range(40):
        hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
        if ids["Snowball"] in hand:
            break
        assert b.step([(0, 0, 9000 * sub, 10000 * sub)], 1)[0][1] == 0, "a cycling play"
        b.step([], 50)
    else:
        raise AssertionError("the Snowball never came to hand")
    out = b.step([(0, hand.index(ids["Snowball"]), 3500 * sub, 22000 * sub)], 1)
    assert out[0][1] == 0, f"the evolved play: {out}"
    hp, drops = tower["hp"], []
    for _ in range(120):
        b.step([], 1)
        [now] = [e["hp"] for e in entities() if e["uid"] == tower["uid"]]
        if now != hp:
            drops.append(hp - now)
            hp = now
    return drops


@pytest.mark.parametrize(("client", "file_name"), TABLES)
def test_a_crown_tower_takes_the_figure_46_at_level_11(client, file_name):
    assert tower_drops(client) == [46]
