//! knockback.DEATH_SLIDE_KNOCK -- what a knockback that lands on a member still in its death-spawn slide does (state.rs
//! `phase_path16402_for`'s pushback tick, `slide_hold`; move16402.rs `pushback_hold_step`).
//!
//! THE READING (client172612006_slide_count_kept, run by both 17.456 setups since RoyaleSim 0.1.75; the ledger keeps
//! slide_waits): the slide is a count of ticks from the death (DeathSpawnRadius / 250, the birth tick spending one; a
//! dying troop's member under spawner.DEATH_SLIDE_STOP = move_count has its last move's tick as its cap, the same count),
//! and a knock landed on it rides the ticks the count has left: one step a tick toward the push's target at the ladder's
//! first speed, nothing taken off, then the ladder's back-step on the tick after the count runs out, and the slide never
//! starts again. Measured on client 17.456 (recorded battles): two Golemites a Log hit on the tick after the Golem's death
//! moved a constant 174 a tick for exactly 4 ticks, then 25 back, then walked; the engine's ladder ran 149, 124, ..., and
//! the slide took a 250 step after it.
//!
//! THE SCENE: a blue Golem at (9000, 9000) killed on the first tick (the death tick D: its Golemites appear 250 out on the
//! x axis), and a red Fireball put down on its landing point 1000 below the death point, so it lands as the slide runs.
//! The knock's tick K is the first tick a Golemite holds an armed push with its slide still on; the push's first speed
//! is read there. The scene runs on both 17.456 tables, each under its own setup (tests/common `calib_for_table`), the
//! old arm set over it for the control.
//!
//! WHAT IS PINNED:
//!   1. client172612006_slide_count_kept: each Golemite's steps from K + 1 are the push's first speed (to the native the
//!      1/256 heading truncates) for the 5 - (K - D) ticks the count has left, its slide over on the last; then one step
//!      of 25 back toward where it came from; then walking steps only (never the slide's 250 again);
//!   2. slide_waits (the old arm, non-vacuity): its first step from K + 1 is the ladder's, 25 short of the first speed;
//!   3. the ledger keeps slide_waits, and both 17.456 setups name the new arm.
//!
//! PLANTS (regression):
//!   * `death_slide_waits` -- the new arm's slide still waits for the ladder: (1) goes red.
//!     RUSTFLAGS='--cfg clash_plant="death_slide_waits"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test death_slide_knock
//!   * `client17456_measured_arms_dropped` (client_arms.rs `client_overrides`: the 17.456 setups run the ledger's
//!     slide_waits) -- (1) and (3) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DeathSlideKnock};
use royalesim::{EntityId, Team};

const LEVEL: i32 = 11;

fn native(v: Vec2) -> (i32, i32) {
    (v.x / K, v.y / K)
}

fn len((x, y): (i32, i32)) -> i32 {
    isqrt(i64::from(x) * i64::from(x) + i64::from(y) * i64::from(y)) as i32
}

/// One Golemite's track from the knock on: the push's first speed read on the knock's tick K, how many ticks after the
/// death K came, and for each tick from K + 1 the step it took and whether its slide still ran after it.
struct Track {
    speed: i32,
    knock_after_death: u32,
    steps: Vec<((i32, i32), bool)>,
}

