"""Battle.progress_json(): the progress of every shot, spell object and unit under way (py.rs `progress_json_text`),
read without a save. Its lists line up with state_json's, row for row; its ids are stable and unique; a flight's clock
counts down to the tick its object goes. crates/royalesim/tests/progress_reads.rs checks the clocks exactly, spell by
spell; this checks what the bindings hand a reader."""

import itertools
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


FILL = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie", "HogRider", "Zap"]


def scene(card, form=0, reds=()):
    """`card` first in blue's deck as `form` (1 its evolution, its first play evolved; 2 its hero form), the rest of the
    deck from FILL, and red `reds` (name, x, y in tiles x 1000) standing."""
    b = royalesim.Battle(None, SLOTS)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in [card, *[n for n in FILL if n != card][:7]]]
    spawns = [(1, ids[n], x * SUB, y * SUB, -1) for n, x, y in reds]
    forms = [[form] + [0] * 7, [0] * 8]
    for count in (2, 1):
        try:
            b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, spawns, forms=forms,
                    evo_counts=[[count] + [0] * 7, [0] * 8] if form == 1 else None)
            return b, ids
        except ValueError:
            if form != 1:
                raise
    raise AssertionError(f"{card}: no evolution count loads")


def run(b, ticks, press=False):
    """Step `ticks`, pressing blue's button every 5 ticks when `press`, and hand back each tick's progress."""
    out = []
    for t in range(ticks):
        b.step([(0, 4, 0, 0)] if press and t % 5 == 0 else [], 1)
        out.append(json.loads(b.progress_json()))
    return out


REDS = [("Knight", 9000, 13000), ("Archer", 10000, 12800)]


@pytest.mark.parametrize(("card", "form", "kind", "row"), [
    ("Tesla", 1, "ring", "Tesla_EV1_AppearStun"),
    ("ElectroGiant", 1, "pulse", "ElectroGiant_EV1_Pulse_AEO"),
    ("BabyDragon", 1, "wind", "BabyDragon_EV1_wind_aeo"),
    ("Knight", 2, "taunt", "Knight_hero_TauntAEO"),
])
def test_an_area_with_no_spell_object_reads_in_areas(card, form, kind, row):
    """`areas`: the Evo Tesla's ring, the Evo Electro Giant's pulse, the Evo Baby Dragon's wind and the Hero Knight's
    taunt, each with its client row, its owner and a clock that counts down a tick a tick (a wind's restarts on each of
    its dragon's attacks); a ring's and a pulse's radius grows over its life."""
    b, ids = scene(card, form, REDS)
    play(b, ids, card, OWN)
    seen = [(p["tick"], a) for p in run(b, 400, press=form == 2) for a in p["areas"]]
    mine = [(t, a) for t, a in seen if (a["kind"], a["row"]) == (kind, row)]
    assert mine, sorted({(a["kind"], a["row"]) for _, a in seen})
    assert mine[0][1]["owner_uid"] >= 0, f"its owner stands when it is made: {mine[0]}"
    key = (mine[0][1]["owner_uid"], mine[0][1]["made_tick"])
    first = [(t, a) for t, a in mine if (a["owner_uid"], a["made_tick"]) == key]
    assert len(first) > 1, first
    if kind != "wind":
        for (t0, a0), (t1, a1) in itertools.pairwise(first):
            assert (t1 - t0, a0["left_ticks"] - a1["left_ticks"]) == (1, 1), (a0, a1)
        assert first[-1][1]["left_ticks"] == 1, f"its last reading names the next tick: {first[-1]}"
    if kind in ("ring", "pulse"):
        radii = [a["radius"] for _, a in first]
        assert radii == sorted(radii), radii
        assert radii[-1] > radii[0], radii
    if kind == "wind":
        assert first[0][1]["half_w"] > 0, first[0]
        assert first[0][1]["half_h"] > 0, first[0]


