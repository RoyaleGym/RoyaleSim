"""Check an INSTALLED royalesim the way a new user meets it: away from any checkout.

CI runs this from an empty folder after `pip install royalesim` from a built wheel. It fails (exit 1) unless the
engine loads its full compiled-in card table, the shipped data folder is complete (the default table's file included,
the very text a default Battle reads, and the 17.456 tables', the very texts a Battle under `client_arms("17.456")`
and under `client_arms("17.456-20261207")` reads), and a battle runs.
"""

import json
import sys

import royalesim

#: The file of the table a Battle runs with no override (tools/stage_wheel_data.py `DEFAULT_TABLE`).
DEFAULT_TABLE = "derived/cards-160635007-20261103.json"
#: The file of the 17.456 client's table (cards.CARD_TABLE = "client172612006", `client_arms("17.456")`).
TABLE_17456 = "derived/cards-172612006.json"
#: The file of the 17.456 client's table with its Season 90 content (2026-12-07) (cards.CARD_TABLE =
#: "client172612006_20261207", `client_arms("17.456-20261207")`).
TABLE_17456_20261207 = "derived/cards-172612006-20261207.json"


def fnv1a64(data: bytes) -> str:
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) % 2**64
    return f"{h:016x}"


def main() -> int:
    errors = []
    if not getattr(royalesim, "__version__", "").strip() or royalesim.__version__.startswith("0+"):
        errors.append(f"royalesim.__version__ is {getattr(royalesim, '__version__', None)!r}")
    if hasattr(royalesim, "BUILD_DATA_DIR"):
        errors.append("the wheel exports BUILD_DATA_DIR: it was built with checkout-data and reads the build machine")
    source = royalesim.card_table_source()
    if source != "embedded":
        errors.append(f"card table source is {source!r}, not the compiled-in table")
    data = royalesim.data_dir()
    for f in ["calibration.json", "derived/arena.json", "derived/cards.json", DEFAULT_TABLE, TABLE_17456,
              TABLE_17456_20261207, "derived/globals.json"]:
        if not (data / f).is_file():
            errors.append(f"{data / f} is missing")
    b = royalesim.Battle(card_names=None, slot_of_k=[[0, 1, 2], [0, 1, 2]])
    if (data / DEFAULT_TABLE).is_file() and fnv1a64((data / DEFAULT_TABLE).read_bytes()) != b.card_table_fnv1a64():
        errors.append(f"{data / DEFAULT_TABLE} is not the table a default Battle reads ({b.card_table()})")
    for client, table in (("17.456", TABLE_17456), ("17.456-20261207", TABLE_17456_20261207)):
        b17 = royalesim.Battle(card_names=None, slot_of_k=[[0, 1, 2], [0, 1, 2]],
                               calibration_overrides=royalesim.client_arms(client))
        if (data / table).is_file() and fnv1a64((data / table).read_bytes()) != b17.card_table_fnv1a64():
            errors.append(f"{data / table} is not the table a {client} Battle reads ({b17.card_table()})")
    catalogue = json.loads(b.catalogue_json())
    if len(catalogue) < 100:
        errors.append(f"the catalogue has {len(catalogue)} cards, not the full table")
    b.reset(0, [list(range(8)), list(range(8, 16))], 1, 0, [5000, 5000], None, [])
    b.step([], 600)
    state = json.loads(b.state_json())
    print(f"royalesim {royalesim.__version__} {royalesim.Battle.provenance()}")
    print(f"cards={len(catalogue)} source={source} data={data}")
    print(f"after 600 ticks: tick={state.get('tick')}")
    for e in errors:
        print("FAIL:", e, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
