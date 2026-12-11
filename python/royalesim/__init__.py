"""RoyaleSim: a deterministic, integer-only Clash Royale battle engine.

The engine is the compiled ``royalesim.royalesim`` module; everything in it is re-exported here.
"""

from importlib.metadata import PackageNotFoundError, version
from pathlib import Path

from . import royalesim as _native
from .royalesim import *  # noqa: F403

__doc__ = _native.__doc__
try:
    __version__ = version("royalesim")
except PackageNotFoundError:  # imported from a source tree that was never installed
    __version__ = "0+unknown"
__all__ = [*(n for n in dir(_native) if not n.startswith("_")), "data_dir", "__version__"]


def data_dir() -> Path:
    """The folder holding the engine's data files (calibration.json, derived/, raw/).

    In a checkout built with ``maturin develop`` this is the checkout's own ``data/``. In an installed wheel it is
    always the copy shipped inside the package: a wheel never looks at the machine it was built on. The engine reads
    its card table the same way: a checkout build reads the table's file under the checkout's ``derived/`` when it
    exists; a wheel runs the copy compiled into it. A Battle runs the 16.635 client's table unless calibration
    ``cards.CARD_TABLE`` names another (``royalesim.card_table_source()``): its file here is
    ``derived/cards-160635007-20261103.json``. ``derived/cards.json`` is the 15.535.29 table,
    ``cards.CARD_TABLE = "client15535"``, ``derived/cards-172612006.json`` the 17.456 client's,
    ``cards.CARD_TABLE = "client172612006"`` (``royalesim.client_arms("17.456")``), and
    ``derived/cards-172612006-20261207.json`` the same client's in Season 90 (from the 2026-12-07 switch),
    ``cards.CARD_TABLE = "client172612006_20261207"`` (``royalesim.client_arms("17.456-20261207")``). A wheel's folder
    carries all four (tools/stage_wheel_data.py).
    """
    built = getattr(_native, "BUILD_DATA_DIR", None)
    if built is not None and (Path(built) / "derived" / "cards.json").is_file():
        return Path(built).resolve()
    return Path(__file__).resolve().parent / "data"
