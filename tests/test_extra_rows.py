"""`Battle.state_json(extra=True)`, RoyaleSim 0.1.73: every name and code list, and the rows as long as their lists.

The lists are what a reader decodes the rows by, so they are pinned here word for word: a name or a code is only ever
added at the end. What each value does is read against the battle by crates/royalesim/tests/export_extras.rs.
"""

import json
import re
from pathlib import Path

import pytest

royalesim = pytest.importorskip("royalesim")

ROOT = Path(__file__).resolve().parent.parent
K = royalesim.SUBTILE_PER_MILLITILE
FIELDS = {
    "ENTITY_EXTRA_FIELDS": (
        "spawn_ms spawn_wave_left dash_state dash_ticks speed_pct hit_speed_pct jumping spawn_speed_pct"
        " life_ms attack_ms attack_load_ms hit_speed_ms load_time_ms attack_step_ms hit_ticks buff_rows next_unit_ms"
        " spawner_state payout_ms cast_ticks effect_ticks ability_phase ability_phase_ticks ability_left stage"
        " stage_left hide_state hide_ms enchant_uid enchant_count enchant_next enchant_ms snipes_left grounded_ms"
        " souls charges"
        " recharge_ms quest_count quest_ms held_by_uid held_state held_ticks speed deploy_total_ms land_ticks"
        " land_x land_y taunted_by_uid taunt_ticks parry_ms special_ms special_count untargetable_ticks z vz"
    ),
    "BUFF_ROW_FIELDS": "row ms pulse_ms pulse",
    "PROJECTILE_EXTRA_FIELDS": (
        "uid firer_uid parent_uid level kind damage unit_damage crown_damage reach speed ticks_flown ticks_left"
        " exact hops_left buff_row buff_ms z vz"
    ),
    "SPELL_EXTRA_FIELDS": (
        "uid owner_uid left_ticks effect_ticks radius half_w half_h damage crown_damage pulse hits_left"
        " buff_row buff_ms"
        " arrows z vz"
    ),
    "ARROW_FIELDS": "x y aim_x aim_y ticks_left z vz",
    "AREA_FIELDS": "kind owner_uid team card_id x y aim_x aim_y radius half_w half_h left_ticks becomes count z vz",
    "ABILITY_WINDOW_FIELDS": "opens_ticks closes_ticks",
}
CODES = {
    "ABILITY_PHASES": "none seeks aims moves acts recovers",
    "HELD_STATES": "none taken drawn inside let_go",
    "SPAWNER_STATES": "none first_look asleep awake",
    "HIDE_STATES": "up hidden rising",
    "DASH_STATES": "none standing dashing",
    "PROJECTILE_KINDS": "homing fixed straight pingpong carrier chain bounce spear hook net enchant pancake",
    "AREA_KINDS": (
        "ring pulse wind taunt split poison tether pull souls mark blow throw spirit ghost cube guard scheduled queued"
    ),
    "TIEBREAK_STATES": "none no_plays drains",
}


@pytest.mark.parametrize("name", [*FIELDS, *CODES])
def test_every_list_is_pinned(name):
    assert list(getattr(royalesim, name)) == {**FIELDS, **CODES}[name].split()


def test_the_public_description_names_every_value_and_list():
    text = (ROOT / "docs" / "api.md").read_text(encoding="utf-8")
    named = set(re.findall(r"`([A-Za-z_]+)`", text))
    rows = ("ENTITY_EXTRA_FIELDS", "PROJECTILE_EXTRA_FIELDS", "SPELL_EXTRA_FIELDS")
    missing = [f"{k}.{n}" for k in rows for n in getattr(royalesim, k) if n not in named]
    missing += [n for n in [*FIELDS, *CODES] if n not in named and n != "DASH_STATES"]
    assert not missing


def battle():
    b = royalesim.Battle(None, [[0, 1, 2], [0, 2, 1]], level=11)
    names = [c[0] for c in json.loads(b.catalogue_json())]
    ids = [names.index(n) for n in ("Musketeer", "Arrows", "Tombstone", "Poison", "Witch", "Giant", "Knight", "Zap")]
    b.reset(5, [ids, ids], 0, 90, [10000, 10000], None, [], [[0] * 8, [0] * 8])
    return b


def test_the_rows_are_as_long_as_their_lists_and_begin_with_the_plain_ones():
    b = battle()
    seen = {"entities": 0, "projectiles": 0, "spells": 0, "arrows": 0, "buff_rows": 0}
    plans = [(0, 0, 3500, 13500), (1, 2, 3500, 18500), (0, 1, 3500, 18500), (1, 1, 3500, 13500), (0, 2, 9000, 9000)]
    for k in range(400):
        cmds = [(t, s, x * K, y * K) for t, s, x, y in plans[k // 30 : k // 30 + 1]] if k % 30 == 0 else []
        if k == 300:
            # a Poison hangs its buff on what stands in it, blue's elixir back by then
            names = [c[0] for c in json.loads(b.catalogue_json())]
            hand = json.loads(b.state_json())["players"][0]["hand"]
            cmds = [(0, hand.index(names.index("Poison")), 3500 * K, 25500 * K)]
        b.step(cmds, 1)
        digest = b.state_hash()
        plain, extra = json.loads(b.state_json()), json.loads(b.state_json(extra=True))
        assert b.state_hash() == digest
        for key, head, tail in (
            ("entities", royalesim.ENTITY_FIELDS, royalesim.ENTITY_EXTRA_FIELDS),
            ("projectiles", royalesim.PROJECTILE_FIELDS, royalesim.PROJECTILE_EXTRA_FIELDS),
            ("spells", royalesim.SPELL_FIELDS, royalesim.SPELL_EXTRA_FIELDS),
        ):
            assert len(plain[key]) == len(extra[key])
            for p, x in zip(plain[key], extra[key], strict=True):
                assert (x[: len(head)], len(x)) == (p, len(head) + len(tail)), key
                seen[key] += 1
                row = dict(zip(tail, x[len(head) :], strict=True))
                for inner, names in (("arrows", royalesim.ARROW_FIELDS), ("buff_rows", royalesim.BUFF_ROW_FIELDS)):
                    for r in row.get(inner, []):
                        assert len(r) == len(names)
                        seen[inner] += 1
        assert all(len(a) == len(royalesim.AREA_FIELDS) for a in extra["areas"])
        assert extra["tiebreak"] == 0
        for p, x in zip(plain["players"], extra["players"], strict=True):
            assert {k: x[k] for k in p} == p
            assert len(x["ability_windows"]) == len(x["abilities"])
            assert x["refill_ms"] >= 0
        assert not {"areas", "tiebreak"} & set(plain)
    assert all(seen.values()), seen


def test_a_base_for_every_unit_type():
    b = battle()
    types, bases = json.loads(b.unit_types_json()), json.loads(b.unit_bases_json())
    base = dict(zip(types, bases, strict=True))
    assert set(bases) <= set(types)
    assert all(base[v] == v for v in bases)
    of = [base[n] for n in ("Knight_EV1", "KnightHero", "Skeleton_EV1", "Golemite")]
    assert of == ["Knight", "Knight", "Skeleton", "Golemite"]
