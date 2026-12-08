"""THE EVO ARCHER QUEEN AND THE EVOLVED CHAMPION'S SLOT, ON THE SEASON 90 TABLE ALONE (client_arms("17.456-20261207")).

The 17.456 client's 2026-12-07 Season 90 content releases the Evo Archer Queen (tools/extract_cards.py `squad_block`,
EVOLUTIONS_SEASON90_ONLY; data/derived/cards-172612006-20261207.json) and its install pack's globals.csv sets
EVO_CHAMPION_SLOT_TRANSFORM_ENABLED, read on that table alone (GLOBALS_SEASON90_ONLY). The deck rule it switches on
(state.rs `BattleState::try_new`, match.EVO_CHAMPION_SLOT = one_more_special, a hypothesis): beside an evolved champion
a deck holds at most one more special card, an evolution, a hero or a champion. Pinned:
  1. the derived table: the last evolution is ArcherQueen_EV1, its squad as the rows write it (her two Rangers, their
     free button, her own button's group) and the global; the 17.456 and 16.635 tables carry neither;
  2. accepted: [the Evo Queen, the Evo Skeletons]; [the Evo Queen] with the Golden Knight in the deck;
  3. refused, the error naming the global: [the Evo Queen, the Evo Skeletons, the Hero Knight]; [the Evo Queen, the Evo
     Skeletons] with the Golden Knight;
  4. unchanged: on the Season 90 table a deck without an evolved champion ([the Evo Skeletons, the Evo Knight, the Hero
     Musketeer]) is accepted; on the 17.456 and 16.635 tables the same deck is accepted and an Archer Queen marked
     form 1 is refused.
The plants that turn 2 to 4 red (evo_champion_slot_unchecked, evo_champion_slot_ungated) are named in
crates/royalesim/tests/evo_archer_queen.rs.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

DERIVED = Path(__file__).resolve().parent.parent / "data" / "derived"
SEASON90 = "17.456-20261207"
FILL = ["Arrows", "Minions", "Zap", "Fireball", "Valkyrie", "HogRider", "Giant", "Archer"]


def table(file_name: str) -> dict:
    return json.loads((DERIVED / file_name).read_text(encoding="utf-8"))


def test_the_season_90_table_carries_her_squad_and_the_global():
    doc = table("cards-172612006-20261207.json")
    evo = doc["evolutions"][-1]
    assert (evo["name"], evo["form_of"], evo["evo_cycles"], evo["elixir"]) == ("ArcherQueen_EV1", "ArcherQueen", 1, 5)
    members = [(m["character"], m["offset_x_milli"], m["offset_y_milli"]) for m in evo["summon_members"]]
    assert members == [("ArcherQueen_EV1", 0, 0), ("ArcherQueen_EV1_Ranger", -1200, 1600),
                       ("ArcherQueen_EV1_Ranger", 1200, 1600)]
    assert (evo["summon_deploy_delay_ms"], evo["summon_offsets_x_mirrored"]) == (100, True)
    sq = evo["evo_squad"]
    assert (sq["member"], sq["is_a_group"]) == ("ArcherQueen_EV1_Ranger", True)
    ma = sq["member_ability"]
    assert (ma["mana_cost"], ma["cooldown_ms"], ma["cast_ms"], ma["trigger_delay_ms"], ma["keep_current_target"],
            ma["time_ms"]) == (0, 0, 933, 200, True, 3500)
    assert ma["buff"]["name"] == "ArcherQueen_EV1_Ranger_Rapid"
    assert ma["buff"]["invisible"]
    a = evo["ability"]
    assert (a["mana_cost"], a["max_charges"], a["cooldown_ms"], a["cast_ms"], a["trigger_delay_ms"],
            a["refund_until_group_delivered"]) == (1, 1, None, 933, 50, True)
    e = a["effect"]
    assert (e["kind"], e["run_delay_ms"], e["buff_delay_ms"], e["delivered_delay_ms"], e["time_ms"]) == \
        ("squad_cloak", 0, 200, 200, 3500)
    assert e["buff"]["name"] == "ArcherQueen_EV1_Rapid_Buff"
    assert e["buff"]["invisible"]
    ranger = doc["units"]["ArcherQueen_EV1_Ranger"]
    assert (ranger["hitpoints"], ranger["damage"], ranger["rarity"]) == (119, 41, "Common")
    assert doc["globals"]["EVO_CHAMPION_SLOT_TRANSFORM_ENABLED"] is True
    for other in ("cards-172612006.json", "cards-160635007-20261103.json"):
        o = table(other)
        assert all(x["name"] != "ArcherQueen_EV1" for x in o["evolutions"]), other
        assert "EVO_CHAMPION_SLOT_TRANSFORM_ENABLED" not in o["globals"], other


def reset(client: str | None, names: list[str], forms: list[int]) -> None:
    """A battle on `client`'s table with Blue's deck `names` (filled to 8) marked `forms`; raises ValueError when the
    decks are refused."""
    royalesim = pytest.importorskip("royalesim")
    over = None if client is None else royalesim.client_arms(client)
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=over, level=11)
    ids = {r[0]: i for i, r in enumerate(json.loads(b.catalogue_json()))}
    fill = [n for n in FILL if n not in names][: 8 - len(names)]
    deck = [ids[n] for n in [*names, *fill]]
    red = [ids[n] for n in ["Knight", *FILL[:7]]]
    b.reset(3, [deck, red], 0, 100, [10000, 10000], None, [], forms=[forms + [0] * (8 - len(forms)), [0] * 8])


def test_beside_an_evolved_champion_one_more_special_card_is_taken():
    reset(SEASON90, ["ArcherQueen", "Skeletons"], [1, 1])
    reset(SEASON90, ["ArcherQueen", "GoldenKnight"], [1, 0])


@pytest.mark.parametrize(("names", "forms"), [
    (["ArcherQueen", "Skeletons", "Knight"], [1, 1, 2]),
    (["ArcherQueen", "Skeletons", "GoldenKnight"], [1, 1, 0]),
])
def test_two_more_special_cards_beside_an_evolved_champion_are_refused(names, forms):
    with pytest.raises(ValueError, match="EVO_CHAMPION_SLOT_TRANSFORM_ENABLED"):
        reset(SEASON90, names, forms)


@pytest.mark.parametrize("client", [SEASON90, "17.456", None])
def test_a_deck_without_an_evolved_champion_is_unchanged(client):
    reset(client, ["Skeletons", "Knight", "Musketeer"], [1, 1, 2])


@pytest.mark.parametrize("client", ["17.456", None])
def test_the_older_tables_refuse_an_archer_queen_marked_evolved(client):
    with pytest.raises(ValueError, match="ArcherQueen has no evolution that loads"):
        reset(client, ["ArcherQueen", "Skeletons"], [1, 1])
