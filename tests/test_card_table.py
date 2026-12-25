"""THE CARD TABLE A BATTLE RUNS, from Python (calibration cards.CARD_TABLE; `Battle.card_table`).

Option B moves the engine's card tables to the current client: since RoyaleSim 0.1.65 the ledger ships the 16.635
client's, and a caller picks another by overriding the key. Pinned: the default is the 16.635 table and
`card_table_source` names it; the override builds every battle of the object on its table, whose values are its own
(the Royal Ghost's hitpoints at level 11); a name the key does not list is refused; and `Battle.card_table_fnv1a64` is
the hash of the very table text the battle read.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

royalesim = pytest.importorskip("royalesim")

KEY = "cards.CARD_TABLE"
SLOTS = [[0, 1, 2], [0, 1, 2]]


def battle(table: str | None) -> object:
    over = None if table is None else {KEY: json.dumps(table)}
    return royalesim.Battle(["Ghost", "Knight"], SLOTS, calibration_overrides=over)


def ghost_hp(b) -> int:
    rows = b.unit_hitpoints(0, 11)
    assert rows[0][0] == "own", rows
    return rows[0][2]


def test_the_default_table_is_16635():
    assert battle(None).card_table() == "cards-160635007-20261103.3"
    assert battle("client160635007_20261103").card_table() == "cards-160635007-20261103.3"
    assert battle("client15535").card_table() == "cards-15535.1"
    assert ghost_hp(battle(None)) != ghost_hp(battle("client15535")), "the 16.635 table's own Royal Ghost"


def test_the_card_table_source_names_the_default_table():
    """`card_table_source()` names the table a Battle with no override runs: its file under the build checkout's
    data/derived/ in a checkout build, else the copy compiled in."""
    source = royalesim.card_table_source()
    if getattr(royalesim, "BUILD_DATA_DIR", None) is None:
        assert source == "embedded", source
    else:
        assert source.startswith("file:"), source
        assert source.endswith("cards-160635007-20261103.json"), source


def test_reset_equips_chef_for_just_one_side_and_preserves_equipment_on_restore():
    over = {KEY: json.dumps("client160635007_20261103")}
    b = royalesim.Battle(["Ghost", "Knight", "Fireball"], SLOTS, calibration_overrides=over)
    decks = [[0, 1] * 4, [2, 1, 0, 1, 0, 1, 0, 1]]
    b.reset(3, decks, 0, 0, [5000, 5000], None, [], tower_troops=["ChefTower", None],
            tower_levels=[11, 11], king_levels=[13, None])
    state = json.loads(b.state_json())
    types = json.loads(b.unit_types_json())
    fields = royalesim.ENTITY_FIELDS
    towers = [dict(zip(fields, row, strict=True)) for row in state["entities"]]
    flanks = [t for t in towers if t["tower_slot"] in (1, 2)]
    assert [(t["team"], types[t["unit_type"]]) for t in flanks if t["team"] == 0] == [(0, "ChefTower")] * 2
    assert [(t["team"], types[t["unit_type"]]) for t in flanks if t["team"] == 1] == [(1, "PrincessTower")] * 2
    blue, red = state["players"]
    assert blue["tower_max_hp"][0] > red["tower_max_hp"][0]
    assert blue["tower_max_hp"][1] < red["tower_max_hp"][1]
    blob, fingerprint = b.save(), b.state_hash()
    b.reset(5, decks, 0, 0, None, None, [])
    b.load(blob)
    assert b.state_hash() == fingerprint
    with pytest.raises(ValueError, match="Knight"):
        b.reset(3, decks, 0, 0, None, None, [], tower_troops=["Knight", None])
    hp = [list(blue["tower_hp"]), list(red["tower_hp"])]
    hp[0][:2] = [1, 0]
    b.reset(3, decks, 0, 100, [5000, 5000], hp, [], tower_troops=["ChefTower", None],
            tower_levels=[11, 11], king_levels=[13, None])
    sub = royalesim.SUBTILE_PER_MILLITILE
    assert b.step([(1, 0, 9000 * sub, 3000 * sub)], 100)[0][1] == 0
    fallen = json.loads(b.state_json())["players"][0]
    assert fallen["tower_hp"][:2] == [0, 0]
    assert fallen["tower_max_hp"] == blue["tower_max_hp"]
    blob = b.save()
    b.reset(5, decks, 0, 0, None, None, [])
    b.load(blob)
    restored = json.loads(b.state_json())["players"][0]
    assert restored["tower_hp"][:2] == [0, 0]
    assert restored["tower_max_hp"] == blue["tower_max_hp"]



@pytest.mark.parametrize(("king", "message"), [(0, "invalid tower level 0"), (999, "has no level 999")])
def test_reset_refuses_a_king_level_off_its_ladder(king, message):
    b = battle("client160635007_20261103")
    decks = [[0, 1] * 4] * 2
    with pytest.raises(ValueError, match=message):
        b.reset(3, decks, 0, 100, None, None, [], king_levels=[king, None])

@pytest.mark.parametrize(("field", "value", "message"), [
    ("tower_troops", ["Missing", None], "tower troop Missing"),
    ("tower_troops", ["Knight", None], "tower troop Knight"),
    ("king_level", [0, None], "invalid tower level 0"),
    ("king_level", [999, None], "has no level 999"),
])
def test_snapshot_refuses_invalid_tower_equipment_and_king_level(field, value, message):
    b = battle("client160635007_20261103")
    decks = [[0, 1] * 4] * 2
    b.reset(3, decks, 0, 100, None, None, [], tower_troops=["ChefTower", None], king_levels=[13, None])
    original = b.save()
    corrupt = json.loads(original)
    corrupt[field] = value
    with pytest.raises(ValueError, match=message):
        b.load(json.dumps(corrupt).encode())
    assert b.save() == original


def test_mirror_evolution_in_extra_state_and_at_the_play():
    b = royalesim.Battle(None, SLOTS, calibration_overrides={KEY: json.dumps("client160635007_20261103")})
    rows = json.loads(b.catalogue_json())
    ids = {r[0]: i for i, r in enumerate(rows)}
    names = ["Knight", "Archer", "Giant", "Musketeer", "Mirror", "Valkyrie", "HogRider", "Minions"]
    deck = [ids[n] for n in names]
    b.reset(9, [deck, deck], 0, 100, [10000, 10000], None, [], forms=[[0, 0, 0, 0, 1, 0, 0, 0], []],
            evo_counts=[[0, 0, 0, 0, 2, 0, 0, 0], []])

    def play(slot):
        sub = royalesim.SUBTILE_PER_MILLITILE
        return b.step([(0, slot, 9000 * sub, 10000 * sub)], 1)[0]

    assert play(0)[1] == 0
    blue = json.loads(b.state_json(extra=True))["players"][0]
    assert blue["hand"][0] == ids["Mirror"]
    assert blue["hand_plays"][0] == ["Knight_EV1", 1]
    assert blue["queue"][0] == blue["next_card"]
    assert play(0)[1] == 0
    assert json.loads(b.state_json())["players"][0]["evo"] == [[ids["Mirror"], 0, 0, 2]]


def test_chef_levels_its_own_troop_and_the_button_points_to_its_hero():
    b = royalesim.Battle(None, SLOTS, level=11, tower_level=11,
                         calibration_overrides={KEY: json.dumps("client160635007_20261103")})
    ids = {row[0]: i for i, row in enumerate(json.loads(b.catalogue_json()))}
    deck = [ids[n] for n in ("Golem", "MiniPekka", "Knight", "Fireball", "Archer", "Musketeer", "Arrows", "Skeletons")]
    b.reset(2, [deck, deck], 0, 0, [10000, 10000], None, [], tower_troops=["ChefTower", None],
            forms=[[0, 2, 0, 0, 0, 0, 0, 0], []])
    b.step([], 660)
    sub = royalesim.SUBTILE_PER_MILLITILE
    assert [row[1] for row in b.step([(0, 0, 3500*sub, 3500*sub), (1, 0, 14500*sub, 28500*sub)], 65)] == [0, 0]
    fields = royalesim.ENTITY_FIELDS + royalesim.ENTITY_EXTRA_FIELDS
    def units(state):
        return [dict(zip(fields, row, strict=True)) for row in state["entities"]]

    state = json.loads(b.state_json(extra=True))
    assert {u["team"]: u["level"] for u in units(state) if u["card_id"] == ids["Golem"]} == {0: 12, 1: 11}
    b.step([], 110)
    assert b.step([(0, 1, 3500*sub, 4500*sub)], 30)[0][1] == 0
    state = json.loads(b.state_json(extra=True))
    hero, = [u for u in units(state) if u["card_id"] == ids["MiniPekka"] and u["team"] == 0]
    owner = state["players"][0]
    assert owner["ability_uids"] == [hero["uid"]]
    ready, _, cost, _, _ = owner["abilities"][0]
    assert ready
    assert b.step([(0, royalesim.HAND_SIZE, 0, 0)], 0)[0][1] == 0
    assert json.loads(b.state_json())["players"][0]["elixir_milli"] == owner["elixir_milli"] - cost * 1000


def test_the_override_runs_the_15535_table():
    old, new = battle("client15535"), battle(None)
    assert old.card_table() == "cards-15535.1"
    assert ghost_hp(new) != ghost_hp(old), "the 15.535.29 table's own Royal Ghost (473 base, 450 on 16.635)"
    old.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    for _ in range(20):
        old.step([], 1)


@pytest.mark.parametrize("table", ["client160402017_20261006", "client160402017_20261019"])
def test_a_removed_table_is_refused_saying_why(table):
    """The 16.402 client's tables with its 2026-10-06 and 2026-10-19 content updates were removed in RoyaleSim 0.1.65:
    an override naming one raises a ValueError that names it, the release and the current client's table."""
    with pytest.raises(ValueError, match=r"removed in RoyaleSim 0\.1\.65") as e:
        battle(table)
    assert table in str(e.value), str(e.value)
    assert "client160635007_20261103" in str(e.value), str(e.value)
    assert not hasattr(royalesim, "EMBEDDED_CARDS_160402017_JSON"), "the 2026-10-06 table's compiled-in copy"
    assert not hasattr(royalesim, "EMBEDDED_CARDS_160402017_20261019_JSON"), "the 2026-10-19 table's compiled-in copy"


