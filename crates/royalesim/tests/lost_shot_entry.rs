//! combat.LOST_TARGET_SHOT's FULL-CREDIT ENTRY (state.rs `phase_target_with`, the lost first attack's test; entity.rs
//! `lost_target`; combat.rs `attack_step`): which first swing of a point-aimed shooter runs on to its shot once its target
//! is dead.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles and the oracle's il-mg-16635 set, read on the
//! loss frame): only a swing entered on the full credit -- its load timer had run out when the attack started, so its
//! progress was credited the whole LoadTime and, while the timer runs, progress + load timer = 2 x LoadTime + 50 -- runs
//! on with no target to its shot. A swing entered a tick or two short of it (the timer at 50 or 100 when the attack
//! started: the sum at 2 x LoadTime, or 50 under) serves the post-kill wait as a kill's: its progress held, then zeroed,
//! and no shot. An Elite Archer entered two ticks short, its target lost on the swing's second tick, waited so; the engine
//! ran its swing on. The full-credit entries ran on, 17 of 18.
//!
//! THE SCENE (on 16.635's table, both sides at level 16): a blue Firecracker S held on (9000, 14000) shoots a red Skeleton
//! A held 4000 north of it; a red Skeleton B waits out of S's sight on (1000, 21000). Once A is gone and S, with no
//! target, reads its load timer at `ready`, B is put 4000 north of S; S's swing at B starts, and B is put on 0 hp on the
//! swing's second tick. WHAT IS PINNED:
//!   1. B put in at a timer of 150 (the swing enters 50 or 100 short of the full credit): S's progress never runs more
//!      than a tick past its value at the kill and reads 0 within 12 ticks: no shot;
//!   2. B put in at a timer of 0 (the full credit): S's swing runs on to its HitSpeed (3000), the shot at the corpse.
//!
//! combat.LOST_TARGET_SHOT_ENTRY = client16635_flag_at_entry (recorded 16.635 battles: 8 of 8 swings entered on the full credit and
//! not yet fired ran on) marks the entry instead of reading the sum on the loss frame, so it holds where a buff has changed the
//! swing's pace or its target is no longer the first:
//!   3. S slowed by an Ice Wizard's shot in its first swing at A, A dead 300 further on: the swing runs on to its shot; under
//!      progress_and_load_sum it waits;
//!   4. a slowed Wall Breaker whose Cannon dies in its charge blows up on the Cannon's point; under progress_and_load_sum it stands.
//!
//! PLANTS:
//!   * `lost_shot_by_sum` -- client16635_flag_at_entry still reads the sum: (3) and (4) go red;
//!   * `lost_shot_partial_credit` -- a swing entered within a tick of the full credit runs on too: (1) goes red.
//!     RUSTFLAGS='--cfg clash_plant="lost_shot_partial_credit"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test lost_shot_entry
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, LostTargetShotEntry};
use royalesim::{EntityId, Team};

