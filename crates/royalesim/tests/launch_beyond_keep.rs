//! targeting.LAUNCH_BEYOND_KEEP (item 308; target.rs `decide`): what a projectile troop keeps after a launch at its target
//! from beyond its reach (Range + both radii).
//!
//! Client 15.535.29 (tools keep_band_census.py over the scenario fixtures): leaving its attack, 8 of 8 kept a target 1 to
//! 25 past the reach and 5 of 5 let one 26 to 100 past go; sp-il-2c295ac9 t2649, a Hero Musketeer that launched 4 past her
//! reach kept her target. The engine's launch flag ended the keep and her rescan found nothing within her sight.
//!
//! The scene: a Blue Musketeer and a Red Giant held on their points; the Musketeer takes the Giant 50 inside her reach,
//! then the Giant is held 10 past it (inside the keep's 25) through her first launch. Under client15535_plain_keep she
//! holds the Giant on the tick after the launch; under rescan she lets it go (nothing else in her sight). Plant:
//! launch_beyond_drops_plain_keep.
//!
//! client16635_progress_alone (the 16.635 table): the launch ends no hold; the progress alone says whether a troop holds its target
//! past its keep reach, more than 50 past a whole HitSpeed. The scene: a raged Musketeer, 67 or so a step, shooting at a Giant that
//! stands 300 past her reach as each shot leaves. After a launch that ran more than 50 past her HitSpeed she holds the Giant a tick
//! more, her swing over; under client15535_plain_keep she lets it go. Plant: overshoot_lets_go.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::card::CardDb;
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, LaunchBeyondKeep};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Under `arm`: the Musketeer's target on the tick after her first launch is the Giant.
fn keeps_after_launch(arm: LaunchBeyondKeep) -> bool {
    let mut cfg: BattleConfig = config();
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.launch_beyond_keep = arm;
    let mut s = BattleState::new(3, cfg);
    let m_at = n(9000, 12500);
    let ids = s
        .scenario_spawn_batch(&[(Team::Blue, "Musketeer", m_at, None), (Team::Red, "Giant", n(9000, 19600), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (m, g) = (ids[0], ids[1]);
    let reach = {
        let (mv, gv) = (s.entity(m).unwrap(), s.entity(g).unwrap());
        (s.config().cards.get(mv.card_idx).range + mv.radius + gv.radius) / K
    };
    let inside = n(9000, 12500 + reach - 50);
    let past = n(9000, 12500 + reach + 10);
    let mut attacking = false;
    for _ in 0..200 {
        assert!(s.debug_set_pos(m, m_at));
        assert!(s.debug_set_pos(g, if attacking { past } else { inside }));
        s.tick();
        let me = s.entity(m).expect("the Musketeer");
        if !attacking && me.target == Some(g) && me.attack_ms > 0 {
            attacking = true;
        }
        if attacking && s.projectiles().iter().any(|p| p.firer == Some(m)) {
            assert!(s.debug_set_pos(m, m_at));
            assert!(s.debug_set_pos(g, past));
            s.tick();
            return s.entity(m).expect("the Musketeer").target == Some(g);
        }
    }
    panic!("the scene drifted: no launch (attacking {attacking})");
}

/// Plant: launch_beyond_drops_plain_keep.
#[test]
fn under_client15535_plain_keep_a_launch_10_past_reach_keeps_the_target() {
    assert!(keeps_after_launch(LaunchBeyondKeep::Client15535PlainKeep), "client15535_plain_keep: the Musketeer let the Giant 10 past her reach go");
    // NOT VACUOUS: the engine's rescan finds nothing in her sight and lets it go.
    assert!(!keeps_after_launch(LaunchBeyondKeep::Rescan), "rescan: the Musketeer kept the Giant 10 past her reach");
}

/// The raged scene under `arm`, read on the tick after the first launch that ran more than 50 past a whole HitSpeed: does the
/// Musketeer still hold the Giant, and her progress.
fn after_an_overshoot(arm: LaunchBeyondKeep) -> (bool, i32) {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.launch_beyond_keep = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    for team in [Team::Blue, Team::Red] {
        for k in [1, 2] {
            s.scenario_set_tower_hp(team, k, 0).expect("a princess tower down");
        }
    }
    s.tick();
    let at = n(9000, 12500);
    let m = s.scenario_spawn_now(Team::Blue, "Musketeer", at, None).expect("the Musketeer");
    let g = s.scenario_spawn_now(Team::Red, "Giant", n(9000, 19600), None).expect("the Giant");
    let hs = card_stat(&s, "Musketeer").hit_speed_ms;
    let reach = {
        let (mv, gv) = (s.entity(m).expect("her"), s.entity(g).expect("the Giant"));
        (s.config().cards.get(mv.card_idx).range + mv.radius + gv.radius) / K
    };
    let step = |s: &mut BattleState, past: i32| {
        for (id, p) in [(m, at), (g, n(9000, 12500 + reach + past))] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_pos(id, p) && s.debug_set_hp(id, top));
        }
        s.tick();
    };
    for k in 0..1500 {
        if k % 60 == 0 {
            s.spawn_unit(Team::Blue, "Rage", at, None).expect("a Rage");
        }
        let (ms, load) = s.entity(m).map(|e| (e.attack_ms, e.attack_load_ms)).expect("her");
        // Inside her reach as a swing starts, 300 past it as the shot leaves.
        let past = if ms % hs > 150 { 300 } else { -50 };
        step(&mut s, past);
        let e = s.entity(m).expect("her");
        if past > 0 && e.attack_load_ms > load && e.attack_ms % hs > 50 && s.projectiles().iter().any(|p| p.firer == Some(m)) {
            step(&mut s, 300);
            let e = s.entity(m).expect("her");
            return (e.target == Some(g), e.attack_ms);
        }
    }
    panic!("the scene drifted: no launch ran more than 50 past her HitSpeed");
}

/// Plant: overshoot_lets_go.
#[test]
fn under_client16635_progress_alone_a_launch_that_overshoots_leaves_the_hold() {
    assert_eq!(after_an_overshoot(LaunchBeyondKeep::Client16635ProgressAlone), (true, 0), "client16635_progress_alone");
    assert!(!after_an_overshoot(LaunchBeyondKeep::Client15535PlainKeep).0, "client15535_plain_keep: she lets the Giant go");
}

#[test]
fn the_ledger_ships_client16635_progress_alone_and_the_older_table_plays_the_arm_before() {
    assert_eq!(Calib::shipped().launch_beyond_keep, LaunchBeyondKeep::Client16635ProgressAlone);
    assert_eq!(BattleState::new(0, config()).config().calib.launch_beyond_keep, LaunchBeyondKeep::Client15535PlainKeep);
}
