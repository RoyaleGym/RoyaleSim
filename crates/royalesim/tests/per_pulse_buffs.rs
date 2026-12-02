//! status.BUFF_PULSE_AMOUNT = per_pulse: the per-hit buff figures of client 17.456 on (tools/extract_cards.py
//! `normalize_per_hit_buffs`; status.rs `BuffDef::pulse_amount`, card.rs `CardDb::pulse_format`, state.rs
//! `BattleState::try_new`). Client 17.456 writes a buff's damage and heal as one pulse's figure (Damage.BaseDamage,
//! Heal.BaseHealing) where 16.635 wrote a per-second one; per_pulse scales that figure by the caster's level.
//!
//!  1. per_pulse scales the per-hit figure (the Battle Healer's spawn heal, the Poison); each format reads 0 under the
//!     other's arms.
//!  2. A battle runs only the arm its table's buffs are written for, and a table that mixes the two is refused.
//!  3. The buff's Debug leaves the per-hit figures out where they are 0, so a per-second table's card fingerprint is
//!     what it was before they came.
//!
//! Plants:
//!   * `per_pulse_unscaled` takes the per-hit figure at level 1 whatever the caster's level: (1) goes red.
//!   * `pulse_format_unchecked` lets a battle run an arm its table's buffs are not written for: (2) goes red.
//!     RUSTFLAGS='--cfg clash_plant="per_pulse_unscaled"' CARGO_TARGET_DIR=target/plant cargo test --test per_pulse_buffs

use royalesim::card::CardDb;
use royalesim::state::{BattleConfig, BattleState, CardTable, PulseAmount};
use royalesim::status::BuffDef;

fn at_256(m: i32) -> Result<i32, ()> {
    Ok(CardDb::scale(m, 256))
}

#[test]
fn per_pulse_scales_the_per_hit_figure() {
    // (1) The 17.456 Battle Healer's spawn heal (Heal.BaseHealing 20, a pulse every 250 ms) at a 256 % multiplier
    // (level 11) heals 51 a pulse; its 16.635 row (79 a second) heals 50 under scaled_per_second_times_frequency,
    // measured on client 15.535.29. Which the 17.456 client heals is the measurement that settles the arm.
    let heal = BuffDef { heal_per_hit: 20, hit_frequency_ms: 250, ..Default::default() };
    assert_eq!(heal.pulse_amount(PulseAmount::PerPulse, at_256), Ok(-51));
    let old = BuffDef { heal_per_second: 79, hit_frequency_ms: 250, ..Default::default() };
    assert_eq!(old.pulse_amount(PulseAmount::ScaledPerSecondTimesFrequency, at_256), Ok(-50));
    // The Poison (36 a hit, once a second): 92 under per_pulse, as its per-second row is under the other arms.
    let poison = BuffDef { damage_per_hit: 36, hit_frequency_ms: 1000, ..Default::default() };
    assert_eq!(poison.pulse_amount(PulseAmount::PerPulse, at_256), Ok(92));
    // Each format reads 0 under the other's arms; the battle refuses that pairing (2).
    for arm in [PulseAmount::ScaledPerSecondTimesFrequency, PulseAmount::PerSecondTimesFrequency] {
        assert_eq!(poison.pulse_amount(arm, at_256), Ok(0), "{arm:?}");
    }
    assert_eq!(old.pulse_amount(PulseAmount::PerPulse, at_256), Ok(0));
    // What the loader and the passes ask of a per-hit row.
    assert!(poison.pulses() && poison.per_hit() && poison.damages() && !poison.heals() && !poison.is_inert());
    assert!(heal.pulses() && heal.per_hit() && heal.heals() && !heal.damages() && !heal.is_inert());
    assert!(!old.per_hit() && old.heals());
}

/// The 16.635 table with every pulsing buff's figure moved to per hit, as a 17.456 table writes it: the HitFrequency
/// share of the per-second figure, truncated (a buff that pulses once, HitFrequency -1, keeps its figure).
fn per_hit_table() -> CardDb {
    let mut db = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    for b in db.buffs.iter_mut().filter(|b| b.pulses()) {
        let f = b.hit_frequency_ms;
        let share = |ps: i32| if f > 0 { (ps as i64 * f as i64 / 1000) as i32 } else { ps };
        *b = BuffDef {
            damage_per_hit: share(b.damage_per_second),
            heal_per_hit: share(b.heal_per_second),
            damage_per_second: 0,
            heal_per_second: 0,
            ..*b
        };
    }
    db
}

fn try_battle(db: &CardDb, arm: PulseAmount) -> Result<(), String> {
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    cfg.calib.buff_pulse_amount = arm;
    BattleState::try_new(1, cfg).map(|_| ())
}

#[test]
fn a_battle_runs_only_the_arm_its_tables_buffs_are_written_for() {
    // (2)
    let old = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    assert_eq!(old.pulse_format(), Ok(Some(false)));
    let new = per_hit_table();
    assert_eq!(new.pulse_format(), Ok(Some(true)));
    try_battle(&old, PulseAmount::ScaledPerSecondTimesFrequency).expect("the 16.635 table under its own arm");
    try_battle(&new, PulseAmount::PerPulse).expect("a per-hit table under per_pulse");
    let e = try_battle(&new, PulseAmount::ScaledPerSecondTimesFrequency).expect_err("a per-hit table under a per-second arm");
    assert!(e.contains("BUFF_PULSE_AMOUNT") && e.contains("per hit"), "{e}");
    let e = try_battle(&old, PulseAmount::PerPulse).expect_err("a per-second table under per_pulse");
    assert!(e.contains("BUFF_PULSE_AMOUNT") && e.contains("per second"), "{e}");
    // A table that mixes the two (one Poison-like buff moved to per hit) is refused under every arm.
    let mut mixed = old.clone();
    let i = mixed.buffs.iter().position(|b| b.damage_per_second > 0 && b.hit_frequency_ms == 1000).expect("a once-a-second damage buff");
    mixed.buffs[i] = BuffDef { damage_per_hit: mixed.buffs[i].damage_per_second, damage_per_second: 0, ..mixed.buffs[i] };
    assert!(mixed.pulse_format().is_err());
    for arm in [PulseAmount::ScaledPerSecondTimesFrequency, PulseAmount::PerPulse] {
        assert!(try_battle(&mixed, arm).is_err(), "{arm:?}");
    }
}

#[test]
fn the_debug_leaves_out_unset_per_hit_figures() {
    // (3) The card fingerprint is the Debug of the table's cards and buffs (state.rs `cards_fingerprint`).
    let old = BuffDef { damage_per_second: 36, hit_frequency_ms: 1000, ..Default::default() };
    let text = format!("{old:?}");
    assert!(text.starts_with("BuffDef { speed_pct: 0,") && text.ends_with("switch_team: false }"), "{text}");
    assert!(!text.contains("per_hit"), "{text}");
    let new = BuffDef { damage_per_hit: 36, hit_frequency_ms: 1000, ..Default::default() };
    assert!(format!("{new:?}").ends_with("switch_team: false, damage_per_hit: 36 }"), "{new:?}");
}
