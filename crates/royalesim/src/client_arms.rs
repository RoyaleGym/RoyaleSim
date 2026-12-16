//! THE CLIENT THE ENGINE MODELS (`client_overrides`; Python `royalesim.client_arms`).
//!
//! The ledger (data/calibration.json) ships client 16.635's mechanics. The older clients' own mechanics (15.535.29's
//! list of arms, which ran a replay of a capture that client recorded) were removed in RoyaleSim 0.1.62
//! (removed_arms.rs): a battle on an older client's rules is no longer runnable, and asking for one is refused.
#![allow(unexpected_cfgs)]

use std::collections::BTreeMap;

/// The ledger key whose arm picks the card values a battle runs (state.rs `CardValuesArm`).
pub const CARD_VALUES_KEY: &str = "cards.CLIENT16402_VALUES";

/// The client the engine models.
pub const CLIENT: &str = "16.635";

/// THE 17.456 CLIENT (build 172612006): its table, the pulse arm its per-hit buffs need, and the nine arms measured on
/// that client's battles (`CLIENT_17456_MEASURED`); `client_overrides` adds the heroes' (`CLIENT_17456_HEROES`). Its other
/// mechanics are the ledger's (the keys the 17.456 data reworks act only where that data's shapes appear, and ship that
/// client's reading where it was measured).
pub const CLIENT_17456: &str = "17.456";
pub const CLIENT_17456_ARMS: &[(&str, &str)] = &[
    ("cards.CARD_TABLE", "\"client172612006\""),
    ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\""),
    CLIENT_17456_MEASURED[0],
    CLIENT_17456_MEASURED[1],
    CLIENT_17456_MEASURED[2],
    CLIENT_17456_MEASURED[3],
    CLIENT_17456_MEASURED[4],
    CLIENT_17456_MEASURED[5],
    CLIENT_17456_MEASURED[6],
    CLIENT_17456_MEASURED[7],
    CLIENT_17456_MEASURED[8],
];

/// THE ARMS MEASURED ON CLIENT 17.456, which both of its tables take. Each arm is a candidate of its key, and the four
/// that read the table act only on a table of the 17.456 client (state.rs `CardTable::is_client_17456`). The ledger's
/// shipped values, the 16.635 client's, are the other arms, except combat.STRAIGHT_SHOT_RANGE_END's: since RoyaleSim
/// 0.1.72 the ledger ships client172612006_spark_aim_tested itself, scored on the 16.635 client's battles too. That entry
/// names the shipped value and stays listed, so the 17.456 setups' overrides do not change.
///   - RoyaleSim 0.1.69, scored together by override on six recorded 17.456 battles (within 250 0.9523 -> 0.9541, hp
///     exact 0.9690 -> 0.9721, two battles' first divergence later and none earlier): a Firecracker's swing outlives the
///     reuse of its lost target's slot and shoots and recoils from the point the target held
///     (combat.LOST_TARGET_SHOT = client172612006_kept_point), and her spark tests the step that reaches its aim point
///     (combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested).
///   - RoyaleSim 0.1.71, the seven after them (all nine on: the six battles within 250 0.9523 -> 0.9709 and hp exact
///     0.9690 -> 0.9821, three battles' first divergence later and none earlier; 42 recorded 17.456 battles from the
///     first five arms' 0.9159 / 0.9552 to 0.9363 / 0.9665, none earlier): an Evo Cannon's bomb passes over a unit
///     born on its landing tick (spells.BARRAGE_LANDING_PHASE = client172612006_newborn_unseen); a Graveyard Skeleton's
///     creation-tick update meets its neighbours where they began the tick (spawner.SCHEDULED_UNIT_FIRST_UPDATE =
///     client172612006_start_of_tick); a stun on the kill tick spends its counted phase where the post-kill wait starts
///     (combat.RETARGET_WAIT_WHILE_HELD = client172612006_hold_first_at_loss); an object made during a tick counts its
///     delayed actions from the next tick (actions.SUB_TICK_DELAY_ROUNDING = client172612006_made_next_tick); a hero's
///     level set rescales its hitpoints first and heals after (status.LEVEL_SET_HEAL_ORDER =
///     client172612006_rescale_then_heal; the level set's phase is one of `CLIENT_17456_HEROES`); a
///     projectile troop holds past its keep reach only once its hit has started (targeting.PROJECTILE_HOLD_SCOPE =
///     client172612006_hit_started); and a newborn's first update does not meet the tick's other newborns
///     (spawner.SPAWNED_FIRST_STEP = client172612006_births_unseen).
///
/// NOT LISTED: spells.BARRAGE_DROP_LAG, measured on the same client (recorded 17.456.261210 battles: the 38 Evo Cannons
/// whose bombs struck a unit, in 26 battles, all struck one tick after the drop's own tick, with the same damage and
/// push). Only a bomb that drops its shot through a flight area reads it, which the 17.456.261210 content of both
/// 17.456 tables alone carries (card.rs `BarrageDrop`), so the ledger ships the client's one_update since RoyaleSim
/// 0.1.71, as it ships the other keys that act on that content alone, and every setup runs it. Nor is
/// placement.SPELL_AS_DEPLOY_NO_DEPLOY_CELLS: the ledger ships the 16.635 client's client16635_can_place_on_buildings
/// since RoyaleSim 0.1.72, which acts on both 17.456 tables too, as recorded 17.456 battles show.
pub const CLIENT_17456_MEASURED: [(&str, &str); 9] = [
    ("combat.LOST_TARGET_SHOT", "\"client172612006_kept_point\""),
    ("combat.STRAIGHT_SHOT_RANGE_END", "\"client172612006_spark_aim_tested\""),
    ("spells.BARRAGE_LANDING_PHASE", "\"client172612006_newborn_unseen\""),
    ("spawner.SCHEDULED_UNIT_FIRST_UPDATE", "\"client172612006_start_of_tick\""),
    ("combat.RETARGET_WAIT_WHILE_HELD", "\"client172612006_hold_first_at_loss\""),
    ("actions.SUB_TICK_DELAY_ROUNDING", "\"client172612006_made_next_tick\""),
    ("status.LEVEL_SET_HEAL_ORDER", "\"client172612006_rescale_then_heal\""),
    ("targeting.PROJECTILE_HOLD_SCOPE", "\"client172612006_hit_started\""),
    ("spawner.SPAWNED_FIRST_STEP", "\"client172612006_births_unseen\""),
];

