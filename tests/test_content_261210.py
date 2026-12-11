"""THE CLIENT'S 2026-12-10 CONTENT (17.456.261210) IN BOTH 17.456 TABLES (data/derived/cards-172612006.json, version
cards-172612006.5, and the Season 90 table cards-172612006-20261207.json, .3; tools/extract_cards.py lays the update's
cumulative folder over the 172612006 install pack for both vintages).

Every figure is the client's own row, read as the tables write it: a UNIFIED LEVEL-1 base value (calibration.json
combat.STAT_BASE_LEVEL), so a level-11 figure is the card's ladder over it (tests/content_261210.rs checks the engine's
level-11 numbers). The rows (csv_logic of the 2026-12-10 update):
  - characters/pekka.toml: Damage 339, Hitpoints 1520, SightRange 5500 (329, 1469, 5000 before);
  - characters/bowler.toml: Speed 60 (45); the Hero Bowler's rows inherit it;
  - characters/skeleton_king.toml: Damage 87 (80);
  - characters/little_prince.toml: LittlePrinceProjectile Damage 43 (41);
  - characters/golden_knight.toml: Damage 72, DashDamage 144 (66, 131);
  - characters/hero_form/ice_wizard_hero.toml: the cube's Hitpoints 32 and LifeTime 3450 (104, 5000), its kill
    timer's Interval 4500 (5000), and no slow when its freeze ends (IceWizardHero_spawn_slow_buff gone);
  - characters/hero_form/bowler_hero.toml: BowlerHero_SiegeProjectile Damage 143 (150);
  - characters/hero_form/valkyrie_hero.toml: ValkyrieHero_AEO BaseDamage 34, TowerDamage 16 (38, 19), the charge
    shape's Radius 5000 (5500), the guard buff's DamageReduction 10 (15);
  - characters/barbarian_king.toml: the pull's two stuns behind a filter, Sparky and the Evo Inferno Dragon taking
    BarbarianKing_Stun_special_no_reset (700 ms at the pull's start, 250 on landing, as everyone's stun);
  - characters/cannon_ev1.toml: each barrage area lives 2050, 1850 or 1950 ms and drops its shot 750 ms in through a
    flight area of 1300, 1100 or 1200 ms;
  - characters/battleram_ev1.toml: DamageSpecialOverride 112 on its second attack entry.
The 16.635 default table (cards-160635007-20261103.json) keeps its own rows: the same figures read the values before.
This file was red on the 0.1.69 tables (cards-172612006.4 and cards-172612006-20261207.2).
"""

from __future__ import annotations

import json
import pathlib

import pytest

DERIVED = pathlib.Path(__file__).resolve().parent.parent / "data" / "derived"
TABLES_17456 = {
    "cards-172612006.json": "cards-172612006.5",
    "cards-172612006-20261207.json": "cards-172612006-20261207.3",
}
TABLE_16635 = "cards-160635007-20261103.json"


def load(name: str) -> dict:
    return json.loads((DERIVED / name).read_text(encoding="utf-8"))


def by_name(records: list[dict], name: str) -> dict:
    found = [r for r in records if r["name"] == name]
    assert len(found) == 1, f"{name}: {len(found)} records"
    return found[0]


def headline(t: dict) -> dict:
    """The update's headline figures as `t` writes them (level 1)."""
    card = lambda n: by_name(t["cards"], n)  # noqa: E731
    hero = lambda n: by_name(t["hero_forms"], n)  # noqa: E731
    pekka, lp, gk = card("Pekka"), card("LittlePrince"), card("GoldenKnight")
    ice = hero("IceWizard_hero")
    bowler_hero, valk = hero("Bowler_hero"), hero("Valkyrie_hero")["ability"]["effect"]
    after = ice["ability"]["effect"]["freeze"]["after"]
    return {
        "pekka": (pekka["hitpoints"], pekka["damage"], pekka["sight_range_milli"]),
        "bowler_speed": card("Bowler")["speed"],
        "skeleton_king_damage": card("SkeletonKing")["damage"],
        "little_prince_shot": (lp["projectile"]["damage"], lp["damage"]),
        "golden_knight": (gk["damage"], gk["ability"]["effect"]["damage"]),
        "ice_cube": (
            ice["ability"]["effect"]["cube"]["life_ms"],
            ice["ability"]["effect"]["cube"].get("lifetime_ms"),
            ice["tables"]["units"]["IceWizardHero_IceCube"]["hitpoints"],
            ice["tables"]["units"]["IceWizardHero_IceCube"]["lifetime_ms"],
        ),
        "ice_after_ms": None if after is None else after["time_ms"],
        "bowler_hero": (
            bowler_hero["speed"],
            bowler_hero["ability"]["effect"]["far"]["projectile"]["damage"],
            bowler_hero["ability"]["effect"]["near"]["projectile"]["damage"],
        ),
        "valkyrie_hero": (
            valk["area"]["damage"],
            valk["area"]["tower_damage"],
            valk["radius_milli"],
            valk["guard_buff"]["damage_reduction"],
        ),
    }


