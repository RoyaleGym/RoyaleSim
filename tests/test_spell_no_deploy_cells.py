"""placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS = client16635_can_place_on_buildings, shipped since RoyaleSim 0.1.72.

THE LAW. Client 16.635 casts a Barbarian Barrel tapped on its own side's NO_DEPLOY cells (the king's block, the back-row
strips, the river corners): 52 of 52 in recorded battles, each Barbarian released 4500 ahead of the tap; recorded 17.456
battles show the same, 7 of 7 and one Log.

WHAT THIS FILE PINS, on the engine as installed, with no override of the key:
  * on the 16.635 default table and under both 17.456 setups, check_deploy and step take a Barbarian Barrel, a Log and a
    Royal Delivery there on both seats (the engine before 0.1.72 answered NO_DEPLOY), and answer NO_DEPLOY for the Heal;
  * on the enemy king's block, NO_DEPLOY cells too, the three are refused for the territory there, OUT_OF_TERRITORY, and
    under spells.ILLEGAL_SPELL_TAP = client16402_clamp_to_legal_edge a step moves the tap to the legal edge and plays it;
  * on the 15.535.29 and 16.402 tables every one is still NO_DEPLOY, as before 0.1.72;
  * refuse, given by calibration_overrides, is the old refusal on every table.

PLANTS (tests/spell_no_deploy_cells.rs holds the Rust twins). spell_no_deploy_cells_closed turns the open tables' cases
red; older_tables_take_the_16635_arms turns the older tables' cases red.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

KEY = "placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS"
OK, NO_DEPLOY, OUT_OF_TERRITORY = 0, 7, 8
#: The hand, in slot order: the three rolling spells and the Heal.
HAND = ["BarbLog", "Log", "RoyalDelivery", "Heal"]
REST = ["Knight", "Archer", "Giant", "Musketeer"]
#: Own NO_DEPLOY cells in native units: the king's block, a river corner, the back strip, and side 1's rotated twins.
TAPS = [(0, 8500, 4500), (0, 500, 14500), (0, 2500, 500), (1, 9500, 27500), (1, 17500, 17500), (1, 15500, 31500)]
OPEN = {"16.635": {}, **{name: royalesim.client_arms(name) for name in ("17.456", "17.456-20261207")}}
OLDER = {"15.535.29": {"cards.CARD_TABLE": '"client15535"'}, "16.402": {"cards.CARD_TABLE": '"client160402017"'}}


def battle(over: dict[str, str]) -> royalesim.Battle:
    """Both sides on 10 elixir past the opening lockout, HAND in hand."""
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over or None, level=11)
    ids = {row[0]: i for i, row in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in HAND + REST]
    b.reset(3, [deck, deck], 0, 200, [10000, 10000], None, [])
    return b


def verdicts(b: royalesim.Battle) -> dict[tuple[int, int, int], list[int]]:
    k = royalesim.SUBTILE_PER_MILLITILE
    return {(t, x, y): [b.check_deploy(t, slot, x * k, y * k) for slot in range(4)] for t, x, y in TAPS}


def test_the_reason_codes_are_the_engines():
    names = royalesim.DEPLOY_REASONS
    assert (names[OK], names[NO_DEPLOY], names[OUT_OF_TERRITORY]) == ("OK", "NO_DEPLOY", "OUT_OF_TERRITORY")


@pytest.mark.parametrize("name", OPEN)
def test_a_rolling_spell_is_taken_on_its_own_no_deploy_cells(name):
    assert KEY not in OPEN[name], "the arm is the ledger's, not a client override"
    assert verdicts(battle(OPEN[name])) == {tap: [OK, OK, OK, NO_DEPLOY] for tap in TAPS}


@pytest.mark.parametrize("name", OPEN)
def test_a_step_plays_the_barrel_from_the_king_block(name):
    b = battle(OPEN[name])
    k = royalesim.SUBTILE_PER_MILLITILE
    assert [r[1] for r in b.step([(0, 0, 8500 * k, 4500 * k)], 1)] == [OK]
    old = battle({**OPEN[name], KEY: '"refuse"'})
    assert [r[1] for r in old.step([(0, 0, 8500 * k, 4500 * k)], 1)] == [NO_DEPLOY]


@pytest.mark.parametrize("name", OPEN)
def test_the_enemy_kings_block_refuses_for_the_territory_and_the_clamp_moves_the_tap(name):
    k = royalesim.SUBTILE_PER_MILLITILE
    b, old = battle(OPEN[name]), battle({**OPEN[name], KEY: '"refuse"'})
    assert [b.check_deploy(0, slot, 8500 * k, 27500 * k) for slot in range(4)] == [OUT_OF_TERRITORY] * 3 + [NO_DEPLOY]
    assert [old.check_deploy(0, slot, 8500 * k, 27500 * k) for slot in range(4)] == [NO_DEPLOY] * 4
    clamp = {**OPEN[name], "spells.ILLEGAL_SPELL_TAP": '"client16402_clamp_to_legal_edge"'}
    assert [r[1] for r in battle(clamp).step([(0, 0, 8500 * k, 27500 * k)], 1)] == [OK]
    assert [r[1] for r in battle({**clamp, KEY: '"refuse"'}).step([(0, 0, 8500 * k, 27500 * k)], 1)] == [NO_DEPLOY]


@pytest.mark.parametrize("name", OLDER)
def test_the_older_tables_keep_the_refusal(name):
    assert verdicts(battle(OLDER[name])) == {tap: [NO_DEPLOY] * 4 for tap in TAPS}


@pytest.mark.parametrize("name", [*OPEN, *OLDER])
def test_refuse_is_the_old_refusal_on_every_table(name):
    over = {**OPEN, **OLDER}[name]
    assert verdicts(battle({**over, KEY: '"refuse"'})) == {tap: [NO_DEPLOY] * 4 for tap in TAPS}