/// THE HEROES' ARMS MEASURED ON CLIENT 17.456 (RoyaleSim 0.1.72: 30 recorded battles with a champion or a hero in every deck
/// and scenes made for one rule each, content 17.456.261210), which both of its setups take beside `CLIENT_17456_MEASURED`.
/// Each is a candidate of its key, whose shipped value is what every setup ran before:
///   - the Barbarian King's pull steps from its own start, sets its units down evenly on its ring in the order it claimed
///     them and keeps them out of contact through the tick after their landing (status.ARC_PULL_CLOCK,
///     status.ARC_PULL_LANDING, collision.ARC_PULL_CONTACT);
///   - a hero whose button sets KeepCurrentTarget takes no target through its cast (targeting.KEEP_TARGET_CAST_SEARCH);
///   - an Evo Archer Queen's first Ranger stands on the outer side for both sides, and her Rangers' casts start a tick after
///     hers (formation.EXPLICIT_OFFSETS_FRAME, status.SQUAD_MEMBER_CAST);
///   - a Hero Ice Golem's slow lives to its area's last update (spells.ATTACHED_AREA_TIMING);
///   - a Hero Bowler's siege picks its entry again on a new target (combat.SIEGE_ENTRY_PICK);
///   - a Hero Mini P.E.K.K.A.'s level set waits for its tick's hits (status.LEVEL_SET_PHASE, measured on client 16.635 too);
///   - a Hero Berserker's rage scales no hit on its last tick (status.DAMAGE_MULTIPLIER_LAST_TICK);
///   - the end of a Hero Electro Wizard's surge keeps the swing in flight (combat.SURGE_END_WITHOUT_RECOVERY);
///   - a Hero Mega Minion's warp, out and back, carries his ordinary step, and his return starts a tick later
///     (combat.WARP_WALK_STEP, combat.WARP_RETURN_FREE, combat.WARP_RETURN_START).
pub const CLIENT_17456_HEROES: [(&str, &str); 14] = [
    ("status.ARC_PULL_CLOCK", "\"client172612006_first_step_on_start\""),
    ("status.ARC_PULL_LANDING", "\"client172612006_even_ring_by_claim\""),
    ("collision.ARC_PULL_CONTACT", "\"client172612006_out_through_landing_plus_1\""),
    ("targeting.KEEP_TARGET_CAST_SEARCH", "\"client172612006_no_search\""),
    ("formation.EXPLICIT_OFFSETS_FRAME", "\"client172612006_left_lane_x_mirror_both_seats\""),
    ("status.SQUAD_MEMBER_CAST", "\"client172612006_next_tick\""),
    ("spells.ATTACHED_AREA_TIMING", "\"client172612006_every_tick_too\""),
    ("combat.SIEGE_ENTRY_PICK", "\"client172612006_again_on_new_target\""),
    ("status.LEVEL_SET_PHASE", "\"client16635_after_hits\""),
    ("status.DAMAGE_MULTIPLIER_LAST_TICK", "\"client172612006_off\""),
    ("combat.SURGE_END_WITHOUT_RECOVERY", "\"client172612006_swing_kept\""),
    ("combat.WARP_WALK_STEP", "\"client172612006_ordinary_walk\""),
    ("combat.WARP_RETURN_FREE", "\"client172612006_ordinary_walk\""),
    ("combat.WARP_RETURN_START", "\"client172612006_tick_later\""),
];

