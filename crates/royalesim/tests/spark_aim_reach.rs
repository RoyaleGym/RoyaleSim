//! combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested: a Firecracker's spark tests the step that reaches its
//! aim too (combat.rs `step_straight`, the one-way branch's aim step).
//!
//! THE LAW, measured on client 17.456 (parity r111, the six truth battles): a spark leaves the rocket's landing point aimed
//! its ProjectileRange (5000) out and flies it at 550 a tick, so its tenth step IS the aim step, 5000 from the landing
//! point. A building a spark reaches on that step loses the spark's damage on it, as one reached on the ninth does. The
//! set's evidence is a crown tower that loses a spark on two consecutive ticks, from two DIFFERENT sparks of one fan (a
//! spark hits a unit once): a side-1 king tower loses 93 on t888 and again on t889, and a king tower loses 93 on t2610 and
//! t2611 and again on t2669 and t2670 (59 ticks apart, one shot a 60). Under every arm before this one the engine took the
//! first of each pair and nothing on the next tick: the second spark's hit falls on ITS aim step, where a spark was gone
//! untested. 93 is a level-15 Firecracker's spark (FirecrackerExplosion's 25 x 372 %, the level-15 ladder), the only
//! 25-damage projectile in the 17.456 table.
//!
//! THE SCENE: the 17.456 table under its own arms, levels 15, past the opening lockout. A Blue Firecracker held on
//! (4904, 17327) shoots a Red Knight held on (8500, 22500), 6,300 off (inside her 6,000 plus his 500): the rocket lands on
//! the Knight and the fan's five sparks leave from there, aimed 5,000 out along the rocket's line turned -32, -16, 0, +16
//! and +32 degrees. Red's king tower stands on (9000, 29000), a square of half-side 1,400 (its collision radius, the square
//! a spark is tested against under combat.STRAIGHT_SHOT_BUILDING_REACH = client16635_sparks_too), 6,520 from the landing
//! point. Two sparks reach that square, on different steps, and the arithmetic is exact: the +32 spark's ninth step stands
//! 158 inside the tower's near face and its tenth 106 (but it has already hit), and the +16 spark's ninth step stands 420
//! outside the face, past its 400 test, and its TENTH, the aim step, 367 inside.
//!
//! WHAT IS PINNED (the king tower's hp after each tick call; the fan's sparks appear on `landed`, and a spark's first step
//! is the tick after it, so its ninth step lands on the landing + 9 and its tenth on the landing + 10):
//!   1. under client172612006_spark_aim_tested the tower loses a spark's 93 on the landing + 9 (the +32 spark) and again on
//!      the landing + 10 (the +16 spark's aim step), and on no other tick: the set's two consecutive drops;
//!   2. under client16402_aim_point_tested the tower loses 93 on the landing + 9 alone: the +16 spark is gone on its aim
//!      step, untested (the engine's arm before this one, and the 16.402 arm this candidate does not disturb);
//!   3. both arms read by their ledger name, the shipped value is unchanged, and the candidate is the ledger's.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test spark_aim_reach`):
//!   * `spark_aim_untested` -- the new arm's spark is still gone untested on the step that reaches its aim: (1) goes red,
//!     (2) and (3) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, StraightShotRangeEnd};
use royalesim::Team;

