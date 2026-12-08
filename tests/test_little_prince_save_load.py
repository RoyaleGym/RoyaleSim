"""A BATTLE SAVED WHILE A RAMPED LITTLE PRINCE WALKS RESUMES AS THE UNSAVED ONE, AND A UNIT MADE ON ONE OF HIS WALKING
TICKS TAKES NOTHING OFF HIS WALK (state.rs `RampRun::walked`, `note_ramp_walks`, `ramp_pass`).

The client's ticker (characters/little_prince.toml LP_DecrGrace, every 50 ms) runs his grace down by his own
`is_moving`: max(0, LP_GraceTimer - 50 * is_moving). The engine read that walk off the previous tick's move-pass column,
which a save does not carry, so the first tick after a load ran no grace down: on the 16.635 and the 17.456 table a save
on any of his seven walking ticks after he ramped on Minions loaded with an equal hash and diverged on the next tick,
the loaded Little Prince keeping LittlePrinceLvlMax seven ticks after the other dropped it; the same on his first walk
after his press. A first update later in the tick (a Tombstone's Skeleton emitted at the end of the Move phase, another
Little Prince's guard taking its birth step in the Reap) rebuilt that column for its fresh units alone, so his walk on
that tick ran no grace down either, with no save, and his reset came a tick late. His run now saves the walk
(crates/royalesim/tests/little_prince_save_load.rs pins the same scenes in Rust). The behaviour is asserted before the
saved `walked` bit, so a run on the old engine stops at the behaviour.
"""

from __future__ import annotations

import json

import pytest

FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"]
LIMIT = 260  # ticks recorded after his play (or press); his walk off the Minions starts some 140 in
W = 12  # ticks a loaded battle is held against the unsaved one
WALK_GRACE = [250, 200, 150, 100, 50, 0, -50]
WALK_REDS = [("Minions", 9000, 12500), ("Knight", 14500, 14000)]
PRESS_REDS = [("Knight", 9000, 14200), ("Archer", 11000, 14000), ("Minions", 8000, 13500)]  # the guard scene
TOMB = (1500, 2500)  # a blue Tombstone in blue's back corner, out of every other unit's way
RED_LP = (17000, 31000)  # red's Little Prince in red's far corner, out of his way


def battle(client: str | None, reds, tomb_ticks: int | None = None, red_lp: bool = False):
    """The audit probe's scene: `reds` standing from tick 100, seed 3; with `tomb_ticks` a blue Tombstone at TOMB with
    that many deploy ticks to run, with `red_lp` red's Little Prince standing at RED_LP. Returns the battle, the
    catalogue ids and the subtile scale."""
    royalesim = pytest.importorskip("royalesim")
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    sub = royalesim.SUBTILE_PER_MILLITILE
    deck = [ids[n] for n in ["LittlePrince", *FILL]]
    spawns = [(1, ids[n], x * sub, y * sub, -1) for n, x, y in reds]
    if red_lp:
        spawns.append((1, ids["LittlePrince"], RED_LP[0] * sub, RED_LP[1] * sub, -1))
    if tomb_ticks is None:
        b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, spawns)
    else:
        b.reset(
            3,
            [deck, deck],
            0,
            100,
            [10000, 10000],
            None,
            spawns,
            unit_spawns=[("Tombstone", 0, TOMB[0] * sub, TOMB[1] * sub, -1, -1, 0)],
            unit_deploy_ticks=[tomb_ticks],
        )
    return b, ids, sub


def ramp_ids(blob: bytes) -> list[tuple[int, int]]:
    return [(r["id"]["index"], r["id"]["generation"]) for r in json.loads(blob)["warps"].get("ramps", [])]


def run_of(blob: bytes, lp: tuple[int, int]) -> tuple[int, int | None, bool]:
    """His run (id `lp`) in the snapshot: (count, grace_ms, walked); `walked` is written only when set. (0, None, False)
    once he has no run (gone)."""
    for r in json.loads(blob)["warps"].get("ramps", []):
        if (r["id"]["index"], r["id"]["generation"]) == lp:
            return r["count"], r["grace_ms"], r.get("walked", False)
    return 0, None, False


def play(b, ids, sub):
    """Blue's Little Prince played at (9000, 9000); returns his run's id."""
    before = set(ramp_ids(b.save()))
    hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
    out = b.step([(0, hand.index(ids["LittlePrince"]), 9000 * sub, 9000 * sub)], 1)
    assert out[0][1] == 0, f"his play was refused: {out}"
    [lp] = [i for i in ramp_ids(b.save()) if i not in before]
    return lp


def record(b, ids, lp, red_press: int | None = None):
    """LIMIT ticks, each with its snapshot, hash and his run, and how many blue Skeletons and red guards stand; red's
    button pressed on tick `red_press`. Each record's tick is the tick that ran."""
    ut = json.loads(b.unit_types_json())
    skel, guard = ut.index("Skeleton"), ut.index("ChampionGuard")
    import royalesim

    col = {f: k for k, f in enumerate(royalesim.ENTITY_FIELDS)}
    recs = []
    for _ in range(LIMIT):
        tick = json.loads(b.state_json())["tick"]
        out = b.step([(1, 4, 0, 0)] if tick == red_press else [], 1)
        assert tick != red_press or out[0][1] == 0, f"red's press was refused: {out}"
        blob = b.save()
        rows = json.loads(b.state_json())["entities"]
        made = {
            "skeletons": sum(1 for r in rows if r[col["unit_type"]] == skel and r[col["team"]] == 0),
            "guards": sum(1 for r in rows if r[col["unit_type"]] == guard and r[col["team"]] == 1),
        }
        recs.append({"tick": tick, "hash": b.state_hash(), "blob": blob, "run": run_of(blob, lp), **made})
    return recs


