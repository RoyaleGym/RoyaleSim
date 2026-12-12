"""`Battle.step_refunds()` (RoyaleSim 0.1.71): every press the last `step` gave back, as (tick, team, card_id, cost).

A hero dead after its button's press and before the effect gets the press's elixir back at the top of the Status phase
of the tick after its death, after that tick's regeneration and before its collector payouts (state.rs
`fire_scheduled`; crates/royalesim/tests/step_refunds.rs pins that order and the report on the engine's side).

The scene, on the 16.635 table and on the 17.456 one under its client's arms: a deployed Hero Musketeer (`unit_spawns`,
form 2) is pressed on the first step, and a Red Rocket already over her (`spells_in_flight`, 100 ms to its landing)
kills her on the third tick, before her turret's P + 5. Pinned:
  - stepped one tick at a time, the refund is reported on the step of the fourth tick alone, dated that tick as
    `step_commands_run` dates a tick (the tick count before it ran), naming the Musketeer's card id and the 3 elixir
    the press paid;
  - from that tick on, Blue's bar is exactly 3 elixir above the same battle's with no Rocket, and equal before it: the
    refund is the elixir, credited on its tick;
  - stepped eight ticks in one call, the same single row;
  - a battle whose hero lives reports nothing, and `reset` and `load` clear the last step's report.
Plant refunds_unreported (state.rs: the elixir comes back and nothing reports it) turns it red.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SLOTS = [[0, 1, 2], [0, 1, 2]]
SUB = royalesim.SUBTILE_PER_MILLITILE
NAMES = ["Musketeer", "Knight", "Archer", "Giant", "Valkyrie", "HogRider", "Fireball", "Rocket"]
MUSKETEER, ROCKET = 0, 7
X, Y = 9000 * SUB, 8000 * SUB
START = 200
#: the press's slot: the first ability button, after the hand's slots
PRESS = (0, royalesim.HAND_SIZE, 0, 0)


def battle(client: str | None, rocket: bool):
    over = dict(royalesim.client_arms(client)) if client else None
    b = royalesim.Battle(NAMES, SLOTS, calibration_overrides=over, level=11)
    flight = [(ROCKET, 0, 1, X, Y, X, Y, -1, 100)] if rocket else []
    b.reset(7, [list(range(8))] * 2, 0, START, [5000, 10000], None, [], forms=[[2, 0, 0, 0, 0, 0, 0, 0], []],
            unit_spawns=[("Musketeer", 0, X, Y, -1, -1, 2)], spells_in_flight=flight)
    return b


def blue_elixir(b) -> int:
    return json.loads(b.state_json())["players"][0]["elixir_milli"]


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_refund_is_reported_on_its_tick_and_is_the_elixir(client):
    b, control = battle(client, True), battle(client, False)
    assert b.step_refunds() == []
    for x in (b, control):
        assert x.step([PRESS], 1)[0][:2] == (MUSKETEER, 0), "the press"
    reports, gaps = [b.step_refunds()], [blue_elixir(b) - blue_elixir(control)]
    for _ in range(7):
        b.step([], 1)
        control.step([], 1)
        reports.append(b.step_refunds())
        gaps.append(blue_elixir(b) - blue_elixir(control))
    assert reports == [[], [], [], [(START + 3, 0, MUSKETEER, 3)], [], [], [], []], reports
    assert gaps == [0, 0, 0, 3000, 3000, 3000, 3000, 3000], gaps
    assert control.step_refunds() == [], "a press whose hero lives is no refund"


@pytest.mark.parametrize("client", [None, "17.456"])
def test_one_step_over_many_ticks_reports_the_refund_once(client):
    b = battle(client, True)
    b.step([PRESS], 8)
    assert b.step_refunds() == [(START + 3, 0, MUSKETEER, 3)]
    blob = b.save()
    b.step([], 1)
    assert b.step_refunds() == []
    c = battle(client, True)
    c.step([PRESS], 8)
    c.load(blob)
    assert c.step_refunds() == [], "load clears the last step's report"
    c = battle(client, True)
    c.step([PRESS], 8)
    c.reset(7, [list(range(8))] * 2, 0, START, [5000, 10000], None, [])
    assert c.step_refunds() == [], "reset clears the last step's report"
