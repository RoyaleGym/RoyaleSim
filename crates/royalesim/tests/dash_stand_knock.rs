//! combat.DASH_STAND_KNOCK = client172612006_count_runs: a knockback does not end a dasher's stand (state.rs
//! `phase_path16402_for`, the pushback tick and the dash block).
//!
//! THE LAW, measured on client 17.456 (7 of 7 recorded knocked stands: two Boss Bandits, two Bandits, three Mega
//! Knights): the stand's count runs on through the knock, and the dash leaves on the first tick after it that the count has
//! reached DashCooldown.
//!
//! THE SCENE, on the 17.456 table: a Blue Boss Bandit (or a Bandit, whose dash columns are the same) stands for her dash at a
//! Knight held in place, and a Fireball lands on her in the stand. A Mega Knight ignores a Fireball's push.
//!
//! WHAT IS PINNED:
//!   1. under client172612006_count_runs both dash on the later of the tick an unknocked one does and the first tick after
//!      the knock; under stand_ends a whole new stand later;
//!   2. the arms read by their ledger names; the shipped value is client172612006_count_runs;
//!   3. client172612006_count_runs_homes (both 17.456 setups since RoyaleSim 0.1.75, in place of client172612006_count_runs;
//!      recorded 17.456 battles: a Boss Bandit whose count ran out in a Fireball's knock stepped at her Skeleton's point as
//!      each tick began, and a Bandit at a Goblin Cage's centre): a dash whose count ran out during the knock leaves on the
//!      first tick after it as under count_runs, and each of its flight steps aims at the Knight's point as the tick began,
//!      the Knight moved 200 a tick across her way from her second flight tick on; on the tick after the Knight's death
//!      she takes one whole step at his last point, and walks from the next. Under client172612006_count_runs (the control)
//!      her flight keeps the departure's direction, off the moving Knight.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test dash_stand_knock`):
//!   * `dash_knock_ends_stand` -- the new arm still ends the stand: (1) goes red, and (3) too.
//!   * `knocked_dash_flies_to_cell` -- client172612006_count_runs_homes's dash still flies to the departure's cell: (3) goes
//!     red.
//!   * `client17456_measured_arms_dropped` (client_arms.rs `client_overrides`) -- the 17.456 setups run the ledger's
//!     count_runs: (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DashStandKnock};
use royalesim::Team;

const ALL: DashStandKnock = DashStandKnock::Client172612006CountRuns;
const OLD: DashStandKnock = DashStandKnock::StandEnds;
const HOMES: DashStandKnock = DashStandKnock::Client172612006CountRunsHomes;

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

/// (2)
#[test]
fn the_arms_read_by_their_ledger_names_and_the_ledger_ships_count_runs() {
    assert_eq!(DashStandKnock::from_calibration_name("client172612006_count_runs"), Some(ALL));
    assert_eq!(DashStandKnock::from_calibration_name("client172612006_count_runs_homes"), Some(HOMES));
    assert_eq!(DashStandKnock::from_calibration_name("stand_ends"), Some(OLD));
    assert_eq!(Calib::shipped().dash_stand_knock, ALL);
}

fn native(v: Vec2) -> (i32, i32) {
    (v.x / K, v.y / K)
}

