//! spawner.LIFE_STATE_FIRST_LOOK_AIM and spawner.LIFE_STATE_AIM_REPICK, read off the engine: where a Goblin Hut's
//! first look reads its aim (state.rs `note_first_looks`, `life_aim_pos`), and when the hut re-picks the aim its waves
//! hold (`life_repick_lost_aim`). Both ship their new arms since the 2026-09-28 round 9 flip,
//! start_of_tick_on_first_wave and on_aim_lost; every test names its arms.
//!
//! THE EVIDENCE, read off the 16.402 corpus with the engine's wave arithmetic (the ledger has the rows):
//!   - a first look on ActionDelay's end reads the aim's START-OF-TICK position: 5 first waves fit it only, none the
//!     post-move position only, 8 both; a hut waking from sleep reads the post-move one (3 only it, none the other);
//!   - a hut re-picks on the tick its aim dies or leaves its reach, and holds the new aim: one hut in one battle, whose
//!     next three waves fit only that rule.
//!
//! The scenes put a blue hut at (9000, 12500), north of its princess towers' reach, with red enemies north of it. A
//! wave's point is checked against the two candidate points of an aim (the line to it scaled to SpawnOffset, then
//! turned by +-SingleDeployOffsetAngle with the 1024 table, each step truncated toward zero:
//! spawner.LIFE_STATE_WAVE_POINT's shipped arithmetic), never against a copied number. WHAT IS PINNED:
//!   1. start_of_tick_on_first_wave: the first look's wave stands on a candidate of its aim's start-of-tick position
//!      (a Knight walking in reach), not of its post-move one; post_move: the other way round;
//!   2. start_of_tick_on_first_wave: a hut that slept and wakes to a walking Knight reads its post-move position;
//!   3. on_aim_lost: the aim dies between waves while a Cannon A is the nearest; a Cannon B is then moved nearer; the
//!      next two waves stand on A's candidates. on_wave: the next wave stands on B's;
//!   4. both keys ship their new arms;
//!   5. spawner.LIFE_STATE_AIM_ON_HOLD = client172612006_lost: a hut whose aim is a Cannon A is zapped while a Cannon B stands
//!      nearer: its next wave stands on B's candidates, though B has been moved back and A is the nearest again by then
//!      (the pick is made as the stun ends, not at the wave); kept: on A's;
//!   6. the same key: a hut zapped while it sleeps runs a whole interval out before it can spawn again; kept: it wakes at
//!      once for an enemy set down after the stun.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test life_state_aim`):
//!   * `life_first_look_post_move` -- the new arm reads the post-move position too: (1) goes red.
//!   * `life_repick_on_wave_only` -- the new arm re-picks only when a wave is due: (3) goes red.
//!   * `life_aim_kept_through_hold` -- the new arm still holds the aim through a stun: (5) and (6) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::formation::sin1024;
use royalesim::state::{BattleConfig, BattleState, Calib, LifeStateAimOnHold, LifeStateAimRepick, LifeStateFirstLookAim};
use royalesim::{EntityId, Team};

const HUT_AT: (i32, i32) = (9000, 12500);

/// A point in native units.
type Point = (i64, i64);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn native(p: Vec2) -> (i64, i64) {
    ((p.x / K) as i64, (p.y / K) as i64)
}

fn with_arms(first: LifeStateFirstLookAim, repick: LifeStateAimRepick) -> BattleConfig {
    let mut cfg = config();
    cfg.calib.life_state_first_look_aim = first;
    cfg.calib.life_state_aim_repick = repick;
    cfg
}

/// The two candidate points of a wave of the hut at `hut` aimed at `aim` (native), by the hut's own SpawnOffset and
/// SingleDeployOffsetAngle.
fn candidates(s: &BattleState, hut: (i64, i64), aim: (i64, i64)) -> [(i64, i64); 2] {
    let ls = card_stat(s, "GoblinHut").life_state.expect("the hut carries its controller");
    let off = (ls.offset / K) as i64;
    let (c, sn) = (sin1024(ls.offset_angle_deg + 90) as i64, sin1024(ls.offset_angle_deg) as i64);
    let (dx, dy) = (aim.0 - hut.0, aim.1 - hut.1);
    let n = isqrt(dx * dx + dy * dy).max(1);
    let (ux, uy) = (off * dx / n, off * dy / n);
    [(hut.0 + (ux * c - uy * sn) / 1024, hut.1 + (ux * sn + uy * c) / 1024), (hut.0 + (ux * c + uy * sn) / 1024, hut.1 + (uy * c - ux * sn) / 1024)]
}

