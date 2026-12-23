//! combat.TIMED_JUMP_KNOCK = client172612006_jump_waits: a knockback in flight does not end a timed jump (a dash with
//! DashConstantTime: the Mega Knight's); its clocks wait for the push (state.rs `phase_path16402_for`, the pushback tick and the
//! dash block).
//!
//! THE LAW, measured on client 17.456 (parity r122, 7 of 7 jumps knocked in flight): unpushed, the blow is on the jump's tick
//! plus 16; pushed for n ticks, on plus 16 plus n. After the push he flies straight at his target while it is out of his Range. One
//! recorded jump each: pushed after his blow, the jump ends on its time; pushed in the stand before it, he jumps on the stand's
//! own due tick, on the ladder, and flies from the ladder's last tick.
//!
//! THE SCENE, on the 17.456 table with the Mega Knight's IgnorePushback taken off (the client's one pusher of him is a Little
//! Prince's guard): he jumps at a Giant held in place, and a Fireball lands on him in flight.
//!
//! WHAT IS PINNED:
//!   1. every such jump's blow on D + 16 + n, and 250 a tick toward the Giant between the push and the blow;
//!   2. under jump_ends no blow comes by then;
//!   3. pushed after the blow, his dash state ends on the tick an unpushed one's does;
//!   4. pushed over the tick D his stand is due, his dash state begins on D, his flight on the ladder's last tick, and the blow
//!      comes 16 ticks after that;
//!   5. the arms read by their ledger names; the shipped value is jump_ends;
//!   6. both 17.456 setups run jump_waits and steps_on (RoyaleSim 0.1.74), and under the 17.456 setup's own calibration,
//!      untouched, a knocked jump's blow comes on D + 16 + n.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="timed_jump_knock_ends"' CARGO_TARGET_DIR=target/plant cargo test --test
//! timed_jump_knock`): the new arm still ends the jump: (1) goes red. timed_jump_landed_waits: a landed jump waits for the push:
//! (3) goes red. timed_jump_enters_after_knock: the jump starts after the ladder: (4) goes red. client17456_measured_arms_dropped
//! (client_arms.rs `client_overrides`): the 17.456 setups run the ledger's jump_ends: (6) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, DashStandKnock, TimedJumpArrival, TimedJumpKnock};
use royalesim::Team;

const NEW: TimedJumpKnock = TimedJumpKnock::Client172612006JumpWaits;
const OLD: TimedJumpKnock = TimedJumpKnock::JumpEnds;
const GIANT_AT: (i32, i32) = (9500, 14500);
const ME_AT: (i32, i32) = (9500, 7500);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn table() -> CardDb {
    let mut v: serde_json::Value = serde_json::from_str(royalesim::card::EMBEDDED_CARDS_172612006_JSON).expect("the 17.456 table");
    let mk = v["cards"].as_array_mut().expect("cards").iter_mut().find(|c| c["name"] == "MegaKnight").expect("the Mega Knight");
    assert_eq!(mk["ignore_pushback"], serde_json::Value::Bool(true), "data: the Mega Knight ships IgnorePushback");
    mk["ignore_pushback"] = serde_json::Value::Bool(false);
    CardDb::from_json_str(&v.to_string(), CardSource::DerivedJson).expect("the edited table parses")
}

/// One tick's end: his point, whether a push is on him, what the Giant lost.
#[derive(Clone, Copy, Debug)]
struct Row {
    pos: Vec2,
    push: bool,
    lost: i32,
    /// 0 none, 1 standing, 2 in the jump
    dash: i64,
}

fn run(db: &CardDb, arm: TimedJumpKnock, cast: Option<(usize, Vec2)>) -> Vec<Row> {
    let mut calib = calib_17456();
    calib.timed_jump_knock = arm;
    calib.dash_stand_knock = DashStandKnock::Client172612006CountRuns;
    run_with(db, calib, cast)
}

