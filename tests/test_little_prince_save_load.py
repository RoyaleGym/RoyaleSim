"""A BATTLE SAVED WHILE A RAMPED LITTLE PRINCE WALKS RESUMES AS THE UNSAVED ONE (state.rs `RampRun::walked`,
`note_ramp_walks`, `ramp_pass`).

The client's ticker (characters/little_prince.toml LP_DecrGrace, every 50 ms) runs his grace down by his own
`is_moving`: max(0, LP_GraceTimer - 50 * is_moving). The engine read that walk off the previous tick's move-pass column,
which a save does not carry, so the first tick after a load ran no grace down: on the 16.635 and the 17.456 table a save
on any of his seven walking ticks after he ramped on Minions loaded with an equal hash and diverged on the next tick,
the loaded Little Prince keeping LittlePrinceLvlMax seven ticks after the other dropped it. His run now saves the walk
(crates/royalesim/tests/little_prince_save_load.rs pins the same scene in Rust, and a spawner's emission on his walking
tick).
"""

from __future__ import annotations

import json

import pytest

FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"]
LIMIT = 260  # ticks recorded after his play; his walk off the Minions starts some 140 in
W = 12  # ticks a loaded battle is held against the unsaved one
WALK_GRACE = [250, 200, 150, 100, 50, 0, -50]


def battle(client: str | None):
    """The audit probe's scene: red Minions at (9000, 12500) and a red Knight at (14500, 14000) standing from tick 100,
    seed 3. Returns the battle and the catalogue ids."""
    royalesim = pytest.importorskip("royalesim")
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    sub = royalesim.SUBTILE_PER_MILLITILE
    deck = [ids[n] for n in ["LittlePrince", *FILL]]
    reds = [(1, ids["Minions"], 9000 * sub, 12500 * sub, -1), (1, ids["Knight"], 14500 * sub, 14000 * sub, -1)]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, reds)
    return b, ids, sub


def run_of(blob: bytes) -> tuple[int, int | None, bool]:
    """His run in the snapshot: (count, grace_ms, walked); `walked` is written only when set. (0, None, False) once he
    has no run (gone)."""
    ramps = json.loads(blob)["warps"].get("ramps", [])
    if not ramps:
        return 0, None, False
    [r] = ramps
    return r["count"], r["grace_ms"], r.get("walked", False)


@pytest.mark.parametrize("client", [None, "17.456"])
def test_a_save_on_any_tick_of_his_walk_resumes_identically(client):
    b, ids, sub = battle(client)
    hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
    out = b.step([(0, hand.index(ids["LittlePrince"]), 9000 * sub, 9000 * sub)], 1)
    assert out[0][1] == 0, f"his play was refused: {out}"
    hashes, blobs, runs = [], [], []
    for _ in range(LIMIT):
        b.step([], 1)
        blob = b.save()
        hashes.append(b.state_hash())
        blobs.append(blob)
        runs.append(run_of(blob))
    # The scene: his grace runs down from a shot's 300 at his third speed (count 6 and more) as he walks off.
    j = next(k for k in range(1, LIMIT) if runs[k][0] > 0 and runs[k - 1][1] == 300 and runs[k][1] == 250)
    count = runs[j - 1][0]
    assert count >= 6, f"the scene: he walks off at his third speed {runs[j - 1]}"
    assert j + 40 <= LIMIT, f"the scene: his walk starts too late to check ({j})"
    assert [r[1] for r in runs[j : j + 7]] == WALK_GRACE, "his grace over the seven walking ticks"
    assert [r[0] for r in runs[j : j + 7]] == [count] * 6 + [0], "his count goes on the seventh walking tick"
    # The save before his first walking Status carries the walk; loaded, it runs his grace down there.
    assert runs[j - 1] == (count, 300, True), "the save before his first walking Status"
    loader, _, _ = battle(client)
    loader.load(blobs[j - 1])
    loader.step([], 1)
    assert run_of(loader.save()) == (count, 250, True), "the loaded battle's first walking Status"
    # Every save from his play to 20 ticks past his reset resumes as the unsaved battle runs on.
    for k in range(j + 28):
        loader.load(blobs[k])
        assert loader.state_hash() == hashes[k], f"the save after record {k} hashes as saved"
        for d in range(1, W + 1):
            loader.step([], 1)
            assert loader.state_hash() == hashes[k + d], (
                f"the battle saved after record {k} diverged {d} ticks on: loaded {run_of(loader.save())}, "
                f"unsaved {runs[k + d]}"
            )
