"""A DEFLECTING MONK TAKES NO PUSH THAT HIS ROW'S IgnorePushback WOULD REFUSE (spell.rs `ignores_pushback`).

Read off the client's rows of clients 16.635 and 17.456; no capture of a push on a deflecting Monk exists. His Deflect
hangs ShieldBoostMonk on him for 4000 ms, and the buff sets IgnorePushBack beside DamageReduction 65. The client asks a
carried buff's IgnorePushBack where it asks the row's IgnorePushback, and PushbackAll lifts both: a Fireball (no
PushbackAll) lands on a deflecting Monk for 35 % and does not move him; the Log (PushbackAll) still rolls him back. The
Evo Battle Ram's charge push (its PushFilter lists PushbackIgnore; no PushbackAll) lands its 212 at 35 % and does not
move him either. The 15.535 and 16.402 rows set the buff's IgnorePushBack too, but those two tables are not yet
regenerated with it (a known gap), so they are not run here. crates/royalesim/tests/deflect_pushback.rs pins the same
through the engine's own API.
"""

from __future__ import annotations

import json

import pytest

CLIENTS = [None, "17.456"]
BLUE = ["Monk", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap", "Arrows"]
RED = ["Fireball", "Log", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap"]
AT = (9000, 10500)


def entities(b) -> dict[int, dict]:
    import royalesim

    f = list(royalesim.ENTITY_FIELDS) + list(royalesim.ENTITY_EXTRA_FIELDS)
    return {r[0]: dict(zip(f, r, strict=True)) for r in json.loads(b.state_json(extra=True))["entities"]}


def hand(b, team: int) -> list[int]:
    return json.loads(b.state_json(extra=True))["players"][team]["hand"]


def run(client: str | None, spell: str, pressed: bool) -> tuple[int, int, int]:
    """Blue's level-11 Monk played at AT, pressed or not, and red `spell` cast at him once his deflect buff is on (50
    ticks after his play unpressed): (his first loss, the most knockback ticks he showed, how far his point moved
    in milli-tiles) over the next 60 ticks."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    b.reset(3, [[ids[n] for n in BLUE], [ids[n] for n in RED]], 0, 100, [10000, 10000], None, [])
    b.step([], 5)
    for _ in range(8):
        h = hand(b, 0)
        if ids["Monk"] in h:
            break
        assert b.step([(0, 0, 9000 * sub, 5000 * sub)], 1)[0][1] == 0
        b.step([], 40)
    out = b.step([(0, hand(b, 0).index(ids["Monk"]), AT[0] * sub, AT[1] * sub)], 1)
    assert out[0][1] == 0, f"the Monk was refused: {out}"
    b.step([], 50)
    monk = next(u for u, e in entities(b).items() if e["team"] == 0 and e["card_id"] == ids["Monk"])
    if pressed:
        assert b.step([(0, 4, 0, 0)], 1)[0][1] == 0, "the press was refused"
        for _ in range(60):
            if "ShieldBoostMonk" in [x[0] for x in entities(b)[monk]["buffs"]]:
                break
            b.step([], 1)
        else:
            pytest.fail("the scene drifted: the deflect buff never came")
    m = entities(b)[monk]
    hp, x0, y0 = m["hp"], m["x"], m["y"]
    h = hand(b, 1)
    assert ids[spell] in h, f"{spell} is not in Red's hand: {h}"
    # The Log is put down on Red's own half and rolls down onto him; the Fireball lands 500 above him.
    out = b.step([(1, h.index(ids[spell]), x0, 18500 * sub if spell == "Log" else y0 + 500 * sub)], 1)
    assert out[0][1] == 0, f"{spell} was refused: {out}"
    loss, kb = 0, 0
    for _ in range(60):
        b.step([], 1)
        m = entities(b)[monk]
        if loss == 0 and m["hp"] < hp:
            loss = hp - m["hp"]
        kb = max(kb, m["knockback_ticks"])
    if pressed:
        assert "ShieldBoostMonk" in [x[0] for x in m["buffs"]], "the scene drifted: the window outlasted the buff"
    assert loss > 0, f"the scene drifted: {spell} never hit the Monk"
    moved = round(((m["x"] - x0) ** 2 + (m["y"] - y0) ** 2) ** 0.5 / sub)
    return loss, kb, moved


@pytest.mark.parametrize("client", CLIENTS)
def test_a_fireball_does_not_push_a_deflecting_monk(client):
    bare, kb, _ = run(client, "Fireball", pressed=False)
    assert kb > 0, "an unpressed Monk under a Fireball is pushed (the vacuity check)"
    loss, kb, moved = run(client, "Fireball", pressed=True)
    assert loss == bare * 35 // 100, f"the Fireball's {bare} lands on the deflecting Monk at 35 %"
    assert (kb, moved) == (0, 0), "the deflecting Monk is not pushed and stands on his point"


@pytest.mark.parametrize("client", CLIENTS)
def test_the_log_still_rolls_a_deflecting_monk_back(client):
    _, bare, _ = run(client, "Log", pressed=False)
    _, kb, moved = run(client, "Log", pressed=True)
    assert bare > 0, "the Log pushes an unpressed Monk"
    assert kb == bare, "the Log (PushbackAll) lifts the buff's IgnorePushBack: his ladder runs as an unpressed Monk's"
    assert moved > 0, "the Log moves the deflecting Monk"


RAM_BLUE = ["BattleRam", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap", "Arrows"]
RAM_RED = ["Monk", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Zap", "Arrows"]


def ram_run(client: str | None, pressed: bool) -> tuple[int, int, int, bool]:
    """Blue's Evo Battle Ram (its first play evolved) played at (3500, 12500) and Red's Monk at (14500, 22000), both
    level 11; pressed on the ram's first charged frame or not, the Monk is moved 1400 aside and 800 ahead of the ram on
    frame 17 of its charge (its push is on from frame 16): inside the push's area (1000 plus his radius 500 round the
    point 800 ahead) and clear of the ram's body (750 plus 500). Over the next 30 ticks: (his first loss, the most
    knockback ticks he showed, how far his point moved in milli-tiles, whether he still carries the deflect buff)."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    b.reset(
        3,
        [[ids[n] for n in RAM_BLUE], [ids[n] for n in RAM_RED]],
        0,
        100,
        [10000, 10000],
        None,
        [],
        forms=[[1] + [0] * 7, [0] * 8],
        evo_counts=[[2] + [0] * 7, [0] * 8],
    )
    b.step([], 5)
    assert (hand(b, 0)[0], hand(b, 1)[0]) == (ids["BattleRam"], ids["Monk"]), "the scene drifted: the hands"
    assert b.step([(1, 0, 14500 * sub, 22000 * sub)], 1)[0][1] == 0, "the Monk was refused"
    assert b.step([(0, 0, 3500 * sub, 12500 * sub)], 1)[0][1] == 0, "the ram was refused"
    monk = next(u for u, e in entities(b).items() if e["team"] == 1 and e["card_id"] == ids["Monk"])
    for _ in range(300):
        b.step([], 1)
        rams = [u for u, charged, _ in b.charge_states() if charged and u % 2 == 0]
        if rams:
            break
    else:
        pytest.fail("the scene drifted: the ram never charges")
    if pressed:
        assert b.step([(1, 4, 0, 0)], 1)[0][1] == 0, "the press was refused"
        b.step([], 16)
        assert "ShieldBoostMonk" in [x[0] for x in entities(b)[monk]["buffs"]], "the scene drifted: no deflect buff"
    else:
        b.step([], 17)
    assert [c for u, c, _ in b.charge_states() if u == rams[0]] == [1], "the scene drifted: the charge ended"
    es = entities(b)
    r, m = es[rams[0]], es[monk]
    assert b.debug_nudge(monk, r["x"] + 1400 * sub - m["x"], r["y"] + 800 * sub - m["y"])
    m = entities(b)[monk]
    hp, x0, y0 = m["hp"], m["x"], m["y"]
    loss, kb = 0, 0
    for _ in range(30):
        b.step([], 1)
        m = entities(b)[monk]
        if loss == 0 and m["hp"] < hp:
            loss = hp - m["hp"]
        kb = max(kb, m["knockback_ticks"])
    assert loss > 0, "the scene drifted: the ram's push never struck the Monk"
    moved = round(((m["x"] - x0) ** 2 + (m["y"] - y0) ** 2) ** 0.5 / sub)
    return loss, kb, moved, "ShieldBoostMonk" in [x[0] for x in m["buffs"]]


@pytest.mark.parametrize("client", CLIENTS)
def test_the_evo_battle_rams_charge_does_not_push_a_deflecting_monk(client):
    bare, kb, _, _ = ram_run(client, pressed=False)
    assert bare == 212, "the push's 83 on the level-11 ladder (83 x 256 / 100) on an unpressed Monk"
    assert kb > 0, "the ram's push moves an unpressed Monk (the vacuity check)"
    loss, kb, moved, still = ram_run(client, pressed=True)
    assert still, "the scene drifted: the window outlasted the deflect buff"
    assert loss == bare * 35 // 100, f"the push's {bare} lands on the deflecting Monk at 35 %"
    assert (kb, moved) == (0, 0), "the ram's push (no PushbackAll) does not move a deflecting Monk"
