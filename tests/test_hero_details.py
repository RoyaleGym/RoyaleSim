"""THE HERO BUTTONS' ROWS THE ENGINE NOW READS (crates/royalesim/tests/hero_details.rs; tools/extract_cards.py
`slap_effect`, `warp_effect`, `reroll_button`, `ability_is_champion`).

THE CLIENT ROWS (the same in the 16.635 and the 17.456 pack):
  * the Hero Giant's landing blow, GiantHero_LandingAEO: a 1000 circle, BaseDamage 53, no TowerDamage, Filter
    CommonAreaDamageGround, which matches enemy characters and lists neither Buildings nor Towers, so an enemy building
    or crown tower in the circle takes the blow too (calibration combat.SLAP_LANDING_REACH, a hypothesis);
  * the Hero Mega Minion's mark: its enemy's death before the press forces the button's 1000 ms Cooldown, and the mark
    searches again only once that cooldown and its 1000 ms DelayBeforeSearchForNextTarget are out, holding the button
    off meanwhile (calibration combat.WARP_MARK_DEATH_WAIT, a hypothesis);
  * the Hero Barbarian Barrel's button: RefundWindow 400 and no IsChampion, which the client reads as a champion's
    button.

WHAT THIS FILE PINS, through the API on both tables: a slapped red Knight lands beside a red Cannon and red's left
princess tower, and on the landing tick the Cannon (past its twin's decay) and the tower each lose exactly 135, the
Knight's own blow; a Hero Mega Minion whose marked Skeleton dies before the press has its press refused
(ABILITY_NOT_READY) on each of the 20 ticks after the one its death shows on, and taken on the 21st. The engine before
this change took neither: the Cannon and the tower lost nothing, and the press on the first of those ticks was taken.
The derived blocks of the two tables carry the rows, and the frozen 16.402 table keeps its blocks as shipped.
"""

from __future__ import annotations

import json
import pathlib

import pytest

royalesim = pytest.importorskip("royalesim")

ROOT = pathlib.Path(__file__).resolve().parent.parent
SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
TABLES = [(None, "16.635"), ("17.456", "17.456")]
FILES = {"16.635": "cards-160635007-20261103.json", "17.456": "cards-172612006.json"}
FILL = ["Knight", "Archer", "Musketeer", "Minions", "Fireball", "Valkyrie", "Zap"]
BLOW = 135  # the landing's 53 on the level ladder at 11
REASON = {name: i for i, name in enumerate(royalesim.DEPLOY_REASONS)}


def battle(client: str | None, card: str, units: list[tuple]):
    """A battle on the client's table, blue's deck `card` as its hero form and FILL, every level 11, with `units` put
    down standing (unit_spawns: name, team, x, y in milli-tiles, form)."""
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in [card, *FILL]]
    spawns = [(name, team, x * SUB, y * SUB, -1, 11, form) for name, team, x, y, form in units]
    b.reset(
        3,
        [deck, deck],
        0,
        100,
        [10000, 10000],
        None,
        [],
        forms=[[2] + [0] * 7, [0] * 8],
        levels=[[11] * 8, [11] * 8],
        tower_levels=[11, 11],
        unit_spawns=spawns,
    )
    return b


