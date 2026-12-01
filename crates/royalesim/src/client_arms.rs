//! THE CLIENT THE ENGINE MODELS (`client_overrides`; Python `royalesim.client_arms`).
//!
//! The ledger (data/calibration.json) ships client 16.635's mechanics. The older clients' own mechanics (15.535.29's
//! list of arms, which ran a replay of a capture that client recorded) were removed in RoyaleSim 0.1.62
//! (removed_arms.rs): a battle on an older client's rules is no longer runnable, and asking for one is refused.

use std::collections::BTreeMap;

/// The ledger key whose arm picks the card values a battle runs (state.rs `CardValuesArm`).
pub const CARD_VALUES_KEY: &str = "cards.CLIENT16402_VALUES";

/// The client the engine models.
pub const CLIENT: &str = "16.635";

/// THE CALIBRATION OVERRIDES THAT RUN ONE CLIENT'S MEASURED SETUP, `section.KEY` -> JSON value, ready for a battle's
/// `calibration_overrides` (state.rs `Calib::shipped_with_overrides`):
///   - "16.635" or "16.635.<build>": none. The ledger ships that client's setup.
///   - "15.535" or "16.402" (or a build of either): refused; their own mechanics were removed in
///     `removed_arms::ARMS_REMOVED_IN`. The error says "the known clients are ..." as any unknown client's does
///     (RoyaleGym's client check matches that phrase).
///
/// Any other client is an error that names the known one.
pub fn client_overrides(client: &str) -> Result<BTreeMap<String, String>, String> {
    let is = |v: &str| {
        client == v
            || client
                .strip_prefix(v)
                .and_then(|rest| rest.strip_prefix('.'))
                .is_some_and(|b| !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit()))
    };
    if is(CLIENT) {
        return Ok(BTreeMap::new());
    }
    if is("15.535") || is("16.402") {
        return Err(format!(
            "client {client:?}: its own mechanics were removed in {}; the known clients are \"{CLIENT}\"",
            crate::removed_arms::ARMS_REMOVED_IN
        ));
    }
    Err(format!("client {client:?}: the known clients are \"{CLIENT}\""))
}
