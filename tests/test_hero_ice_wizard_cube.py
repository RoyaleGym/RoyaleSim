"""THE HERO ICE WIZARD'S CUBE ON THE 17.456.261210 TABLES, THROUGH THE API (crates/royalesim/tests/hero_ice_wizard.rs
`on_the_17456_tables_the_cube_drains_its_81_from_its_deploys_end_and_its_knight_walks_unslowed` and
`on_the_16635_table_the_cube_lasts_100_ticks_and_its_knight_walks_slowed_for_40` run the same scene in Rust).

THE CLIENT ROWS (characters/hero_form/ice_wizard_hero.toml): from the 2026-12-10 content the cube's row,
IceWizardHero_IceCube, has Hitpoints 32 and LifeTime 3450 (104 and 5000 before); its lifetime timer, an
ActionInterval running the ActionKill IceWizardHero_cube_kill, fires at 4500 ms (5000); and the freeze buff
IceWizardHero_FreezeBuff has no OnRemoveAction, so the 2000 ms IceWizardHero_SlowBuff it left
(IceWizardHero_spawn_slow_buff) is gone. The engine kills the cube on the timer's clock from its creation and drains it
over the LifeTime from the end of its 20-tick deploy (lifetime.HP_DECAY: (hitpoints x 100000 / LifeTime) / 20
hundredths a tick; spawner.ICE_CUBE_TWO_CLOCKS).

WHAT THIS FILE PINS, a red Knight frozen by a blue Hero Ice Wizard's press (both level 11), from the cube's first frame
c, the press's tick + 5:
  1. on both 17.456 tables: the cube's hitpoints 81 (its maximum) from c to c + 20, its deploy counting down 20 to 0;
     81 - 117 k / 100 on c + 20 + k, its last hitpoint on c + 89; gone on c + 90 and after. The Knight stands to
     c + 90, steps on c + 91 and carries no buff from c + 90 for 40 ticks;
  2. on the 16.635 table: 266 to c + 20, 266 - 266 k / 100 after, 56 on c + 99, gone on c + 100. The Knight stands to
     c + 100, steps on c + 101 and carries the after-slow (its buff entry names IceWizardHero_SlowBuff) from c + 100,
     2000 ms less 50 a tick, for 40 ticks, and no buff from c + 140;
  3. `buff_kinds_json()` names IceWizardHero_SlowBuff on the 16.635 table and on neither 17.456 table.
"""

from __future__ import annotations

import json

import pytest

royalesim = pytest.importorskip("royalesim")

SUB = royalesim.SUBTILE_PER_MILLITILE
F = {name: i for i, name in enumerate(royalesim.ENTITY_FIELDS)}
DECK = ["IceWizard", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"]
CUBE = "IceWizardHero_IceCube"
SLOW = "IceWizardHero_SlowBuff"
# The scene's points, milli-tiles: the hero (held there until its cube comes, then out of every reach), the Knight 4000
# ahead of it (held there until the press).
HERO_AT = (9000, 9000)
KNIGHT_AT = (9000, 13000)
AWAY = (1000, 1000)
FRAMES = 160


def rows(b) -> list[dict]:
    return [dict(zip(F, r, strict=True)) for r in json.loads(b.state_json(extra=False))["entities"]]


def battle(client: str | None):
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in DECK]
    spawns = [
        ("IceWizard", 0, HERO_AT[0] * SUB, HERO_AT[1] * SUB, -1, 11, 2),
        ("Knight", 1, KNIGHT_AT[0] * SUB, KNIGHT_AT[1] * SUB, -1, 11, 0),
    ]
    b.reset(
        3,
        [deck, deck],
        0,
        100,
        [10000, 10000],
        [[10000, 0, 0], [10000, 10000, 10000]],
        [],
        forms=[[2] + [0] * 7, [0] * 8],
        levels=[[11] * 8, [11] * 8],
        tower_levels=[11, 11],
        unit_spawns=spawns,
    )
    return b