/// One run: per tick k after the hut's play (k = 0 its creation tick), the watched enemies' positions after the tick,
/// and the waves as (k, point).
struct Run {
    s: BattleState,
    hut: (i64, i64),
    after: Vec<Vec<(i64, i64)>>,
    waves: Vec<(u32, (i64, i64))>,
}

/// A blue hut at HUT_AT, the red `enemies` set down first; `each(k, s)` runs before tick k.
fn run(cfg: BattleConfig, enemies: &[(&str, (i32, i32))], ticks: u32, mut each: impl FnMut(u32, &mut BattleState, &[EntityId])) -> Run {
    let mut s = BattleState::new(0, cfg);
    let ids: Vec<EntityId> = enemies.iter().map(|(card, p)| s.scenario_spawn_now(Team::Red, card, at(*p), None).expect("spawn an enemy")).collect();
    s.spawn_unit(Team::Blue, "GoblinHut", at(HUT_AT), None).expect("play the hut");
    let mut hut = None;
    let mut seen: Vec<EntityId> = Vec::new();
    let (mut after, mut waves) = (Vec::new(), Vec::new());
    for k in 0..ticks {
        each(k, &mut s, &ids);
        s.tick();
        // The play is created in the first tick's Spawn phase.
        hut = hut.or_else(|| s.entities().find(|v| v.card == "GoblinHut").map(|v| native(v.pos)));
        after.push(ids.iter().map(|id| s.entities().find(|v| v.id == *id).map_or((i64::MIN, i64::MIN), |v| native(v.pos))).collect());
        for v in s.entities().filter(|v| v.card == "SpearGoblin_Dummy") {
            if !seen.contains(&v.id) {
                seen.push(v.id);
                waves.push((k, native(v.pos)));
            }
        }
    }
    Run { s, hut: hut.expect("the hut stands"), after, waves }
}

/// A red Knight walking in the hut's reach when its first look comes: the look's wave, the Knight's start-of-tick
/// and post-move positions on the look tick.
fn first_look(first: LifeStateFirstLookAim) -> (Run, Point, Point, Point) {
    let r = run(with_arms(first, LifeStateAimRepick::OnWave), &[("Knight", (12000, 18000))], 40, |_, _, _| {});
    let &(k, wave) = r.waves.first().expect("the scene drifted: no first look's wave");
    assert_eq!(k, 20, "the scene drifted: the first wave came on {k}, not on the first look");
    let (start, moved) = (r.after[k as usize - 1][0], r.after[k as usize][0]);
    (r, wave, start, moved)
}

/// Plant: life_first_look_post_move.
#[test]
fn the_first_look_reads_the_start_of_tick_position_under_the_new_arm() {
    let (r, wave, start, moved) = first_look(LifeStateFirstLookAim::StartOfTickOnFirstWave);
    let (from_start, from_moved) = (candidates(&r.s, r.hut, start), candidates(&r.s, r.hut, moved));
    assert!(from_start.iter().all(|p| !from_moved.contains(p)), "vacuous: the Knight's two positions {start:?} and {moved:?} give a shared point");
    assert!(from_start.contains(&wave), "start_of_tick_on_first_wave: the first wave on {wave:?}, not on {from_start:?} (the Knight's start-of-tick {start:?}); post-move {from_moved:?}");
}

#[test]
fn the_first_look_reads_the_post_move_position_under_the_old_arm() {
    let (r, wave, _, moved) = first_look(LifeStateFirstLookAim::PostMove);
    let from_moved = candidates(&r.s, r.hut, moved);
    assert!(from_moved.contains(&wave), "post_move: the first wave on {wave:?}, not on {from_moved:?} (the Knight's post-move {moved:?})");
}

#[test]
fn a_wake_from_sleep_reads_the_post_move_position_under_the_new_arm() {
    // Nobody in reach on the first look (the hut sleeps); the Knight walks to the right bridge and into the reach.
    let r = run(with_arms(LifeStateFirstLookAim::StartOfTickOnFirstWave, LifeStateAimRepick::OnWave), &[("Knight", (10000, 22000))], 300, |_, _, _| {});
    let &(k, wave) = r.waves.first().expect("the scene drifted: the Knight never woke the hut");
    assert!(k > 21, "the scene drifted: the first wave on {k}, the first look's tick (the hut did not sleep)");
    let (start, moved) = (r.after[k as usize - 1][0], r.after[k as usize][0]);
    let (from_start, from_moved) = (candidates(&r.s, r.hut, start), candidates(&r.s, r.hut, moved));
    assert!(from_start.iter().all(|p| !from_moved.contains(p)), "vacuous: the Knight's two positions {start:?} and {moved:?} give a shared point");
    assert!(from_moved.contains(&wave), "a wake from sleep: the wave of {k} on {wave:?}, not on {from_moved:?} (the Knight's post-move {moved:?})");
}

