"""THE 16.635 TABLE IS THE 2026-10-19 ONE WITH THE 16.635 CLIENT'S CHANGES, AND NOTHING ELSE.

data/derived/cards-160635007-20261103.json (tools/extract_cards.py --vintage 160635007-20261103: build 160635007, the
2026-11-03 Play update, content 16.635.8) against data/derived/cards-160402017-20261019.json (content 16.402.22). The
new client moves no card's numbers. What differs is how a few mechanics are written: the hero buttons and the Golden
Knight's are refunded until their ability is delivered (RefundUntilDelivered, in place of a 50 ms RefundWindow), the
Little Prince's guard charge leaves out the dash-immune, the Evo Battle Ram's push damage is flagged NoCounter, the Evo
Mega Knight stands while its uppercut runs and its root lets a pull move the victim, the Hero Electro Wizard's surge
stuns 600 ms and no longer stands, the Evo Electro Giant's pulse is back on CommonAreaDamageFilter (it takes a Clone
copy again), the Evo Cannon's and Evo Firecracker's damage buffs stack by cast (CastIdSpecificBuff), and an Evo
Skeletons copy takes no duplication. The Evo Giant's unit and rage areas are new rows. The November table appends
the Giant and Mirror evolutions in that order. The tests pin both clients' values so a change to the table reader
cannot move another record unnoticed.

The 2026-10-19 table is no longer committed (its cards.CARD_TABLE arm was removed in RoyaleSim 0.1.65), so the three
diffs skip where it is absent, a clone and CI included. What runs everywhere, on committed tables only: every 16.635
value they name is the 16.635 table's own (a None one absent from it), the added records and forms are there, and its
catalogue is the 16.402 client's install-time table's (data/derived/cards-160402017.json), card for card in order.
"""

import json
import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
DERIVED = ROOT / "data" / "derived"
OLD, NEW = "cards-160402017-20261019.json", "cards-160635007-20261103.json"

REFUND = {"ability/refund_until_delivered": (None, True), "ability/refund_window_ms": (50, None)}
SURGE_STUN = "list_columns/AttackSequenceList[{}]/CustomBuffOnDamageTime"
CAST = (None, True)

#: card -> {field path: (2026-10-19 value, 16.635 value)}: the values the extractor writes in `cards`.
CARDS = {
    "GoldenKnight": REFUND,
    "LittlePrince": {"ability/effect/hit_filter_dash_immune": (None, True)},
}
#: evolution or hero form -> {field path: (2026-10-19 value, 16.635 value)}.
FORMS = {
    "BattleRam_EV1": {"evo_ram/push/damage_flags": (None, "NoCounter")},
    # CommonAreaDamageFilterNoClones is gone from game_object_filters.toml
    "ElectroGiant_EV1": {
        "evo_delevel_pulse/filter/filter_clones": (True, None),
        "evo_delevel_pulse/filter/name": ("CommonAreaDamageFilterNoClones", "CommonAreaDamageFilter"),
    },
    "MegaKnight_EV1": {
        "evo_uppercut/root_tags": (None, "NO_MOVE_ALLOW_ATTRACT"),
        "evo_uppercut/uppercut_tags": (None, "NO_ATTACK,NO_MOVE_ALLOW_ATTRACT"),
    },
    "Balloon_hero": REFUND,
    "ElectroWizard_hero": {
        "ability/effect/entry_stand_ms": (150, None),
        "ability/effect/stun_ms": (None, 600),
        **{f"tables/units/{u}/{SURGE_STUN.format(i)}": (None, 600)
           for u in ("ElectroWizardHero", "ElectroWizardHero_Surge") for i in (1, 2)},
    },
    "Giant_hero": REFUND,
    "IceWizard_hero": REFUND,
    "Valkyrie_hero": REFUND,
}
#: section -> (records added, {record: {field path: (2026-10-19 value, 16.635 value)}}).
RECORDS = {
    "units": (["Giant_EV1"], {}),
    "projectiles": ([], {"Cannon_EV1_barrage_projectile": {"target_buff/cast_id_specific": CAST}}),
    "area_effect_objects": (
        ["GiantEvoRage1", "GiantEvoRage2", "GiantEvoRage3", "GiantEvoRage4", "GiantEvoRageBase"],
        {"FirecrackerFireworksBig_EV1": {"buff/cast_id_specific": CAST},
         "FirecrackerFireworksSmall_EV1": {"buff/cast_id_specific": CAST}},
    ),
    "buffs": ([], {"Cannon_EV1_barrage_damage_buff": {"cast_id_specific": CAST},
                   "FirecrackerFireworks_EV1": {"cast_id_specific": CAST},
                   "SkeletonDuplication_EV1": {"not_cloned": CAST}}),
}