def test_a_saved_battle_that_ran_a_removed_table_is_refused_saying_why():
    b = battle(None)
    b.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    blob = json.loads(b.save())
    blob["calib"]["card_table"] = "Client160402017"
    with pytest.raises(ValueError, match=r"client160402017_20261006.*removed in RoyaleSim 0\.1\.65") as e:
        b.load(json.dumps(blob).encode())
    assert "client160635007_20261103" in str(e.value), str(e.value)
    assert "make the save again" in str(e.value), "a save's refusal gives the remedy a save has"
    assert "name it instead" not in str(e.value), "an override's advice, which a save cannot take"


def test_a_save_made_on_another_table_is_refused_naming_both_and_the_remedy():
    """A SAVE IS RESTORED ON THE TABLE IT RAN (py.rs `Battle.load`, `table_mismatch`). A save made by RoyaleSim 0.1.64
    or older with no table chosen ran the 15.535.29 table, the default then, as does one made since on client15535. In a
    default Battle (the 16.635 table since 0.1.65) it is refused with a ValueError naming both tables and the override
    that loads it, not the generic "different card data"; a Battle built with that override restores it exactly. A save
    made before the key was saved (no card_table in its calibration) ran the same table and is refused the same way."""
    old = battle("client15535")
    old.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    old.step([], 20)
    blob, h = old.save(), old.state_hash()
    remedy = 'calibration_overrides={"cards.CARD_TABLE": "\\"client15535\\""}'
    pre_key = json.loads(blob)
    del pre_key["calib"]["card_table"]
    for saved in (blob, json.dumps(pre_key).encode()):
        with pytest.raises(ValueError, match="card table client15535") as e:
            battle(None).load(saved)
        msg = str(e.value)
        for want in ("card table client15535 (cards-15535.1)", "client160635007_20261103 (cards-160635007-20261103.3)",
                     "RoyaleSim 0.1.64 or older", remedy):
            assert want in msg, (want, msg)
        assert "different card data" not in msg, msg
    again = battle("client15535")
    again.load(blob)
    assert again.state_hash() == h, "the Battle the remedy builds restores the save"
    # the other way round: a 16.635 save in a 15.535.29 Battle names the 16.635 table's override
    new = battle(None)
    new.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    with pytest.raises(ValueError, match=r'"cards\.CARD_TABLE": "\\"client160635007_20261103\\""'):
        battle("client15535").load(new.save())


