"""WHAT A READER IS HANDED FOLLOWS THE CLIENT'S ROWS (Battle.progress_json, Battle.state_json's entity buffs).

On the 16.635 table (the default), the 17.456 one (client_arms("17.456")) and its Season 90 table
(client_arms("17.456-20261207")), through the API Gym and Train read:
the Princess's real arrow is her CustomFirstProjectile, PrincessProjectile, not the decoration of her Projectile column;
the Evo Princess's first volley is her freezing entry's row and her second her plain entry's; a Fire Spirit, whose shot
is its death, keeps its uid on that shot; the Rage's bottle, area and damage name their rows down the chain; a 16.635
Earthquake lists its hidden split (EarthquakeHiddenDamage) among the areas, and 17.456 has none; an Evo Knight's row
lists Knight_Fortify_EV1 while it runs; a unit the Hero Knight's taunt holds says who holds it, for how long and with
which buff row; a Hero Bowler's shot leaves from his row's ProjectileStartZ, 1000, and his siege shells from their
attack entries' CustomProjectileStartZ (the far one 4000, the near one 0); the Evo Elite Barbarian's spear names its
entry's row and leaves from its CustomProjectileStartZ, 1400; an Evo Goblin Barrel's decoy names its row.
crates/royalesim/tests/progress_exports.rs pins the same through the engine's own API, the other shot rows with it.
"""

from __future__ import annotations

import json

import pytest

CLIENTS = [None, "17.456", "17.456-20261207"]
FILL = ["Knight", "Archer", "Giant", "Musketeer", "MiniPekka", "HogRider", "Fireball", "Zap", "Minions"]


def battle(client, card, form=0, reds=(), count=2):
    """A level-11 Battle: blue's deck `card` (as `form`: 1 evolved, its next play evolved after `count` basic plays
    counted, the card's cycle; 2 hero) and seven FILL cards, red `reds` = [(name, x, y)] standing (milli-tiles).
    Returns (battle, ids)."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in [card, *[n for n in FILL if n != card][:7]]]
    spawns = [(1, ids[n], x * sub, y * sub, -1) for n, x, y in reds]
    forms = [[form] + [0] * 7, [0] * 8]
    counts = [[count] + [0] * 7, [0] * 8] if form == 1 else None
    b.reset(3, [deck, deck], 0, 100, [10000, 10000], None, spawns, forms=forms, evo_counts=counts)
    return b, ids


def play(b, ids, card, x, y):
    """Play `card` for blue at (x, y) milli-tiles once it is in hand; the tick it went down."""
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    for _ in range(40):
        hand = json.loads(b.state_json(extra=True))["players"][0]["hand"]
        if ids[card] in hand:
            out = b.step([(0, hand.index(ids[card]), x * sub, y * sub)], 1)
            assert out[0][1] == 0, f"{card} was refused: {out}"
            return out[0][2]
        b.step([(0, 0, 9000 * sub, 10000 * sub)], 1)
        b.step([], 50)
    raise AssertionError(f"{card} never came to hand")


def entities(b):
    royalesim = pytest.importorskip("royalesim")
    rows = json.loads(b.state_json(extra=False))["entities"]
    return {r[0]: dict(zip(royalesim.ENTITY_FIELDS, r, strict=True)) for r in rows}


def blue_shots(b, ticks):
    """Blue's unit shots by uid at their first reading: (progress row, state row)."""
    royalesim = pytest.importorskip("royalesim")
    seen = {}
    for _ in range(ticks):
        b.step([], 1)
        pg = json.loads(b.progress_json())
        st = json.loads(b.state_json(extra=False))
        for p, r in zip(pg["projectiles"], st["projectiles"], strict=True):
            q = dict(zip(royalesim.PROJECTILE_FIELDS, r, strict=True))
            if q["team"] == 0 and q["firer_card_id"] >= 0 and p["uid"] not in seen:
                seen[p["uid"]] = (p, q)
    return seen


@pytest.mark.parametrize("client", CLIENTS)
def test_the_princess_names_her_real_arrow(client):
    b, ids = battle(client, "Princess", 0, [("Golem", 9000, 19000)])
    play(b, ids, "Princess", 9000, 9000)
    rows = [p["row"] for p, _ in blue_shots(b, 200).values()]
    assert len(rows) >= 2, "the scene drifted: she does not fire"
    assert set(rows) == {"PrincessProjectile"}, rows


