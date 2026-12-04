"""A SPLASH SHOT'S OWN LAYERS AND PUSHBACK (card.rs `ShotSplashDef`; combat.rs `fire` and `step_projectiles`).

A troop's or a building's shot that splashes and is no straight shot to a range lands its splash on the layers its
projectile ROW's AoeToAir / AoeToGround name, not on the ones its attacker targets, and pushes each unit it hits by the
row's Pushback. On the client's tables the two part on the Wall Breakers' rows (WallbreakerProjectile, its _EV1 and
WallbreakerMiniProjectile: AoeToAir and AoeToGround, on a troop whose AttacksAir is blank) and on the Goblin Rocket
Silo's rocket (GoblinRocketSpell: the same, with Pushback 1800). crates/royalesim/tests/shot_splash.rs runs the census
and both battles on the 15.535, 16.635 and 17.456 tables; this runs the battles through the API.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

DERIVED = Path(__file__).resolve().parent.parent / "data" / "derived"
TABLES = [(None, "cards-160635007-20261103.json"), ("17.456", "cards-172612006.json")]
DECK = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie", "BabyDragon"]


def records(file_name: str) -> dict[str, dict]:
    doc = json.loads((DERIVED / file_name).read_text(encoding="utf-8"))
    out = {r["name"]: r for sec in ("cards", "evolutions") for r in doc[sec]}
    out.update(doc["units"])
    return out


@pytest.mark.parametrize(("client", "file_name"), TABLES)
def test_the_rows_name_both_layers_on_a_ground_attacker(client, file_name):
    recs = records(file_name)
    for name, shot, push in [
        ("Wallbreakers", "WallbreakerProjectile", None),
        ("Wallbreakers_EV1", "WallbreakerProjectile_EV1", None),
        ("Wallbreaker_mini", "WallbreakerMiniProjectile", None),
        ("GoblinRocketSilo2", "GoblinRocketSpell", 1800),
    ]:
        r = recs[name]
        p = r["projectile"]
        assert p["name"] == shot
        assert (r["attacks_air"], r["attacks_ground"]) == (False, True), f"{name}: the attacker reaches ground alone"
        assert (p["aoe_to_air"], p["aoe_to_ground"]) == (True, True), f"{name}: its row's splash reaches both layers"
        assert p["radius_milli"] > 0, f"{name}: a splash shot"
        assert not p["projectile_radius_milli"], f"{name}: no straight one"
        assert p["pushback_milli"] == push, name


def battle(client: str | None, units: list[tuple], deploy: list[int]):
    """Both sides at level 11 on `client`'s table, the board `units` = [(name, team, x, y, hp)] in milli-tiles (hp -1
    for the row's), each with its deploy ticks still to run."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in DECK]
    spawns = [(name, team, x * sub, y * sub, hp, -1, 0) for name, team, x, y, hp in units]
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, [], unit_spawns=spawns, unit_deploy_ticks=deploy)
    return b, sub


def entities(b) -> dict[int, dict]:
    import royalesim

    f = royalesim.ENTITY_FIELDS
    return {r[0]: dict(zip(f, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]}


@pytest.mark.parametrize(("client", "file_name"), TABLES)
def test_a_wall_breakers_blast_reaches_the_minions_beside_it(client, file_name):
    """A blue Wall Breaker runs at a red Elixir Collector and blasts on its own point, (3668, 18656), the tick after
    its fire. Two red Minions about 930 and 725 from that point (in the air, still deploying, hitpoints 1000) and a red
    Knight about 1250 from it (on the ground, hitpoints 2000) each take its 302 at level 11 (118 x 256 %)."""
    units = [
        ("Wallbreaker", 0, 3500, 17600, -1),
        ("Elixir Collector", 1, 3500, 20500, -1),
        ("Minions", 1, 3000, 19300, 1000),
        ("Minions", 1, 4000, 19300, 1000),
        ("Knight", 1, 2600, 19300, 2000),
    ]
    b, _ = battle(client, units, [0, 0, 19, 19, 19])
    start = entities(b)
    # The Minions and the Knight, by their raised hitpoints (the Collector keeps its own).
    victims = {u: e for u, e in start.items() if e["team"] == 1 and e["tower_slot"] < 0 and e["hp"] in (1000, 2000)}
    assert sorted(e["flying"] for e in victims.values()) == [False, True, True], "two Minions in the air and a Knight"
    drops: dict[int, list[int]] = {u: [] for u in victims}
    hp = {u: e["hp"] for u, e in victims.items()}
    for _ in range(40):
        b.step([], 1)
        now = entities(b)
        for u in victims:
            if now[u]["hp"] != hp[u]:
                drops[u].append(hp[u] - now[u]["hp"])
                hp[u] = now[u]["hp"]
    assert all(d == [302] for d in drops.values()), f"each unit in the blast takes its 302, the Minions too: {drops}"


@pytest.mark.parametrize(("client", "file_name"), TABLES)
def test_the_rocket_reaches_the_air_and_pushes_what_it_hits(client, file_name):
    """A blue GoblinRocketSilo2 (the silo's last row) on (11500, 11500) fires its rocket at the red king (9000, 29000).
    A red Knight 2000 below the king's centre and a red Baby Dragon 2000 to its right, mid-deploy when it lands
    (hitpoints 5000), each take its 1600 at level 11 (625 x 256 %) and are pushed 1600 away from the king's centre
    over its 13-tick ladder (Pushback 1800: v0 300, the 250 cap on two steps, then 225 .. 0 and -25; the ladder
    crates/royalesim/tests/knockback16402.rs pins). A second Knight 2000 to the king's left, still waiting out a
    stagger, takes neither."""
    units = [
        ("GoblinRocketSilo2", 0, 11500, 11500, -1),
        ("Knight", 1, 9000, 27000, 5000),
        ("BabyDragon", 1, 11000, 29000, 5000),
        ("Knight", 1, 7000, 29000, 5000),
    ]
    b, sub = battle(client, units, [0, 85, 85, 140])
    start = entities(b)
    [king] = [u for u, e in start.items() if e["team"] == 1 and e["tower_slot"] == 0]
    victims = [u for u, e in start.items() if e["team"] == 1 and e["tower_slot"] < 0]
    by_place = {(start[u]["x"] // sub, start[u]["y"] // sub): u for u in victims}
    knight, dragon, waiting = by_place[(9000, 27000)], by_place[(11000, 29000)], by_place[(7000, 29000)]
    king_hp = start[king]["hp"]
    for _ in range(120):
        b.step([], 1)
        now = entities(b)
        if now[king]["hp"] < king_hp:
            break
    else:
        raise AssertionError("the rocket never landed on the king")
    assert king_hp - now[king]["hp"] == 1600, "the king takes the rocket"
    assert all(now[u]["deploy_ticks"] > 13 for u in (knight, dragon)), "the two stand mid-deploy through the ladder"
    lost = {u: 5000 - now[u]["hp"] for u in (knight, dragon, waiting)}
    ladder = {u: now[u]["knockback_ticks"] for u in (knight, dragon, waiting)}
    assert lost == {knight: 1600, dragon: 1600, waiting: 0}, "the Knight and the flier take it, the waiting one not"
    assert ladder == {knight: 13, dragon: 13, waiting: 0}, "the two hit are pushed, the waiting one is not"
    b.step([], 13)
    end = entities(b)
    moved = {u: ((end[u]["x"] - start[u]["x"]) // sub, (end[u]["y"] - start[u]["y"]) // sub) for u in lost}
    assert moved == {knight: (0, -1600), dragon: (1600, 0), waiting: (0, 0)}, "each pushed 1600 from the king's centre"