def test_a_save_its_own_table_refuses_too_names_no_override():
    """A save whose card data its own table no longer carries (one made by an older release: RoyaleSim 0.1.63's, before
    0.1.64's volley columns) is refused on that table too, so the override would only lead to a second refusal: the
    message names both tables and that refusal ("different card data ... make it again"), and no override."""
    old = battle("client15535")
    old.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    blob = json.loads(old.save())
    blob["cards_fingerprint"] = (blob["cards_fingerprint"] + 1) % 2**64
    stale = json.dumps(blob).encode()
    with pytest.raises(ValueError, match="different card data") as there:
        battle("client15535").load(stale)
    with pytest.raises(ValueError, match="card table client15535") as e:
        battle(None).load(stale)
    msg = str(e.value)
    assert "client160635007_20261103 (cards-160635007-20261103.3)" in msg, msg
    assert "refused too" in msg, msg
    assert str(there.value) in msg, "the refusal the save's own table gives"
    assert "calibration_overrides" not in msg, "no override, which would only be refused again"


#: THE CARD DATA A SAVE IS CHECKED AGAINST (state.rs `cards_fingerprint`, a save's "cards_fingerprint"), on each table
#: whose data RoyaleSim 0.1.70 did not move: the value a RoyaleSim 0.1.69 save on it carries. A table that loads the
#: Hero Ice Wizard's form (16.635, 16.402) prints its after-slow bare, as 0.1.69 did, although it became optional.
SAVE_FINGERPRINTS_0_1_69 = {
    "client160635007_20261103": 1487168419724964973,
    "client160402017": 14557117196513522412,
    "client15535": 7960721106485986216,
}
#: The two 17.456 tables' values in RoyaleSim 0.1.69, on content 17.456.261209; 0.1.70 carries 17.456.261210.
SAVE_FINGERPRINTS_0_1_69_MOVED = {
    "client172612006": 14838828054821998396,
    "client172612006_20261207": 15184974362855613590,
}


