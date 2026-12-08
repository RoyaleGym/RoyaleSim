"""client_arms: the calibration overrides that run one client's measured setup (docs/api.md).

WHAT THIS PINS. The engine models client 16.635: `royalesim.client_arms("16.635")` is {} (the ledger is that client's).
The older clients' own mechanics were removed in RoyaleSim 0.1.62, so asking for "15.535.29" or "16.402" is a
ValueError naming that release, and an unknown client is a ValueError naming the known one. "17.456-20261207" (exactly)
selects the table of the 17.456 client's Season 90 content (2026-12-07) with per_pulse; "17.456" keeps its own table.
Both 17.456 setups also run the two arms measured on that client's battles (RoyaleSim 0.1.69):
combat.LOST_TARGET_SHOT = client172612006_kept_point and combat.STRAIGHT_SHOT_RANGE_END =
client172612006_spark_aim_tested; "16.635" stays {}, the ledger's own arms.

PLANTS. client17456_measured_arms_dropped (client_arms.rs `client_overrides`) turns the two 17.456 cases red.
"""

from __future__ import annotations

import pytest

royalesim = pytest.importorskip("royalesim")


def test_the_modelled_client_is_the_ledger():
    assert royalesim.client_arms("16.635") == {}
    assert royalesim.client_arms("16.635.8") == {}


@pytest.mark.parametrize("old", ["15.535.29", "15.535", "16.402", "16.402.17"])
def test_an_older_client_is_refused(old):
    # the phrase RoyaleGym's client check matches stays in the error
    with pytest.raises(ValueError, match=r"removed in RoyaleSim.*known clients.*16\.635"):
        royalesim.client_arms(old)


def test_an_unknown_client_is_refused():
    with pytest.raises(ValueError, match=r"known clients.*16\.635"):
        royalesim.client_arms("17.0")


#: The arms measured on client 17.456, which both of its setups run.
MEASURED = {"combat.LOST_TARGET_SHOT": '"client172612006_kept_point"',
            "combat.STRAIGHT_SHOT_RANGE_END": '"client172612006_spark_aim_tested"'}


@pytest.mark.parametrize("name", ["17.456", "17.456.261206"])
def test_the_17456_client_selects_its_table_and_per_pulse(name):
    assert royalesim.client_arms(name) == {"cards.CARD_TABLE": '"client172612006"',
                                           "status.BUFF_PULSE_AMOUNT": '"per_pulse"', **MEASURED}


def test_the_17456_20261207_client_selects_its_own_table_and_per_pulse():
    assert royalesim.client_arms("17.456-20261207") == {"cards.CARD_TABLE": '"client172612006_20261207"',
                                                        "status.BUFF_PULSE_AMOUNT": '"per_pulse"', **MEASURED}


@pytest.mark.parametrize("bad", ["17.456-20261207.1", "17.456-20261208", "17.0"])
def test_an_unknown_client_names_the_20261207_key(bad):
    with pytest.raises(ValueError, match=r'known clients.*"17\.456-20261207"'):
        royalesim.client_arms(bad)