/// Cannons north of the hut, out of their own range of it (centre more than 7100 away) and within the buildings'
/// wake reach (centre - 600 at most 7228): X (edge 6600) is the first aim; A (edge about 6862) is the nearest when X
/// dies before tick 30; B (edge about 7055) is moved to edge about 6778 before tick 40, nearer than A.
const X_AT: (i32, i32) = (9000, 19700);
const A_AT: (i32, i32) = (13000, 18800);
const B_AT: (i32, i32) = (4800, 18900);
const B_MOVED: (i32, i32) = (5000, 18700);

fn lost_aim(repick: LifeStateAimRepick) -> Run {
    run(with_arms(LifeStateFirstLookAim::PostMove, repick), &[("Cannon", X_AT), ("Cannon", A_AT), ("Cannon", B_AT)], 110, |k, s, ids| {
        if k == 30 {
            assert!(s.debug_set_hp(ids[0], 0), "the scene drifted: X is gone before tick 30");
        }
        if k == 40 {
            assert!(s.debug_set_pos(ids[2], at(B_MOVED)), "the scene drifted: B is gone before tick 40");
        }
    })
}

/// Plant: life_repick_on_wave_only.
#[test]
fn a_lost_aim_is_re_picked_on_the_tick_and_held_under_the_new_arm() {
    let r = lost_aim(LifeStateAimRepick::OnAimLost);
    assert_eq!(r.after[30][0], (i64::MIN, i64::MIN), "vacuous: X did not die on tick 30");
    let ticks: Vec<u32> = r.waves.iter().map(|w| w.0).collect();
    assert_eq!(ticks.get(..3), Some(&[20, 63, 107][..]), "the scene drifted: the wave ticks {ticks:?}");
    // Where the Cannons stand (a building's point may be snapped where it is set down): X before it dies, A and B
    // after B's move.
    let (x, a, b) = (candidates(&r.s, r.hut, r.after[20][0]), candidates(&r.s, r.hut, r.after[62][1]), candidates(&r.s, r.hut, r.after[62][2]));
    assert!(x.contains(&r.waves[0].1), "the first wave on {:?}, not on X's {x:?}", r.waves[0].1);
    assert!(a.iter().all(|p| !b.contains(p)), "vacuous: A and B give a shared point");
    for w in &r.waves[1..3] {
        assert!(a.contains(&w.1), "on_aim_lost: the wave of {} on {:?}, not on A's {a:?} (B's {b:?})", w.0, w.1);
    }
}

#[test]
fn a_lost_aim_is_re_picked_when_the_wave_is_due_under_the_old_arm() {
    let r = lost_aim(LifeStateAimRepick::OnWave);
    let b = candidates(&r.s, r.hut, r.after[62][2]);
    let w = r.waves.get(1).expect("the scene drifted: no second wave");
    assert_eq!(w.0, 63, "the scene drifted: the second wave on {}", w.0);
    assert!(b.contains(&w.1), "on_wave: the wave of 63 on {:?}, not on B's {b:?}, the nearest then", w.1);
}

#[test]
fn both_keys_ship_their_new_arms() {
    let c = Calib::shipped();
    assert_eq!(c.life_state_first_look_aim, LifeStateFirstLookAim::StartOfTickOnFirstWave, "start_of_tick_on_first_wave ships (a hypothesis, round 9)");
    assert_eq!(c.life_state_aim_repick, LifeStateAimRepick::OnAimLost, "on_aim_lost ships (a hypothesis, round 9: one hut in one battle)");
    assert_eq!(config().calib.life_state_first_look_aim, LifeStateFirstLookAim::StartOfTickOnFirstWave);
    assert_eq!(config().calib.life_state_aim_repick, LifeStateAimRepick::OnAimLost);
}

fn held_hut(arm: LifeStateAimOnHold) -> BattleConfig {
    let mut cfg = with_arms(LifeStateFirstLookAim::PostMove, LifeStateAimRepick::OnAimLost);
    cfg.calib.life_state_aim_on_hold = arm;
    cfg
}