def fingerprint(table: str | None) -> int:
    b = battle(table)
    b.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    return json.loads(b.save())["cards_fingerprint"]


@pytest.mark.parametrize("table", [*SAVE_FINGERPRINTS_0_1_69, None])
def test_a_0_1_69_save_still_loads_where_the_table_did_not_move(table):
    """A save made by RoyaleSim 0.1.69 on the 16.635 default table, the 16.402 one or the 15.535.29 one carries the card
    data this release checks it against (CHANGELOG 0.1.70); only the 17.456 tables', whose content moved, differ."""
    assert fingerprint(table) == SAVE_FINGERPRINTS_0_1_69[table or "client160635007_20261103"]


@pytest.mark.parametrize("table", sorted(SAVE_FINGERPRINTS_0_1_69_MOVED))
def test_a_0_1_69_save_on_a_17456_table_is_refused(table):
    over = {"client172612006": "17.456", "client172612006_20261207": "17.456-20261207"}[table]
    b = royalesim.Battle(["Ghost", "Knight"], SLOTS, calibration_overrides=royalesim.client_arms(over))
    b.reset(0, [[0] * 8, [1] * 8], 0, 200, [10_000, 10_000], None, [])
    blob = json.loads(b.save())
    assert blob["cards_fingerprint"] != SAVE_FINGERPRINTS_0_1_69_MOVED[table]
    blob["cards_fingerprint"] = SAVE_FINGERPRINTS_0_1_69_MOVED[table]
    with pytest.raises(ValueError, match="different card data"):
        royalesim.Battle(["Ghost", "Knight"], SLOTS, calibration_overrides=royalesim.client_arms(over)).load(
            json.dumps(blob).encode())


