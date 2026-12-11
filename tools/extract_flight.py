"""THE FLIGHT COLUMNS of each embedded card table's client (data/derived/flight-<table>.json), for the bindings'
`Battle.progress_json`: every unit row's ProjectileStartZ (the height its shots leave from) and every projectile row's
Gravity (its arc's pull), as the decoded csv_logic/ of the client writes them, bases resolved and, on the tables that
follow the client's data (`WITH_HERO_FORMS`), the client's hero form files laid over (tools/extract_cards.py
`load_tables` with `hero_forms_of`: a hero's own unit and shot rows, the Hero Bowler's BowlerHero and its siege
shells, carry the columns too). A row the client leaves without the column is left out: it reads as 0.

These are kept apart from the card tables on purpose: no rule of the engine reads them (combat.rs
`DEFLECT_FLIGHT_ROWS` carries the three firers a rule does), so they change no card fingerprint, no table version and
no save.

    python tools/extract_flight.py            # every table below, written in place
    python tools/extract_flight.py --vintage 172612006   # one table
    python tools/extract_flight.py --check    # exit 1 if a written file differs from what the pack gives
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import extract_cards as ec  # noqa: E402

ROOT = HERE.parent
# vintage key (extract_cards.VINTAGES) -> (the card table it goes with, the file written)
TABLES = {
    "15.535.29": ("cards-15.535.json", "flight-15.535.json"),
    "160635007-20261103": ("cards-160635007-20261103.json", "flight-160635007-20261103.json"),
    "172612006": ("cards-172612006.json", "flight-172612006.json"),
    "172612006-20261207": ("cards-172612006-20261207.json", "flight-172612006-20261207.json"),
}
# Each file's version stem, moved when its content moves: .2 from RoyaleSim 0.1.69, the hero form rows laid over; .3
# from RoyaleSim 0.1.70 for the two 17.456 files: content 17.456.261210, its source and vintage named, no column moved.
VERSION = {"15.535.29": 1, "160635007-20261103": 2, "172612006": 3, "172612006-20261207": 3}
# The tables whose file carries the hero form rows: the three that follow the client's data. The 15.535 file is frozen
# as it shipped (as its card table is), without them: a hero's shot reads start_z 0 and gravity 0 there.
WITH_HERO_FORMS = {"160635007-20261103", "172612006", "172612006-20261207"}


def column(table, col: str) -> dict[str, int]:
    """{row name: value} of every row of `table` that sets `col` to a number other than 0."""
    out: dict[str, int] = {}
    for name, row in sorted(table.records.items()):
        v = row.get(col)
        if v is None or v == "":
            continue
        if isinstance(v, bool) or not isinstance(v, (int, float)) or int(v) != v:
            raise SystemExit(f"{table.key}.{name}.{col}: {v!r} is not a whole number")
        if int(v) != 0:
            out[name] = int(v)
    return out


def build(key: str) -> dict:
    v = ec.VINTAGES[key]
    # The hero form files laid over, as the card table's hero pass reads them: a hero form's rows are rows of the
    # client's tables that no base file carries (BowlerHero, MusketeerHero, BowlerHero_SiegeProjectile...).
    t = ec.load_tables(key, hero=ec.hero_forms_of(v) if key in WITH_HERO_FORMS else None)
    start_z: dict[str, int] = {}
    for k in ("characters", "buildings"):
        for name, z in column(t[k], "ProjectileStartZ").items():
            if name in start_z and start_z[name] != z:
                raise SystemExit(f"{key}: {name} is a character and a building with two ProjectileStartZ")
            start_z[name] = z
    return {
        "version": f"flight-{key}.{VERSION[key]}",
        "card_table": TABLES[key][0],
        "source": v.source,
        "vintage": v.vintage,
        "columns": {
            "start_z": "characters/buildings ProjectileStartZ, native units, by unit row; absent = 0",
            "gravity": "projectiles Gravity, by projectile row; absent = 0",
        },
        "start_z": dict(sorted(start_z.items())),
        "gravity": column(t["projectiles"], "Gravity"),
    }


def text(doc: dict) -> str:
    return json.dumps(doc, indent=1, ensure_ascii=False) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--check", action="store_true", help="compare, write nothing")
    ap.add_argument("--vintage", choices=sorted(TABLES), action="append", help="only this table (repeatable)")
    a = ap.parse_args()
    # A table added to TABLES needs its version stem and a decision on the hero form rows before anything is written: a
    # stem moves with the file's content, and a released file's content moves only with a new stem.
    unversioned = sorted(set(TABLES) - set(VERSION))
    if unversioned:
        raise SystemExit(
            f"no VERSION for {unversioned}: give each its stem (a released file's bumped), and decide its"
            " WITH_HERO_FORMS"
        )
    stray = sorted(WITH_HERO_FORMS - set(TABLES))
    if stray:
        raise SystemExit(f"WITH_HERO_FORMS names tables TABLES does not: {stray}")
    bad = 0
    for key, (_, out) in TABLES.items():
        if a.vintage and key not in a.vintage:
            continue
        p = ROOT / "data" / "derived" / out
        new = text(build(key))
        if a.check:
            if not p.is_file() or p.read_text(encoding="utf-8") != new:
                print(f"{out}: differs from the pack", file=sys.stderr)
                bad += 1
            continue
        p.write_text(new, encoding="utf-8", newline="\n")
        doc = json.loads(new)
        print(f"{out}: {len(doc['start_z'])} start heights, {len(doc['gravity'])} gravities")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
