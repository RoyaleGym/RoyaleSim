"""The Elixir Collector's payout clock under a speed buff, through the protocol (economy.PRODUCTION_SPAWN_SPEED;
state.rs `mana_pass`, `production_step`; the Rust side is crates/royalesim/tests/elixir_collector_rage.rs).

WHAT THIS PINS. A Rage cast on a Collector of its own side lands on it on tick 110 and its 130 % row stands on the
Collector 95 ticks; 15 ms a tick off the payout clock over 95 ticks is 1,425 ms, 28.5 steps of 50, so the payout comes
28 ticks early: 271 against the 299 of the same battle with no Rage, on both the 16.635 table and 17.456. The
measurement behind it is the client 15.535.29 Elixir Collector run the ledger's economy.PRODUCTION_SPAWN_SPEED entry
records (two payouts, 10 and 27 ticks early); the engine before it stepped a fixed TICK_MS whatever the Collector
carried, which that run refutes.

HOW A PAYOUT IS READ: two battles on the same config, one with the Collector and one without, both from 2 elixir, so
the 2-elixir Rage is castable on tick 100 (after match.DEPLOY_LOCKOUT_TICKS refuses every deploy before 90). The regen
is identical in both, so a payout is the tick the gap between their bars WIDENS by an elixir. MAX_MANA is left at its
shipped 10, which keeps both bars under the cap for the 340 ticks read: raising it would raise the regen rate with it,
since the per-tick gain is `TICK_MS x MAX_MANA x mana_unit / regen`, and a payout due at the cap is held instead of
paid.
"""

from __future__ import annotations

import json

import pytest

DECK = ["Elixir Collector", "Rage", "Knight", "Archer", "Giant", "Musketeer", "Zap", "Valkyrie"]
RAGE = 1
IDS = list(range(len(DECK)))
#: a blue building mid-way down its own half, native units
AT = (9000, 8000)


def run(royalesim, client: str | None, rage_at: int | None, ticks: int = 340):
    """(the ticks Blue's bar pulled ahead of the battle without the Collector, the tick the Rage ran, the first and last
    tick the Collector carried a speed row, and how many there were)."""
    fields = list(royalesim.ENTITY_FIELDS) + list(royalesim.ENTITY_EXTRA_FIELDS)
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = dict(royalesim.client_arms(client)) if client else None
    battles = []
    for collector in (True, False):
        b = royalesim.Battle(card_names=DECK, slot_of_k=[[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
        spawns = [(0, 0, AT[0] * sub, AT[1] * sub, -1)] if collector else []
        b.reset(3, [IDS, IDS], 0, 0, [2000, 2000], None, spawns)
        battles.append(b)
    withb, without = battles
    out, gap, cast, sped, cid = [], 0, None, [], None
    for k in range(ticks):
        cmds = []
        if rage_at is not None and cast is None and k >= rage_at:
            hand = json.loads(withb.state_json())["players"][0]["hand"]
            assert RAGE in hand, f"the Rage is not in hand on tick {k}: {hand}"
            cmds = [(0, hand.index(RAGE), AT[0] * sub, AT[1] * sub)]
        res = withb.step(cmds, 1)
        if cmds:
            assert res[0][1] == 0, f"the Rage was refused: {res}"
            cast = k
        without.step([], 1)
        rows = [dict(zip(fields, r, strict=True)) for r in json.loads(withb.state_json(extra=True))["entities"]]
        if cid is None:
            found = [e for e in rows if e["card_id"] == 0]
            cid = found[0]["uid"] if found else None
        if cid is not None:
            row = next((e for e in rows if e["uid"] == cid), None)
            if row is not None and row["buffs"]:
                sped.append(k)
        a = json.loads(withb.state_json())["players"][0]["elixir_milli"]
        o = json.loads(without.state_json())["players"][0]["elixir_milli"]
        if a - o - gap >= 900:
            out.append(k)
        gap = a - o
    span = (min(sped), max(sped), len(sped)) if sped else None
    return out, cast, span


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_rage_on_the_collector_pulls_its_payout_28_ticks_early(client):
    royalesim = pytest.importorskip("royalesim")
    try:
        royalesim.Battle(card_names=DECK, slot_of_k=[[0, 1, 2], [0, 1, 2]])
    except Exception as e:
        pytest.fail(f"this build refuses the Elixir Collector or the Rage ({e}): rebuild the extension from this tree")
    plain, _, none_sped = run(royalesim, client, None)
    raged, cast, sped = run(royalesim, client, 100)
    assert none_sped is None, "the Collector carried a speed row with no cast on it"
    assert plain == [299], "the table's own 15000 ms cadence: D = 19, then 300 steps of 50 ms"
    assert cast == 100, "the Rage was not cast on tick 100"
    assert sped == (110, 204, 95), "the Rage's 95 ticks at 130 % on the Collector, from 110"
    assert raged == [271], "95 ticks at 130 % (15 ms each) are 28.5 steps of 50, so the payout is 28 ticks early"
