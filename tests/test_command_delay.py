"""The command delay across the Python boundary (state.rs `BattleConfig::command_delay_ticks`).

``Battle.set_command_delay_ticks(blue, red)`` sets it for the battle running now and every battle the object starts
from the next ``reset`` (once a command waits under the old delay it raises);
a play then waits in ``pending_commands`` and runs k ticks on, checked again in full; a waiting card reads reason 18
(CardPending). With no delay, nothing waits: the default is the engine as it always ran.
"""

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = 18
DECK = ["Knight", "Archers", "Fireball", "Musketeer", "MiniPekka", "Skeletons", "Cannon", "Zap"]


def battle(blue, red):
    # These scenes read the engine's held card through the delay (CardPending); the touch model's own tests are
    # crates/royalesim/tests/delayed_play_hand.rs.
    b = royalesim.Battle(
        card_names=DECK,
        slot_of_k=[[0, 1, 2], [0, 1, 2]],
        calibration_overrides={"match.DELAYED_PLAY_HAND": json.dumps("cycles_at_run")},
    )
    b.set_command_delay_ticks(blue, red)
    ids = list(range(len(DECK)))
    b.reset(0, [ids, ids], 0, 0, [10000, 10000], None, [])
    b.step([], 90)
    return b


def test_default_is_no_delay():
    b = royalesim.Battle(card_names=DECK, slot_of_k=[[0, 1, 2], [0, 1, 2]])
    assert b.command_delay_ticks() == (0, 0)
    ids = list(range(len(DECK)))
    b.reset(0, [ids, ids], 0, 0, [10000, 10000], None, [])
    b.step([], 90)
    b.step([(0, 0, 9500 * SUB, 8500 * SUB)], 1)
    assert b.pending_commands(0) == []


def test_a_play_waits_then_runs():
    b = battle(22, 0)
    out = b.step([(0, 0, 9500 * SUB, 8500 * SUB)], 0)
    assert out[0][1] == 0, f"the play is accepted: {out}"
    pending = b.pending_commands(0)
    assert len(pending) == 1, pending
    assert pending[0][0] == "deploy", pending
    assert pending[0][4] == 22, f"22 ticks left: {pending}"
    assert b.check_deploy(0, 0, 9500 * SUB, 9500 * SUB) == 18, "the waiting card reads CardPending"
    assert royalesim.DEPLOY_REASONS[18] == "CARD_PENDING"
    blue = json.loads(b.state_json())["players"][0]
    assert blue["pending_cost"] == 3, blue["pending_cost"]
    assert len(blue["pending"]) == 1, blue["pending"]
    assert blue["pending"][0][0] == 0, "a play"
    assert blue["pending"][0][4] == 22, "22 ticks left"
    b.step([], 22)
    assert len(b.pending_commands(0)) == 1, "it has not run after 22 ticks: it runs at the top of the next"
    b.step([], 1)
    assert b.pending_commands(0) == []
    assert b.commands_run() == [(0, "deploy", 0)], "it ran, accepted"


def test_step_commands_run_lists_every_delayed_command_of_the_step():
    """``step_commands_run()`` covers every tick of the last ``step``, not only its last one: (tick, team, kind, what,
    reason), ``what`` the card id of a play."""
    b = battle(20, 0)
    play = b.step([(0, 0, 9500 * SUB, 8500 * SUB)], 0)
    assert play[0][1] == 0, f"scene: the play is accepted: {play}"
    due = b.pending_commands(0)[0]
    b.step([], 40)
    assert b.commands_run() == [], "the last tick of the step ran nothing"
    rows = b.step_commands_run()
    assert len(rows) == 1, rows
    tick, team, kind, what, reason = rows[0]
    assert (team, kind, what, reason) == (0, "deploy", due[1], 0), rows
    assert tick > 0
    b.step([], 1)
    assert b.step_commands_run() == [], "a step that ran nothing reports nothing"


def test_a_delay_set_right_after_reset_reaches_the_running_battle():
    """THE ORDER TRAP (before RoyaleSim 0.1.65 a delay set after ``reset`` reached only the next battle, silently, so
    a trainer that set it there played every card at once): set right after ``reset``, it reaches this battle."""
    b = royalesim.Battle(
        card_names=DECK,
        slot_of_k=[[0, 1, 2], [0, 1, 2]],
        calibration_overrides={"match.DELAYED_PLAY_HAND": json.dumps("cycles_at_run")},
    )
    ids = list(range(len(DECK)))
    b.reset(0, [ids, ids], 0, 0, [10000, 10000], None, [])
    b.set_command_delay_ticks(20, 20)
    assert b.command_delay_ticks() == (20, 20)
    b.step([], 90)
    out = b.step([(0, 0, 9500 * SUB, 8500 * SUB)], 0)
    assert out[0][1] == 0, f"the play is accepted: {out}"
    pending = b.pending_commands(0)
    assert len(pending) == 1, f"the play waits under the new delay: {pending}"
    assert pending[0][4] == 20, pending


def test_a_delay_change_while_a_command_waits_is_refused():
    b = battle(22, 0)
    b.step([(0, 0, 9500 * SUB, 8500 * SUB)], 0)
    assert len(b.pending_commands(0)) == 1
    with pytest.raises(ValueError, match="waiting under the command delay"):
        b.set_command_delay_ticks(5, 5)
    assert b.command_delay_ticks() == (22, 0), "a refused change changes nothing"
    b.step([], 23)
    assert b.pending_commands(0) == []
    b.set_command_delay_ticks(5, 5)
    assert b.command_delay_ticks() == (5, 5), "with nothing waiting, it applies"
