//! THE CLIENT THE ENGINE MODELS (src/client_arms.rs `client_overrides`; Python `royalesim.client_arms`).
//!
//! WHAT IS PINNED:
//!   1. "16.635" and any 16.635 build need no override: the ledger is that client's;
//!   2. the older clients (15.535, 16.402, any build of either) are refused, the error naming the release that removed
//!      their mechanics and the client the engine models;
//!   3. any other name is refused, the error naming the known client;
//!   4. "17.456" and any 17.456 build select that client's table, the pulse arm its per-hit buffs need and the two arms
//!      measured on that client;
//!   5. "17.456-20261207", exactly, selects the table of that client's Season 90 content (2026-12-07), per_pulse and the
//!      same two arms, ahead of the "17.456" branch, which keeps its own table for "17.456" and every "17.456.<digits>"
//!      build; every error that lists the known clients names it;
//!   6. THE ARMS MEASURED ON CLIENT 17.456 (RoyaleSim 0.1.69): a battle built from either 17.456 client's overrides runs
//!      combat.LOST_TARGET_SHOT = client172612006_kept_point and combat.STRAIGHT_SHOT_RANGE_END =
//!      client172612006_spark_aim_tested, and the shipped ledger (the 16.635 client's, "16.635"'s empty overrides) keeps
//!      client16402_point_first_attack_fires and client16402_aim_point_tested.
//!
//! PLANTS: client17456_measured_arms_dropped (client_arms.rs `client_overrides`: the 17.456 overrides leave the two
//! measured keys out) turns 4, 5 and 6 red.

use royalesim::client_arms::{client_overrides, CLIENT, CLIENT_17456, CLIENT_17456_20261207};
use royalesim::removed_arms::ARMS_REMOVED_IN;
use royalesim::state::{Calib, LostTargetShot, StraightShotRangeEnd};

/// The two keys measured on client 17.456 and the arms its overrides select.
const MEASURED: [(&str, &str); 2] = [
    ("combat.LOST_TARGET_SHOT", "\"client172612006_kept_point\""),
    ("combat.STRAIGHT_SHOT_RANGE_END", "\"client172612006_spark_aim_tested\""),
];

/// (1)
#[test]
fn the_modelled_client_is_the_ledger() {
    assert_eq!(CLIENT, "16.635");
    assert!(client_overrides("16.635").expect("16.635").is_empty());
    assert!(client_overrides("16.635.8").expect("16.635.8").is_empty());
}

/// (4)
#[test]
fn the_17456_client_selects_its_table_and_per_pulse() {
    assert_eq!(CLIENT_17456, "17.456");
    for name in ["17.456", "17.456.261206"] {
        let o = client_overrides(name).expect(name);
        let want = [("cards.CARD_TABLE", "\"client172612006\""), ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\""), MEASURED[0], MEASURED[1]];
        assert_eq!(o.len(), want.len(), "{name}: {o:?}");
        for (k, v) in want {
            assert_eq!(o.get(k).map(String::as_str), Some(v), "{name}: {k}");
        }
    }
    for bad in ["17.456.", "17.4561", "17.45"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains("known clients") && err.contains(CLIENT_17456), "{bad}: {err}");
    }
}

/// (5)
#[test]
fn the_17456_20261207_client_selects_its_own_table_and_per_pulse() {
    assert_eq!(CLIENT_17456_20261207, "17.456-20261207");
    let o = client_overrides("17.456-20261207").expect("17.456-20261207");
    let want = [("cards.CARD_TABLE", "\"client172612006_20261207\""), ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\""), MEASURED[0], MEASURED[1]];
    assert_eq!(o.len(), want.len(), "{o:?}");
    for (k, v) in want {
        assert_eq!(o.get(k).map(String::as_str), Some(v), "{k}");
    }
    // "17.456" and its builds keep their own table exactly
    for name in ["17.456", "17.456.261206", "17.456.20261207"] {
        let o = client_overrides(name).expect(name);
        assert_eq!(o.get("cards.CARD_TABLE").map(String::as_str), Some("\"client172612006\""), "{name}");
        assert_eq!(o.len(), 4, "{name}: {o:?}");
    }
    // the name is exact
    for bad in ["17.456-20261207.1", "17.456-2026120", "17.456-", "17.456-20261208", " 17.456-20261207"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains("known clients") && err.contains(CLIENT_17456_20261207), "{bad}: {err}");
    }
    // every refusal that lists the known clients names it
    for bad in ["17.0", "15.535.29", "16.402"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains(&format!("{CLIENT_17456_20261207:?}")), "{bad}: {err}");
    }
}

/// (2)
#[test]
fn an_older_client_is_refused_naming_the_release_that_removed_it() {
    for old in ["15.535", "15.535.29", "15.535.13", "16.402", "16.402.17"] {
        let err = client_overrides(old).expect_err(old);
        assert!(err.contains(ARMS_REMOVED_IN) && err.contains("known clients") && err.contains(CLIENT), "{old}: {err}");
    }
}

/// (3)
#[test]
fn an_unknown_client_is_refused_naming_the_known_one() {
    for bad in ["", "15", "15.5", "15.535.", "15.535x", "15.535.29a", "16.4", "16.635.", "17.0"] {
        let err = client_overrides(bad).expect_err(bad);
        assert!(err.contains("known clients") && err.contains(CLIENT), "{bad}: {err}");
    }
}

/// (6)
#[test]
fn the_17456_clients_run_the_arms_measured_on_their_battles_and_the_ledger_keeps_its_own() {
    for name in ["17.456", "17.456.261206", "17.456-20261207"] {
        let o = client_overrides(name).expect(name);
        let calib = Calib::shipped_with_overrides(&o).unwrap_or_else(|e| panic!("{name}: {e}")).0;
        assert_eq!(calib.lost_target_shot, LostTargetShot::Client172612006KeptPoint, "{name}");
        assert_eq!(calib.straight_shot_range_end, StraightShotRangeEnd::Client172612006SparkAimTested, "{name}");
    }
    let ledger = client_overrides("16.635").expect("16.635");
    for calib in [Calib::shipped(), Calib::shipped_with_overrides(&ledger).expect("16.635").0] {
        assert_eq!(calib.lost_target_shot, LostTargetShot::Client16402PointFirstAttackFires);
        assert_eq!(calib.straight_shot_range_end, StraightShotRangeEnd::Client16402AimPointTested);
    }
}