/// The hut's aim is A from its first wave (tick 20). B stands nearer from tick 25 to tick 55; a red Zap is cast on the hut on
/// tick 28, and its stun is over by tick 50. Returns the run, the last tick the stun held the hut, and B's points.
fn zapped_hut(arm: LifeStateAimOnHold) -> (Run, u32) {
    let mut last_held = 0;
    let r = run(held_hut(arm), &[("Cannon", A_AT), ("Cannon", B_AT)], 110, |k, s, ids| {
        match k {
            25 => assert!(s.debug_set_pos(ids[1], at(B_MOVED)), "the scene drifted: B is gone before tick 25"),
            28 => s.spawn_unit(Team::Red, "Zap", at(HUT_AT), None).map(|_| ()).expect("a red Zap"),
            55 => assert!(s.debug_set_pos(ids[1], at(B_AT)), "the scene drifted: B is gone before tick 55"),
            _ => {}
        }
        if s.entities().any(|v| v.card == "GoblinHut" && v.stun_ms > 0) {
            last_held = k;
        }
    });
    (r, last_held)
}

/// Plant: life_aim_kept_through_hold.
#[test]
fn a_stunned_hut_takes_the_nearest_enemy_as_its_stun_ends() {
    for arm in [LifeStateAimOnHold::Kept, LifeStateAimOnHold::Client172612006Lost] {
        let (r, last_held) = zapped_hut(arm);
        assert!((30..54).contains(&last_held), "the scene drifted: the stun's last tick {last_held}");
        assert_eq!(r.waves[0].0, 20, "the scene drifted: the first wave on {}", r.waves[0].0);
        let (a, b) = (candidates(&r.s, r.hut, r.after[70][0]), candidates(&r.s, r.hut, r.after[70][1]));
        assert!(a.iter().all(|p| !b.contains(p)), "vacuous: A and B give a shared point");
        assert!(a.contains(&r.waves[0].1), "the scene drifted: the first wave on {:?}, not on A's {a:?}", r.waves[0].1);
        // Ten ticks of stun: the second wave is due ten later than the 63 of a free hut.
        let w = r.waves[1];
        assert!(w.0 > 63, "vacuous: the stun did not stand the clock: the second wave on {}", w.0);
        let want = if arm == LifeStateAimOnHold::Kept { a } else { b };
        assert!(want.contains(&w.1), "{arm:?}: the wave of {} on {:?}, not on {want:?} (A's {a:?}, B's {b:?})", w.0, w.1);
    }
}

/// Plant: life_aim_kept_through_hold.
#[test]
fn a_hut_stunned_asleep_runs_an_interval_out_before_it_wakes() {
    // No enemy until tick 60: the hut sleeps from its first look, is zapped on 30, and a Cannon stands in its reach from 60.
    let first_wave = |arm| {
        let mut held = false;
        let r = run(held_hut(arm), &[], 140, |k, s, _| {
            match k {
                30 => s.spawn_unit(Team::Red, "Zap", at(HUT_AT), None).map(|_| ()).expect("a red Zap"),
                60 => s.scenario_spawn_now(Team::Red, "Cannon", at(A_AT), None).map(|_| ()).expect("a red Cannon"),
                _ => {}
            }
            let now = s.entities().any(|v| v.card == "GoblinHut" && v.stun_ms > 0);
            held |= now;
            assert!(!(now && k >= 58), "the scene drifted: still stunned on tick {k}");
        });
        assert!(held, "vacuous: the Zap never stunned the hut");
        r.waves.first().expect("the scene drifted: no wave").0
    };
    let (kept, lost) = (first_wave(LifeStateAimOnHold::Kept), first_wave(LifeStateAimOnHold::Client172612006Lost));
    assert!((60..=61).contains(&kept), "kept: it wakes for the Cannon at once, a wave on {kept}");
    assert!((75..=100).contains(&lost), "client172612006_lost: the wave when the interval after the stun is out, not on {lost}");
}

#[test]
fn the_hold_arms_are_read_by_their_ledger_names() {
    assert_eq!(LifeStateAimOnHold::from_calibration_name("client172612006_lost"), Some(LifeStateAimOnHold::Client172612006Lost));
    assert_eq!(LifeStateAimOnHold::from_calibration_name("kept"), Some(LifeStateAimOnHold::Kept));
    assert_eq!(Calib::shipped().life_state_aim_on_hold, LifeStateAimOnHold::Kept);
}
