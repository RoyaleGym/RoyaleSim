"""THE SEASON 90 TABLE IS THE 17.456 TABLE BUT FOR ITS OWN CONTENT (data/derived/cards-172612006-20261207.json and
flight-172612006-20261207.json, made by tools/extract_cards.py and tools/extract_flight.py from the "172612006-20261207"
vintage; `client_arms("17.456-20261207")`).

Both tables are read from the same 17.456 client's rows. The Season 90 one adds what the season releases, the Evo Archer
Queen and the deck rule an evolved champion brings (EVO_CHAMPION_SLOT_TRANSFORM_ENABLED), and nothing else. The
season's balance changes landed as the 2026-12-10 content update (17.456.261210), which both tables lay (RoyaleSim
0.1.70: .5 and .3), so the list of fields set aside did not grow: with the fields that name each table and the season's
releases set aside, the two files are equal. A reader or a vintage setting the 17.456 table takes and the Season 90
table misses (the client's 0-based level indexes, which size the Evo P.E.K.K.A.'s kill-heal victim at level 11), or a
content update one table lays and the other does not, shows here as a difference.
"""

from __future__ import annotations

import copy
import json
import pathlib

DERIVED = pathlib.Path(__file__).resolve().parent.parent / "data" / "derived"
SEASON_EVO = "ArcherQueen_EV1"
SEASON_GLOBAL = "EVO_CHAMPION_SLOT_TRANSFORM_ENABLED"


def load(name: str) -> dict:
    return json.loads((DERIVED / name).read_text(encoding="utf-8"))


def without_names_and_season(table: dict) -> dict:
    """`table` less the fields that name it (version, warning, provenance, the towers' provenance lines) and the
    season's own content (its Evo Archer Queen and its deck rule's global)."""
    t = copy.deepcopy(table)
    del t["version"], t["vintage_warning"]
    for key in ("source", "vintage", "vintage_key", "roster_dating"):
        del t["provenance"][key]
    for tower in t["towers"]:
        del tower["no_deploy_size_provenance"]
    t["evolutions"] = [e for e in t["evolutions"] if e["name"] != SEASON_EVO]
    t["globals"].pop(SEASON_GLOBAL, None)
    return t


def test_the_season_90_card_table_is_the_17456_table_but_its_own_content():
    base, season = load("cards-172612006.json"), load("cards-172612006-20261207.json")
    assert (base["version"], season["version"]) == ("cards-172612006.5", "cards-172612006-20261207.3")
    keys = (base["provenance"]["vintage_key"], season["provenance"]["vintage_key"])
    assert keys == ("172612006", "172612006-20261207")
    # The season's own content: in the Season 90 table, not in the 17.456 one.
    assert [e["name"] for e in season["evolutions"]].count(SEASON_EVO) == 1
    assert SEASON_EVO not in [e["name"] for e in base["evolutions"]]
    assert (season["globals"].get(SEASON_GLOBAL), SEASON_GLOBAL in base["globals"]) == (True, False)
    # The reading the 17.456 table takes, on both: the Evo P.E.K.K.A. sizes its kill-heal victim at unified level 11.
    for t in (base, season):
        pekka = next(e for e in t["evolutions"] if e["name"] == "Pekka_EV1")
        assert pekka["evo_kill_heal"]["level"] == 11, t["version"]
    a, b = without_names_and_season(base), without_names_and_season(season)
    assert (len(a["cards"]), len(a["evolutions"]), len(a["hero_forms"])) == (146, 45, len(b["hero_forms"]))
    for key in sorted(set(a) | set(b)):
        assert a.get(key) == b.get(key), f"the Season 90 table's {key!r} differs from the 17.456 table's"


def test_the_season_90_flight_table_is_the_17456_table_but_its_names():
    base, season = load("flight-172612006.json"), load("flight-172612006-20261207.json")
    assert (base["version"], season["version"]) == ("flight-172612006.3", "flight-172612006-20261207.3")
    assert (base["card_table"], season["card_table"]) == ("cards-172612006.json", "cards-172612006-20261207.json")
    a, b = (dict(t) for t in (base, season))
    for t in (a, b):
        for key in ("version", "card_table", "source", "vintage"):
            del t[key]
    assert a["columns"], "the flight table carries its columns"
    for key in sorted(set(a) | set(b)):
        assert a.get(key) == b.get(key), f"the Season 90 flight table's {key!r} differs from the 17.456 one's"