@pytest.mark.parametrize("client", CLIENTS)
def test_the_evo_princess_names_her_freezing_then_her_plain_arrow(client):
    b, ids = battle(client, "Princess", 1, [("Golem", 9000, 19000)])
    play(b, ids, "Princess", 9000, 9000)
    rows = [v[0]["row"] for _, v in sorted(blue_shots(b, 200).items())]
    assert rows[:3] == ["Princess_EV1_FreezeProjectile", "Princess_EV1_Projectile", "Princess_EV1_FreezeProjectile"]


@pytest.mark.parametrize("client", CLIENTS)
def test_a_fire_spirit_keeps_its_uid_on_the_shot_its_death_fires(client):
    b, ids = battle(client, "FireSpirits", 0, [("Knight", 9000, 14000)])
    play(b, ids, "FireSpirits", 9000, 9000)
    spirits = set()
    checked = 0
    for _ in range(120):
        spirits |= {u for u, e in entities(b).items() if e["team"] == 0 and e["card_id"] == ids["FireSpirits"]}
        b.step([], 1)
        pg = json.loads(b.progress_json())
        for p in pg["projectiles"]:
            if p["row"] == "FireSpiritsProjectile" and p["ticks_flown"] == 0:
                assert p["firer_uid"] in spirits, (p, spirits)
                assert p["firer_uid"] not in entities(b), "its spirit is gone on its fire tick"
                checked += 1
    assert checked >= 1, "the scene drifted: no spirit fired"


@pytest.mark.parametrize("client", CLIENTS)
def test_the_rages_objects_name_their_rows_down_its_chain(client):
    b, ids = battle(client, "Rage", 0, [("Knight", 9000, 20000)])
    play(b, ids, "Knight", 9000, 14500)
    b.step([], 25)
    play(b, ids, "Rage", 9000, 17000)
    seen = []
    for _ in range(130):
        b.step([], 1)
        for s in json.loads(b.progress_json())["spells"]:
            if (s["depth"], s["row"]) not in seen:
                seen.append((s["depth"], s["row"]))
    assert seen == [(0, "RageBottle"), (1, "Rage"), (2, "RageDamage")]


@pytest.mark.parametrize("client", CLIENTS)
def test_an_earthquakes_hidden_split_is_an_area_on_16635_alone(client):
    b, ids = battle(client, "Earthquake", 0, [("Knight", 9000, 19000)])
    play(b, ids, "Earthquake", 9000, 19500)
    b.step([], 4)
    pg = json.loads(b.progress_json())
    st = json.loads(b.state_json(extra=False))
    assert [s["row"] for s in pg["spells"]] == ["Earthquake"], "one Earthquake row"
    assert len(st["spells"]) == 1, "one Earthquake row in state_json"
    splits = [a for a in pg["areas"] if a["kind"] == "split"]
    if client in ("17.456", "17.456-20261207"):
        assert splits == [], "the 17.456 Earthquake has no hidden split"
        return
    royalesim = pytest.importorskip("royalesim")
    sub = royalesim.SUBTILE_PER_MILLITILE
    quake = dict(zip(royalesim.SPELL_FIELDS, st["spells"][0], strict=True))
    assert len(splits) == 1
    a = splits[0]
    assert (a["row"], a["owner_uid"], a["team"], a["made_tick"]) == ("EarthquakeHiddenDamage", -1, 0, None)
    # on the Earthquake's own point, its Radius 3500 (milli-tiles)
    assert (a["x"], a["y"], a["radius"]) == (quake["x"], quake["y"], 3500 * sub)
    # its own clock (LifeDuration 3050, a pulse every 1000 from 1000) ends two ticks past the Earthquake's
    assert a["left_ticks"] == pg["spells"][0]["left_ticks"] + 2, (a, pg["spells"][0])


@pytest.mark.parametrize("client", CLIENTS)
def test_an_evo_knight_lists_his_fortify_while_it_runs(client):
    royalesim = pytest.importorskip("royalesim")
    assert royalesim.IDLE_BUFF_SHOWN_MS == 2**31 // 4 - 1
    b, ids = battle(client, "Knight", 1, [("Musketeer", 9000, 14500)])
    play(b, ids, "Knight", 9000, 9000)
    shown = []
    for _ in range(150):
        b.step([], 1)
        me = next(e for e in entities(b).values() if e["team"] == 0 and e["card_id"] == ids["Knight"])
        shown.append(["Knight_Fortify_EV1", royalesim.IDLE_BUFF_SHOWN_MS] in me["buffs"])
    assert shown[0], "on while he deploys and walks"
    assert not all(shown), "off while he swings"
    assert "Knight_Fortify_EV1" in json.loads(b.buff_kinds_json())


