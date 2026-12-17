//! combat.RETARGET_WAIT_WHILE_HELD = client172612006_hold_first_at_loss: a post-kill wait whose unit a stun landed on at
//! its target's death counts the hold's first phase where it finds the kill, and pauses from the hold's next phase
//! (state.rs `phase_target`, `retarget_wait_hold_own_first`; entity.rs wait_held).
//!
//! THE LAW, measured on client 17.456 (parity r114, the six truth battles): an Electro Wizard with 45 hitpoints left,
//! zapping a Knight that attacked him, died on tick H, and his last zap (500 ms, -342) landed on the Knight on H. The
//! Knight's target reads none from H; his attack progress holds 2,000 through H + 13, reads 0 on H + 14, and he takes a
//! crown tower and walks on H + 15. The engine's held Target phases are H + 1 .. H + 10, so that is the stun's end + 5,
//! which client 16.635 also recorded for a kill on the tick a hit's stun landed (2 of 2; status.STUN_CLEARS_TARGET). Under
//! client16402_first_held_counts the engine finds the kill on H + 1, a held phase on which no wait ran yet, so it counts
//! H + 2 as the hold's first phase: 0 on H + 13 and the walk on H + 14, a tick early. The reference engine reads the same
//! way: the removal notice starts the target-lost countdown at the kill, and the stun switches the targeting component
//! off from the tick after the one whose visit took the countdown's first step.
//!
//! THE SCENE: the 17.456 table under its own arms, the Knight at level 16 and the Electro Wizard at 15 (the set's levels).
//! A Red Knight held at (9000, 21000), a Blue Electro Wizard held 3,000 off at full hitpoints (his zaps stun the Knight
//! once each hit speed), and a Blue Skeleton put 900 ahead of the Knight on tick `wait` and held there at 1 hitpoint, so
//! the Knight's first hit kills it; the Knight is let go on that kill. A search over `wait` finds a kill on a tick a zap
//! lands on the Knight (H, the set's case) and a kill 1 to 4 ticks before a zap lands (the control: the hold lands
//! inside the wait).
//!
//! THE SECOND SCENE, the arm's law where a wait starts without a kill found (combat.LOST_TARGET_SHOT): on the same table,
//! with combat.LOST_TARGET_SHOT = client172612006_kept_point, a Blue Firecracker held on (4,460, 16,688), a Red Cannon
//! 7,078 off (her first target, in her reach) and a Red Knight held 7,653 off (in her sight). Her first attack enters at
//! the full credit and the Cannon is struck to 0 hitpoints, so she keeps the swing with no target and fires on tick S;
//! the Target phase after the shot starts her post-kill wait as a kill's. A Red Zap (ZapFreeze, 500 ms) is put on her
//! point at the earliest tick that still lets the shot leave on S, so its stun lands on S, after her shot, as the
//! Electro Wizard's last zap landed on the Knight on H: she is held on the phase that starts her wait.
//!
//! combat.POST_KILL_WAIT_CLOCK = client16635_visits_from_removal, shipped since RoyaleSim 0.1.73, counts every wait by one clock and
//! leaves this key nothing to say (tests/post_kill_wait_clock.rs); both scenes run from_the_find, under which it speaks.
//!
//! WHAT IS PINNED:
//!   1. under client172612006_hold_first_at_loss the Knight's attack progress holds its kill-tick value through H + 13,
//!      reads 0 on H + 14, and his first step is on H + 15: the set's Knight;
//!   2. under client16402_first_held_counts (the arm before it) it reads 0 on H + 13 and he steps on H + 14;
//!   3. a zap landing inside the wait pauses it, and both arms give the same ticks;
//!   4. the arm reads by its ledger name and the ledger ships it;
//!   5. the second scene: under the candidate the Firecracker's wait counts its start, S + 1, as the hold's first phase
//!      and she takes her next target on S + 15, the Knight's H + 15; under client16402_first_held_counts on S + 14. Not measured on a
//!      client: the arm's own law at the third place a wait starts.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! wait_hold_at_loss`):
//!   * `loss_phase_hold_unmarked` -- the new arm leaves the hold at the wait's start unmarked: (1) and (5) go red, (2),
//!     (3) and (4) stay green.
//!   * `lost_shot_wait_hold_unmarked` -- the new arm leaves the hold unmarked where a lost target's shot starts the wait:
//!     (5) goes red, (1) to (4) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::entity::AttackPhase;
use royalesim::state::{BattleConfig, BattleState, CardTable, LostTargetShot, PostKillWaitClock, RetargetWaitWhileHeld};
use royalesim::Team;

