"""LEVELS AT THE EDGE OF THE CLIENT'S LADDERS (crates/royalesim/tests/levels_edges.rs; card.rs `CardGlobals`,
`CardDb::check_copy_levels`; state.rs `resolve_card`; tools/extract_cards.py `check_tower_rates`).

THE CLIENT ROWS (the same in the 16.635 and the 17.456 pack):
  * globals.csv MIRROR_LEVEL_OFFSET 1 and MIRROR_CAP_TO_MAX_LEVEL FALSE, and rarities.csv's PowerLevelMultiplier
    running four entries past every LevelCount (Common 450, 495, 545, 600 for unified 17 to 20): a Mirror's copy stands
    one level above the Mirror, uncapped, so a level-17 deck's Mirror puts its copy down at 18, on 495 % (calibration
    match.MIRROR_LEVEL_BEYOND_MAX = ladder_tail);
  * globals.csv's crown tower rates (HITPOINT_ / DAMAGE_INCREASE_PERCENT_PER_KING_LEVEL / _PER_TOWER_LEVEL and their
    AFTER / AT_TOURNAMENTCAP rows, TOWER_SCALING_START_EXP_LEVEL): the engine runs them from its embedded 2018 globals
    and the ledger, not from the table, so a table is built only when its client gives the same numbers.

WHAT THIS FILE PINS: through the API on both tables, a level-17 deck's Mirror after a Knight is priced 4, its play is
taken, and its copy stands at level 18 with 3415 hitpoints (690 x 495 %); the engine before this change priced it -1
and refused the play (InvalidLevel, reason ENGINE_ERROR). That old reading, match.MIRROR_LEVEL_BEYOND_MAX =
refuse_play, stays one `calibration_overrides` entry away and still does exactly that, while a level-16 deck's Mirror
copies at 17 under either arm. The extractor's tower-rate check passes on every client pack the engine follows, and
refuses a globals file whose rate parts, naming the row.

PLANT `tower_rates_unchecked`: TOWER_RATES_CHECKED off (monkeypatched) lets a parted rate through. The refusal test
runs the same rows under the plant too and asserts that they pass there, so the check is one that can fail. The two
engine plants are in levels_edges.rs's header.
"""

from __future__ import annotations

import copy
import json
import pathlib
import sys

import pytest

royalesim = pytest.importorskip("royalesim")

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import extract_cards as ec  # noqa: E402

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
REASON = {name: i for i, name in enumerate(royalesim.DEPLOY_REASONS)}
TABLES = [(None, "16.635"), ("17.456", "17.456")]
DECK = ["Knight", "Archer", "Giant", "Bomber", "Mirror", "Valkyrie", "HogRider", "Minions"]


def battle(client: str | None, level: int, arm: str | None = None):
    """A battle on the client's table, both decks DECK at `level`, crown towers at 16, past the start lockout; `arm`
    overrides match.MIRROR_LEVEL_BEYOND_MAX."""
    over = {} if client is None else dict(royalesim.client_arms(client))
    if arm is not None:
        over["match.MIRROR_LEVEL_BEYOND_MAX"] = json.dumps(arm)
    over = over or None
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in DECK]
    b.reset(3, [deck, deck], 0, 200, [10000, 10000], None, [], levels=[[level] * 8, [level] * 8], tower_levels=[16, 16])
    return b, ids


