"""A UNIT CARRIES FIVE AND MORE DISTINCT BUFF ROWS (status.rs `MAX_BUFFS_PER_ENTITY` is the initial group size, not a
cap; entity.rs `grow_buffs`, state.rs `land_buff`).

The client's rows put no cap on how many buffs one unit carries, and 17.456 routinely stacks five and more: the Goblin
Curse hangs two rows (GoblinCurse + GoblinCurseDamage), then Poison, the Snowball's slow (IceWizardSlowDown,
SpeedMultiplier -30) and the Earthquake (SpeedMultiplier -50) sit on one victim together. The engine once held four
slots per entity and dropped the fifth: a red Knight under the curse, Poison and the Snowball slow never took the
Earthquake cast on it -- its speed stayed 70 while a Golem beside it went to 50, and the Earthquake row appeared only
once the curse slots freed. The list now grows past four (crates/royalesim/tests/buff_cap.rs runs the same scene in
Rust and round-trips a grown list through a save).
"""

from __future__ import annotations

import json

import pytest

FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie", "HogRider"]


def battle(client: str | None):
    """The audit probe's scene: a red Knight and Golem standing in red's half (the cast point (3500, 22000) is the
    Golem's, the Knight 583 millitiles off it), blue's deck the four spells and filler. Returns the battle, the
    catalogue ids, the table's IceWizardSlowDown row name, the Knight's row and a cast helper."""
    royalesim = pytest.importorskip("royalesim")
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    sub = royalesim.SUBTILE_PER_MILLITILE
    deck = [ids[n] for n in ["GoblinCurse", "Poison", "Snowball", "Earthquake", *FILL][:8]]
    rdeck = [ids[n] for n in FILL]
    sp = [(1, ids["Golem"], 3500 * sub, 22000 * sub, -1), (1, ids["Knight"], 4000 * sub, 22300 * sub, -1)]
    b.reset(3, [deck, rdeck], 0, 100, [10000, 10000], None, sp)
    fields = list(royalesim.ENTITY_FIELDS) + list(royalesim.ENTITY_EXTRA_FIELDS)
    kinds = json.loads(b.buff_kinds_json())
    [slow] = [n for n in kinds if n.startswith("IceWizardSlowDown")]

    def ents() -> list[dict]:
        return [dict(zip(fields, r, strict=True)) for r in json.loads(b.state_json(extra=True))["entities"]]

    def knight() -> dict:
        [row] = [e for e in ents() if e["team"] == 1 and e["card_id"] == ids["Knight"]]
        return row

    def cast(name: str) -> None:
        # The four spells open the hand; a cast refused for elixir is retried a tick later (the
        # probe's loop), so the casts go down within a few ticks of each other.
        for _ in range(60):
            hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
            if ids[name] in hand:
                out = b.step([(0, hand.index(ids[name]), 3500 * sub, 22000 * sub)], 1)
                if out[0][1] == 0:
                    return
                assert out[0][1] == 4, f"the {name} cast was refused: {out}"
            b.step([], 1)
        raise AssertionError(f"{name} never landed")

    def until(name: str, present: bool) -> None:
        for _ in range(120):
            if any(n == name for n, _ in knight()["buffs"]) == present:
                return
            b.step([], 1)
        raise AssertionError(f"the {name} row never {'appeared' if present else 'left'}")

    return b, slow, knight, cast, until


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_knight_under_four_buffs_takes_the_earthquake_too(client):
    b, slow, knight, cast, until = battle(client)
    # Poison and the Snowball land first: two rows, the slow's -30 the strongest (70). The
    # Snowball's roll takes its own ticks, so wait for the row, don't hope for it.
    cast("Poison")
    cast("Snowball")
    until(slow, True)
    row = knight()
    assert sorted(n for n, _ in row["buffs"]) == sorted(["Poison", slow]), "the Poison and the Snowball slow"
    assert row["speed_pct"] == 70, "the Snowball's -30 (the stronger of the two slows)"

    # The Goblin Curse hangs two more rows (its damage and its mark), then the Earthquake the
    # FIFTH, while the first four still stand.
    cast("GoblinCurse")
    b.step([], 1)
    cast("Earthquake")
    b.step([], 3)
    row = knight()
    assert sorted(n for n, _ in row["buffs"]) == sorted(
        ["GoblinCurseDamage", "GoblinCurse", "Poison", slow, "Earthquake"]), \
        "the Earthquake lands as the FIFTH row, not dropped"
    assert row["speed_pct"] == 50, "the Earthquake's -50 (a Golem under the same casts went 50 in the audit's run)"
    assert row["hit_speed_pct"] == 70, "the Earthquake carries no hit-speed column: the Snowball's -30 stands"