/// The arm every client's battles ran to RoyaleSim 0.1.72.
const SHIPPED: RetargetWaitWhileHeld = RetargetWaitWhileHeld::Client16402FirstHeldCounts;
const CANDIDATE: RetargetWaitWhileHeld = RetargetWaitWhileHeld::Client172612006HoldFirstAtLoss;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// What one run of the scene saw.
#[derive(Debug, PartialEq, Eq)]
struct Run {
    /// The tick the Skeleton died on (H).
    kill: u32,
    /// The ticks on which a zap landed on the Knight (his stun rose), from the start.
    zaps: Vec<u32>,
    /// The Knight's attack progress after each tick from H on.
    progress: Vec<i32>,
    /// His first step after H, as an offset from H.
    step: Option<u32>,
}

fn scene(arm: RetargetWaitWhileHeld, wait: u32) -> Option<Run> {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.retarget_wait_while_held = arm;
    cfg.calib.post_kill_wait_clock = PostKillWaitClock::FromTheFind;
    cfg.card_level = [15, 16];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::new(0, cfg);
    let (w_at, k_at, sk_at) = (n(9000, 18000), n(9000, 21000), n(9000, 20100));
    let knight = s.scenario_spawn_now(Team::Red, "Knight", k_at, None).expect("the Knight");
    let wiz = s.scenario_spawn_now(Team::Blue, "ElectroWizard", w_at, None).expect("the Electro Wizard");
    let mut skel = None;
    let (mut kill, mut zaps, mut progress, mut step) = (None, Vec::new(), Vec::new(), None);
    let (mut last, mut stun_prev) = (k_at, 0);
    for t in 0..400u32 {
        if t == wait {
            skel = Some(s.scenario_spawn_now(Team::Blue, "Skeleton", sk_at, None).expect("the Skeleton"));
        }
        if s.entity(wiz).is_some() {
            let hw = s.entity(wiz).expect("him").max_hp;
            assert!(s.debug_set_pos(wiz, w_at) && s.debug_set_hp(wiz, hw));
        }
        if let Some(sk) = skel.filter(|sk| s.entity(*sk).is_some()) {
            assert!(s.debug_set_pos(sk, sk_at) && s.debug_set_hp(sk, 1));
        }
        if kill.is_none() {
            let hk = s.entity(knight).expect("the Knight").max_hp;
            assert!(s.debug_set_pos(knight, k_at) && s.debug_set_hp(knight, hk));
        }
        s.tick();
        let k = s.entity(knight)?;
        if k.stun_ms > stun_prev {
            zaps.push(t);
        }
        stun_prev = k.stun_ms;
        if kill.is_none() && skel.is_some_and(|sk| s.entity(sk).is_none()) {
            kill = Some(t);
            last = k.pos;
        }
        if let Some(h) = kill {
            progress.push(k.attack_ms);
            if k.pos != last {
                step = Some(t - h);
                break;
            }
        }
    }
    kill.map(|kill| Run { kill, zaps, progress, step })
}

/// The first Skeleton delay whose run satisfies `pick` under the shipped arm.
fn find_wait(pick: impl Fn(&Run) -> bool) -> u32 {
    (0..160u32)
        .find(|&w| scene(SHIPPED, w).is_some_and(|r| pick(&r)))
        .expect("the scene drifted: no Skeleton delay gives the timing searched for")
}

/// The set's case: a zap lands on the Knight on the kill tick.
fn zap_on_kill(r: &Run) -> bool {
    r.zaps.contains(&r.kill)
}

