"""THE DATA A WHEEL CARRIES (tools/stage_wheel_data.py: an installed wheel's `royalesim.data_dir()`).

A wheel runs the card tables compiled into it, and its data_dir() is the folder Python consumers read the derived files
from. Pinned: the file of the table a Battle runs with no override (the ledger's cards.CARD_TABLE, the 16.635 client's
since RoyaleSim 0.1.65) is staged, as are the 17.456 client's (cards.CARD_TABLE = "client172612006",
`client_arms("17.456")`), the same client's with its Season 90 content (2026-12-07) (cards.CARD_TABLE =
"client172612006_20261207", `client_arms("17.456-20261207")`) and cards.json (the 15.535.29 table, cards.CARD_TABLE =
"client15535"), so a wheel's data_dir() carries the file of each table it can run, as a checkout's does; the
install-time 16.402 table, which a wheel cannot run, is not. The stage copies every listed file byte for byte, and the
default table's and the 17.456 tables' staged files are the very texts a Battle on each reads (its
`card_table_fnv1a64`).
"""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent

#: The cards.CARD_TABLE values a wheel can run (compiled in), by the derived/ file a checkout reads for each (card.rs
#: `CardDb::table_file_name`).
WHEEL_TABLES = {
    "client15535": "derived/cards.json",
    "client160635007_20261103": "derived/cards-160635007-20261103.json",
    "client172612006": "derived/cards-172612006.json",
    "client172612006_20261207": "derived/cards-172612006-20261207.json",
}


def _stager():
    spec = importlib.util.spec_from_file_location("stage_wheel_data", ROOT / "tools" / "stage_wheel_data.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def fnv1a64(data: bytes) -> str:
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) % 2**64
    return f"{h:016x}"


def test_the_file_of_every_table_a_wheel_runs_is_staged():
    m = _stager()
    ledger = json.loads((ROOT / "data" / "calibration.json").read_text(encoding="utf-8"))
    shipped = WHEEL_TABLES[ledger["cards"]["CARD_TABLE"]["value"]]
    assert shipped == m.DEFAULT_TABLE, "the ledger's table is the default"
    unstaged = [f for f in WHEEL_TABLES.values() if f not in m.FILES]
    assert unstaged == [], "a table a wheel runs has no file in data_dir()"
    assert "derived/cards-160402017.json" not in m.FILES, "read from a checkout only: a wheel cannot run it"
    assert len(set(m.FILES)) == len(m.FILES), "a file listed twice"


def test_the_stage_copies_every_file_and_the_default_is_the_text_a_battle_reads(tmp_path):
    m = _stager()
    src = ROOT / "data"
    missing = [f for f in m.FILES if not (src / f).is_file()]
    if missing:
        pytest.skip(f"SKIPPED, NOT PASSED: stage 3 has not run here ({missing} absent) -- a skip here is not a pass")
    if (src / "derived" / "cards.json").read_bytes() != (src / "derived" / "cards-15.535.json").read_bytes():
        pytest.skip("SKIPPED, NOT PASSED: cards.json here is not the 15.535.29 table (stage 3's copy line)")
    dst = tmp_path / "data"
    assert m.stage(src, dst) == 0
    assert sorted(str(p.relative_to(dst).as_posix()) for p in dst.rglob("*") if p.is_file()) == sorted(m.FILES)
    for f in m.FILES:
        assert (dst / f).read_bytes() == (src / f).read_bytes(), f
    royalesim = pytest.importorskip("royalesim")
    staged = (dst / m.DEFAULT_TABLE).read_bytes()
    assert royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]]).card_table_fnv1a64() == fnv1a64(staged)
    assert staged.decode("utf-8") == royalesim.EMBEDDED_CARDS_160635007_20261103_JSON, "the copy a wheel compiles in"
    staged = (dst / WHEEL_TABLES["client172612006"]).read_bytes()
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=royalesim.client_arms("17.456"))
    assert b.card_table_fnv1a64() == fnv1a64(staged), "the 17.456 table's staged file"
    assert staged.decode("utf-8") == royalesim.EMBEDDED_CARDS_172612006_JSON, "the 17.456 copy a wheel compiles in"
    staged = (dst / WHEEL_TABLES["client172612006_20261207"]).read_bytes()
    b = royalesim.Battle(None, [[0, 1, 2], [0, 1, 2]], calibration_overrides=royalesim.client_arms("17.456-20261207"))
    assert b.card_table_fnv1a64() == fnv1a64(staged), "the 2026-12-07 17.456 table's staged file"
    assert staged.decode("utf-8") == royalesim.EMBEDDED_CARDS_172612006_20261207_JSON, "the copy a wheel compiles in"


def test_the_stage_refuses_a_missing_file(tmp_path):
    m = _stager()
    (tmp_path / "derived").mkdir()
    assert m.stage(tmp_path, tmp_path / "out") == 1
    assert not (tmp_path / "out").exists()
