"""A BUILDING HIDDEN UNDER GROUND UNDER THE LIGHTNING AND THE EARTHQUAKE (spell.rs `strike`; card.rs `HiddenSplitDef`).

Read off the client's rows of clients 16.635 and 17.456; no capture of either spell on a hidden Tesla exists. The
Lightning's area takes its targets through CommonAreaDamageFilter, which leaves Hidden out, so no strike picks a hidden
Tesla. The 16.635 Earthquake leaves the Teslas out of its own area by name and puts EarthquakeHiddenDamage down at the
tap, which hits an enemy Tesla 112 (level-scaled: 286 at level 11) every 1000 ms from 1000 ms over 3050 ms, through its
hide (DamagesHidden); the 17.456 Earthquake has no such area, its buff reaching a hidden building itself (286 a pulse).
crates/royalesim/tests/hidden_targets.rs pins the rows and the ticks; this runs the scenes through the API.
"""

from __future__ import annotations

import json
from itertools import pairwise

import pytest

CLIENTS = [None, "17.456"]
DECK = ["Lightning", "Earthquake", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Valkyrie"]
TESLA_AT = (9500, 20500)


def battle(client: str | None, units: list[tuple[str, int, int]]):
    """Both sides at level 11 on `client`'s table (None: the shipped 16.635 one), Red's `units` = [(name, x, y)] in
    milli-tiles standing on the board, five ticks run."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in DECK]
    spawns = [(name, 1, x * sub, y * sub, -1, -1, 0) for name, x, y in units]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [], unit_spawns=spawns, unit_deploy_ticks=[0] * len(units))
    b.step([], 5)
    return b, ids, sub


def entities(b) -> dict[int, dict]:
    import royalesim

    f = royalesim.ENTITY_FIELDS
    return {r[0]: dict(zip(f, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]}


def red(b, ids, name: str) -> int:
    uids = [u for u, e in entities(b).items() if e["team"] == 1 and e["card_id"] == ids[name]]
    assert len(uids) == 1, f"Red's {name}: {uids}"
    return uids[0]


def cast(b, ids, sub, name: str, at: tuple[int, int]) -> None:
    hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
    assert ids[name] in hand, f"{name} is not in Blue's hand: {hand}"
    out = b.step([(0, hand.index(ids[name]), at[0] * sub, at[1] * sub)], 1)
    assert out[0][1] == 0, f"{name} was refused: {out}"


def run(client, units, spell: str, ticks: int):
    """Blue casts `spell` on the Tesla beside a copy of the battle without the cast; per tick, (the tick, the Tesla's
    loss against the copy that tick, whether it was hidden before the tick, its buffs after it), and both battles."""
    b, ids, sub = battle(client, units)
    control, _, _ = battle(client, units)
    tesla = red(b, ids, "Tesla")
    assert tesla in b.hidden_uids(), "the scene drifted: the Tesla is up at the cast"
    cast(b, ids, sub, spell, TESLA_AT)
    control.step([], 1)
    out, lost = [], 0
    for _ in range(ticks):
        hidden = tesla in b.hidden_uids()
        b.step([], 1)
        control.step([], 1)
        e, c = entities(b).get(tesla), entities(control).get(tesla)
        now = c["hp"] - (e["hp"] if e else 0)
        out.append((json.loads(b.state_json(extra=False))["tick"], now - lost, hidden, e["buffs"] if e else None))
        lost = now
    return out, b, control, ids


@pytest.mark.parametrize("client", CLIENTS)
def test_no_lightning_strike_picks_a_hidden_tesla(client):
    """Red's hidden Tesla (1171 at level 11) and a Musketeer (721) inside the Lightning: the first strike, on the
    highest-hitpoint candidate, takes the Musketeer; the Tesla loses nothing and stays under ground."""
    units = [("Tesla", *TESLA_AT), ("Musketeer", 10500, 22500)]
    out, b, control, ids = run(client, units, "Lightning", 40)
    assert all(hidden for _, _, hidden, _ in out), "the Tesla rose"
    assert [x[1] for x in out if x[1]] == [], "the hidden Tesla took a strike"
    alive = [e["card_id"] for e in entities(b).values() if e["team"] == 1 and e["kind"] == 0]
    assert ids["Musketeer"] not in alive, "the Musketeer took no strike"
    assert ids["Musketeer"] in [e["card_id"] for e in entities(control).values() if e["team"] == 1], "the copy lost it"


@pytest.mark.parametrize("client", CLIENTS)
def test_the_earthquake_hits_a_hidden_tesla_three_times(client):
    """The Earthquake on Red's hidden Tesla: three losses of 286 (the scaled 112), 20 ticks apart, hidden before each.
    On the 16.635 table they are its hidden-target area's and the Tesla never carries the Earthquake's buff; on the
    17.456 table they are the buff's own pulses."""
    out, _, _, _ = run(client, [("Tesla", *TESLA_AT)], "Earthquake", 80)
    hits = [(t, loss, hidden) for t, loss, hidden, _ in out if loss]
    assert [(loss, hidden) for _, loss, hidden in hits] == [(286, True)] * 3, hits
    assert [b[0] - a[0] for a, b in pairwise(hits)] == [20, 20], hits
    buffed = any(buffs for _, _, _, buffs in out)
    assert buffed == (client == "17.456"), f"the Tesla's buffs: {[x[3] for x in out]}"


def test_the_16635_hits_fall_two_ticks_after_the_17456_pulses():
    """The 16.635 hidden-target area first acts the tick after the Earthquake's first update and waits its 1000 ms
    offset in full; the 17.456 buff pulses on the Earthquake's own clock, at 1000 ms of its age: two ticks apart."""
    ticks = {c: [t for t, loss, _, _ in run(c, [("Tesla", *TESLA_AT)], "Earthquake", 80)[0] if loss] for c in CLIENTS}
    assert ticks[None] == [t + 2 for t in ticks["17.456"]], ticks


@pytest.mark.parametrize("table", [None, "client160402017"])
def test_a_reader_sees_one_earthquake(table):
    """The 16.635 (and 16.402) Earthquake runs as two areas, its own and the one that hits the Teslas, but the client
    draws nothing for the second (EarthquakeHiddenDamage carries no effect): `state_json` lists one Earthquake row from
    the cast until its own area ends, and `progress_json` lists the same objects in the same order."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if table is None else {"cards.CARD_TABLE": json.dumps(table)}
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in DECK]
    spawns = [("Tesla", 1, TESLA_AT[0] * sub, TESLA_AT[1] * sub, -1, -1, 0)]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [], unit_spawns=spawns, unit_deploy_ticks=[0])
    b.step([], 5)
    cast(b, ids, sub, "Earthquake", TESLA_AT)
    card = royalesim.SPELL_FIELDS.index("card_id")
    counts = []
    for _ in range(80):
        rows = json.loads(b.state_json(extra=False))["spells"]
        listed = json.loads(b.progress_json())["spells"]
        assert all(r[card] == ids["Earthquake"] for r in rows), rows
        assert len(listed) == len(rows), (rows, listed)
        counts.append(len(rows))
        b.step([], 1)
    k = counts.count(1)
    assert k >= 55, counts
    assert counts == [1] * k + [0] * (len(counts) - k), counts