/// The control: no zap on the kill tick, one 1 to 4 ticks after it.
fn zap_inside_wait(r: &Run) -> bool {
    !r.zaps.contains(&r.kill) && r.zaps.iter().any(|&z| z > r.kill && z <= r.kill + 4)
}

/// (1): the candidate counts the hold's first phase where it finds the kill: 0 on H + 14, the first step on H + 15.
#[test]
fn a_stun_landing_on_the_kill_tick_spends_its_counted_phase_where_the_wait_starts() {
    let w = find_wait(zap_on_kill);
    let r = scene(CANDIDATE, w).expect("the Knight lives");
    assert!(zap_on_kill(&r), "the scene: the candidate's run differs before the kill ({r:?})");
    let held = r.progress[0];
    assert_ne!(held, 0, "the scene: the Knight's progress is not running at his kill ({r:?})");
    assert!(
        r.progress[..=13].iter().all(|&p| p == held),
        "client172612006_hold_first_at_loss: the Knight's progress holds {held} through H + 13 ({:?})",
        r.progress
    );
    assert_eq!(r.progress.get(14), Some(&0), "client172612006_hold_first_at_loss: the progress reads 0 on H + 14 ({:?})", r.progress);
    assert_eq!(r.step, Some(15), "client172612006_hold_first_at_loss: the Knight's first step is on H + 15, the set's");
}

/// (2): the shipped arm counts the hold's second phase: 0 on H + 13, the first step on H + 14.
#[test]
fn the_shipped_arm_walks_a_tick_early() {
    let w = find_wait(zap_on_kill);
    let r = scene(SHIPPED, w).expect("the Knight lives");
    let held = r.progress[0];
    assert!(r.progress[..=12].iter().all(|&p| p == held), "client16402_first_held_counts: the progress holds through H + 12 ({:?})", r.progress);
    assert_eq!(r.progress.get(13), Some(&0), "client16402_first_held_counts: the progress reads 0 on H + 13 ({:?})", r.progress);
    assert_eq!(r.step, Some(14), "client16402_first_held_counts: the Knight's first step is on H + 14");
}

/// (3): a zap that lands inside the wait, after the kill tick, pauses it the same way under both arms.
#[test]
fn a_stun_landing_inside_the_wait_is_counted_as_before() {
    let w = find_wait(zap_inside_wait);
    let old = scene(SHIPPED, w).expect("the Knight lives");
    let new = scene(CANDIDATE, w).expect("the Knight lives");
    assert!(zap_inside_wait(&new), "the scene: the candidate's run differs before the kill ({new:?})");
    let step = old.step.expect("the Knight walks");
    assert!(step > 6, "the scene: the zap did not pause the Knight's wait (first step on H + {step})");
    assert_eq!(new, old, "client172612006_hold_first_at_loss: a hold landing inside the wait moved");
}