def test_a_table_the_key_does_not_list_is_refused():
    with pytest.raises(ValueError, match=r"client9999|CARD_TABLE"):
        battle("client9999")


def test_the_default_table_keeps_every_card_id():
    """CARD IDS ARE FIXED, APPEND ONLY (option B): the default catalogue's ids (`card_names` None, the positions every
    caller reads) name the same cards on the shipped 16.635 table as on the 15.535.29 one. The engine refuses two event
    cards of the newer table (the Super Hog Rider, GlobalLightning), which CATALOGUE_ORDER lists last, so its catalogue
    is the older one's less those two at its end; a card either table adds may only come after them."""
    def names(table: str | None) -> list[str]:
        over = None if table is None else {KEY: json.dumps(table)}
        b = royalesim.Battle(None, SLOTS, calibration_overrides=over)
        return [row[0] for row in json.loads(b.catalogue_json())]

    old, new = names("client15535"), names(None)
    assert len(new) > 100, len(new)
    assert old[len(new) :] == ["SuperHogRider", "GlobalLightning"], old[len(new) :]
    assert new == old[: len(new)], [(i, a, b) for i, (a, b) in enumerate(zip(old, new, strict=False)) if a != b][:5]


def fnv1a64(data: bytes) -> str:
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) % 2**64
    return f"{h:016x}"


def read_text(file_name: str, embedded: str) -> str:
    """The text the engine reads for a table (card.rs `CardDb::table_text`): the build checkout's file where a checkout
    build has it, else the copy compiled in."""
    data_dir = getattr(royalesim, "BUILD_DATA_DIR", None)
    if data_dir is not None:
        path = Path(data_dir) / "derived" / file_name
        if path.exists():
            return path.read_text(encoding="utf-8")
    return getattr(royalesim, embedded)


@pytest.mark.parametrize(
    ("table", "file_name", "embedded"),
    [
        (None, "cards-160635007-20261103.json", "EMBEDDED_CARDS_160635007_20261103_JSON"),
        ("client15535", "cards.json", "EMBEDDED_CARDS_JSON"),
        ("client160635007_20261103", "cards-160635007-20261103.json", "EMBEDDED_CARDS_160635007_20261103_JSON"),
        ("client172612006", "cards-172612006.json", "EMBEDDED_CARDS_172612006_JSON"),
        ("client172612006_20261207", "cards-172612006-20261207.json", "EMBEDDED_CARDS_172612006_20261207_JSON"),
    ],
)
def test_the_battle_hashes_the_table_it_read(table, file_name, embedded):
    """THE STAMP IS OF THE TABLE THE BATTLE LOADED (py.rs `Battle.card_table_fnv1a64`): the default's (the 16.635
    table) or an override's, not the 15.535.29 one every battle was stamped with before (RoyaleGym's card-table stamp
    reads this name)."""
    got = battle(table).card_table_fnv1a64()
    assert got == fnv1a64(read_text(file_name, embedded).encode("utf-8")), (table, got)
    assert len(got) == 16, got
    int(got, 16)


def test_two_tables_hash_apart():
    assert battle(None).card_table_fnv1a64() != battle("client15535").card_table_fnv1a64()


def test_the_override_runs_the_16635_table():
    """The 16.635 client (build 160635007, content 16.635.8), named: the default's own table, catalogue and stamp."""
    new = battle("client160635007_20261103")
    assert new.card_table() == "cards-160635007-20261103.3"
    assert new.card_table_fnv1a64() == battle(None).card_table_fnv1a64()

    def names(table: str | None) -> list[str]:
        over = None if table is None else {KEY: json.dumps(table)}
        b = royalesim.Battle(None, SLOTS, calibration_overrides=over)
        return [row[0] for row in json.loads(b.catalogue_json())]

    assert names("client160635007_20261103") == names(None), "card ids are fixed, append only"