def blue_knights(b, ids) -> list[tuple[int, int]]:
    """Blue's Knights as (level, max_hp), oldest first."""
    rows = [dict(zip(F, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]]
    return [(r["level"], r["max_hp"]) for r in rows if r["team"] == 0 and r["card_id"] == ids["Knight"]]


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_a_level_17_decks_mirror_puts_its_knight_copy_down_at_18(client, what):
    b, ids = battle(client, 17)
    out = b.step([(0, 0, 9000 * SUB, 9000 * SUB)], 1)
    assert out[0][:2] == (ids["Knight"], REASON["OK"]), f"{what}: the Knight's play {out}"
    b.step([], 40)
    hand = json.loads(b.state_json())["players"][0]["hand"]
    assert hand[0] == ids["Mirror"], f"{what}: the Mirror came up into slot 0: {hand}"
    assert b.hand_costs(0)[0] == 4, f"{what}: the Mirror of a Knight costs 3 + 1: {b.hand_costs(0)}"
    out = b.step([(0, 0, 5500 * SUB, 10500 * SUB)], 1)
    assert out[0][:2] == (ids["Mirror"], REASON["OK"]), f"{what}: the Mirror's play {out}"
    b.step([], 40)
    assert blue_knights(b, ids) == [(17, 3105), (18, 3415)], f"{what}: the Knight at 17 (690 x 450 %), its copy at 18"


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_a_level_16_decks_mirror_is_unchanged(client, what):
    b, ids = battle(client, 16)
    b.step([(0, 0, 9000 * SUB, 9000 * SUB)], 1)
    b.step([], 40)
    assert b.hand_costs(0)[0] == 4, what
    out = b.step([(0, 0, 5500 * SUB, 10500 * SUB)], 1)
    assert out[0][:2] == (ids["Mirror"], REASON["OK"]), f"{what}: {out}"
    b.step([], 40)
    assert blue_knights(b, ids) == [(16, 2822), (17, 3105)], what


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_the_old_refuse_play_arm_runs_by_override_and_refuses_a_level_17_decks_mirror(client, what):
    """refuse_play, the engine through 0.1.68: the level-17 deck's Mirror is priced -1, its play refused and it stays in
    hand with no copy put down; the level-16 deck's still copies at 17. Plant mirror_beyond_max_unread (levels_edges.rs)
    turns the Rust twin of this test red."""
    b, ids = battle(client, 17, "refuse_play")
    assert b.calibration_overrides()["match.MIRROR_LEVEL_BEYOND_MAX"] == '"refuse_play"', f"{what}: the override is run"
    b.step([(0, 0, 9000 * SUB, 9000 * SUB)], 1)
    b.step([], 40)
    assert json.loads(b.state_json())["players"][0]["hand"][0] == ids["Mirror"], what
    assert b.hand_costs(0)[0] == -1, f"{what}: no play resolves from the Mirror's slot: {b.hand_costs(0)}"
    out = b.step([(0, 0, 5500 * SUB, 10500 * SUB)], 1)
    assert out[0][:2] == (ids["Mirror"], REASON["ENGINE_ERROR"]), f"{what}: the Mirror's play is refused: {out}"
    assert json.loads(b.state_json())["players"][0]["hand"][0] == ids["Mirror"], f"{what}: it stays in hand"
    b.step([], 40)
    assert blue_knights(b, ids) == [(17, 3105)], f"{what}: the Knight alone, no copy"
    b, ids = battle(client, 16, "refuse_play")
    b.step([(0, 0, 9000 * SUB, 9000 * SUB)], 1)
    b.step([], 40)
    assert b.hand_costs(0)[0] == 4, what
    out = b.step([(0, 0, 5500 * SUB, 10500 * SUB)], 1)
    assert out[0][:2] == (ids["Mirror"], REASON["OK"]), f"{what}: {out}"
    b.step([], 40)
    assert blue_knights(b, ids) == [(16, 2822), (17, 3105)], what


# ---- the tower rates


def _pack(key: str) -> pathlib.Path:
    path = ec.VINTAGES[key].file("globals.csv")
    if not path.is_file():
        pytest.skip(f"SKIPPED, NOT PASSED: {path} is absent (a decoded client pack, which a clone never has)")
    return path


@pytest.mark.parametrize("key", ["15.535.29", "160402017", "160635007-20261103", "172612006"])
def test_every_client_pack_gives_the_tower_rates_the_engine_runs(key):
    path = _pack(key)
    rates = ec.check_tower_rates(ec.globals_rows(path), path.name)
    assert rates == {
        **{n: 10 for n in ec.TOWER_RATE_ROWS if "TOURNAMENTCAP" in n},
        "HITPOINT_INCREASE_PERCENT_PER_KING_LEVEL": 7,
        "HITPOINT_INCREASE_PERCENT_PER_TOWER_LEVEL": 8,
        "DAMAGE_INCREASE_PERCENT_PER_KING_LEVEL": 8,
        "DAMAGE_INCREASE_PERCENT_PER_TOWER_LEVEL": 8,
        "TOWER_SCALING_START_EXP_LEVEL": 9,
    }
    assert rates == ec.engine_tower_rates(), "the engine's own rates are the client's"


@pytest.mark.parametrize(
    ("row", "value"),
    [
        ("HITPOINT_INCREASE_PERCENT_PER_TOWER_LEVEL", "9"),
        ("DAMAGE_INCREASE_PERCENT_PER_KING_LEVEL", "7"),
        ("HITPOINT_INCREASE_PERCENT_PER_KING_LEVEL_AT_TOURNAMENTCAP", "11"),
        ("TOWER_SCALING_START_EXP_LEVEL", ""),
    ],
)
def test_a_globals_file_whose_tower_rate_parts_stops_the_build(row, value, monkeypatch):
    """A client that moved one rate (the king's damage at the 2018 row's 7, say), or a file without the row: the build
    stops and names it. Plant `tower_rates_unchecked`: with the check off the same rows go through."""
    rows = {n: {"NumberValue": str(v)} for n, v in ec.engine_tower_rates().items()}
    assert ec.check_tower_rates(copy.deepcopy(rows), "globals.csv") == ec.engine_tower_rates()
    rows[row]["NumberValue"] = value
    with pytest.raises(SystemExit, match=f"globals.csv: {row} = {value or None} parts from the "):
        ec.check_tower_rates(rows, "globals.csv")
    monkeypatch.setattr(ec, "TOWER_RATES_CHECKED", False)
    assert ec.check_tower_rates(rows, "globals.csv")[row] == (int(value) if value else None)