const S_AT: (i32, i32) = (9000, 14000);
const IN_AT: (i32, i32) = (9000, 18000);
const OUT_AT: (i32, i32) = (1000, 21000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Hold S on its point, A on IN_AT and B on `b_at`, each while it lives.
fn hold(s: &mut BattleState, fc: EntityId, a: EntityId, b: EntityId, b_at: Vec2) {
    assert!(s.debug_set_pos(fc, n(S_AT)), "the shooter lives");
    if s.entity(a).is_some() {
        s.debug_set_pos(a, n(IN_AT));
    }
    if s.entity(b).is_some() {
        s.debug_set_pos(b, b_at);
    }
}

/// The scene with B put in when S's load timer reads `ready`: S's swing's entry at B (progress + load timer - 2 x LoadTime
/// on its first tick), its progress on the kill, and its progress over the 24 ticks after B is put on 0 hp.
fn swing_after_kill(ready: i32) -> (i32, i32, Vec<i32>) {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.decks = [vec!["Firecracker".into(), "Knight".into()], vec!["Skeletons".into(), "Knight".into()]];
    cfg.card_level = [16, 16];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", n(S_AT), None).expect("the shooter");
    let a = s.scenario_spawn_now(Team::Red, "Skeleton", n(IN_AT), None).expect("the first target");
    let b = s.scenario_spawn_now(Team::Red, "Skeleton", n(OUT_AT), None).expect("the second target");
    let lt = card_stat(&s, "Firecracker").load_time_ms;
    let hs = card_stat(&s, "Firecracker").hit_speed_ms;
    // 1. S's first swing at A, to its shot; then A gone. The shot's tick is the one after HitSpeed - 50: its frame reads HitSpeed
    // (combat.ATTACK_COUNTERS_SHOWN), the recoil having ended the swing.
    let mut shot = false;
    let mut was = 0;
    for _ in 0..300 {
        hold(&mut s, fc, a, b, n(OUT_AT));
        s.tick();
        let now = s.entity(fc).expect("the shooter").attack_ms;
        if was == hs - 50 && now == hs {
            shot = true;
            break;
        }
        was = now;
    }
    assert!(shot, "the scene drifted: S never shot at A");
    if s.entity(a).is_some() {
        assert!(s.debug_set_hp(a, 0));
    }
    // 2. S with no target: B put in when its load timer reads `ready`.
    let mut put = false;
    for _ in 0..300 {
        hold(&mut s, fc, a, b, n(OUT_AT));
        s.tick();
        let e = s.entity(fc).expect("the shooter");
        if e.target.is_none() && e.attack_ms == 0 && e.attack_load_ms == ready {
            put = true;
            break;
        }
    }
    assert!(put, "the scene drifted: S's load timer never read {ready} with no target");
    // 3. S's swing at B: its entry, a second tick, then B on 0 hp.
    let mut entered = None;
    for _ in 0..10 {
        hold(&mut s, fc, a, b, n(IN_AT));
        s.tick();
        let e = s.entity(fc).expect("the shooter");
        if e.target == Some(b) && e.attack_ms > 0 {
            entered = Some(e.attack_ms + e.attack_load_ms - 2 * lt);
            break;
        }
    }
    let entry = entered.expect("the scene drifted: S never swung at B");
    hold(&mut s, fc, a, b, n(IN_AT));
    s.tick();
    let at_kill = s.entity(fc).expect("the shooter").attack_ms;
    assert_eq!(s.entity(fc).expect("the shooter").target, Some(b), "the scene drifted: S let go of B before the kill");
    assert!(s.debug_set_hp(b, 0));
    let mut out = Vec::new();
    for _ in 0..24 {
        hold(&mut s, fc, a, b, n(IN_AT));
        s.tick();
        out.push(s.entity(fc).expect("the shooter").attack_ms);
    }
    (entry, at_kill, out)
}

/// (1) A swing entered short of the full credit serves the post-kill wait: no run-on, no shot.
/// Plant: lost_shot_partial_credit.
#[test]
fn a_first_swing_entered_short_of_the_full_credit_waits_with_no_shot() {
    let (entry, at_kill, r) = swing_after_kill(150);
    assert!(entry == -50 || entry == 0, "the scene drifted: the swing entered at progress + load - 2 x LoadTime = {entry}, not 50 or 100 short: {r:?}");
    let peak = r.iter().copied().max().unwrap_or(0);
    assert!(peak <= at_kill + 50, "the swing ran on past its value at the kill ({at_kill}) to {peak}: {r:?}");
    assert!(r[..12].contains(&0), "the progress zeroed in the post-kill wait: {r:?}");
}

/// (2) A swing entered on the full credit runs on to its shot at the corpse: its clock reaches HitSpeed - 50, its last
/// tick before the shot's wrap.
#[test]
fn a_first_swing_entered_on_the_full_credit_runs_on_to_its_shot() {
    let (entry, at_kill, r) = swing_after_kill(0);
    assert_eq!(entry, 50, "the scene drifted: the swing did not enter on the full credit: {r:?}");
    let peak = r.iter().copied().max().unwrap_or(0);
    assert!(peak >= 2950 && at_kill < 2950, "the swing ran on to its last tick before the shot (2950) from {at_kill}: {r:?}");
}

/// On the 16.635 table under combat.LOST_TARGET_SHOT_ENTRY = `arm`: a blue `who` held at `at` swings at a red `foe` held at `foe_at`
/// and is slowed by an Ice Wizard's shot in its first swing; `foe` is put to 0 hitpoints once the swing has run `run` past its
/// entry. Does the swing end in a shot (or, for a Kamikaze, in its own death) within 40 ticks, with nobody else in sight?
fn slowed_swing_fires(arm: LostTargetShotEntry, who: &str, foe: &str, at: (i32, i32), foe_at: (i32, i32), run: i32) -> bool {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the table loads"));
    cfg.calib.lost_target_shot_entry = arm;
    cfg.decks = [vec!["Firecracker".into(), "Wallbreakers".into()], vec!["Skeletons".into(), "Cannon".into(), "IceWizard".into()]];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    for team in [Team::Blue, Team::Red] {
        for k in [1, 2] {
            s.scenario_set_tower_hp(team, k, 0).expect("a princess tower down");
        }
    }
    s.tick();
    let wizard = s.scenario_spawn_now(Team::Red, "IceWizard", n((17000, 31000)), None).expect("the Ice Wizard");
    let shooter = s.scenario_spawn_now(Team::Blue, who, n(at), None).expect("the shooter");
    let target = s.scenario_spawn_now(Team::Red, foe, n(foe_at), None).expect("its target");
    let (mut entry, mut slowed, mut last) = (None, false, 0);
    for _ in 0..200 {
        assert!(s.debug_set_pos(shooter, n(at)) && s.debug_set_pos(wizard, n((17000, 31000))));
        s.debug_set_pos(target, n(foe_at));
        s.tick();
        let e = s.entity(shooter).expect("the shooter");
        assert!(e.attack_ms < card_stat(&s, who).hit_speed_ms, "the scene drifted: it shot before the kill");
        let Some(from) = entry else {
            if e.attack_ms > 0 {
                entry = Some(e.attack_ms);
                let p = e.pos;
                s.scenario_projectile_in_flight(wizard, Some(shooter), p, p).expect("his shot");
            }
            continue;
        };
        slowed |= e.attack_ms - last == 35;
        last = e.attack_ms;
        if e.attack_ms >= from + run {
            assert!(slowed, "the scene drifted: it was never slowed");
            assert!(s.debug_set_hp(target, 0));
            for _ in 0..40 {
                s.debug_set_pos(shooter, n(at));
                s.debug_set_pos(wizard, n((17000, 31000)));
                s.tick();
                if s.entity(shooter).is_none() || s.projectiles().iter().any(|p| p.firer == Some(shooter)) {
                    return true;
                }
            }
            return false;
        }
    }
    panic!("the scene drifted: {who} never swung at {foe}");
}

/// Plant: lost_shot_by_sum.
#[test]
fn a_slowed_first_swing_runs_on_to_its_shot() {
    let scene = |arm| slowed_swing_fires(arm, "Firecracker", "Skeleton", S_AT, IN_AT, 300);
    assert!(scene(LostTargetShotEntry::Client16635FlagAtEntry), "client16635_flag_at_entry: the shot at the corpse");
    assert!(!scene(LostTargetShotEntry::ProgressAndLoadSum), "progress_and_load_sum: the slowed swing waits");
}

/// Plant: lost_shot_by_sum.
#[test]
fn a_wall_breaker_whose_building_dies_in_its_charge_blows_up() {
    let scene = |arm| slowed_swing_fires(arm, "Wallbreakers", "Cannon", (9000, 12000), (9000, 13300), 70);
    assert!(scene(LostTargetShotEntry::Client16635FlagAtEntry), "client16635_flag_at_entry: it blows up on the Cannon's point");
    assert!(!scene(LostTargetShotEntry::ProgressAndLoadSum), "progress_and_load_sum: it stands");
    assert_eq!(Calib::shipped().lost_target_shot_entry, LostTargetShotEntry::Client16635FlagAtEntry);
}