@pytest.mark.parametrize(
    ("over", "file_name", "embedded", "count"),
    [
        (None, "cards-160635007-20261103.json", "EMBEDDED_CARDS_160635007_20261103_JSON", 45),
        ("17.456", "cards-172612006.json", "EMBEDDED_CARDS_172612006_JSON", 45),
        # The Season 90 table adds the Evo Archer Queen (tools/extract_cards.py EVOLUTIONS_SEASON90_ONLY).
        ("17.456-20261207", "cards-172612006-20261207.json", "EMBEDDED_CARDS_172612006_20261207_JSON", 46),
    ],
)
def test_every_evolution_of_the_table_loads(over, file_name, embedded, count):
    """EVERY EVOLVED FORM OF A COMPILED TABLE LOADS: each card's catalogue evo_cycle is the evo_cycles of the table's
    evolution row for it, and 0 where it has none. On the 17.456 table the Evo Lumberjack's ghost lists IgnoreBuff Rage
    while the Barbarian King's BarbarianKing_Rage_Buff (Base Rage) carries the Rage's columns: each row keeps a buff of
    its own, so the form loads there too, and a battle resets with it."""
    o = None if over is None else royalesim.client_arms(over)
    b = royalesim.Battle(None, SLOTS, calibration_overrides=o)
    rows = json.loads(b.catalogue_json())
    cycle = royalesim.CATALOGUE_FIELDS.index("evo_cycle")
    want = {e["form_of"]: e["evo_cycles"] for e in json.loads(read_text(file_name, embedded))["evolutions"]}
    assert len(want) == count, len(want)
    assert {r[0]: r[cycle] for r in rows if r[cycle]} == want
    ids = {r[0]: i for i, r in enumerate(rows)}
    names = ["RageBarbarian", "Knight", "Archer", "Giant", "Musketeer", "Valkyrie", "HogRider", "Minions"]
    deck = [ids[n] for n in names]
    b.reset(9, [deck, deck], 0, 100, [10000, 10000], None, [], forms=[[1, 0, 0, 0, 0, 0, 0, 0], []])


