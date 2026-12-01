//! A KNOCKED UNIT'S TARGET -- calibration targeting.KNOCKED_TARGET_HOLD, target.rs `decide`, `knocked_lets_go`.
//!
//! THE READING (client 15.535.29): a unit in a knock ladder (its own attack's recoil, or a push) holding a target that is
//! not a crown tower keeps it on every tick its centre is within SightRange + both radii + 25 (1,450 ticks, the largest
//! +24 past round sight) and lets it go on the first tick past that, 9 of 9 (+70 to +170: a Sparky in its own recoil
//! four times, an AxeMan and Musketeers pushed). sp-il-8b9b t509-512: a Sparky fired at a Hog Rider from 377 inside its
//! round sight, its recoil carried it to 54 inside (held) and then 70 past (let go, the princess tower taken).
//!
//! The scene: a blue Sparky fires at a red Knight held still 6,000 away (its round sight 5,000 + 1,000 + 500 = 6,500); its
//! recoil ladder carries it back past 6,525.
//!
//! A HOOKED UNIT ON A LADDER (targeting.KNOCKED_TARGET_HOLD = client16402_decides_on_ladder): a unit a hook drags is no
//! ladder decider, and a push that lands on it while it is dragged reads the 15.535.29 keep above (`knocked_lets_go`): past
//! its sight + both radii + 25 it lets its target go and rescans. The scene: tests/hook_release.rs's blue Fisherman hooks
//! a red Knight that is attacking a blue Giant; on the drag's first step the Giant is put far past the Knight's sight and
//! held there (the dragged Knight keeps it), and a blue Fireball is put down 1,000 north of the Knight.
//!
//! PLANT (regression): knocked_lost_target_held -> `a_recoiling_sparky_whose_target_dies_takes_the_next_under_client15535_rescans` red.
//!   RUSTFLAGS='--cfg clash_plant="knocked_lost_target_held"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!   --test knocked_target_hold
//! PLANT (regression): knocked_target_held (target.rs `knocked_lets_go`: the new arm keeps a knocked unit's target at any
//! distance) -> `under_client16402_decides_on_ladder_a_hooked_knight_pushed_past_its_sight_lets_its_target_go` red.
//!   RUSTFLAGS='--cfg clash_plant="knocked_target_held"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!   --test knocked_target_hold
//!
//! targeting.KNOCKED_LOST_TARGET = client15535_rescans (client 15.535.29: 28 of 28 ladders whose unit's target was gone
//! took a new one before the ladder ended): a laddered unit with no live target decides as one off the ladder would.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, KnockedLostTarget, KnockedTargetHold};
use royalesim::EntityId;
use royalesim::Team;

const SPARKY_AT: (i32, i32) = (9000, 6500);
const KNIGHT_AT: (i32, i32) = (9000, 12500);
/// targeting.LOGIC_RANGE_EXTENSION_TO_KEEP_TARGET, native.
const KEEP_EXTENSION: i64 = 25;

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The Sparky's ladder ticks after its first shot: (the start-of-tick centre distance less its round sight + both radii +
/// 25, native; whether it still held the Knight after the tick).
fn ladder(arm: KnockedTargetHold) -> Vec<(i64, bool)> {
    let mut cfg = config();
    cfg.calib.knocked_target_hold = arm;
    let mut s = BattleState::new(3, cfg);
    let sparky = s.scenario_spawn_now(Team::Blue, "ZapMachine", at(SPARKY_AT), None).expect("the Sparky");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", at(KNIGHT_AT), Some(100_000)).expect("the Knight");
    let mut out = Vec::new();
    for _ in 0..400 {
        assert!(s.debug_set_pos(knight, at(KNIGHT_AT)));
        let (sp, kn) = (s.entity(sparky).expect("the Sparky"), s.entity(knight).expect("the Knight"));
        let knocked = sp.push_active;
        let sight = s.config().cards.get(sp.card_idx).sight_range as i64;
        let (dx, dy) = ((kn.pos.x - sp.pos.x) as i64, (kn.pos.y - sp.pos.y) as i64);
        let past = (isqrt(dx * dx + dy * dy) - sight - sp.radius as i64 - kn.radius as i64) / K as i64 - KEEP_EXTENSION;
        s.tick();
        if knocked {
            out.push((past, s.entity(sparky).expect("the Sparky").target == Some(knight)));
        } else if !out.is_empty() {
            break;
        }
    }
    assert!(!out.is_empty(), "the scene drifted: the Sparky never recoiled");
    assert!(out.iter().any(|&(p, _)| p > 0), "vacuous: the recoil never carried the Sparky past its keep reach: {out:?}");
    out
}

