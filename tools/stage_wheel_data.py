"""Copy the engine's runtime data into python/royalesim/data/, so a wheel built next carries it.

Run from the repository root after stage 3 (README, "Install"), before `maturin build`. The list is every file the
engine or its Python consumers read at run time, all of which a clean clone can generate; nothing from the decoded
client pack, which is not redistributed (mechanic_register.json needs that pack, so it is not shipped).

THE CARD TABLES. A wheel runs the tables compiled into it (card.rs `EMBEDDED_CARDS_JSON`, the 15.535.29 one,
`EMBEDDED_CARDS_160635007_20261103_JSON`, the 16.635 one a Battle runs by default since RoyaleSim 0.1.65, and
`EMBEDDED_CARDS_172612006_JSON`, the 17.456 one `client_arms("17.456")` runs, and
`EMBEDDED_CARDS_172612006_20261207_JSON`, the one of its 2026-12-07 content push `client_arms("17.456-20261207")` runs),
and its `royalesim.data_dir()` carries the same files a checkout's does for each, so a consumer reading the derived/
file of the table a Battle runs finds it in either: derived/cards-160635007-20261103.json for the default
(`DEFAULT_TABLE`), derived/cards-172612006.json under cards.CARD_TABLE = "client172612006",
derived/cards-172612006-20261207.json under cards.CARD_TABLE = "client172612006_20261207", derived/cards.json (and
cards-15.535.json, of which it is a copy) under cards.CARD_TABLE = "client15535". The 160402017 install-time table is
read from a checkout only (a wheel cannot run it), so it is not staged.
"""

import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
#: The file of the table the ledger ships (data/calibration.json cards.CARD_TABLE, card.rs `CardDb::table_file_name`).
DEFAULT_TABLE = "derived/cards-160635007-20261103.json"
FILES = [
    "calibration.json",
    "derived/arena.json",
    "derived/cards.json",
    "derived/cards-15.535.json",
    DEFAULT_TABLE,
    "derived/cards-172612006.json",
    "derived/cards-172612006-20261207.json",
    "derived/cards-2018.json",
    "derived/globals.json",
    "raw/retroroyale-2018/README.md",
    "raw/retroroyale-2018/csv_logic/globals.csv",
    "raw/retroroyale-2018/csv_logic/rarities.csv",
]


def stage(src: Path, dst: Path) -> int:
    """Copy FILES from `src` (a data/ folder after stage 3) to `dst`, replacing it; 1 with the reason on stderr when a
    file is missing or cards.json is not the 15.535.29 table."""
    missing = [f for f in FILES if not (src / f).is_file()]
    if missing:
        print(f"stage_wheel_data: missing {missing}; run stage 3 first", file=sys.stderr)
        return 1
    if (src / "derived/cards.json").read_bytes() != (src / "derived/cards-15.535.json").read_bytes():
        why = "cards.json is not cards-15.535.json, the 15.535.29 table the engine compiles in"
        print(f"stage_wheel_data: {why}", file=sys.stderr)
        return 1
    shutil.rmtree(dst, ignore_errors=True)
    for f in FILES:
        (dst / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src / f, dst / f)
    print(f"stage_wheel_data: {len(FILES)} files -> {dst}")
    return 0


def main() -> int:
    return stage(ROOT / "data", ROOT / "python" / "royalesim" / "data")


if __name__ == "__main__":
    sys.exit(main())
