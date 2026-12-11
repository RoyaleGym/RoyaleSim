"""THE HERO BOWLER'S SIEGE ROW IS ITS SHELL'S SHOOTER (tools/extract_cards.py `siege_effect`).

On the committed 16.635 and 17.456 tables (data/derived/cards-160635007-20261103.json, cards-172612006.json) the siege
form BowlerHero_Siege fires the far entry's shell, BowlerHero_SiegeProjectile (Damage 150 on 16.635, 143 on 17.456 from
its 2026-12-10 content, 17.456.261210; CrownTowerDamagePercent -50: a crown tower takes half; its _CloseRange inherits
both), where the hero's own row BowlerHero fires its boulder,
BowlerProjectile (Damage 113, no crown percent: 100). The hero's row sets no Damage, so each row's damage is its shot's,
and so are the damage's source and its crown tower percent. The siege row once kept the hero's source
(projectiles.BowlerProjectile.Damage) and its 100, so each shell took its whole 384 (level 11) off a crown tower
(crates/royalesim/tests/hero_bowler.rs `its_siege_shells_take_half_their_damage_off_a_crown_tower` runs the battle).
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

DERIVED = Path(__file__).resolve().parent.parent / "data" / "derived"
TABLES = ["cards-160635007-20261103.json", "cards-172612006.json"]
#: The shell row's Damage on each table (level 1).
SHELL_DAMAGE = {"cards-160635007-20261103.json": 150, "cards-172612006.json": 143}


def units(file_name: str) -> dict:
    doc = json.loads((DERIVED / file_name).read_text(encoding="utf-8"))
    [hero] = [h for h in doc["hero_forms"] if h["name"] == "Bowler_hero"]
    return hero["tables"]["units"]


@pytest.mark.parametrize("file_name", TABLES)
def test_the_siege_row_takes_its_shells_damage_source_and_crown_percent(file_name):
    u = units(file_name)
    siege, shell = u["BowlerHero_Siege"], u["BowlerHero_Siege"]["projectile"]
    assert shell["name"] == "BowlerHero_SiegeProjectile"
    assert shell["damage"] == SHELL_DAMAGE[file_name]
    assert (shell["crown_tower_damage_percent_raw"], shell["crown_tower_damage_percent"]) == (-50, 50)
    assert siege["damage"] == SHELL_DAMAGE[file_name]
    assert siege["damage_source"] == "projectiles.BowlerHero_SiegeProjectile.Damage"
    assert siege["crown_tower_damage_percent"] == 50
    assert "crown_tower_damage_percent" not in siege["defaults_applied"], "the shell sets it: no default"


@pytest.mark.parametrize("file_name", TABLES)
def test_the_heros_own_row_keeps_its_boulders(file_name):
    own = units(file_name)["BowlerHero"]
    assert own["projectile"]["name"] == "BowlerProjectile"
    assert own["projectile"]["crown_tower_damage_percent_raw"] is None
    assert (own["damage"], own["damage_source"], own["crown_tower_damage_percent"]) == (
        113, "projectiles.BowlerProjectile.Damage", 100)
    assert "crown_tower_damage_percent" in own["defaults_applied"], "its boulder sets none: the default 100"