#[test]
fn the_old_arm_keeps_a_knocked_units_target() {
    // since parity r82 client 16.402 ships client16402_decides_on_ladder; client 15.535.29 keeps client15535_sight_keep
    // (the 15.535.29 arm list, retired in RoyaleSim 0.1.62)
    assert_eq!(Calib::shipped().knocked_target_hold, KnockedTargetHold::Client16402DecidesOnLadder);
    let out = ladder(KnockedTargetHold::HeldWhileKnocked);
    assert!(out.iter().all(|&(_, held)| held), "held_while_knocked (the arm before the c4 flip) let the Knight go: {out:?}");
}

/// Where the second red Knight stands: 3,000 beside the Sparky's start, inside its reach.
const SECOND_AT: (i32, i32) = (SPARKY_AT.0 + 3000, SPARKY_AT.1);

/// The Sparky's ladder ticks after its first shot's recoil: on the ladder's first tick its Knight is killed and a second
/// red Knight is put down at SECOND_AT; whether it held the second Knight after each later ladder tick, under
/// targeting.KNOCKED_LOST_TARGET = `arm` (KNOCKED_TARGET_HOLD = held_while_knocked, whose knocked block reads
/// KNOCKED_LOST_TARGET; under the shipped client16402_decides_on_ladder a unit on a ladder decides as one off it would,
/// whatever KNOCKED_LOST_TARGET says).
fn ladder_after_kill(arm: KnockedLostTarget) -> Vec<bool> {
    let mut cfg = config();
    cfg.calib.knocked_target_hold = KnockedTargetHold::HeldWhileKnocked;
    cfg.calib.knocked_lost_target = arm;
    let mut s = BattleState::new(3, cfg);
    let sparky = s.scenario_spawn_now(Team::Blue, "ZapMachine", at(SPARKY_AT), None).expect("the Sparky");
    let first = s.scenario_spawn_now(Team::Red, "Knight", at(KNIGHT_AT), Some(100_000)).expect("the first Knight");
    let mut second = None;
    let mut out = Vec::new();
    for _ in 0..400 {
        if s.entity(first).is_some() {
            assert!(s.debug_set_pos(first, at(KNIGHT_AT)));
        }
        if let Some(k) = second.filter(|k| s.entity(*k).is_some()) {
            assert!(s.debug_set_pos(k, at(SECOND_AT)));
        }
        s.tick();
        let (pushed, target) = {
            let sp = s.entity(sparky).expect("the Sparky");
            (sp.push_active, sp.target)
        };
        if pushed {
            if second.is_none() {
                assert!(s.debug_set_hp(first, 0));
                second = Some(s.scenario_spawn_now(Team::Red, "Knight", at(SECOND_AT), Some(100_000)).expect("the second Knight"));
                continue;
            }
            out.push(target.is_some() && target == second);
        } else if !out.is_empty() {
            break;
        }
    }
    assert!(out.len() >= 3, "the scene drifted: fewer than 3 ladder ticks after the first Knight's death: {out:?}");
    out
}

/// Plant: knocked_lost_target_held.
#[test]
fn a_recoiling_sparky_whose_target_dies_takes_the_next_under_client15535_rescans() {
    let new = ladder_after_kill(KnockedLostTarget::Client15535Rescans);
    assert!(new.iter().any(|&held| held), "client15535_rescans: the Sparky took no target on its ladder: {new:?}");
    // NOT VACUOUS: held_none holds none to the ladder's end.
    let old = ladder_after_kill(KnockedLostTarget::HeldNone);
    assert!(old.iter().all(|&held| !held), "held_none: the Sparky took the second Knight on its ladder: {old:?}");
}

/// A blue Firecracker shooting at a red Knight held 5,000 ahead; from its recoil's first ladder tick the Knight is put `ahead`
/// of it each tick (7,600: past its keep reach 6,000 + 25 + both radii, inside its sight + both radii + 25; 6,500: inside its
/// keep reach) and a second red Knight 3,000 beside its ladder's start, held there: whether it held the second Knight after
/// each later ladder tick, under targeting.KNOCKED_TARGET_HOLD = `arm`.
fn recoil_switch(arm: KnockedTargetHold, ahead: i32) -> Vec<bool> {
    let mut cfg = config();
    cfg.calib.knocked_target_hold = arm;
    let mut s = BattleState::new(3, cfg);
    let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", at((9000, 6500)), None).expect("the Firecracker");
    let k1 = s.scenario_spawn_now(Team::Red, "Knight", at((9000, 11500)), Some(100_000)).expect("the Knight");
    let (mut k2, mut k2_at): (Option<EntityId>, Vec2) = (None, Vec2::default());
    let mut out = Vec::new();
    for _ in 0..300 {
        let f = s.entity(fc).expect("the Firecracker");
        let (knocked, fp) = (f.push_active, f.pos);
        if knocked && k2.is_none() {
            k2_at = Vec2::new(fp.x + 3000 * K, fp.y);
            k2 = Some(s.scenario_spawn_now(Team::Red, "Knight", k2_at, Some(100_000)).expect("the second Knight"));
        }
        let k1_at = if k2.is_some() { Vec2::new(fp.x, fp.y + ahead * K) } else { at((9000, 11500)) };
        assert!(s.debug_set_pos(k1, k1_at));
        if let Some(k) = k2 {
            assert!(s.debug_set_pos(k, k2_at));
        }
        s.tick();
        if knocked && k2.is_some() {
            out.push(s.entity(fc).expect("the Firecracker").target == k2);
        } else if !out.is_empty() {
            break;
        }
    }
    assert!(out.len() >= 3, "the scene drifted: {} ladder ticks after the second Knight", out.len());
    out
}