/// (4): the ledger's own names, and the shipped value.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_ledger_ships_it() {
    assert_eq!(RetargetWaitWhileHeld::from_calibration_name("client172612006_hold_first_at_loss"), Some(CANDIDATE));
    assert_eq!(
        royalesim::state::Calib::shipped().retarget_wait_while_held,
        CANDIDATE,
        "the shipped value since RoyaleSim 0.1.73"
    );
    let o: std::collections::BTreeMap<String, String> =
        [("combat.RETARGET_WAIT_WHILE_HELD".to_string(), "\"client172612006_hold_first_at_loss\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.retarget_wait_while_held, CANDIDATE);
}

/// What one run of the second scene saw, its ticks counted from the Cannon's death.
#[derive(Debug, PartialEq, Eq)]
struct ShotRun {
    /// The tick the Firecracker's shot left (S).
    shot: Option<u32>,
    /// The ticks on which her stun rose.
    zaps: Vec<u32>,
    /// The first tick after S on which she holds a target.
    retake: Option<u32>,
}

/// The second scene under `arm`, a Red Zap put on the Firecracker's point before tick `zap` (none: no Zap).
fn shot_scene(arm: RetargetWaitWhileHeld, zap: Option<u32>) -> ShotRun {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.retarget_wait_while_held = arm;
    cfg.calib.post_kill_wait_clock = PostKillWaitClock::FromTheFind;
    cfg.calib.lost_target_shot = LostTargetShot::Client172612006KeptPoint;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let (fc_at, cannon_at, knight_at) = (n(4460, 16688), n(8500, 22500), n(12000, 18000));
    let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", fc_at, None).expect("the Firecracker");
    let cannon = s.scenario_spawn_now(Team::Red, "Cannon", cannon_at, None).expect("the Cannon");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("the Knight");
    let (lt, hs) = (card_stat(&s, "Firecracker").load_time_ms, card_stat(&s, "Firecracker").hit_speed_ms);
    let tick_ms = s.config().calib.tick_ms;
    let mut entered = false;
    for _ in 0..400 {
        assert!(s.debug_set_pos(fc, fc_at) && s.debug_set_pos(knight, knight_at));
        let e = s.entity(fc).expect("the Firecracker");
        // The full-credit entry (state.rs phase_target): progress + load timer = 2 x LoadTime + a tick, in the windup.
        if e.target == Some(cannon) && e.attack_phase == AttackPhase::Windup && e.attack_ms < hs && e.attack_ms + e.attack_load_ms == 2 * lt + tick_ms {
            entered = true;
            break;
        }
        s.tick();
    }
    assert!(entered, "the scene drifted: the Firecracker never entered her first attack at the full credit");
    assert!(s.debug_set_hp(cannon, 0));
    let mut run = ShotRun { shot: None, zaps: Vec::new(), retake: None };
    let mut stun_prev = 0;
    for t in 0..80u32 {
        if zap == Some(t) {
            s.spawn_unit(Team::Red, "Zap", fc_at, None).expect("the Zap");
        }
        let hf = s.entity(fc).expect("the Firecracker").max_hp;
        assert!(s.debug_set_pos(fc, fc_at) && s.debug_set_hp(fc, hf) && s.debug_set_pos(knight, knight_at));
        s.tick();
        let e = s.entity(fc).expect("the Firecracker");
        if e.stun_ms > stun_prev {
            run.zaps.push(t);
        }
        stun_prev = e.stun_ms;
        if run.shot.is_none() && s.projectiles().iter().any(|p| p.firer == Some(fc)) {
            run.shot = Some(t);
        } else if run.shot.is_some() && e.target.is_some() {
            run.retake = Some(t);
            break;
        }
    }
    run
}

/// (5): where a lost target's shot starts the wait, a stun that landed on the shot's tick spends its counted phase there
/// under the candidate: the next target on S + 15, the Knight's H + 15; on S + 14 under the shipped arm.
#[test]
fn a_stun_landing_on_a_lost_targets_shot_spends_its_counted_phase_where_the_wait_starts() {
    let bare = shot_scene(SHIPPED, None);
    let shot = bare.shot.unwrap_or_else(|| panic!("the scene drifted: the Firecracker's kept swing never fired ({bare:?})"));
    assert!(bare.zaps.is_empty(), "the scene drifted: she is stunned with no Zap ({bare:?})");
    // The earliest Zap that leaves the shot on S: one landing before her Attack phase on S would hold the swing.
    let zap = (0..=shot + 1)
        .find(|&z| shot_scene(SHIPPED, Some(z)).shot == Some(shot))
        .expect("the scene drifted: no Zap leaves the shot on its tick");
    let old = shot_scene(SHIPPED, Some(zap));
    let new = shot_scene(CANDIDATE, Some(zap));
    assert_eq!(old.zaps, vec![shot], "the scene: the Zap's stun does not land on the shot's tick ({old:?})");
    assert_eq!((new.shot, &new.zaps), (Some(shot), &old.zaps), "the scene: the candidate's run differs before the wait ({new:?})");
    assert_eq!(
        new.retake.map(|t| t - shot),
        Some(15),
        "client172612006_hold_first_at_loss: the lost target's shot's wait counts the hold's first phase where it starts, the next target on S + 15 ({new:?})"
    );
    assert_eq!(old.retake.map(|t| t - shot), Some(14), "client16402_first_held_counts: the next target on S + 14 ({old:?})");
}