def rows(b) -> list[dict]:
    return [dict(zip(F, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]]


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_a_slaps_landing_blow_strikes_the_enemy_building_and_crown_tower_in_its_reach(client, what):
    near, far = (5000, 23900), (16500, 31000)
    b = battle(
        client,
        "Giant",
        [
            ("Giant", 0, 13000, 22000, 2),
            ("Knight", 1, 13000, 24500, 0),
            ("Cannon", 1, *near, 0),
            ("Cannon", 1, *far, 0),
        ],
    )
    names = json.loads(b.unit_types_json())

    def red() -> dict:
        out = {}
        for r in rows(b):
            if r["team"] != 1:
                continue
            if r["tower_slot"] >= 0:
                out[f"tower{r['tower_slot']}"] = (r["hp"], r["x"], r["y"])
            elif names[r["unit_type"]] == "Cannon":
                out["near" if abs(r["x"] - near[0] * SUB) < 1000 * SUB else "far"] = (r["hp"], r["x"], r["y"])
            else:
                out[names[r["unit_type"]]] = (r["hp"], r["x"], r["y"])
        return out

    first = red()
    left = min((k for k in first if k.startswith("tower")), key=lambda k: first[k][1])  # red's left princess tower
    b.step([], 3)
    assert b.step([(0, 4, 0, 0)], 1)[0][1] == REASON["OK"], f"{what}: the press"
    frames = [red()]
    for _ in range(60):
        b.step([], 1)
        frames.append(red())

    def loss(k: int, key: str) -> int:
        return frames[k - 1][key][0] - frames[k][key][0]

    knight = [(k, loss(k, "Knight")) for k in range(1, len(frames)) if loss(k, "Knight")]
    assert len(knight) == 1, f"{what}: the Knight's losses {knight}"
    assert knight[0][1] == BLOW, f"{what}: the Knight's losses {knight}"
    land = knight[0][0]
    for k in range(1, len(frames)):
        want = BLOW if k == land else 0
        got = (loss(k, "near") - loss(k, "far"), loss(k, left))
        assert got == (want, want), f"{what}: frame {k} (the landing {land}): the near Cannon past its twin, the tower"


@pytest.mark.parametrize(("client", "what"), TABLES)
def test_a_marks_enemy_dying_before_the_press_holds_the_button_for_20_ticks(client, what):
    b = battle(
        client,
        "MegaMinion",
        [("MegaMinion", 0, 9000, 9000, 2), ("Skeleton", 1, 3500, 18000, 0), ("Knight", 1, 14500, 18000, 0)],
    )
    names = json.loads(b.unit_types_json())

    def red(name: str) -> bool:
        return any(r["team"] == 1 and r["tower_slot"] < 0 and names[r["unit_type"]] == name for r in rows(b))

    made = json.loads(b.state_json(extra=False))["tick"]
    for _ in range(200):
        if not red("Skeleton"):
            break
        b.step([], 1)
    gone = json.loads(b.state_json(extra=False))["tick"]
    # The scene: the Skeleton (the lowest max hitpoints) was the mark, taken 1500 ms after the hero's creation, and the
    # Knight still stands to be the next one.
    assert gone - made > 30, f"{what}: the scene drifted: gone {gone}, made {made}"
    assert red("Knight"), f"{what}: the scene drifted: no Knight"
    b.step([], 1)
    verdicts = []
    for _ in range(21):
        out = b.step([(0, 4, 0, 0)], 1)[0]
        verdicts.append((out[2] - gone, royalesim.DEPLOY_REASONS[out[1]]))
        if out[1] == REASON["OK"]:
            break
    want = [(k, "ABILITY_NOT_READY") for k in range(1, 21)] + [(21, "OK")]
    assert verdicts == want, f"{what}: the presses after the mark's enemy died: {verdicts}"


@pytest.mark.parametrize("what", ["16.635", "17.456"])
def test_the_tables_that_follow_the_data_carry_the_hero_blocks_rows(what):
    table = json.loads((ROOT / "data" / "derived" / FILES[what]).read_text(encoding="utf-8"))
    forms = {h["name"]: h["ability"] for h in table["hero_forms"]}
    slap = forms["Giant_hero"]["effect"]
    assert (slap["landing_ignore_buildings"], slap["landing_no_effect_to_crown_towers"]) == (False, False)
    assert "landing_filter" not in slap
    warp = forms["MegaMinion_hero"]["effect"]
    cooldown = forms["MegaMinion_hero"]["cooldown_ms"]
    assert (warp["died_cooldown_ms"], warp["remark_delay_ms"], cooldown) == (1000, 1000, 1000)
    assert (forms["BarbLog_hero"]["refund_window_ms"], forms["BarbLog_hero"]["is_champion"]) == (400, True)
    # Every hero button is a champion's: the rows that leave IsChampion out (these four and the Barbarian Barrel's) too.
    assert all(forms[f]["is_champion"] for f in ("Berserker_hero", "Wizard_hero", "MiniPekka_hero", "MegaMinion_hero"))
    assert all(a["is_champion"] for a in forms.values())


def test_the_frozen_16402_table_keeps_its_blocks_as_shipped():
    table = json.loads((ROOT / "data" / "derived" / "cards-160402017.json").read_text(encoding="utf-8"))
    forms = {h["name"]: h["ability"] for h in table["hero_forms"]}
    assert forms["Giant_hero"]["effect"]["landing_filter"] == "CommonAreaDamageGround"
    assert "landing_ignore_buildings" not in forms["Giant_hero"]["effect"]
    assert "died_cooldown_ms" not in forms["MegaMinion_hero"]["effect"]