NEW = {
    "pekka": (1520, 339, 5500),
    "bowler_speed": 60,
    "skeleton_king_damage": 87,
    "little_prince_shot": (43, 43),
    "golden_knight": (72, 144),
    "ice_cube": (4500, 3450, 32, 3450),
    "ice_after_ms": None,
    "bowler_hero": (60, 143, 143),
    "valkyrie_hero": (34, 16, 5000, 10),
}

OLD = {
    "pekka": (1469, 329, 5000),
    "bowler_speed": 45,
    "skeleton_king_damage": 80,
    "little_prince_shot": (41, 41),
    "golden_knight": (66, 131),
    "ice_cube": (5000, None, 104, 5000),
    "ice_after_ms": 2000,
    "bowler_hero": (45, 150, 150),
    "valkyrie_hero": (38, 19, 5500, 15),
}


@pytest.mark.parametrize("name", sorted(TABLES_17456))
def test_the_17456_tables_carry_the_20261210_figures(name):
    t = load(name)
    assert t["version"] == TABLES_17456[name]
    assert headline(t) == NEW


@pytest.mark.parametrize("name", sorted(TABLES_17456))
def test_the_17456_tables_read_the_20261210_shapes(name):
    t = load(name)
    king = by_name(t["cards"], "BarbarianKing")["ability"]["effect"]
    assert (king["air_stun"]["name"], king["air_stun_ms"], king["land_stun"]["name"], king["land_stun_ms"]) == (
        "BarbarianKing_Stun",
        700,
        "BarbarianKing_Stun",
        250,
    )
    special = king["special_stun"]
    assert special["if_data"] == ["ZapMachine", "InfernoDragon_EV1"]
    assert (
        special["air_stun"]["name"],
        special["air_stun_ms"],
        special["land_stun"]["name"],
        special["land_stun_ms"],
    ) == ("BarbarianKing_Stun_special_no_reset", 700, "BarbarianKing_Stun_special_no_reset", 250)
    # The special stun stops walking and spawning, not the attack clock (no HitSpeedMultiplier): it keeps the charge.
    assert (
        special["air_stun"]["speed_multiplier_raw"],
        special["air_stun"]["hit_speed_multiplier_raw"],
        special["air_stun"]["spawn_speed_multiplier_raw"],
    ) == (-100, None, -100)
    assert special["air_stun_tags"] == special["land_stun_tags"] == ["NO_ATTACK", "NO_MOVE", "NO_SUMMON"]
    bombs = by_name(t["evolutions"], "Cannon_EV1")["evo_barrage"]["bombs"]
    life = {
        "Cannon_EV1_barrage_aeo_slow": (2050, 1300),
        "Cannon_EV1_barrage_aeo_fast": (1850, 1100),
        "Cannon_EV1_barrage_aeo_JULIO": (1950, 1200),
    }
    assert len(bombs) == 9
    for b in bombs:
        assert (b["life_ms"], b["drop_ms"], b["flight_life_ms"]) == (life[b["area"]][0], 750, life[b["area"]][1]), b
        assert b["flight_area"] == b["area"].replace("_aeo_", "_flight_aeo_"), b
    assert by_name(t["evolutions"], "BattleRam_EV1")["evo_ram"]["follow_up"] == {"damage_special": 112}


def test_the_16635_table_keeps_its_own_rows():
    t = load(TABLE_16635)
    assert t["version"] == "cards-160635007-20261103.3"
    assert headline(t) == OLD
    assert [c["name"] for c in t["cards"]].count("BarbarianKing") == 0
    bombs = by_name(t["evolutions"], "Cannon_EV1")["evo_barrage"]["bombs"]
    assert sorted({b["life_ms"] for b in bombs}) == [1100, 1200, 1300]
    assert not any("drop_ms" in b for b in bombs)
    assert "follow_up" not in by_name(t["evolutions"], "BattleRam_EV1")["evo_ram"]
