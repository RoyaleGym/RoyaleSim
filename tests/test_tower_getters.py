"""`Battle.tower_troops()` and `Battle.king_levels()` (RoyaleSim 0.1.71): what `reset`'s keyword-only `tower_troops`
and `king_levels` set for the battle running, [blue, red], in the shape the keywords take.

Pinned, on the 16.635 table: both raise RuntimeError before a `reset`; a reset without the keywords reads
[None, None] and [None, None]; a reset with them reads exactly what it was given, for each side; a save restores them
into a Battle reset with others; and the next reset without them clears them. On the 17.456 table under its client's
arms the same keywords read back the same. Plant tower_getters_blank (py.rs: the getters read nothing the battle was
given) turns it red.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SLOTS = [[0, 1, 2], [0, 1, 2]]
DECK = [[0, 1] * 4, [2, 1, 0, 1, 0, 1, 0, 1]]


def battle(over: dict | None = None):
    over = {"cards.CARD_TABLE": json.dumps("client160635007_20261103")} if over is None else over
    return royalesim.Battle(["Ghost", "Knight", "Fireball"], SLOTS, calibration_overrides=over)


def test_the_getters_need_a_battle():
    b = battle()
    with pytest.raises(RuntimeError, match="reset"):
        b.tower_troops()
    with pytest.raises(RuntimeError, match="reset"):
        b.king_levels()


def test_the_getters_read_what_reset_set_and_a_save_restores():
    b = battle()
    b.reset(3, DECK, 0, 0, None, None, [])
    assert (b.tower_troops(), b.king_levels()) == ([None, None], [None, None])
    b.reset(3, DECK, 0, 0, None, None, [], tower_troops=["ChefTower", None], tower_levels=[11, 11],
            king_levels=[13, None])
    assert (b.tower_troops(), b.king_levels()) == (["ChefTower", None], [13, None])
    blob = b.save()
    b.reset(5, DECK, 0, 0, None, None, [], tower_troops=[None, "Cannoneer"], tower_levels=[11, 11],
            king_levels=[None, 14])
    assert (b.tower_troops(), b.king_levels()) == ([None, "Cannoneer"], [None, 14])
    b.load(blob)
    assert (b.tower_troops(), b.king_levels()) == (["ChefTower", None], [13, None])
    other = battle()
    other.reset(7, DECK, 0, 0, None, None, [], tower_troops=["DaggerDuchess", "DaggerDuchess"])
    other.load(blob)
    assert (other.tower_troops(), other.king_levels()) == (["ChefTower", None], [13, None])
    b.reset(3, DECK, 0, 0, None, None, [])
    assert (b.tower_troops(), b.king_levels()) == ([None, None], [None, None])


def test_the_getters_on_the_17456_table():
    b = battle(dict(royalesim.client_arms("17.456")))
    b.reset(3, DECK, 0, 0, None, None, [], tower_troops=["Cannoneer", "ChefTower"], tower_levels=[11, 11],
            king_levels=[12, 13])
    assert (b.tower_troops(), b.king_levels()) == (["Cannoneer", "ChefTower"], [12, 13])