/// The scene's rows under `calib` as given.
fn run_with(db: &CardDb, calib: Calib, cast: Option<(usize, Vec2)>) -> Vec<Row> {
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    let ids = s
        .scenario_spawn_batch(&[(Team::Red, "Giant", at(GIANT_AT), None), (Team::Blue, "MegaKnight", at(ME_AT), None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (giant, me) = (ids[0], ids[1]);
    let (gmax, mmax) = (s.entity(giant).expect("the Giant").max_hp, s.entity(me).expect("the Mega Knight").max_hp);
    (0..110)
        .map(|t| {
            if let Some((_, p)) = cast.filter(|c| c.0 == t) {
                s.spawn_unit(Team::Red, "Fireball", p, None).expect("the Fireball");
            }
            assert!(s.debug_set_pos(giant, at(GIANT_AT)) && s.debug_set_hp(giant, gmax) && s.debug_set_hp(me, mmax));
            s.tick();
            let m = s.entity(me).expect("the Mega Knight");
            Row {
                pos: m.pos,
                push: m.push_active,
                lost: gmax - s.entity(giant).expect("the Giant").hp,
                dash: s.entity_extras(me).expect("the Mega Knight")[2],
            }
        })
        .collect()
}

fn step(r: &[Row], t: usize) -> i64 {
    i64::from(r[t].pos.dist(r[t - 1].pos)) / i64::from(K)
}

/// The unpushed jump: (its first moving tick, his point before it, the blow's loss).
fn free_jump(db: &CardDb) -> (usize, Vec2, i32) {
    let r = run(db, NEW, None);
    let d = (1..r.len()).find(|&t| step(&r, t) >= 240).expect("a jump");
    let blow = (d..r.len()).find(|&t| r[t].lost >= 300).expect("a blow");
    assert_eq!(blow, d + 16, "unpushed");
    (d, r[d - 1].pos, r[blow].lost)
}

/// The knocked jumps of `arm`: for each cast whose push lies inside the flight, (the rows, the first and last pushed ticks).
fn knocked(db: &CardDb, arm: TimedJumpKnock, d: usize, from: Vec2) -> Vec<(Vec<Row>, usize, usize)> {
    let mut out = Vec::new();
    // ahead of him on his way, so the push is back along it
    let tap = Vec2::new(from.x, from.y + 2500 * K);
    for cast in 0..d + 16 {
        let r = run(db, arm, Some((cast, tap)));
        let Some(a) = r.iter().position(|x| x.push) else { continue };
        let n = r[a..].iter().take_while(|x| x.push).count();
        // the push armed at the end of tick a moves him on a + 1 ..= a + n
        if a > d && a + 1 < d + 16 {
            out.push((r, a + 1, a + n));
        }
    }
    out
}

/// (1) Plant: timed_jump_knock_ends.
#[test]
fn a_knocked_jump_waits_for_the_push_and_lands_after_it() {
    let db = table();
    let (d, from, loss) = free_jump(&db);
    let all = knocked(&db, NEW, d, from);
    assert!(all.len() >= 3, "the scene drifted: {} knocked jumps", all.len());
    for (r, a, b) in &all {
        let want = d + 16 + (b - a + 1);
        let blow = (d..r.len()).find(|&t| r[t].lost >= loss - 50);
        assert_eq!(blow, Some(want), "pushed {a}..={b}, jumped {d}");
        let near = i64::from((3200 + 250) * K);
        for t in b + 1..want {
            if r[t - 1].pos.dist2(at(GIANT_AT)) > near * near {
                assert!((245..=250).contains(&step(r, t)), "pushed {a}..={b}: step {} on {t}", step(r, t));
                assert!(r[t].pos.dist2(at(GIANT_AT)) < r[t - 1].pos.dist2(at(GIANT_AT)), "pushed {a}..={b}: away on {t}");
            }
        }
    }
}

/// (2)
#[test]
fn the_old_arm_drops_the_jump() {
    let db = table();
    let (d, from, loss) = free_jump(&db);
    let all = knocked(&db, OLD, d, from);
    assert!(all.len() >= 3, "the scene drifted: {} knocked jumps", all.len());
    for (r, a, b) in &all {
        let due = d + 16 + (b - a + 1);
        assert!(r[d..=due].iter().all(|x| x.lost < loss - 50), "pushed {a}..={b}: a blow by {due}");
    }
}

/// The rows of each cast at `tap` whose push runs, with the first and last pushed ticks.
fn pushes(db: &CardDb, tap: Vec2) -> Vec<(Vec<Row>, usize, usize)> {
    (0..60)
        .filter_map(|cast| {
            let r = run(db, NEW, Some((cast, tap)));
            let a = r.iter().position(|x| x.push)?;
            let n = r[a..].iter().take_while(|x| x.push).count();
            Some((r, a + 1, a + n))
        })
        .collect()
}

/// (3) Plant: timed_jump_landed_waits.
#[test]
fn a_push_after_the_blow_leaves_the_jumps_end_where_it_was() {
    let db = table();
    let (d, _, _) = free_jump(&db);
    let free = run(&db, NEW, None);
    let end = (d..free.len()).find(|&t| free[t].dash != 2).expect("the jump ends");
    assert_eq!(end, d + 20, "unpushed");
    let tap = Vec2::new(free[d + 16].pos.x, free[d + 16].pos.y + 1000 * K);
    let mut seen = 0;
    for (r, a, b) in pushes(&db, tap) {
        if a > d + 16 && a <= d + 20 {
            seen += 1;
            assert!(step(&r, a) > 0, "the scene drifted: no push");
            assert_eq!((d..r.len()).find(|&t| r[t].dash != 2), Some(end), "pushed {a}..={b}, blow {}", d + 16);
        }
    }
    assert!(seen >= 2, "the scene drifted: {seen} landed jumps pushed");
}

/// (4) Plant: timed_jump_enters_after_knock.
#[test]
fn a_stand_due_on_the_ladder_jumps_there_and_flies_from_its_last_tick() {
    let db = table();
    let (d, from, loss) = free_jump(&db);
    // behind him, so the push is toward the Giant and he keeps him in sight
    let tap = Vec2::new(from.x, from.y - 600 * K);
    let (mut seen, mut bad) = (0, Vec::new());
    for (r, a, b) in pushes(&db, tap) {
        // the ladder covers D, and began inside the stand
        if a <= d && d < b && a + 14 > d {
            seen += 1;
            // the tick before D: a pushed stand is kept paused and reads 0; one the push has not reached yet (a == D) reads 1
            let (dash, want) = ((r[d - 1].dash, r[d].dash), (i64::from(a == d), 2));
            let last = step(&r, b);
            let blow = (d..r.len()).find(|&t| r[t].lost >= loss - 50);
            if dash != want || !(245..=250).contains(&last) || blow != Some(b + 16) {
                bad.push(format!("pushed {a}..={b}, due {d}: dash {dash:?} for {want:?}, step {last} on its last tick, blow {blow:?} for {}", b + 16));
            }
        }
    }
    assert!(bad.is_empty(), "{} of {seen}:\n{}", bad.len(), bad.join("\n"));
    assert!(seen >= 3, "the scene drifted: {seen} stands due on the ladder");
}

/// (5)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(TimedJumpKnock::from_calibration_name("client172612006_jump_waits"), Some(NEW));
    assert_eq!(TimedJumpKnock::from_calibration_name("jump_ends"), Some(OLD));
    assert_eq!(Calib::shipped().timed_jump_knock, OLD);
}

/// (6) Plant: client17456_measured_arms_dropped.
#[test]
fn both_17456_setups_run_the_waiting_jump() {
    for (name, c) in [("17.456", calib_17456()), ("17.456-20261207", calib_17456_20261207())] {
        assert_eq!(c.timed_jump_knock, NEW, "{name}");
        assert_eq!(c.timed_jump_arrival, TimedJumpArrival::Client172612006StepsOn, "{name}");
    }
    let db = table();
    let (d, from, loss) = free_jump(&db);
    // ahead of him on his way, as in (1)
    let tap = Vec2::new(from.x, from.y + 2500 * K);
    let mut seen = 0;
    for cast in 0..d + 16 {
        let r = run_with(&db, calib_17456(), Some((cast, tap)));
        let Some(a) = r.iter().position(|x| x.push) else { continue };
        let n = r[a..].iter().take_while(|x| x.push).count();
        if a > d && a + 1 < d + 16 {
            seen += 1;
            let blow = (d..r.len()).find(|&t| r[t].lost >= loss - 50);
            assert_eq!(blow, Some(d + 16 + n), "the 17.456 setup: pushed {}..={}, jumped {d}", a + 1, a + n);
        }
    }
    assert!(seen >= 3, "the scene drifted: {seen} knocked jumps");
}
