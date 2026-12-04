"""Battle.progress_json(): the progress of every shot, spell object and unit under way (py.rs `progress_json_text`),
read without a save. Its lists line up with state_json's, row for row; its ids are stable and unique; a flight's clock
counts down to the tick its object goes. crates/royalesim/tests/progress_reads.rs checks the clocks exactly, spell by
spell; this checks what the bindings hand a reader."""

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SLOTS = [[0, 1, 2], [0, 1, 2]]
NAMES = ["Knight", "Archer", "Giant", "Musketeer", "Fireball", "Poison", "HogRider", "Minions"]
SUB = royalesim.SUBTILE_PER_MILLITILE
# a spot on the blue side's own half, and the red side's left Princess Tower
OWN = (9000 * SUB, 10000 * SUB)
RED_TOWER = (3500 * SUB, 25500 * SUB)


def battle():
    b = royalesim.Battle(None, SLOTS)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in NAMES]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [])
    return b, ids


def play(b, ids, name, at):
    """Play `name` for blue at `at` once it is in hand, cycling the hand's first card at `OWN` until it is; a play the
    side cannot pay for yet waits for the elixir."""
    for _ in range(40):
        hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
        wanted = ids[name] in hand
        slot, spot = (hand.index(ids[name]), at) if wanted else (0, OWN)
        if b.step([(0, slot, *spot)], 1)[0][1] == 0:
            if wanted:
                return
            continue
        b.step([], 50)
    raise AssertionError(f"{name} was never played")


def test_the_lists_line_up_with_state_json_and_every_id_is_unique():
    b, ids = battle()
    for name, at in (("HogRider", OWN), ("Fireball", RED_TOWER), ("Poison", RED_TOWER), ("Knight", OWN)):
        play(b, ids, name, at)
        for _ in range(60):
            b.step([], 1)
            p = json.loads(b.progress_json())
            s = json.loads(b.state_json())
            assert p["tick"] == s["tick"]
            for key in ("projectiles", "spells", "entities"):
                assert len(p[key]) == len(s[key]), (key, p["tick"])
            objs = [r["uid"] for r in p["projectiles"] + p["spells"]]
            assert 0 not in objs, f"every object is tagged at a tick's end: {objs}"
            assert len(set(objs)) == len(objs), objs
            units = [r["uid"] for r in p["entities"]]
            assert len(set(units)) == len(units), units
            for r in p["entities"]:
                assert r["deploy_ms"] <= r["deploy_total_ms"] or r["deploy_total_ms"] == 0, r
                assert (r["leap_left_ticks"] is None) == (r["leap_ticks"] == 0), r


def test_a_fireballs_flight_counts_down_to_the_tick_it_goes():
    b, ids = battle()
    play(b, ids, "Fireball", RED_TOWER)
    b.step([], 1)
    seen = {}
    for _ in range(200):
        p = json.loads(b.progress_json())
        for r in p["spells"]:
            if r["depth"] == 0 and r["ticks_flown"] is not None:
                seen.setdefault(r["uid"], []).append((p["tick"], r))
        b.step([], 1)
    assert len(seen) == 1, seen.keys()
    (rows,) = seen.values()
    t0, first = rows[0]
    assert first["row"], first
    assert isinstance(first["gravity"], int), first
    assert first["total_ticks"] >= first["ticks_flown"] + first["left_ticks"] - 1, first
    for t, r in rows:
        assert r["left_ticks"] == first["left_ticks"] - (t - t0), (t, r)
        assert r["ticks_flown"] == first["ticks_flown"] + (t - t0), (t, r)
        assert r["total_ticks"] == first["total_ticks"], (t, r)
    last = rows[-1][1]
    assert last["left_ticks"] == 1, f"the flight's last reading names the next tick: {last}"


def test_a_tower_shot_starts_at_its_firers_height_and_keeps_its_firer():
    b, ids = battle()
    play(b, ids, "HogRider", OWN)
    shots = {}
    for _ in range(600):
        b.step([], 1)
        for r in json.loads(b.progress_json())["projectiles"]:
            shots.setdefault(r["uid"], []).append(r)
    rows = [rs for rs in shots.values() if rs[0]["row"] and rs[0]["start_z"]]
    assert rows, "a tower fired at the Hog Rider"
    for rs in rows:
        assert len({r["firer_uid"] for r in rs}) == 1, rs
        assert [r["ticks_flown"] for r in rs] == list(range(rs[0]["ticks_flown"], rs[0]["ticks_flown"] + len(rs))), rs
        for r in rs:
            if r["ticks_flown"] == 0:
                assert r["z"] == r["start_z"], r
            assert r["total_ticks"] >= r["ticks_flown"], r
