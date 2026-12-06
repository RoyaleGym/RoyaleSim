"""A PULSING AREA'S FIRST APPLICATION WAITS ITS OWN ROW'S HitSpeedOffset; a row that names none applies on landing
(spells.PULSING_AREA_EFFECT = hit_speed_offset_full_wait; crates/royalesim/tests/pulse_first_hit.rs).

THE CLIENT ROWS (tools/extract_cards.py `norm_aeo`; the 16.635 and the 17.456 table carry them, the 15.535.29 table no
HitSpeedOffset column at all):
  * WarmAOE, the Warm Spell's area: HitSpeed 500, HitSpeedOffset 500, LifeDuration 1000, Buff WarmUp, BuffTime 1000,
    OnlyOwnTroops. A pulsing area's first application waits its offset in full -- the Poison's 250 on L + 5, measured on
    the 16.402 corpus -- so the Warm Spell's falls on its area's landing tick L + 10 (500 / 50) and its next on L + 20.
  * GiantEvoRage1..4, the Evo Giant's rage areas: HitSpeed 300 and NO HitSpeedOffset (they inherit AEO.Rage, which sets
    none on any table), so each applies on its first update, as the Rage spell's own area does on its landing tick.

WHAT THIS FILE PINS. The Warm Spell, cast on the caster's own Knight standing on the point (OnlyOwnTroops), on the
16.635 table (the default) and on the 17.456 one (`client_arms("17.456")`): the WarmUp first hangs on the Knight ten
ticks after the WarmAOE object first stands on the board, it is refreshed twenty ticks after it (its milliseconds back
to 1000), and nothing is carried before the tenth. The engine before this change looked the pulse wait up by CARD NAME
in the ledger (spells.PULSING_AREA_EFFECT.hit_speed_offset_ms lists only the Poison and the Tornado) and applied on the
landing tick, so the Knight was raged from L and refreshed on L + 10 and L + 20.

The scene reads the Knight's buffs and their milliseconds out of `state_json` and the spell objects out of
`progress_json`.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
CAST_AT = (9000, 20000)
VICTIM_AT = (9000, 20000)
TABLES = [(None, "16.635"), ("17.456", "17.456")]
FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"]
WARM = "WarmUp"

def warm_scene(client: str | None, ticks: int = 45) -> tuple[list[tuple[int, int | None]], int]:
    """Red's Warm Spell cast on red's own Knight held on the point: per tick, the WarmUp milliseconds left (None
    where the Knight does not carry it), and the tick the WarmAOE object first stands on the board (L)."""
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in ["WarmSpell", *[n for n in FILL if n != "WarmSpell"][:7]]]
    spawn = [(1, ids["Knight"], VICTIM_AT[0] * SUB, VICTIM_AT[1] * SUB, -1)]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, spawn)

    def knight() -> dict:
        ents = [dict(zip(F, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]]
        [row] = [e for e in ents if e["team"] == 1 and e["tower_slot"] < 0 and e["kind"] == 0]
        return row

    for _ in range(40):
        hand = json.loads(b.state_json(extra=True))["players"][1]["hand"]
        if ids["WarmSpell"] in hand:
            break
        assert b.step([(1, 0, 9000 * SUB, 22000 * SUB)], 1)[0][1] == 0, "a cycling play"
        b.step([], 50)
    else:
        raise AssertionError("the Warm Spell never came to hand")
    out = b.step([(1, hand.index(ids["WarmSpell"]), CAST_AT[0] * SUB, CAST_AT[1] * SUB)], 1)
    assert out[0][1] == 0, f"the cast: {out}"
    log, landed = [], None
    for _ in range(ticks):
        tick = json.loads(b.state_json(extra=False))["tick"]
        spells = json.loads(b.progress_json())["spells"]
        if landed is None and any(s.get("row") == "WarmAOE" for s in spells):
            landed = tick
        log.append((tick, dict(knight()["buffs"]).get(WARM)))
        b.step([], 1)
    assert landed is not None, "the WarmAOE never stood on the board"
    return log, landed

def applications(log: list[tuple[int, int | None]], landed: int) -> list[int]:
    """The ticks after L on which the WarmUp is applied or refreshed: the first one carried, and every later one whose
    milliseconds left did not simply fall by a tick."""
    out, prev = [], None
    for tick, ms in log:
        if ms is not None and tick >= landed and (prev is None or ms > prev - 50):
            out.append(tick - landed)
        prev = ms
    return out

@pytest.mark.parametrize(("client", "label"), TABLES)
def test_the_warm_spells_first_application_waits_its_offset(client, label):
    log, landed = warm_scene(client)
    got = applications(log, landed)
    assert got[:2] == [10, 20], f"{label}: the WarmUp applications after L (tick {landed}): {got}"

@pytest.mark.parametrize(("client", "label"), TABLES)
def test_nothing_lands_before_the_offset_is_waited(client, label):
    log, landed = warm_scene(client)
    early = [tick - landed for tick, ms in log if ms is not None and tick < landed + 10]
    assert early == [], f"{label}: the WarmUp was carried before L + 10: {early}"