def walk_start(recs, third_speed: bool = True) -> int:
    """The record of the Status that read his first walking step: the first his grace ran down from a shot's 300 with a
    count on. Asserts the scene."""
    runs = [r["run"] for r in recs]
    j = next(k for k in range(1, LIMIT) if runs[k][0] > 0 and runs[k - 1][1] == 300 and runs[k][1] == 250)
    if third_speed:
        assert runs[j - 1][0] >= 6, f"the scene: he walks off at his third speed {runs[j - 1]}"
    assert j + 40 <= LIMIT, f"the scene: his walk starts too late to check ({j})"
    return j


def assert_walk(recs, j):
    runs = [r["run"] for r in recs]
    count = runs[j - 1][0]
    assert [r[1] for r in runs[j : j + 7]] == WALK_GRACE, "his grace over the seven walking ticks"
    assert [r[0] for r in runs[j : j + 7]] == [count] * 6 + [0], "his count goes on the seventh walking tick"


def assert_resumes(client, reds, recs, lp, j):
    """The save before his first walking Status, loaded, runs his grace down there; every save from the first record to
    20 ticks past his reset resumes as the unsaved battle runs on; then the saved walk itself."""
    runs = [r["run"] for r in recs]
    count = runs[j - 1][0]
    loader, _, _ = battle(client, reds)
    loader.load(recs[j - 1]["blob"])
    loader.step([], 1)
    first = run_of(loader.save(), lp)
    assert first[:2] == (count, 250), f"the loaded battle's first walking Status: {first} (the unsaved one reads 250)"
    for k in range(j + 28):
        loader.load(recs[k]["blob"])
        assert loader.state_hash() == recs[k]["hash"], f"the save after record {k} hashes as saved"
        for d in range(1, W + 1):
            loader.step([], 1)
            assert loader.state_hash() == recs[k + d]["hash"], (
                f"the battle saved after record {k} diverged {d} ticks on: loaded {run_of(loader.save(), lp)}, "
                f"unsaved {runs[k + d]}"
            )
    assert runs[j - 1] == (count, 300, True), "the save before his first walking Status carries the walk"
    assert first[2], "the loaded battle's run carries the walk of its first tick"


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_save_on_any_tick_of_his_walk_resumes_identically(client):
    b, ids, sub = battle(client, WALK_REDS)
    lp = play(b, ids, sub)
    recs = record(b, ids, lp)
    j = walk_start(recs)
    assert_walk(recs, j)
    assert_resumes(client, WALK_REDS, recs, lp, j)


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_save_on_any_tick_after_his_press_resumes_identically(client):
    """The guard scene: his button pressed once he has deployed; every save from the press through his first walk after
    the cast's hold resumes."""
    import royalesim

    b, ids, sub = battle(client, PRESS_REDS)
    lp = play(b, ids, sub)
    col = {f: k for k, f in enumerate(royalesim.ENTITY_FIELDS)}
    for _ in range(80):
        mine = [r for r in json.loads(b.state_json())["entities"] if r[col["team"]] == 0 and r[col["tower_slot"]] == -1]
        if mine and all(r[col["deploy_ticks"]] == 0 for r in mine):
            break
        b.step([], 1)
    out = b.step([(0, 4, 0, 0)], 1)
    assert out[0][1] == 0, f"his press was refused: {out}"
    recs = record(b, ids, lp)
    j = walk_start(recs, third_speed=False)
    assert_resumes(client, PRESS_REDS, recs, lp, j)


@pytest.mark.parametrize("maker", ["skeleton", "guard"])
@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_unit_made_on_his_walking_tick_takes_nothing_off_his_walk(client, maker):
    """A blue Tombstone's first Skeleton, or red's Little Prince's guard, made on his second walking move pass: his
    grace reads the same seven values and his count goes on the same tick."""
    red_lp = maker == "guard"
    b, ids, sub = battle(client, WALK_REDS, red_lp=red_lp)
    base = record(b, ids, play(b, ids, sub))
    j = walk_start(base)
    assert all(r[maker + "s"] == 0 for r in base), "the scene: made with nothing asked"
    on = base[j]["tick"]  # his second walking move pass

    def run(knob):
        b, ids, sub = battle(client, WALK_REDS, tomb_ticks=None if red_lp else knob, red_lp=red_lp)
        lp = play(b, ids, sub)
        recs = record(b, ids, lp, red_press=knob if red_lp else None)
        made = next(r["tick"] for r in recs if r[maker + "s"] > 0)
        return recs, made

    # Aim it: one run on a probe knob reads where it lands (the Tombstone's deploy ticks, red's press tick), and the
    # knob moves by the miss.
    probe = 140
    _, made = run(probe)
    recs, made = run(probe + on - made)
    assert made == on, f"the scene: made on tick {made}, not on his second walking move pass {on}"
    jt = walk_start(recs)
    assert recs[jt]["tick"] == base[j]["tick"], "the scene: the maker moves his walk"
    assert_walk(recs, jt)
    e = next(k for k, r in enumerate(recs) if r[maker + "s"] > 0)
    assert recs[e]["run"][2], "his run carries the walk of the tick the unit was made on"