/// targeting.KNOCKED_TARGET_HOLD = client16402_decides_on_ladder (client 16.402, parity r81, live13: 89 of 102 clean ladders
/// with a nearer enemy and the held target past the keep reach took the nearest). Plant: knocked_ladder_holds.
#[test]
fn under_client16402_decides_on_ladder_a_recoiling_firecracker_takes_the_nearer_knight() {
    let new = recoil_switch(KnockedTargetHold::Client16402DecidesOnLadder, 7600);
    assert!(new.iter().any(|&b| b), "client16402_decides_on_ladder: never took the nearer Knight: {new:?}");
    // the control: inside its keep reach it keeps the first Knight
    let kept = recoil_switch(KnockedTargetHold::Client16402DecidesOnLadder, 6500);
    assert!(kept.iter().all(|&b| !b), "client16402_decides_on_ladder: let the Knight inside its keep reach go: {kept:?}");
}

/// The hooked Knight's scene (the module doc): the blue Fisherman, the red Knight 6,500 north of him, the blue Giant the
/// Knight attacks 1,500 behind it.
const FISHERMAN_AT: (i32, i32) = (9000, 11000);
const HOOKED_AT: (i32, i32) = (9000, 17500);
const GIANT_AT: (i32, i32) = (9000, 19000);
/// Where the Giant is held from the drag's first step: over 8,000 from the Knight, past its sight 5,500 + both radii + 25.
const GIANT_FAR: (i32, i32) = (16500, 21000);

/// The hooked Knight's scene under targeting.KNOCKED_TARGET_HOLD = `arm`: (whether the Knight held the Giant on the drag's
/// first step, whether it still held it after the tick that followed the Fireball's push).
fn hooked_and_pushed(arm: KnockedTargetHold) -> (bool, bool) {
    let mut cfg = config();
    cfg.calib.knocked_target_hold = arm;
    let mut s = BattleState::new(0, cfg);
    s.scenario_spawn_now(Team::Blue, "Fisherman", at(FISHERMAN_AT), None).expect("the Fisherman");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", at(HOOKED_AT), None).expect("the red Knight");
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", at(GIANT_AT), Some(100_000)).expect("the blue Giant");
    let mut giant_at = at(GIANT_AT);
    // Some(the Knight held the Giant on the drag's first step) from then on; the ticks since the Fireball went down.
    let mut first_step: Option<bool> = None;
    let mut since = 0;
    let mut pushed = false;
    for _ in 0..200 {
        assert!(s.debug_set_pos(giant, giant_at));
        let before = s.entity(knight).expect("the red Knight").pos;
        s.tick();
        let k = s.entity(knight).expect("the red Knight");
        if let Some(held) = first_step {
            if pushed {
                return (held, k.target == Some(giant));
            }
            pushed = k.push_active;
            since += 1;
            assert!(pushed || since < 3, "the scene drifted: the Fireball did not push the dragged Knight");
            continue;
        }
        let (dx, dy) = ((k.pos.x / K - before.x / K) as i64, (k.pos.y / K - before.y / K) as i64);
        if (505..=515).contains(&isqrt(dx * dx + dy * dy)) {
            first_step = Some(k.target == Some(giant));
            let p = k.pos;
            giant_at = at(GIANT_FAR);
            let aim = Vec2::new(p.x, p.y + 1000 * K);
            s.scenario_spell_in_flight(Team::Blue, "Fireball", None, aim, aim, 0).expect("the Fireball");
        }
    }
    panic!("the scene drifted: no drag of the red Knight");
}

/// targeting.KNOCKED_TARGET_HOLD = client16402_decides_on_ladder: a hooked Knight pushed while its target stands past its
/// sight + both radii + 25 lets it go; under held_while_knocked (the control) it keeps it. Plant: knocked_target_held.
#[test]
fn under_client16402_decides_on_ladder_a_hooked_knight_pushed_past_its_sight_lets_its_target_go() {
    let (held, kept) = hooked_and_pushed(KnockedTargetHold::Client16402DecidesOnLadder);
    assert!(held, "the scene drifted: the dragged Knight did not hold the Giant");
    assert!(!kept, "client16402_decides_on_ladder: the hooked Knight, pushed, kept the Giant past its sight");
    let (held, kept) = hooked_and_pushed(KnockedTargetHold::HeldWhileKnocked);
    assert!(held && kept, "held_while_knocked: the hooked Knight, pushed, let the Giant go (held on the drag: {held})");
}
