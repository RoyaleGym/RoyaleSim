//! THE CLIENT THE ENGINE MODELS (src/client_arms.rs `client_overrides`; Python `royalesim.client_arms`).
//!
//! WHAT IS PINNED:
//!   1. "16.635" and any 16.635 build need no override: the ledger is that client's;
//!   2. the older clients (15.535, 16.402, any build of either) are refused, the error naming the release that removed
//!      their mechanics and the client the engine models;
//!   3. any other name is refused, the error naming the known client.
//!
//! PLANTS: none.

use royalesim::client_arms::{client_overrides, CLIENT};
use royalesim::removed_arms::ARMS_REMOVED_IN;

/// (1)
#[test]
fn the_modelled_client_is_the_ledger() {
    assert_eq!(CLIENT, "16.635");
    assert!(client_overrides("16.635").expect("16.635").is_empty());
    assert!(client_overrides("16.635.8").expect("16.635.8").is_empty());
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