/// The Blue Firecracker (the shooter), the Red Knight it shoots (the rocket's target, and so the landing point) and Red's
/// king tower, all native.
const SHOOTER: (i32, i32) = (4904, 17327);
const TARGET: (i32, i32) = (8500, 22500);
const KING: (i32, i32) = (9000, 29000);
/// One level-15 spark's damage on a crown tower (the row's 25 at the level-15 ladder, its 100 % crown share).
const SPARK: i32 = 93;
/// Tick calls read: past the last spark's flight (the rocket needs ~9 ticks and the sparks 10 more).
const TICKS: u32 = 60;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The scene under `arm`: the Red king tower's hp after each of `TICKS` tick calls (the first the Firecracker's deploy),
/// and the tick the fan of five sparks appears on (the landing tick; `None` if it never does).
fn scene(arm: StraightShotRangeEnd) -> (Vec<i32>, Option<usize>) {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.straight_shot_range_end = arm;
    cfg.decks = [vec!["Firecracker".into(), "Knight".into()], vec!["Knight".into(), "Archer".into()]];
    cfg.card_level = [15, 15];
    cfg.tower_level = [15, 15];
    let mut s = BattleState::new(11, cfg);
    past_deploy_lockout(&mut s);
    let king = s
        .entities()
        .find(|e| e.team == Team::Red && e.kind.is_crown_tower() && e.pos == n(KING.0, KING.1))
        .map(|e| e.id)
        .expect("Red's king tower on (9000, 29000)");
    let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", n(SHOOTER.0, SHOOTER.1), None).expect("the Firecracker");
    let kn = s.scenario_spawn_now(Team::Red, "Knight", n(TARGET.0, TARGET.1), None).expect("the Knight");
    let full = s.entity(king).expect("the king tower").hp;
    let mut hp = Vec::with_capacity(TICKS as usize);
    let mut landed = None;
    for i in 0..TICKS {
        // Both units held where they were put, the Knight on full hp so the rocket always has its target.
        if s.entity(fc).is_some() {
            assert!(s.debug_set_pos(fc, n(SHOOTER.0, SHOOTER.1)));
        }
        if let Some(e) = s.entity(kn) {
            let m = e.max_hp;
            assert!(s.debug_set_pos(kn, n(TARGET.0, TARGET.1)) && s.debug_set_hp(kn, m));
        }
        s.tick();
        // The fan is five sparks of the Firecracker's own card, all born on the landing tick.
        let now = s.projectiles().iter().filter(|q| q.firer == Some(fc) && q.straight.is_some()).count();
        if landed.is_none() && now >= 5 {
            landed = Some(i as usize + 1);
        }
        hp.push(s.entity(king).map_or(0, |e| e.hp));
    }
    assert!(hp.iter().all(|&h| h <= full), "the tower never heals");
    (hp, landed)
}

/// The ticks a drop of `amount` lands on (1-based, the first tick call being 1).
fn drops(hp: &[i32], amount: i32) -> Vec<usize> {
    let mut out = Vec::new();
    let mut prev = hp[0];
    for (i, &h) in hp.iter().enumerate() {
        if prev - h == amount {
            out.push(i + 1);
        }
        prev = h;
    }
    out
}

/// (1) and (2): the aim step is tested under the new arm and not under the shipped one.
#[test]
fn a_spark_tests_the_step_that_reaches_its_aim() {
    let (shipped, shipped_on) = scene(StraightShotRangeEnd::Client16402AimPointTested);
    let (candidate, candidate_on) = scene(StraightShotRangeEnd::Client172612006SparkAimTested);
    assert_eq!(shipped_on, candidate_on, "the rocket lands on the same tick under both arms (the arm is the spark's aim step, not its flight)");
    let landed = candidate_on.expect("the rocket's sparks appear");
    assert_eq!(
        drops(&shipped, SPARK),
        vec![landed + 9],
        "client16402_aim_point_tested: only the +32 spark's ninth step reaches the tower's square; the +16 spark is gone on its aim step (the landing + 10), untested: {shipped:?}"
    );
    assert_eq!(
        drops(&candidate, SPARK),
        vec![landed + 9, landed + 10],
        "client172612006_spark_aim_tested: the tower loses a spark on the landing + 9 and again on the landing + 10, the +16 spark's aim step, as the set's king tower does on two consecutive ticks: {candidate:?}"
    );
}

/// (3): the ledger's own names, and the shipped value untouched.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_default_is_unchanged() {
    assert_eq!(
        StraightShotRangeEnd::from_calibration_name("client172612006_spark_aim_tested"),
        Some(StraightShotRangeEnd::Client172612006SparkAimTested)
    );
    assert_eq!(
        StraightShotRangeEnd::from_calibration_name("client16402_aim_point_tested"),
        Some(StraightShotRangeEnd::Client16402AimPointTested)
    );
    assert_eq!(
        royalesim::state::Calib::shipped().straight_shot_range_end,
        StraightShotRangeEnd::Client16402AimPointTested,
        "the shipped value is client16402_aim_point_tested; the candidate is selectable by override alone"
    );
    let o: std::collections::BTreeMap<String, String> =
        [("combat.STRAIGHT_SHOT_RANGE_END".to_string(), "\"client172612006_spark_aim_tested\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.straight_shot_range_end, StraightShotRangeEnd::Client172612006SparkAimTested);
}