def load(name: str) -> dict:
    p = DERIVED / name
    if not p.exists():
        pytest.skip(
            f"SKIPPED, NOT PASSED: {p.relative_to(ROOT)} is absent. The 2026-10-19 table is no longer committed (its "
            "cards.CARD_TABLE arm was removed in RoyaleSim 0.1.65); tools/extract_cards.py --vintage "
            "160402017-20261019 makes it where the client's pack is, and a clone never has that pack.")
    return json.loads(p.read_text(encoding="utf-8"))


def committed(name: str) -> dict:
    """A table this repository commits: its absence is a broken checkout, not a skip."""
    return json.loads((DERIVED / name).read_text(encoding="utf-8"))


#: A path segment naming a list element, as `diff` writes it: key[name] or key[index].
ELEMENT = re.compile(r"(.+)\[(.+)\]")


def value_at(record, path: str):
    """The leaf at `path`, named as `diff` names it (a list element by its `name`, else by its index), or None where the
    record has none: the inverse of `diff`'s naming, so its pins can be read off one table alone."""
    x = record
    for seg in path.split("/"):
        m = ELEMENT.fullmatch(seg)
        key, label = (m.group(1), m.group(2)) if m else (seg, None)
        if not isinstance(x, dict):
            return None
        x = x.get(key)
        if label is not None:
            if not isinstance(x, list):
                return None
            named = [e for e in x if isinstance(e, dict) and e.get("name") == label]
            if named:
                x = named[0]
            elif label.isdigit() and int(label) < len(x):
                x = x[int(label)]
            else:
                return None
    return x


def diff(x, y, path: str, out: dict) -> None:
    """Every leaf that differs, as path -> (x, y). A list element is named by its `name`, else by its index."""
    if isinstance(x, dict) and isinstance(y, dict):
        for k in sorted(set(x) | set(y)):
            diff(x.get(k), y.get(k), f"{path}/{k}" if path else k, out)
    elif isinstance(x, list) and isinstance(y, list) and len(x) == len(y):
        for i, (p, q) in enumerate(zip(x, y, strict=True)):
            label = p.get("name", i) if isinstance(p, dict) else i
            diff(p, q, f"{path}[{label}]", out)
    elif x != y:
        out[path] = (x, y)


def changes(a: dict, b: dict) -> dict:
    d: dict = {}
    diff(a, b, "", d)
    return d


def test_the_cards_differ_by_the_clients_changes_alone():
    old, new = load(OLD), load(NEW)
    assert [c["name"] for c in old["cards"]] == [c["name"] for c in new["cards"]], "the same catalogue"
    got = {a["name"]: changes(a, b) for a, b in zip(old["cards"], new["cards"], strict=True)}
    assert {n: d for n, d in got.items() if d} == CARDS