/// The flight of `who` under `arm` with a Fireball cast at `tap` on tick `cast`, from its first step: per tick, (her point
/// before it, her point after it, the Knight's point as it began, None once he is gone). From her second flight tick the
/// Knight is moved 200 across her way before each tick, and on her `kill`-th flight tick (counted from 0) he is put at
/// 0 hp before it, so he dies in it. None when the flight did not leave on the first tick after the knock with its count
/// already reached during the knock (an overdue stand).
#[allow(clippy::type_complexity)]
fn homing_flight(who: &str, arm: DashStandKnock, cast: u32, tap: Vec2, kill: usize) -> Option<Vec<((i32, i32), (i32, i32), Option<(i32, i32)>)>> {
    let (free, _, _) = dash(who, arm, None);
    let mut calib = calib_17456();
    calib.dash_stand_knock = arm;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    let ids = s
        .scenario_spawn_batch(&[(Team::Red, "Knight", at(KNIGHT_AT), None), (Team::Blue, who, at((9500, 5700)), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (knight, her) = (ids[0], ids[1]);
    let (kmax, hmax) = (s.entity(knight).expect("the Knight").max_hp, s.entity(her).expect("the dasher").max_hp);
    let mut knock: Option<(u32, u32)> = None;
    let mut kp = KNIGHT_AT;
    let mut rows = Vec::new();
    for t in 0..140u32 {
        if t == cast {
            s.spawn_unit(Team::Red, "Fireball", tap, None).expect("the Fireball");
        }
        let flying = !rows.is_empty();
        let alive = s.entity(knight).is_some();
        if alive {
            if flying {
                kp.0 += 200;
            }
            let hp = if flying && rows.len() == kill { 0 } else { kmax };
            assert!(s.debug_set_pos(knight, at(kp)) && s.debug_set_hp(knight, hp));
        }
        assert!(s.debug_set_hp(her, hmax));
        let before = native(s.entity(her).expect("the dasher").pos);
        s.tick();
        let m = s.entity(her).expect("the dasher");
        let after = native(m.pos);
        if !flying {
            if m.push_active {
                knock = Some((knock.map_or(t, |k| k.0), t));
                continue;
            }
            let (dx, dy) = (i64::from(after.0 - before.0), i64::from(after.1 - before.1));
            if dx * dx + dy * dy <= 400 * 400 {
                continue;
            }
            let (first, last) = knock?;
            if !(first + 2 <= free && free <= last + 1 && t == last + 2) {
                return None;
            }
        }
        rows.push((before, after, alive.then_some(kp)));
        if rows.len() >= kill + 3 {
            return Some(rows);
        }
    }
    panic!("{who}: no flight in 140 ticks (knock {knock:?})");
}

/// Whether `step` from `from` points at `to`, within about 1 degree.
fn aims_at(from: (i32, i32), step: (i32, i32), to: (i32, i32)) -> bool {
    let a = (i64::from(to.0 - from.0), i64::from(to.1 - from.1));
    let s = (i64::from(step.0), i64::from(step.1));
    let cross = s.0 * a.1 - s.1 * a.0;
    let dot = s.0 * a.0 + s.1 * a.1;
    let (ls, la) = (isqrt(s.0 * s.0 + s.1 * s.1), isqrt(a.0 * a.0 + a.1 * a.1));
    dot > 0 && cross.abs() * 50 <= ls * la
}

/// (3) combat.DASH_STAND_KNOCK = client172612006_count_runs_homes, both 17.456 setups. Plants: knocked_dash_flies_to_cell,
/// dash_knock_ends_stand, client17456_measured_arms_dropped.
#[test]
fn under_client172612006_count_runs_homes_an_overdue_dash_homes_on_its_target_and_ends_a_step_after_its_death() {
    for (name, c) in [("17.456", calib_17456()), ("17.456-20261207", calib_17456_20261207())] {
        assert_eq!(c.dash_stand_knock, HOMES, "{name}: the 17.456 setups name the homing arm");
    }
    const KILL: usize = 3;
    for who in ["BossBandit", "Assassin"] {
        let (free, stand, _) = dash(who, HOMES, None);
        let (dx, dy) = (i64::from(stand.x - at(KNIGHT_AT).x), i64::from(stand.y - at(KNIGHT_AT).y));
        let d = i64::from(stand.dist(at(KNIGHT_AT)));
        let tap = Vec2::new(stand.x + (dx * 600 * i64::from(K) / d) as i32, stand.y + (dy * 600 * i64::from(K) / d) as i32);
        let mut seen = 0;
        // every cast before her unknocked departure, as (1) sweeps: the Fireball flies to the tap from Red's King tower, so
        // it lands many ticks after its cast and a cast inside the stand's own ticks lands after she has left; a cast on or
        // after `free` can never knock her stand, and `homing_flight` keeps only the casts whose knock made it overdue
        for cast in 0..free {
            let Some(rows) = homing_flight(who, HOMES, cast, tap, KILL) else { continue };
            seen += 1;
            // every flight step before the death aims at the Knight's point as its tick began (the first at KNIGHT_AT)
            for (n, (a, b, k)) in rows.iter().take(KILL + 1).enumerate() {
                let step = (b.0 - a.0, b.1 - a.1);
                let to = k.unwrap_or_else(|| panic!("{who} cast {cast}: the Knight gone on flight tick {n}"));
                assert!(aims_at(*a, step, to), "{who} cast {cast}: flight tick {n} stepped {step:?} from {a:?}, not at the Knight's {to:?}: {rows:?}");
            }
            // the tick after his death: one whole step at his last point, then a walk
            let (a, b, k) = rows[KILL + 1];
            assert!(k.is_none(), "{who} cast {cast}: precondition: the Knight is gone on flight tick {}", KILL + 1);
            let step = (b.0 - a.0, b.1 - a.1);
            let last = rows[KILL].2.expect("his last point");
            let l = isqrt(i64::from(step.0).pow(2) + i64::from(step.1).pow(2));
            assert!(l >= 450 && aims_at(a, step, last), "{who} cast {cast}: the step after his death {step:?} ({l}) from {a:?}, his last point {last:?}");
            let (a, b, _) = rows[KILL + 2];
            let walk = isqrt(i64::from(b.0 - a.0).pow(2) + i64::from(b.1 - a.1).pow(2));
            assert!(walk < 150, "{who} cast {cast}: the dash went on after the step at his last point ({walk})");
            // count_runs, the control: the flight keeps its departure's line, off the moving Knight
            let old = homing_flight(who, ALL, cast, tap, KILL).unwrap_or_else(|| panic!("{who} cast {cast}: count_runs: no overdue flight"));
            let first = (old[0].1 .0 - old[0].0 .0, old[0].1 .1 - old[0].0 .1);
            let off = old.iter().take(KILL + 1).skip(2).any(|(a, b, k)| !aims_at(*a, (b.0 - a.0, b.1 - a.1), k.expect("the Knight")));
            let kept = old.iter().take(KILL).all(|(a, b, _)| aims_at(*a, (b.0 - a.0, b.1 - a.1), (a.0 + first.0 * 10, a.1 + first.1 * 10)));
            assert!(off && kept, "{who} cast {cast}: count_runs: the flight homed ({old:?})");
        }
        assert!(seen >= 1, "{who}: the scene drifted: no Fireball made an overdue stand");
    }
}