/// THE 17.456 CLIENT IN SEASON 90 (build 172612006, from the 2026-12-07 switch, content 17.456.261210): that season's
/// table, the pulse arm its per-hit buffs need and the client's measured arms (`CLIENT_17456_MEASURED`). Its other
/// mechanics are the ledger's, as for "17.456". The name is exact: no build number follows it.
pub const CLIENT_17456_20261207: &str = "17.456-20261207";
pub const CLIENT_17456_20261207_ARMS: &[(&str, &str)] = &[
    ("cards.CARD_TABLE", "\"client172612006_20261207\""),
    ("status.BUFF_PULSE_AMOUNT", "\"per_pulse\""),
    CLIENT_17456_MEASURED[0],
    CLIENT_17456_MEASURED[1],
    CLIENT_17456_MEASURED[2],
    CLIENT_17456_MEASURED[3],
    CLIENT_17456_MEASURED[4],
    CLIENT_17456_MEASURED[5],
    CLIENT_17456_MEASURED[6],
    CLIENT_17456_MEASURED[7],
    CLIENT_17456_MEASURED[8],
];

/// THE CALIBRATION OVERRIDES THAT RUN ONE CLIENT'S MEASURED SETUP, `section.KEY` -> JSON value, ready for a battle's
/// `calibration_overrides` (state.rs `Calib::shipped_with_overrides`):
///   - "16.635" or "16.635.<build>": none. The ledger ships that client's setup.
///   - "17.456-20261207": the 17.456 client's table in Season 90 (from the 2026-12-07 switch), content 17.456.261210
///     (cards.CARD_TABLE = client172612006_20261207), per_pulse and the client's measured arms,
///     `CLIENT_17456_20261207_ARMS` and `CLIENT_17456_HEROES`. Matched before "17.456", exactly.
///   - "17.456" or "17.456.<build>": its table (cards.CARD_TABLE = client172612006), the pulse arm its per-hit buffs
///     need (status.BUFF_PULSE_AMOUNT = per_pulse) and the client's measured arms (`CLIENT_17456_MEASURED`),
///     `CLIENT_17456_ARMS` and `CLIENT_17456_HEROES`.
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
    // A 17.456 setup's arms and the heroes', `section.KEY` -> JSON value. PLANT client17456_measured_arms_dropped: the 17.456
    // tables run the ledger's arms for the keys of `CLIENT_17456_MEASURED`, as before 0.1.69. PLANT
    // client17456_heroes_arms_dropped: and for those of `CLIENT_17456_HEROES`, as before 0.1.72.
    let arms = |list: &[(&str, &str)]| -> BTreeMap<String, String> {
        list.iter()
            .chain(CLIENT_17456_HEROES.iter().filter(|_| cfg!(not(clash_plant = "client17456_heroes_arms_dropped"))))
            .filter(|(k, _)| {
                cfg!(not(clash_plant = "client17456_measured_arms_dropped")) || !CLIENT_17456_MEASURED.iter().any(|(m, _)| m == k)
            })
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    if is(CLIENT) {
        return Ok(BTreeMap::new());
    }
    // Ahead of "17.456", whose builds ("17.456.<digits>") it must never be read as.
    if client == CLIENT_17456_20261207 {
        return Ok(arms(CLIENT_17456_20261207_ARMS));
    }
    if is(CLIENT_17456) {
        return Ok(arms(CLIENT_17456_ARMS));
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
