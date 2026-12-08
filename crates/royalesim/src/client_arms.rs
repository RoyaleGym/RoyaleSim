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

/// THE 17.456 CLIENT (build 172612006): its table and the pulse arm its per-hit buffs need. Its other mechanics are the
/// ledger's (the keys the 17.456 data reworks act only where that data's shapes appear), and unmeasured: no 17.456
/// battle has been scored yet.
pub const CLIENT_17456: &str = "17.456";
pub const CLIENT_17456_ARMS: &[(&str, &str)] =
    &[("cards.CARD_TABLE", "\"client172612006\""), ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\"")];

/// THE 17.456 CLIENT WITH ITS 2026-12-07 CONTENT PUSH (build 172612006, the Season 90 balance content): that content's
/// table and the pulse arm its per-hit buffs need. Its other mechanics are the ledger's, as for "17.456", and unmeasured.
/// The name is exact: no build number follows it.
pub const CLIENT_17456_20261207: &str = "17.456-20261207";
pub const CLIENT_17456_20261207_ARMS: &[(&str, &str)] =
    &[("cards.CARD_TABLE", "\"client172612006_20261207\""), ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\"")];

/// THE CALIBRATION OVERRIDES THAT RUN ONE CLIENT'S MEASURED SETUP, `section.KEY` -> JSON value, ready for a battle's
/// `calibration_overrides` (state.rs `Calib::shipped_with_overrides`):
///   - "16.635" or "16.635.<build>": none. The ledger ships that client's setup.
///   - "17.456-20261207": the 17.456 client's table with its Season 90 content (2026-12-07) (cards.CARD_TABLE =
///     client172612006_20261207) and per_pulse, `CLIENT_17456_20261207_ARMS`. Matched before "17.456", exactly.
///   - "17.456" or "17.456.<build>": its table (cards.CARD_TABLE = client172612006) and the pulse arm its per-hit buffs
///     need (status.BUFF_PULSE_AMOUNT = per_pulse), `CLIENT_17456_ARMS`.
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
    // Ahead of "17.456", whose builds ("17.456.<digits>") it must never be read as.
    if client == CLIENT_17456_20261207 {
        return Ok(CLIENT_17456_20261207_ARMS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
    }
    if is(CLIENT_17456) {
        return Ok(CLIENT_17456_ARMS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
    }
    if is("15.535") || is("16.402") {
        return Err(format!(
            "client {client:?}: its own mechanics were removed in {}; the known clients are \"{CLIENT}\", \"{CLIENT_17456}\", \
             \"{CLIENT_17456_20261207}\"",
            crate::removed_arms::ARMS_REMOVED_IN
        ));
    }
    Err(format!("client {client:?}: the known clients are \"{CLIENT}\", \"{CLIENT_17456}\", \"{CLIENT_17456_20261207}\""))
}