/// The scene on `table` under its own setup, `arm` set over it when given: each Golemite's track over 16 ticks from K + 1.
fn tracks(table: CardTable, arm: Option<DeathSlideKnock>) -> Vec<Track> {
    let db = CardDb::load_table(table).unwrap_or_else(|e| panic!("{table:?}: {e}"));
    let calib = calib_for_table(&db);
    assert_eq!(calib.card_table, table);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    if let Some(a) = arm {
        cfg.calib.death_slide_knock = a;
    }
    let mut s = BattleState::new(7, cfg);
    let golem = s.scenario_spawn_now(Team::Blue, "Golem", t(900, 900), None).expect("the Golem");
    assert!(s.debug_set_hp(golem, 0));
    s.tick();
    let death = s.tick_count();
    assert!(s.entity(golem).is_none(), "{table:?} {arm:?}: precondition: the Golem died on the first tick");
    let mut ids: Vec<(u32, EntityId)> =
        find_live(&s, Team::Blue, "Golemite").into_iter().filter(|e| e.spawned_by.is_none()).map(|e| (e.team_seq, e.id)).collect();
    ids.sort();
    let ids: Vec<EntityId> = ids.into_iter().map(|(_, id)| id).collect();
    assert_eq!(ids.len(), 2, "{table:?} {arm:?}: precondition: two Golemites");
    assert!(ids.iter().all(|m| s.entity(*m).unwrap().death_slide_radius > 0), "{table:?} {arm:?}: precondition: both slide");
    let aim = t(900, 800);
    s.scenario_spell_in_flight(Team::Red, "Fireball", Some(LEVEL), aim, aim, 0).expect("the Fireball");
    let mut knocked: Option<(u32, Vec<i32>)> = None;
    for _ in 0..6 {
        s.tick();
        let views: Vec<_> = ids.iter().map(|m| s.entity(*m).expect("a Golemite died to the Fireball")).collect();
        if views.iter().all(|v| v.push_active && v.death_slide_radius > 0) {
            knocked = Some((s.tick_count() - death, views.iter().map(|v| v.push_speed).collect()));
            break;
        }
    }
    let (after, speeds) = knocked.unwrap_or_else(|| panic!("{table:?} {arm:?}: the scene drifted: no knock landed on both sliding Golemites"));
    let mut out: Vec<Track> = speeds.into_iter().map(|speed| Track { speed, knock_after_death: after, steps: Vec::new() }).collect();
    for _ in 0..16 {
        let before: Vec<Vec2> = ids.iter().map(|m| s.entity(*m).unwrap().pos).collect();
        s.tick();
        for (k, m) in ids.iter().enumerate() {
            let e = s.entity(*m).expect("a Golemite died");
            let (a, b) = (native(before[k]), native(e.pos));
            out[k].steps.push(((b.0 - a.0, b.1 - a.1), e.death_slide_radius > 0));
        }
    }
    out
}

/// knockback.DEATH_SLIDE_KNOCK = client172612006_slide_count_kept, both 17.456 setups (recorded 17.456 battles: two Golemites
/// a Log hit on the tick after their Golem's death moved 174 a tick for 4 ticks, then 25 back, then walked). Plants:
/// death_slide_waits, client17456_measured_arms_dropped.
#[test]
fn under_client172612006_slide_count_kept_a_knock_on_a_sliding_golemite_rides_the_slide_count_then_steps_back() {
    assert_eq!(Calib::shipped().death_slide_knock, DeathSlideKnock::SlideWaits, "the ledger keeps slide_waits");
    for (name, c) in [("17.456", calib_17456()), ("17.456-20261207", calib_17456_20261207())] {
        assert_eq!(c.death_slide_knock, DeathSlideKnock::Client172612006SlideCountKept, "{name}");
    }
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        for (k, tr) in tracks(table, None).into_iter().enumerate() {
            let left = 5 - tr.knock_after_death as usize;
            assert!((1..=4).contains(&tr.knock_after_death) && left >= 2, "{table:?} Golemite {k}: precondition: knocked on D + {} with 2 or more slide ticks left", tr.knock_after_death);
            assert!((100..=250).contains(&tr.speed), "{table:?} Golemite {k}: precondition: a push of some length, under the step cap ({})", tr.speed);
            // a step's 250 cap holds here too (`move_towards`)
            let want = tr.speed.min(250);
            for (n, (step, sliding)) in tr.steps.iter().take(left).enumerate() {
                let l = len(*step);
                assert!((want - 2..=want).contains(&l), "{table:?} Golemite {k}: step {n} after the knock is {step:?} ({l}), not the push's first speed {want}: {:?}", tr.steps);
                assert_eq!(*sliding, n + 1 < left, "{table:?} Golemite {k}: the slide ends on the count's last tick (step {n}): {:?}", tr.steps);
            }
            // the ladder's back-step (0 - 25), against the push's line
            let (back, sliding) = tr.steps[left];
            let first = tr.steps[0].0;
            assert!(!sliding && (24..=26).contains(&len(back)), "{table:?} Golemite {k}: the back-step is {back:?}: {:?}", tr.steps);
            assert!(back.0 * first.0 + back.1 * first.1 < 0, "{table:?} Golemite {k}: the back-step {back:?} goes back along {first:?}");
            // then it walks: no slide step again
            for (n, (step, sliding)) in tr.steps.iter().enumerate().skip(left + 1) {
                assert!(!sliding && len(*step) < 150, "{table:?} Golemite {k}: tick {n} after the knock took {step:?} (sliding {sliding}): {:?}", tr.steps);
            }
        }
        for (k, tr) in tracks(table, Some(DeathSlideKnock::SlideWaits)).into_iter().enumerate() {
            let l = len(tr.steps[0].0);
            assert!((tr.speed - 27..=tr.speed - 25).contains(&l), "{table:?} slide_waits, Golemite {k}: the first step after the knock is the ladder's ({l} of {}): {:?}", tr.speed, tr.steps);
        }
    }
}
