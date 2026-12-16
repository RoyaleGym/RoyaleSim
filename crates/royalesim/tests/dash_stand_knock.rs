//! combat.DASH_STAND_KNOCK = client172612006_count_runs: a knockback does not end a dasher's stand (state.rs
//! `phase_path16402_for`, the pushback tick and the dash block).
//!
//! THE LAW, measured on client 17.456 (parity r120, 2 of 2 knocked stands in 42 recorded battles, both a Boss Bandit's): the
//! stand's count runs on through the knock, and the dash leaves on the first tick after it that the count has reached
//! DashCooldown.
//!
//! THE SCENE, on the 17.456 table: a Blue Boss Bandit (or a Bandit, whose dash columns are the same) stands for her dash at a
//! Knight held in place, and a Fireball lands on her in the stand. A Mega Knight ignores a Fireball's push.
//!
//! WHAT IS PINNED:
//!   1. under client172612006_count_runs both dash on the later of the tick an unknocked one does and the first tick after
//!      the knock; under stand_ends a whole new stand later;
//!   2. client172612006_boss_bandit_count_runs is the first for the Boss Bandit and stand_ends for the Bandit;
//!   3. the arms read by their ledger names; the shipped value is stand_ends.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test dash_stand_knock`):
//!   * `dash_knock_ends_stand` -- the new arms still end the stand: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DashStandKnock};
use royalesim::Team;

const ALL: DashStandKnock = DashStandKnock::Client172612006CountRuns;
const BOSS: DashStandKnock = DashStandKnock::Client172612006BossBanditCountRuns;
const OLD: DashStandKnock = DashStandKnock::StandEnds;

const KNIGHT_AT: (i32, i32) = (9500, 14500);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The tick of `who`'s first dash step, the point she left on it, and her pushed ticks (first, last) if a Fireball is cast at
/// a point on a tick.
fn dash(who: &str, arm: DashStandKnock, cast: Option<(u32, Vec2)>) -> (u32, Vec2, Option<(u32, u32)>) {
    let (me, knight_at) = ((9500, 5700), KNIGHT_AT);
    let mut calib = calib_17456();
    calib.dash_stand_knock = arm;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    let ids = s
        .scenario_spawn_batch(&[(Team::Red, "Knight", at(knight_at), None), (Team::Blue, who, at(me), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (knight, her) = (ids[0], ids[1]);
    let (kmax, hmax) = (s.entity(knight).expect("the Knight").max_hp, s.entity(her).expect("the dasher").max_hp);
    let mut knock: Option<(u32, u32)> = None;
    let mut prev = s.entity(her).expect("the dasher").pos;
    for t in 0..120u32 {
        if let Some((_, p)) = cast.filter(|c| c.0 == t) {
            s.spawn_unit(Team::Red, "Fireball", p, None).expect("the Fireball");
        }
        assert!(s.debug_set_pos(knight, at(knight_at)) && s.debug_set_hp(knight, kmax) && s.debug_set_hp(her, hmax));
        s.tick();
        let m = s.entity(her).expect("the dasher");
        if m.push_active {
            knock = Some((knock.map_or(t, |k| k.0), t));
        } else if m.pos.dist2(prev) > (400 * i64::from(K)).pow(2) {
            return (t, prev, knock);
        }
        prev = m.pos;
    }
    panic!("{who}: no dash in 120 ticks (knock {knock:?})");
}

/// Every Fireball that lands inside `who`'s stand: whether she dashed on time (`runs_on`) or after a new stand. Returns how
/// many there were.
fn check(who: &str, arm: DashStandKnock, runs_on: bool) -> u32 {
    let (free, stand, none) = dash(who, arm, None);
    assert_eq!((none, dash(who, OLD, None).0), (None, free), "{who}: unknocked, the arms agree");
    // behind her from the Knight, so the push is toward him: pushed out of her sight of him she loses her target, and what
    // her stand does then is not measured
    let (dx, dy) = (i64::from(stand.x - at(KNIGHT_AT).x), i64::from(stand.y - at(KNIGHT_AT).y));
    let d = i64::from(stand.dist(at(KNIGHT_AT)));
    let tap = Vec2::new(stand.x + (dx * 600 * i64::from(K) / d) as i32, stand.y + (dy * 600 * i64::from(K) / d) as i32);
    let mut seen = 0;
    for cast in 0..60u32 {
        let (j, _, knock) = dash(who, arm, Some((cast, tap)));
        let Some((first, last)) = knock else { continue };
        // the stand is the 16 ticks before the flight
        if first + 14 < free || first + 2 > free {
            continue;
        }
        seen += 1;
        // the push's last step is on the tick after `last`
        let due = free.max(last + 2);
        if runs_on {
            assert_eq!(j, due, "{who} cast {cast}: pushed {first}..={last}, unknocked {free}, dashed {j}");
        } else {
            assert!(j >= last + 16, "{who} cast {cast}: pushed {first}..={last}, a new stand, dashed {j}");
        }
    }
    seen
}

/// (1) Plant: dash_knock_ends_stand.
#[test]
fn a_knocked_stand_counts_on_and_the_dash_leaves_on_time_or_right_after_the_knock() {
    for who in ["BossBandit", "Assassin"] {
        assert!(check(who, ALL, true) >= 3, "{who}: the scene drifted");
        assert!(check(who, OLD, false) >= 3, "{who}: the scene drifted");
    }
}

/// (2) Plant: dash_knock_ends_stand.
#[test]
fn the_narrow_arm_is_the_boss_bandits_alone() {
    assert!(check("BossBandit", BOSS, true) >= 3, "the scene drifted");
    assert!(check("Assassin", BOSS, false) >= 3, "the scene drifted");
}

/// (3)
#[test]
fn the_arms_read_by_their_ledger_names_and_none_is_shipped() {
    assert_eq!(DashStandKnock::from_calibration_name("client172612006_count_runs"), Some(ALL));
    assert_eq!(DashStandKnock::from_calibration_name("client172612006_boss_bandit_count_runs"), Some(BOSS));
    assert_eq!(DashStandKnock::from_calibration_name("stand_ends"), Some(OLD));
    assert_eq!(Calib::shipped().dash_stand_knock, OLD);
}