def test_the_evolutions_and_hero_forms_differ_by_the_clients_changes_alone():
    old, new = load(OLD), load(NEW)
    got = {}
    for sec, added in (("evolutions", ["Giant_EV1", "Mirror_EV1"]), ("hero_forms", [])):
        a = {e["name"]: e for e in old[sec]}
        b = {e["name"]: e for e in new[sec]}
        assert [e["name"] for e in new[sec]] == [e["name"] for e in old[sec]] + added, (
            f"{sec}: November appends only its newly supported forms")
        for n in sorted(a):
            d = changes(a[n], b[n])
            if d:
                got[n] = d
    assert got == FORMS


def test_the_records_differ_by_the_clients_changes_alone():
    old, new = load(OLD), load(NEW)
    got = {}
    for sec in RECORDS:
        a, b = old[sec], new[sec]
        assert not set(a) - set(b), f"{sec}: nothing removed"
        changed = {n: changes(a[n], b[n]) for n in sorted(set(a) & set(b))}
        got[sec] = (sorted(set(b) - set(a)), {n: d for n, d in changed.items() if d})
    assert got == RECORDS
    assert changes(old["globals"], new["globals"]) == {"MIRROR_EVO_LEVEL_OFFSET": (None, 1)}


def test_the_16635_table_carries_the_clients_changes():
    """ON THE COMMITTED 16.635 TABLE ALONE: every 16.635-side value CARDS, FORMS and RECORDS name is the table's own, a
    None one absent from it; the records the client added are there, the November evolutions are the last two, and the
    one global it added is 1."""
    new = committed(NEW)
    cards = {c["name"]: c for c in new["cards"]}
    forms = {e["name"]: e for sec in ("evolutions", "hero_forms") for e in new[sec]}
    got, want = {}, {}
    for by_name, pins in ((cards, CARDS), (forms, FORMS)):
        for name, fields in pins.items():
            for path, (_, value) in fields.items():
                got[(name, path)], want[(name, path)] = value_at(by_name[name], path), value
    for sec, (added, changed) in RECORDS.items():
        assert [n for n in added if n not in new[sec]] == [], f"{sec}: an added record is missing"
        for name, fields in changed.items():
            for path, (_, value) in fields.items():
                got[(name, path)], want[(name, path)] = value_at(new[sec][name], path), value
    assert got == want
    assert len(want) >= 20, "the pins read nothing"
    assert [e["name"] for e in new["evolutions"]][-2:] == ["Giant_EV1", "Mirror_EV1"]
    assert new["globals"]["MIRROR_EVO_LEVEL_OFFSET"] == 1


def test_the_16635_table_keeps_the_install_time_catalogue():
    """CARD IDS DO NOT MOVE: the 16.635 table's cards are the 16.402 client's install-time table's (both committed),
    the same names in the same order."""
    old, new = committed("cards-160402017.json"), committed(NEW)
    assert [c["name"] for c in new["cards"]] == [c["name"] for c in old["cards"]]


def test_the_path_reader_is_the_diffs_naming():
    """`value_at` reads back every leaf `diff` names, by name, by index and nested, and None where there is none."""
    a = {"l": [{"name": "p", "x": 1}, {"x": 2}], "t": {"u": {"k": [{"x": 5}, {"x": 6}]}}}
    b = {"l": [{"name": "p", "x": 3}, {"x": 4}], "t": {"u": {"k": [{"x": 5}, {"x": 7}]}}, "n": 9}
    d = changes(a, b)
    assert d == {"l[p]/x": (1, 3), "l[1]/x": (2, 4), "t/u/k[1]/x": (6, 7), "n": (None, 9)}
    assert {path: (value_at(a, path), value_at(b, path)) for path in d} == d
    assert value_at(a, "l[q]/x") is None
    assert value_at(a, "l[5]/x") is None


def test_the_diff_names_an_unnamed_entry_by_its_index():
    """The helper the pins above rest on: an entry without a name is told apart by its place, so a change to the
    first attack entry cannot pass for one to the second."""
    a = {"l": [{"x": 1}, {"x": 2}]}
    b = {"l": [{"x": 1}, {"x": 3}]}
    assert changes(a, b) == {"l[1]/x": (2, 3)}
