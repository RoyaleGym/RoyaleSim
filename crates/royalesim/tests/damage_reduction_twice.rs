//! A BUFF'S PULSE AND AN AREA EFFECT'S HIT TAKE THE DAMAGE REDUCTION TWICE -- calibration status.DAMAGE_REDUCTION_PASSES,
//! state.rs `buff_pulse_pass`, spell.rs `step_spells` (`reduce_at_writer`), combat.rs `resolve`.
//!
//! THE READING (recorded battles of client 16.635, 5 of 5; the reference engine's BuffComponent pulse and
//! HitQueue.drainAreaDamage): the damage of a buff's pulse and of an area effect goes through its target's damage reduction
//! at the writer (truncated; one cut to 0 is not dealt) and once more as it lands (417 -> 354 -> 300 at 15 %). Shots, blows
//! and splashes take it once (99 of 99).
//!
//! THE SCENE: a blue Evo Knight held idle (its Knight_Fortify_EV1, DamageReduction 60, up) and a plain blue Knight held apart,
//! both at level 11; a red Zap (a one-shot area) or a red Poison (an area hanging a pulsing buff) cast on each. With D the
//! plain Knight's loss, the Evo Knight loses max(1, D x 40 / 100) under once and max(1, (D x 40 / 100) x 40 / 100) under
//! client16635_twice_for_areas_and_buffs.
//!
//! PLANT (regression): area_reduced_once -> `under_client16635_a_zap_and_a_poison_pulse_take_the_reduction_twice` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, DamageReductionPasses};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The first losses (plain Knight, Evo Knight) to a red `spell` cast on each, on the calibration `cfg` carries.
fn first_losses(cfg: BattleConfig, spell: &str) -> (i32, i32) {
    let mut cfg = cfg;
    cfg.decks = [vec!["Knight".into(), "Archer".into()], vec!["Musketeer".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let (pe, pk) = (n(9000, 10000), n(4000, 10000));
    s.spawn_unit(Team::Blue, "Knight_EV1", pe, None).expect("the Evo Knight");
    s.spawn_unit(Team::Blue, "Knight", pk, None).expect("the Knight");
    for _ in 0..60 {
        s.tick();
    }
    let evo = find_live(&s, Team::Blue, "Knight_EV1")[0].id;
    let plain = find_live(&s, Team::Blue, "Knight")[0].id;
    s.spawn_unit(Team::Red, spell, pe, None).expect("the spell on the Evo Knight");
    s.spawn_unit(Team::Red, spell, pk, None).expect("the spell on the Knight");
    let (mut le, mut lp) = (None, None);
    for _ in 0..80 {
        assert!(s.debug_set_pos(evo, pe));
        assert!(s.debug_set_pos(plain, pk));
        let (be, bp) = (s.entity(evo).unwrap().hp, s.entity(plain).unwrap().hp);
        s.tick();
        let (ae, ap) = (s.entity(evo).unwrap().hp, s.entity(plain).unwrap().hp);
        if le.is_none() && ae < be {
            le = Some(be - ae);
        }
        if lp.is_none() && ap < bp {
            lp = Some(bp - ap);
        }
        if le.is_some() && lp.is_some() {
            break;
        }
    }
    (lp.unwrap_or_else(|| panic!("{spell}: the Knight took nothing")), le.unwrap_or_else(|| panic!("{spell}: the Evo Knight took nothing")))
}

/// Plant: area_reduced_once.
#[test]
fn under_client16635_a_zap_and_a_poison_pulse_take_the_reduction_twice() {
    let mut cfg = config();
    under_16635(&mut cfg);
    assert_eq!(cfg.calib.damage_reduction_passes, DamageReductionPasses::Client16635TwiceForAreasAndBuffs, "shipped");
    for spell in ["Zap", "Poison"] {
        let (d, got) = first_losses(cfg.clone(), spell);
        assert_eq!(got, (d * 40 / 100 * 40 / 100).max(1), "{spell}: {d} on the plain Knight, twice through 60 %");
    }
}

#[test]
fn on_an_older_table_they_take_it_once() {
    for spell in ["Zap", "Poison"] {
        let (d, got) = first_losses(config(), spell);
        assert_eq!(got, (d * 40 / 100).max(1), "{spell}: {d} on the plain Knight, once through 60 %");
    }
}
