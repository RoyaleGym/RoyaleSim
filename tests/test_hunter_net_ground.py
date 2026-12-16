"""THE EVO HUNTER'S NET PUTS A FLYER ON THE GROUND (crates/royalesim/tests/hunter_net.rs; tools/extract_cards.py
`net_block`, card.rs `NetDef::ground`, combat.rs `Projectile::ground_ms`, entity.rs `grounded_ms`).

THE CLIENT ROWS (characters/hunter_ev1.toml, the same on the 16.635 and the 17.456 table): the net's hit runs
`[ACTION.Hunter_EV1_air_to_ground]`, an ActionAirToGround with TotalDuration 3000 and TransitionDuration 200, so a
netted flyer is a ground unit for spells.AIR_TO_GROUND_WINDOW = total_plus_both_transitions: 3000 + 2 x 200 = 3400 ms,
the same law a Vines catch uses. The net's snare row is a full stop for 3000 ms, so the window outlives the snare by
400 ms.

WHAT THIS FILE PINS. An evolved Hunter put down beside a red Baby Dragon inside its net's reach, on the 16.635 table
and both 17.456 ones: from the tick the net lands the Dragon reports `clone_states`' window for exactly 68 ticks
(3400 / 50), its `flying` column never changes, and the window is gone on the 68th. The engine before 0.1.69 read
`evo_net.ground_ms` into nothing (a silent drop: card.rs `RawNet` had no field for it), so a netted flyer only ever took
the snare and stayed a flier for every ground-only attacker.

THE DESCENT (calibration combat.NET_GROUND_ONSET = client16635_after_transition, shipped since RoyaleSim 0.1.72). The
net puts the Dragon on the ground only once its row's TransitionDuration (200 ms, four ticks) and the run's two updates
after it have gone by, so status bit 9 (`grounded`), what the next tick's targeting reads, is set from the sixth tick
after the landing to the window's last (62 ticks). Under the old arm, landing_tick, it is set from the landing (68).

THE GUARD ON THE NET'S HIT (calibration combat.NET_HIT_DODGING, a hypothesis). The 17.456 and 16.635 rows guard the
net's hit with `ExecuteIfTrue = '!is_dodging_damage'`, so a unit in a dash's flight takes neither the snare nor the
window. No flier on any shipped table carries a `dash` block, so the window half is unreachable today and the Rust
file says so; what this file can see is the guard's loaded shape on each table, which is the difference between a row
read and a row dropped.
"""

from __future__ import annotations

import json
import pathlib

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
BITS = {name: i for i, name in enumerate(royalesim.STATUS_BITS)}
GROUNDED = 1 << BITS["grounded"]
HUNTER_AT = (4000, 12500)
DRAGON_AT = (4000, 17000)
TOTAL_MS, TRANSITION_MS = 3000, 200
WINDOW_MS = TOTAL_MS + 2 * TRANSITION_MS
TICK_MS = 50
#: The ticks after the landing on which the state first shows the Dragon grounded: the transition's and the run's two.
DESCENT = TRANSITION_MS // TICK_MS + 2
TABLES = [(None, "16.635"), ("17.456", "17.456"), ("17.456-20261207", "17.456-20261207")]
FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"]