#: The arms measured on client 17.456 that both of its setups run (RoyaleSim 0.1.69 and 0.1.71 to 0.1.76);
#: tests/test_client_arms.py pins them one by one.
MEASURED_17456 = {k: json.dumps(v) for k, v in {
    "combat.LOST_TARGET_SHOT": "client172612006_kept_point",
    "combat.STRAIGHT_SHOT_RANGE_END": "client172612006_spark_aim_tested",
    "spells.BARRAGE_LANDING_PHASE": "client172612006_newborn_unseen",
    "spawner.SCHEDULED_UNIT_FIRST_UPDATE": "client172612006_start_of_tick",
    "combat.RETARGET_WAIT_WHILE_HELD": "client172612006_hold_first_at_loss",
    "actions.SUB_TICK_DELAY_ROUNDING": "client172612006_made_next_tick",
    "status.LEVEL_SET_HEAL_ORDER": "client172612006_rescale_then_heal",
    "targeting.PROJECTILE_HOLD_SCOPE": "client172612006_hit_started_buildings_too",
    "spawner.SPAWNED_FIRST_STEP": "client172612006_births_unseen",
    "combat.CAGE_CAPTIVE_DRAG": "client172612006_pull_centre",
    "combat.DASH_STAND_KNOCK": "client172612006_count_runs_homes",
    "spells.CAPTURE_ROLL_STRIKES": "client172612006_buffs_then_strikes",
    "spawner.LIFE_STATE_AIM_FILTER": "client172612006_acquirable",
    "spawner.DEATH_RING_DIRECTION": "client172612006_start_of_tick",
    "targeting.NEWBORN_FIRST_TARGET": "client16635_hit_order",
    "combat.TROOP_SPLASH_BUILDING_REACH": "client172612006_square_strict",
    "combat.HIT_STARTED_FLAG": "client172612006_cleared_by_hit",
    "targeting.SIGHT_CLIP_BEHIND": "client172612006_buildings_too",
    "hide.DRILL_PENDING_LINE": "client172612006_pending_damage_too",
    "status.ARC_PULL_CLOCK": "client172612006_first_step_on_start",
    "status.ARC_PULL_LANDING": "client172612006_even_ring_by_claim",
    "collision.ARC_PULL_CONTACT": "client172612006_out_through_landing_plus_1",
    "targeting.KEEP_TARGET_CAST_SEARCH": "client172612006_no_search",
    "formation.EXPLICIT_OFFSETS_FRAME": "client172612006_left_lane_x_mirror_both_seats",
    "status.SQUAD_MEMBER_CAST": "client172612006_next_tick",
    "spells.ATTACHED_AREA_TIMING": "client172612006_every_tick_too",
    "combat.SIEGE_ENTRY_PICK": "client172612006_again_on_new_target",
    "status.LEVEL_SET_PHASE": "client16635_after_hits",
    "status.DAMAGE_MULTIPLIER_LAST_TICK": "client172612006_off",
    "combat.SURGE_END_WITHOUT_RECOVERY": "client172612006_swing_kept",
    "combat.WARP_WALK_STEP": "client172612006_ordinary_walk",
    "combat.WARP_RETURN_FREE": "client172612006_ordinary_walk",
    "combat.WARP_RETURN_START": "client172612006_tick_later",
    "formation.LINE_SIDE_MARGIN": "client172612006_row_margin",
    "knockback.CREATION_KNOCK_BODY": "client172612006_knocked_point",
    "spells.AREA_SPAWNED_AREA_START": "client172612006_life_from_next_tick",
    "pathfinding.REPLAN_DROP_SEGMENT": "client172612006_frozen_at_plan",
    "spawner.FIRST_STEP_DYING_CONTACT": "client16635_hit_order",
    "spawner.LIFE_STATE_AIM_ON_HOLD": "client172612006_lost",
    "movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE": "client172612006_from_surface_plus_2",
    "movement.SPAWN_PATHFIND_SURFACE_FACING": "client172612006_faces_forward",
    "collision.STUNNED_DASHER_AVOIDANCE": "client172612006_scans_from_second_held_tick",
    "movement.PUSHED_JUMP_GOAL": "client172612006_landing_cell",
    "combat.TIMED_JUMP_KNOCK": "client172612006_jump_waits",
    "combat.TIMED_JUMP_ARRIVAL": "client172612006_steps_on",
    "spawner.SPECTRALS_AFTER_GENERAL": "client172612006_with_him",
    "targeting.REHIDE_CANCEL_CLOCK": "client172612006_from_cancel",
    "status.BUFF_DEATH_SPAWN_KAMIKAZE": "client16635_deleted_at_hit",
    "status.WARP_BACK_LANDING": "client16402_nearest_bank_half_row",
    "spawner.EVO_COPY_COUNT": "client172612006_after_hit_tick",
    "spawner.HIT_HOLD_START": "client172612006_hold_from_next_tick",
    "spells.GHOST_PAIR_AREA_BIRTH": "client172612006_unseen_on_birth_tick",
    "spawner.ICE_KILL_ON_FIND": "client172612006_kill_replaces_find",
    "combat.WARP_HIDING": "client172612006_hidden_to_arrival",
    "transform.SWITCH_AVOIDANCE_OFFSET": "client172612006_kept_decaying",
    "combat.SPIN_DEAD_TARGET_STEP": "client172612006_route_kept",
    "spells.CAPTURE_DRAG": "client172612006_eased_from_last_point",
    "combat.CHAIN_HOP_SPECTRAL": "client172612006_takes_spectral",
    "hide.HIDING_DAMAGE_WINDOW": "client172612006_hide_time_buffs_land",
    "spawner.FLAG_WATER_POINT": "client172612006_first_dry_tile_row",
    "knockback.DEATH_SLIDE_KNOCK": "client172612006_slide_count_kept",
    "collision.SELF_PULL_BODY": "client172612006_pushes",
    "pathfinding.HELD_PRESS_ROUTE": "client172612006_replanned_goal_dropped",
    "charge.RAM_RECOIL_RUN_UP": "client172612006_recoil_steps_count",
    "combat.DASH_STAND_RETARGET": "client172612006_kept_within_reach_plus_1000",
    "hide.RING_ON_RISE": "client172612006_past_half_way_down",
    "status.RAGE_GHOST_LAPSE": "client172612006_body_reached",
    "combat.SIEGE_NEAR_START": "client172612006_past_target",
    "status.HIT_STUN_PRESS_START": "client172612006_before_the_hold",
    "combat.SPIN_GUARD_START": "client172612006_on_pick",
    "spells.REROLL_HIDE_WINDOW": "client172612006_hit_through_log_tick",
    "spells.REROLL_MOVE_PHASE": "client172612006_after_move",
}.items()}


