//! A DAMAGE-OVER-TIME PULSE'S SHARE ON A CROWN TOWER -- calibration status.CROWN_PULSE_SHARE, spell.rs `crown_pulse`,
//! `crown_per_second_share`, state.rs `buff_pulse_pass`.
//!
//! THE READING (client 16.635, parity r102, the oracle's il-mg-16635 set): 75 of 75 Tornado casts that reached a princess
//! tower took 40 off it at level 16. The Tornado buff's per-second figure there is 245 and its pulse (550 ms) 134: the
//! crown-tower percent (30) of the second, rounded up, is 74, and its 550 ms share is 40, where the old arm's percent of
//! the pulse, rounded up, is 41. A row that pulses once a second (the Poison) deals the same under both arms.
//!
//! THE SCENE: Blue casts a Tornado 3000 from the Red left princess tower's centre, toward the arena's middle, with nothing
//! else on the board; the tower's hp losses in the 80 ticks after the cast. The level is the first of 16, 15, 14, 13, 11
//! at which the two readings of the loaded Tornado row part, so the scene does not hang on the table's numbers.
//!
//! PLANTS:
//!   * `crown_pulse_share_of_the_pulse` -- the new arm takes the crown-tower percent of the pulse:
//!     `under_client16635_per_second_percent_a_tornado_pulse_takes_the_share_of_the_second` goes red.
//!
//!     RUSTFLAGS='--cfg clash_plant="crown_pulse_share_of_the_pulse"' CARGO_TARGET_DIR=target/plant cargo test --profile
//!     gate --test crown_pulse_share
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::SpellShape;
use royalesim::combat::damage_against;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CrownPulseShare};
use royalesim::status::BuffDef;
use royalesim::Team;

/// The damage-over-time buff `spell`'s area hangs, from the loaded table.
fn area_buff(s: &BattleState, spell: &str) -> BuffDef {
    let def = card_stat(s, spell).spell.as_ref().unwrap_or_else(|| panic!("{spell} is not a spell"));
    let hit = match &def.shape {
        SpellShape::AreaEffect { hit } => hit,
        SpellShape::PulsingAreaEffect { hit, .. } => hit,
        other => panic!("{spell}: {other:?} hangs no area buff"),
    };
    let b = hit.buff.unwrap_or_else(|| panic!("{spell} hangs no buff"));
    s.cards().buffs[b.buff as usize]
}

/// The two readings of one pulse of `spell`'s buff on a crown tower at `level`: (pulse_percent,
/// client16635_per_second_percent), or None when the card has no such level.
fn readings(s: &BattleState, spell: &str, level: i32) -> Option<(i32, i32)> {
    let d = area_buff(s, spell);
    let idx = s.cards().index(spell).unwrap_or_else(|| panic!("{spell} loads"));
    s.cards().check_levels(idx, level).ok()?;
    let per_second = s.cards().scaled(idx, level, d.damage_per_second).ok()?;
    let rounding = Calib::shipped().crown_rounding;
    let pulse = (per_second as i64 * d.hit_frequency_ms as i64 / 1000) as i32;
    let old = damage_against(EntityKind::PrincessTower, pulse, d.crown_pct, rounding);
    let share = damage_against(EntityKind::PrincessTower, per_second, d.crown_pct, rounding);
    let new = (share as i64 * d.hit_frequency_ms as i64 / 1000) as i32;
    Some((old, new))
}

/// Under status.CROWN_PULSE_SHARE = `arm`: Blue's `spell` at `level` cast 3000 from the Red left princess tower's centre
/// toward the arena's middle, nothing else on the board. The tower's hp losses as (tick k after the cast, loss) over the
/// 80 ticks after it.
fn tower_losses(arm: CrownPulseShare, spell: &str, level: i32) -> Vec<(u32, i32)> {
    let mut cfg = config();
    cfg.calib.crown_pulse_share = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let tower = s.tower_ids(Team::Red)[1].expect("the Red left princess tower");
    let p = s.entity(tower).expect("the tower").pos;
    let sy = if p.y < 16000 * K { 1 } else { -1 };
    let tap = Vec2::new(p.x, p.y + sy * 3000 * K);
    s.spawn_unit(Team::Blue, spell, tap, Some(level)).unwrap_or_else(|e| panic!("cast {spell}: {e:?}"));
    let mut hp = s.entity(tower).expect("the tower").hp;
    let mut out = Vec::new();
    for k in 0..80u32 {
        s.tick();
        let now = s.entity(tower).map_or(0, |e| e.hp);
        if now != hp {
            out.push((k, hp - now));
        }
        hp = now;
    }
    out
}

/// Plant: crown_pulse_share_of_the_pulse.
#[test]
fn under_client16635_per_second_percent_a_tornado_pulse_takes_the_share_of_the_second() {
    let s = BattleState::new(0, config());
    let found = [16, 15, 14, 13, 11].into_iter().find_map(|l| readings(&s, "Tornado", l).filter(|(old, new)| old != new).map(|r| (l, r)));
    let (level, (old, new)) = found.expect("data guard: the Tornado row's two readings never part; the scene proves nothing");
    let got = tower_losses(CrownPulseShare::Client16635PerSecondPercent, "Tornado", level);
    assert!(!got.is_empty(), "client16635_per_second_percent: the Tornado never reached the tower");
    assert!(got.iter().all(|&(_, loss)| loss == new), "client16635_per_second_percent at level {level}: every pulse deals {new}, got {got:?}");
    // Vacuity: the old arm deals the percent of the pulse.
    let was = tower_losses(CrownPulseShare::PulsePercent, "Tornado", level);
    assert!(!was.is_empty(), "pulse_percent: the Tornado never reached the tower");
    assert!(was.iter().all(|&(_, loss)| loss == old), "pulse_percent at level {level}: every pulse deals {old}, got {was:?}");
}

#[test]
fn a_poison_pulse_on_a_crown_tower_is_the_same_under_both_arms() {
    let s = BattleState::new(0, config());
    let d = area_buff(&s, "Poison");
    assert_eq!(d.hit_frequency_ms, 1000, "data guard: the Poison row pulses once a second");
    let level = [16, 15, 14, 13, 11].into_iter().find(|&l| readings(&s, "Poison", l).is_some()).expect("a Poison level");
    let old = tower_losses(CrownPulseShare::PulsePercent, "Poison", level);
    let new = tower_losses(CrownPulseShare::Client16635PerSecondPercent, "Poison", level);
    assert!(!old.is_empty(), "the Poison never reached the tower");
    assert_eq!(old, new, "a once-a-second pulse deals a crown tower the same under both arms");
}

/// Since parity r102 for clients 16.402 and 16.635 (pulse_percent before it; client 15.535.29 keeps pulse_percent).
#[test]
fn the_shipped_arm_is_client16635_per_second_percent() {
    assert_eq!(
        royalesim::state::Calib::shipped().crown_pulse_share,
        royalesim::state::CrownPulseShare::Client16635PerSecondPercent
    );
    assert_eq!(config().calib.crown_pulse_share, royalesim::state::CrownPulseShare::Client16635PerSecondPercent);
}