def netted_scene(client: str | None, ticks: int = 260, onset: str | None = None):
    """Blue's evolved Hunter held on its point and a red Baby Dragon held in its net's reach: the Dragon's
    (tick, window, status_flags, flying) on each tick from the net's landing on, and the battle. `onset` forces
    combat.NET_GROUND_ONSET."""
    over = {} if client is None else dict(royalesim.client_arms(client))
    if onset is not None:
        over["combat.NET_GROUND_ONSET"] = json.dumps(onset)
    over = over or None
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in ["Hunter", *FILL][:8]]
    red = [ids[n] for n in ["BabyDragon", *FILL][:8]]
    spawn = [(1, ids["BabyDragon"], DRAGON_AT[0] * SUB, DRAGON_AT[1] * SUB, -1)]
    b.reset(
        3,
        [deck, red],
        0,
        100,
        [10000, 10000],
        None,
        spawn,
        forms=[[1] + [0] * 7, [0] * 8],
        evo_counts=[[2] + [0] * 7, [0] * 8],
    )

    def rows() -> dict[int, dict]:
        ents = (dict(zip(F, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"])
        return {e["uid"]: e for e in ents if e["tower_slot"] < 0}

    for _ in range(40):
        hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
        if ids["Hunter"] in hand:
            out = b.step([(0, hand.index(ids["Hunter"]), HUNTER_AT[0] * SUB, HUNTER_AT[1] * SUB)], 1)
            if out[0][1] == 0:
                break
            assert out[0][1] == 4, f"the Hunter's deploy: {out}"
        b.step([], 1)
    else:
        raise AssertionError("the Hunter never came to hand")
    hunter = next(u for u, e in rows().items() if e["team"] == 0 and e["card_id"] == ids["Hunter"])
    dragon = next(u for u, e in rows().items() if e["team"] == 1 and e["card_id"] == ids["BabyDragon"])
    # The window `clone_states` reports is the net's own: read it each tick and start at the landing (his shotgun's
    # pellets are in flight at the Dragon too, so the shots alone do not say when the net landed).
    log = []
    for k in range(ticks):
        here = rows()
        if hunter not in here or dragon not in here:
            break
        window = {uid: w for uid, _, w in b.clone_states()}.get(dragon, 0)
        if window > 0 or log:
            # Every tick from the landing on, the window's end included: the zero is the 68th entry.
            log.append((k, window, here[dragon]["status_flags"], here[dragon]["flying"]))
        if log and window == 0:
            # His next net comes 105 ticks after the first throw and would open another window.
            break
        b.step([], 1)
    assert log, "no net grounded the Dragon"
    return log, b


@pytest.mark.parametrize(("client", "label"), TABLES)
def test_a_netted_dragon_is_grounded_for_its_rows_window(client, label):
    log, _ = netted_scene(client)
    first = log[0]
    assert first[1] == WINDOW_MS, f"{label}: the window on the landing tick: {first}"
    held = [i for i, row in enumerate(log) if row[1] > 0]
    assert held == list(range(WINDOW_MS // TICK_MS)), f"{label}: the window's ticks: {held}"
    assert log[WINDOW_MS // TICK_MS][1] == 0, f"{label}: the window's end: {log[WINDOW_MS // TICK_MS]}"
    ground = [i for i, row in enumerate(log) if row[2] & GROUNDED]
    assert ground == list(range(DESCENT, WINDOW_MS // TICK_MS)), f"{label}: the ground ticks: {ground}"
    assert all(row[3] for row in log), f"{label}: the Dragon's flying column moved"


@pytest.mark.parametrize(("client", "label"), TABLES)
def test_under_landing_tick_the_dragon_is_grounded_from_the_landing(client, label):
    """combat.NET_GROUND_ONSET = landing_tick (0.1.69 to 0.1.71), the vacuity check: the same window, and status bit 9
    from the landing tick to the window's last."""
    log, _ = netted_scene(client, onset="landing_tick")
    assert log[0][1] == WINDOW_MS, f"{label}: the window on the landing tick: {log[0]}"
    ground = [i for i, row in enumerate(log) if row[2] & GROUNDED]
    assert ground == list(range(WINDOW_MS // TICK_MS)), f"{label}: the ground ticks: {ground}"


@pytest.mark.parametrize(("client", "label"), TABLES)
def test_the_window_outlives_the_snare_by_400_ms(client, label):
    """The net's snare row is 3000 ms and its ground window 3400: the Dragon is still a ground unit after the snare has
    gone, which is what the two client columns say and what a 3000 ms window would get wrong."""
    log, _ = netted_scene(client)
    snare = TOTAL_MS // TICK_MS
    want = (WINDOW_MS - TOTAL_MS) // TICK_MS
    past = [row[1] for row in log[snare : snare + want]]
    want_ms = [WINDOW_MS - TICK_MS * (snare + i) for i in range(want)]
    assert past == want_ms, f"{label}: the window past the snare: {past}"
    assert log[snare + want][1] == 0, f"{label}: the window on the tick after it: {log[snare + want]}"


# ---------------------------------------------------------------------------
# THE GUARD ON THE NET'S HIT (calibration combat.NET_HIT_DODGING)

DERIVED = pathlib.Path(__file__).resolve().parent.parent / "data" / "derived"
#: (the table file, the label, whether its rows guard the net's hit with `!is_dodging_damage`).
GUARDED = [
    ("cards-160635007-20261103.json", "16.635", True),
    ("cards-172612006.json", "17.456", True),
    ("cards-15.535.json", "15.535.29", False),
]

@pytest.mark.parametrize(("file", "label", "guarded"), GUARDED)
def test_the_net_block_carries_its_window_and_its_guard(file, label, guarded):
    """The extractor writes the net's ActionAirToGround whole: TotalDuration, TransitionDuration beside it, and the
    guard on its hit. The loader now READS all three (card.rs `NetDef::ground`, `NetDef::dodging_evades`), so a key the
    extractor stopped writing would silently un-ground or un-guard the net -- the exact failure this pins.

    The 15.535.29 table is frozen as shipped: it carries no TransitionDuration and no guard, and its net opens its
    TotalDuration alone (3000 ms, 400 short of what its row names) and snares a dodging unit as it always did."""
    path = DERIVED / file
    if not path.is_file():
        pytest.skip(f"{path} is absent: this table was NOT checked. This is not a pass.")
    doc = json.loads(path.read_text(encoding="utf-8"))
    net = next((e["evo_net"] for e in doc.get("evolutions", []) if e["name"] == "Hunter_EV1"), None)
    assert net is not None, f"{label}: the Evo Hunter's net is not in {file}"
    assert net["ground_ms"] == TOTAL_MS, f"{label}: the net's TotalDuration: {net}"
    if guarded:
        assert net["ground_transition_ms"] == TRANSITION_MS, f"{label}: the net's TransitionDuration: {net}"
        assert net["hit_unless"] == "is_dodging_damage", f"{label}: the guard on the net's hit: {net}"
    else:
        assert "ground_transition_ms" not in net, f"{label}: the frozen table gained a TransitionDuration: {net}"
        assert "hit_unless" not in net, f"{label}: the frozen table gained a guard its rows do not carry: {net}"