def test_the_17456_client_runs_its_table_under_per_pulse():
    """THE 17.456 CLIENT (client_arms("17.456"): its table, client172612006, and status.BUFF_PULSE_AMOUNT = per_pulse,
    which its per-hit buffs need): the card ids of the 16.635 table with the Barbarian King appended; a battle resets
    under its arms and is refused on its table under the shipped pulse arm."""
    over = royalesim.client_arms("17.456")
    assert over == {KEY: json.dumps("client172612006"), "status.BUFF_PULSE_AMOUNT": json.dumps("per_pulse"),
                    **MEASURED_17456}

    def names(o: dict) -> list[str]:
        b = royalesim.Battle(None, SLOTS, calibration_overrides=o)
        return [row[0] for row in json.loads(b.catalogue_json())]

    new, old = names(over), names({KEY: json.dumps("client160635007_20261103")})
    assert new[: len(old)] == old, "card ids are fixed, append only"
    assert new[len(old):] == ["BarbarianKing"], new[len(old):]
    b = royalesim.Battle(None, SLOTS, calibration_overrides=over)
    assert b.card_table() == "cards-172612006.5"
    b.reset(1, [list(range(8)), list(range(8))], 0, 0, None, None, [])
    alone = royalesim.Battle(None, SLOTS, calibration_overrides={KEY: json.dumps("client172612006")})
    with pytest.raises(ValueError, match="per hit"):
        alone.reset(1, [list(range(8)), list(range(8))], 0, 0, None, None, [])


def test_the_17456_20261207_client_runs_its_table_under_per_pulse():
    """THE 17.456 CLIENT IN SEASON 90 (client_arms("17.456-20261207"): its table,
    client172612006_20261207, and per_pulse). Structure only, as the table is re-extracted from the real content: every
    card of the 17.456 table keeps its id, a card new to the content comes after them; a battle resets under its arms
    and is refused on its table under the shipped pulse arm; a save made on it restores in a Battle built with the same
    arms, and in another table's Battle is refused naming that remedy."""
    over = royalesim.client_arms("17.456-20261207")
    assert over == {KEY: json.dumps("client172612006_20261207"), "status.BUFF_PULSE_AMOUNT": json.dumps("per_pulse"),
                    **MEASURED_17456}

    def names(o: dict) -> list[str]:
        b = royalesim.Battle(None, SLOTS, calibration_overrides=o)
        return [row[0] for row in json.loads(b.catalogue_json())]

    new, old = names(over), names(royalesim.client_arms("17.456"))
    assert len(old) > 100, len(old)
    assert new[: len(old)] == old, "card ids are fixed, append only"
    b = royalesim.Battle(None, SLOTS, calibration_overrides=over)
    assert b.card_table() == "cards-172612006-20261207.3"
    assert royalesim.Battle(None, SLOTS, calibration_overrides=royalesim.client_arms("17.456")).card_table() == (
        "cards-172612006.5"), "the 17.456 arm keeps its own table"
    b.reset(1, [list(range(8)), list(range(8))], 0, 0, None, None, [])
    b.step([], 20)
    blob, h = b.save(), b.state_hash()
    again = royalesim.Battle(None, SLOTS, calibration_overrides=over)
    again.load(blob)
    assert again.state_hash() == h, "a save made on it restores on it"
    with pytest.raises(ValueError, match="card table client172612006_20261207") as e:
        battle(None).load(blob)
    assert 'calibration_overrides=royalesim.client_arms("17.456-20261207")' in str(e.value), str(e.value)
    alone = royalesim.Battle(None, SLOTS, calibration_overrides={KEY: json.dumps("client172612006_20261207")})
    with pytest.raises(ValueError, match="per hit"):
        alone.reset(1, [list(range(8)), list(range(8))], 0, 0, None, None, [])
