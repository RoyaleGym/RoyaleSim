"""Battle.cycle_queue(team): a side's cycle queue as catalogue card ids, front first (state.rs `cycle_queue`), read
without a save. It is the queue `state_json(extra=True)` reports, after the reset and after each play, and a played card
goes to its back."""

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SLOTS = [[0, 1, 2], [0, 1, 2]]
NAMES = ["Knight", "Archer", "Giant", "Musketeer", "Fireball", "Valkyrie", "HogRider", "Minions"]


def test_the_queue_is_the_states_and_a_played_card_goes_to_its_back():
    b = royalesim.Battle(None, SLOTS)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in NAMES]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [])

    def state_queue(team):
        return json.loads(b.state_json(extra=True))["players"][team]["queue"]

    for team in (0, 1):
        q = b.cycle_queue(team)
        assert q == state_queue(team), team
        assert len(q) == len(deck) - 4, q
        assert set(q) <= set(deck), q
    sub = royalesim.SUBTILE_PER_MILLITILE
    for _ in range(3):
        played = json.loads(b.state_json(extra=True))["players"][0]["hand"][0]
        assert b.step([(0, 0, 9000 * sub, 10000 * sub)], 1)[0][1] == 0, "the play is accepted"
        b.step([], 60)
        q = b.cycle_queue(0)
        assert q == state_queue(0)
        assert q[-1] == played, f"the played card {played} is at the back: {q}"


def test_a_bad_team_is_refused():
    b = royalesim.Battle(None, SLOTS)
    deck = list(range(8))
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [])
    with pytest.raises(ValueError, match="team 2"):
        b.cycle_queue(2)