def scene(client: str | None) -> list[tuple[dict | None, dict]]:
    """(the cube's row or None, the Knight's row) on each frame from the cube's first frame c, FRAMES of them."""
    b = battle(client)
    names = json.loads(b.unit_types_json())
    first = {names[r["unit_type"]]: r for r in rows(b) if r["tower_slot"] < 0}
    assert set(first) == {"Knight", "IceWizardHero"}, f"the scene: {sorted(first)}"
    knight, hero = first["Knight"]["uid"], first["IceWizardHero"]["uid"]

    def hold(uid: int, at: tuple[int, int]) -> None:
        r = {x["uid"]: x for x in rows(b)}[uid]
        dx, dy = at[0] * SUB - r["x"], at[1] * SUB - r["y"]
        if dx or dy:
            assert b.debug_nudge(uid, dx, dy), "the scene drifted"

    hp0 = first["Knight"]["hp"]
    for _ in range(200):
        hold(hero, HERO_AT)
        hold(knight, KNIGHT_AT)
        b.step([], 1)
        if {x["uid"]: x for x in rows(b)}[knight]["hp"] < hp0:
            break
    else:
        pytest.fail("the scene drifted: the hero's shot never marked the Knight")
    hold(knight, KNIGHT_AT)
    hold(hero, HERO_AT)
    assert b.step([(0, 4, 0, 0)], 1)[0][1] == royalesim.DEPLOY_REASONS.index("OK"), "the press"
    frames: list[tuple[dict | None, dict]] = []
    for _ in range(FRAMES + 5):
        if frames and any(c is not None for c, _ in frames):
            hold(hero, AWAY)
        b.step([], 1)
        now = {x["uid"]: x for x in rows(b)}
        cubes = [x for x in now.values() if names[x["unit_type"]] == CUBE]
        assert len(cubes) <= 1, cubes
        frames.append((cubes[0] if cubes else None, now[knight]))
    c = next(i for i, (cube, _) in enumerate(frames) if cube is not None)
    assert c == 4, f"the cube's first frame on the press's tick + 5, not + {c + 1}"
    return frames[c : c + FRAMES]


def cube_hp(hp: int, drain_ms: int, gone: int) -> list[tuple[int, int, int] | None]:
    """The cube's (hp, max_hp, deploy_ticks) on c + i: its deploy's 20 ticks, then lifetime.HP_DECAY's drain."""
    rate = (hp * 100000 // drain_ms) // 20
    return [
        None if i >= gone else (hp, hp, 20 - i) if i <= 20 else (hp - rate * (i - 20) // 100, hp, 0)
        for i in range(FRAMES)
    ]


def slow_ms(knight: dict) -> list[int]:
    return [ms for name, ms in knight["buffs"] if SLOW in name.split("|")]


@pytest.mark.parametrize("client", ["17.456", "17.456-20261207"])
def test_the_17456_cube_drains_81_and_is_gone_on_its_creation_plus_90_leaving_no_slow(client):
    frames = scene(client)
    assert (81 * 100000 // 3450) // 20 == 117
    got = [None if cube is None else (cube["hp"], cube["max_hp"], cube["deploy_ticks"]) for cube, _ in frames]
    assert got == cube_hp(81, 3450, 90), f"{client}: the cube from c"
    assert (got[21], got[26], got[89], got[90]) == ((80, 81, 0), (74, 81, 0), (1, 81, 0), None), client
    at = [(k["x"], k["y"]) for _, k in frames]
    assert all(at[i + 1] == at[i] for i in range(90)), f"{client}: the Knight stands from c to c + 90"
    assert at[91] != at[90], f"{client}: the Knight's first step on c + 91"
    assert [k["buffs"] for _, k in frames[90:130]] == [[]] * 40, f"{client}: the Knight's buffs from c + 90"


def test_the_16635_cube_lasts_100_ticks_and_leaves_a_40_tick_slow():
    frames = scene(None)
    assert (266 * 100000 // 5000) // 20 == 266
    got = [None if cube is None else (cube["hp"], cube["max_hp"], cube["deploy_ticks"]) for cube, _ in frames]
    assert got == cube_hp(266, 5000, 100), "16.635: the cube from c"
    assert (got[99], got[100]) == ((56, 266, 0), None)
    at = [(k["x"], k["y"]) for _, k in frames]
    assert all(at[i + 1] == at[i] for i in range(100)), "16.635: the Knight stands from c to c + 100"
    assert at[101] != at[100], "16.635: the Knight's first step on c + 101"
    assert [slow_ms(k) for _, k in frames[100:140]] == [[2000 - 50 * i] for i in range(40)], "16.635: the after-slow"
    assert all(len(k["buffs"]) == 1 for _, k in frames[100:140]), "16.635: the after-slow alone"
    assert [k["buffs"] for _, k in frames[140:150]] == [[]] * 10, "16.635: no buff from c + 140"


@pytest.mark.parametrize(("client", "named"), [("17.456", False), ("17.456-20261207", False), (None, True)])
def test_buff_kinds_name_the_after_slow_on_the_16635_table_only(client, named):
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over)
    kinds = json.loads(b.buff_kinds_json())
    assert any(SLOW in str(k).split("|") for k in kinds) is named, kinds