def test_a_slapped_unit_reads_where_and_when_it_lands():
    """`thrown`: a unit the Hero Giant's slap has in the air names the tick whose pass lands it and the point it lands
    on, the same reading from its first tick in the air to its last; after that tick it stands there (and its ladder
    may slide it on)."""
    # a Golem: thrown as a Knight is, and it outlives the landing's blow
    b, ids = scene("Giant", 2, [("Golem", 9000, 12500)])
    play(b, ids, "Giant", OWN)
    told = None
    for t in range(600):
        b.step([(0, 4, 0, 0)] if t % 5 == 0 else [], 1)
        p = json.loads(b.progress_json())
        now = next(((u["uid"], u["thrown"]) for u in p["entities"] if u["thrown"]), None)
        if told is None:
            told = now
            continue
        if p["tick"] <= told[1]["land_tick"]:
            assert now == told, f"the reading moved in flight: {now} after {told}"
        if p["tick"] == told[1]["land_tick"] + 1:
            assert now is None, "a landed unit reads no flight"
            board = json.loads(b.state_json())["entities"]
            rows = {r[0]: dict(zip(royalesim.ENTITY_FIELDS, r, strict=True)) for r in board}
            unit = rows[told[0]]
            assert (unit["x"], unit["y"]) == (told[1]["land_x"], told[1]["land_y"]), (unit, told)
            return
    raise AssertionError(f"no slap landed in the run: {told}")


@pytest.mark.parametrize("card", ["Firecracker", "ElectroDragon"])
def test_a_shot_made_from_a_shot_names_it(card):
    """`parent_uid`: a Firecracker's sparks name its rocket, an Electro Dragon's chain hops the shot before them; `hop`
    counts a chained shot's place in its chain (0 the fired shot, 1 the first hop). Red Golems walk past to the towers,
    so the firer lives to fire."""
    b, ids = scene(card, 0, [("Golem", 9000, 14000), ("Golem", 8000, 14200)])
    play(b, ids, card, OWN)
    uids, kids = {}, []
    for p in run(b, 400):
        for r in p["projectiles"]:
            uids.setdefault(r["uid"], r)
            if r["parent_uid"] is not None:
                kids.append(r)
    assert kids, f"{card}: no shot named a parent"
    for k in kids:
        assert k["parent_uid"] in uids, k
        assert k["parent_uid"] != k["uid"], k
        assert uids[k["parent_uid"]]["firer_uid"] == k["firer_uid"], (k, uids[k["parent_uid"]])
    if card == "ElectroDragon":
        assert all(k["hop"] >= 1 for k in kids), kids
        dragon = {k["firer_uid"] for k in kids}
        fired = [r for r in uids.values() if r["parent_uid"] is None and r["firer_uid"] in dragon]
        assert fired, "its fired shots"
        assert all(r["hop"] == 0 for r in fired), f"its fired shots are hop 0: {fired[:3]}"
        others = [r for r in uids.values() if r["firer_uid"] not in dragon]
        assert all(r["hop"] is None for r in others), "a tower's shot is in no chain"


@pytest.mark.parametrize(("card", "form", "rows"), [
    ("Wizard", 2, {(0, "WizardHero_DamageAEO"), (1, "WizardHero_MiniTornadoAEO")}),
    ("BattleHealer", 0, {(0, "BattleHealerHeal")}),
    ("Valkyrie", 1, {(0, "Valkyrie_MiniTornado_EV1")}),
])
def test_an_area_a_unit_or_its_button_puts_down_names_its_row(card, form, rows):
    """A spell object a unit's hit, its evolution or its button puts down names its client row (by its part, or by its
    depth in the record's shape)."""
    b, ids = scene(card, form, REDS)
    play(b, ids, card, OWN)
    named = {(s["depth"], s["row"]) for p in run(b, 400, press=form == 2) for s in p["spells"]}
    assert rows <= named, sorted(named, key=str)