@pytest.mark.parametrize("client", CLIENTS)
def test_a_unit_the_hero_knights_taunt_holds_says_so(client):
    b, ids = battle(client, "Knight", 2, [("Knight", 9000, 14000)])
    play(b, ids, "Knight", 9000, 9000)
    b.step([], 40)
    hero = next(u for u, e in entities(b).items() if e["team"] == 0 and e["card_id"] == ids["Knight"])
    red = next(u for u, e in entities(b).items() if e["team"] == 1 and e["card_id"] == ids["Knight"])
    assert all(u["taunted"] is None for u in json.loads(b.progress_json())["entities"])
    out = b.step([(0, 4, 0, 0)], 1)
    assert out[0][1] == 0, f"the press was refused: {out}"
    lefts = []
    for _ in range(100):
        b.step([], 1)
        row = next((u for u in json.loads(b.progress_json())["entities"] if u["uid"] == red), None)
        if row is None or row["taunted"] is None:
            continue
        assert (row["taunted"]["by_uid"], row["taunted"]["row"]) == (hero, "Knight_hero_IsTauntedBuff")
        lefts.append(row["taunted"]["left_ticks"])
    assert lefts, "the scene drifted: the taunt took no one"
    assert lefts[0] == 79, lefts
    assert lefts == list(range(79, 79 - len(lefts), -1)), lefts


@pytest.mark.parametrize("client", CLIENTS)
def test_a_hero_bowlers_shot_leaves_from_his_rows_start_height(client):
    b, ids = battle(client, "Bowler", 2, [("Golem", 9000, 14500)])
    play(b, ids, "Bowler", 9000, 9000)
    got = {(p["row"], p["start_z"], p["gravity"]) for p, _ in blue_shots(b, 200).values()}
    assert got, "the scene drifted: he does not fire"
    assert got == {("BowlerHeroProjectile", 1000, 0)}, got


# the rows and start heights of the Hero Bowler's shots: (start_z, gravity) by row
BOWLER_FLIGHTS = {
    "BowlerHeroProjectile": (1000, 0),
    "BowlerHero_SiegeProjectile": (4000, 100),
    "BowlerHero_SiegeProjectile_CloseRange": (0, 40),
}


@pytest.mark.parametrize("client", CLIENTS)
def test_a_hero_bowlers_siege_shells_leave_from_their_entries_start_heights(client):
    # a red Knight 9000 ahead, past his boulder's reach: after the press, his far shells (entry 1,
    # CustomProjectileStartZ 4000), then the near ones (entry 2, 0) as the Knight walks up to him
    b, ids = battle(client, "Bowler", 2, [("Knight", 9000, 18000)])
    play(b, ids, "Bowler", 9000, 9000)
    b.step([], 40)
    out = b.step([(0, 4, 0, 0)], 1)
    assert out[0][1] == 0, f"the press was refused: {out}"
    got = [(p["row"], p["start_z"], p["gravity"]) for p, _ in blue_shots(b, 140).values()]
    mine = [g for g in got if g[0] in BOWLER_FLIGHTS]
    assert ("BowlerHero_SiegeProjectile", 4000, 100) in mine, got
    # on the 17.456 setups the near shell's row sets ConstantHeight 2000, and it leaves from that (CHANGELOG 0.1.73)
    want = dict(BOWLER_FLIGHTS)
    if client is not None:
        want["BowlerHero_SiegeProjectile_CloseRange"] = (2000, 40)
    assert all((z, g) == want[r] for r, z, g in mine), mine


@pytest.mark.parametrize("client", CLIENTS)
def test_the_evo_elite_barbarians_spear_names_its_entry_and_leaves_from_its_height(client):
    b, ids = battle(client, "AngryBarbarians", 1, [("Golem", 9000, 13500)], count=1)
    play(b, ids, "AngryBarbarians", 9000, 8500)
    got = [
        (p["row"], p["start_z"], p["gravity"])
        for p, q in blue_shots(b, 120).values()
        if q["firer_card_id"] == ids["AngryBarbarians"]
    ]
    assert got, "the scene drifted: no spear"
    assert set(got) == {("AngryBarbarian_EV1_RangedProjectile", 1400, 70)}, got


@pytest.mark.parametrize("client", CLIENTS)
def test_an_evo_goblin_barrels_decoy_names_its_row(client):
    b, ids = battle(client, "GoblinBarrel", 1, [("Knight", 9000, 22000)])
    play(b, ids, "GoblinBarrel", 9000, 22000)
    seen = []
    for _ in range(60):
        b.step([], 1)
        for s in json.loads(b.progress_json())["spells"]:
            if (s["depth"], s["row"]) not in seen:
                seen.append((s["depth"], s["row"]))
    assert seen == [(0, "GoblinBarrelSpell_EV1"), (0, "GoblinBarrelSpell_EV1_Decoy")]
