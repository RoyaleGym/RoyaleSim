//! spawner.SCHEDULED_UNIT_FIRST_UPDATE = client172612006_start_of_tick: a Graveyard Skeleton's creation-tick update meets
//! the other units where they stood before the tick's walk (state.rs `materialise_released`, `first_update`,
//! `start_board_for`; `Scratch::pre`).
//!
//! THE LAW, measured on client 17.456 (parity r113, the six truth battles): a Graveyard Skeleton born on (1000, 26000)
//! stands on its slot on its first frame. An enemy Skeleton walking past began that tick on (1680, 25229), 1,028 from the
//! slot and out of contact (two radii of 500), and ended its step on (1673, 25319), 957 from it. The engine's creation-tick
//! update (client_creation_tick) read the moved point and pushed the newborn (-30, 31) on its first frame; the client did
//! not. On the next tick the client pushed the walker (30, -31) and the newborn (-45, 39), the ordinary contact law from
//! the unpushed slot, and the engine's own contact law gives both from there. The three of the set's 24 Graveyard
//! Skeletons born against a STANDING body (an attacking Skeleton twice, a crown tower) were pushed on their first frame in
//! both engines, as client_creation_tick has it and as client 15.535.29's ten Graveyard fixtures measured. The reference
//! engine reads the same way: a unit an action spawns is registered with its visit at once, inside the tick's first
//! pending pass, before any component moves, over the tick's index as its pre-pass built it.
//!
//! THE SCENE: the 17.456 table under its own arms, points as placed. A Blue Graveyard cast on (7600, 10500) puts its first
//! Skeleton on (4100, 10500). A Red Knight (radius 500, as the Skeleton's) walks south along x = 3500 toward Blue's left
//! princess tower, 600 west of the slot. A first run with the Knight alone finds the tick on which its step takes it
//! inside 1,000 of the slot; the Knight is then put down so that this step is the one the Skeleton is born on: it begins
//! that tick out of contact and ends it inside, as the set's walker did.
//!
//! WHAT IS PINNED:
//!   1. client172612006_start_of_tick: the Skeleton's first frame is its slot, and the push comes on its next frame;
//!   2. client_creation_tick (the shipped arm): the first frame already carries the push, pointing away from the Knight's
//!      moved point, at most the contact law's cap of 150;
//!   3. client172612006_start_of_tick against a standing body: a Skeleton born overlapping a crown tower is pushed on its
//!      first frame, the client 15.535.29 frames tests/scheduled_first_update.rs pins for client_creation_tick;
//!   4. the arm reads by its ledger name and the shipped value is unchanged.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! scheduled_start_board`):
//!   * `scheduled_first_update_reads_moved` -- the new arm's units still step on the moved board: (1) goes red, (2), (3)
//!     and (4) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, ScheduledUnitFirstUpdate, TapSnap};
use royalesim::{EntityId, Team};

const NEW: ScheduledUnitFirstUpdate = ScheduledUnitFirstUpdate::Client172612006StartOfTick;
const SHIPPED: ScheduledUnitFirstUpdate = ScheduledUnitFirstUpdate::ClientCreationTick;
/// The Graveyard's cast, and the Knight's start: due north of its walk's line, x = 3500.
const CAST: (i32, i32) = (7600, 10500);
const KNIGHT: (i32, i32) = (3500, 13000);
/// The Skeleton row the Graveyard puts down.
const SKELETON: &str = "Graveyard_rework_Skeleton";

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn native(p: Vec2) -> (i32, i32) {
    (p.x / K, p.y / K)
}

fn dist(a: (i32, i32), b: (i32, i32)) -> i64 {
    let d = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    royalesim::fixed::isqrt(d.0 * d.0 + d.1 * d.1)
}

fn state(arm: ScheduledUnitFirstUpdate) -> BattleState {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    // The Graveyard goes down on its raw point (placement.TAP_SNAP's old arm, none).
    cfg.calib.placement_tap_snap = TapSnap::None;
    cfg.calib.scheduled_unit_first_update = arm;
    cfg.decks = [vec!["Graveyard".into(), "Knight".into()], vec!["Knight".into(), "Graveyard".into()]];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

fn skeleton(s: &BattleState) -> Option<EntityId> {
    s.entities().find(|v| v.team == Team::Blue && v.card == SKELETON).map(|v| v.id)
}

/// The contact distance of the Knight and the Skeleton, native: their two collision radii.
fn contact(s: &BattleState) -> i64 {
    i64::from((card_stat(s, "Knight").collision_radius + card_stat(s, SKELETON).collision_radius) / K)
}

/// The first Skeleton of a bare cast: (the tick call after the cast it is first on the board in, its first frame).
fn bare(arm: ScheduledUnitFirstUpdate) -> (u32, (i32, i32)) {
    let mut s = state(arm);
    s.spawn_unit(Team::Blue, "Graveyard", n(CAST), None).expect("cast the Graveyard");
    for k in 1..200u32 {
        s.tick();
        if let Some(id) = skeleton(&s) {
            return (k, native(s.entity(id).unwrap().pos));
        }
    }
    panic!("the scene drifted: the Graveyard put no Skeleton down in 200 ticks");
}

/// The Knight alone: its point after each tick call from its placement (index 0 is the point it was put on).
fn knight_walk(calls: u32) -> Vec<(i32, i32)> {
    let mut s = state(SHIPPED);
    let id = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT), None).expect("the Knight");
    let mut at = vec![native(s.entity(id).unwrap().pos)];
    for _ in 0..calls {
        s.tick();
        at.push(native(s.entity(id).expect("the Knight died on its walk").pos));
    }
    at
}

struct Seen {
    /// The Skeleton's slot (its first frame with no neighbour).
    slot: (i32, i32),
    /// The Knight's point before and after the Skeleton's creation call.
    knight: ((i32, i32), (i32, i32)),
    /// The Skeleton's first three frames.
    frames: Vec<(i32, i32)>,
}

/// The Graveyard cast, and the Knight put down so that the step that takes it into contact with the first slot is the
/// Skeleton's creation call.
fn scene(arm: ScheduledUnitFirstUpdate) -> Seen {
    let (born, slot) = bare(arm);
    assert_eq!(slot, (CAST.0 - 3500, CAST.1), "the scene drifted: the first slot");
    let walk = knight_walk(born);
    let s0 = state(arm);
    let r = contact(&s0);
    assert_eq!(r, 1000, "the scene drifted: the Knight's and the Skeleton's radii");
    let step = (1..walk.len()).find(|&c| dist(walk[c], slot) < r).expect("the scene drifted: the Knight never reaches the slot");
    assert!(step as u32 <= born, "the scene drifted: the Knight reaches the slot too late to be placed");
    // Put down before call `at`, the Knight has taken `step` calls when call `born` ends.
    let at = born + 1 - step as u32;
    let mut s = s0;
    s.spawn_unit(Team::Blue, "Graveyard", n(CAST), None).expect("cast the Graveyard");
    let mut knight = None;
    let mut before = (0, 0);
    for k in 1..=born {
        if k == at {
            knight = Some(s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT), None).expect("the Knight"));
        }
        if k == born {
            before = native(s.entity(knight.expect("the Knight is down")).unwrap().pos);
        }
        s.tick();
    }
    let knight = knight.expect("the Knight is down");
    let after = native(s.entity(knight).unwrap().pos);
    let id = skeleton(&s).expect("the scene drifted: the Skeleton is not born on its bare call");
    let mut frames = vec![native(s.entity(id).unwrap().pos)];
    for _ in 0..2 {
        s.tick();
        frames.push(native(s.entity(id).expect("the Skeleton died").pos));
    }
    Seen { slot, knight: (before, after), frames }
}

/// The scene's own law: the Knight begins the creation call out of contact with the slot and ends it inside.
fn check_crossing(seen: &Seen) {
    let (before, after) = seen.knight;
    assert!(dist(before, seen.slot) >= 1000, "the scene drifted: the Knight began the creation call in contact, {before:?}");
    assert!(dist(after, seen.slot) < 1000, "the scene drifted: the Knight ended the creation call out of contact, {after:?}");
}

/// (1): the candidate leaves the Skeleton on its slot on its first frame; the push comes on the next.
/// Plant: scheduled_first_update_reads_moved.
#[test]
fn a_graveyard_skeleton_meets_a_walker_where_it_began_the_tick() {
    let seen = scene(NEW);
    check_crossing(&seen);
    assert_eq!(seen.frames[0], seen.slot, "client172612006_start_of_tick: the first frame is the slot, as the set's Skeleton on its first frame");
    assert_ne!(seen.frames[1], seen.slot, "client172612006_start_of_tick: the contact push comes on the next frame");
}

/// (2): the shipped arm reads the Knight's moved point and pushes the Skeleton on its first frame, away from the Knight.
#[test]
fn the_shipped_arm_pushes_the_skeleton_off_the_walkers_moved_point() {
    let seen = scene(SHIPPED);
    check_crossing(&seen);
    let (first, slot, (_, moved)) = (seen.frames[0], seen.slot, seen.knight);
    let push = (first.0 - slot.0, first.1 - slot.1);
    let away = (slot.0 - moved.0, slot.1 - moved.1);
    assert_ne!(push, (0, 0), "client_creation_tick: the first frame carries the push");
    assert!(dist(seen.frames[0], seen.slot) <= 150, "client_creation_tick: the push {push:?} is past the contact cap");
    assert!(push.0 as i64 * away.0 as i64 + push.1 as i64 * away.1 as i64 > 0, "client_creation_tick: the push {push:?} points toward the Knight");
}

/// A Skeleton's first three frames, native.
type Frames = [(i32, i32); 3];

/// The two ub-gy slots whose Skeleton overlaps the Red left princess tower (3500, 25500), and the client's first three
/// frames of the Skeleton born on each (client 15.535.29; tests/scheduled_first_update.rs).
const IN_TOWER: [((i32, i32), Frames); 2] = [
    ((3000, 25500), [(2850, 25500), (2700, 25500), (2550, 25500)]),
    ((4500, 25000), [(4634, 24933), (4768, 24866), (4902, 24799)]),
];

/// The first three frames of the first Skeleton of a Blue Graveyard whose first slot is `slot`, on the shipped table
/// (the one those frames were read against).
fn in_tower(arm: ScheduledUnitFirstUpdate, slot: (i32, i32)) -> Vec<(i32, i32)> {
    let mut cfg = config();
    cfg.calib.scheduled_unit_first_update = arm;
    cfg.calib.placement_tap_snap = TapSnap::None;
    let mut s = BattleState::new(0, cfg);
    // The first slot lies 3,500 west of a cast left of the middle.
    s.spawn_unit(Team::Blue, "Graveyard", n((slot.0 + 3500, slot.1)), None).expect("cast the Graveyard");
    for _ in 1..200u32 {
        s.tick();
        if let Some(id) = skeleton(&s) {
            let mut frames = vec![native(s.entity(id).unwrap().pos)];
            for _ in 0..2 {
                s.tick();
                frames.push(native(s.entity(id).expect("the Skeleton died").pos));
            }
            return frames;
        }
    }
    panic!("the scene drifted: the Graveyard put no Skeleton down in 200 ticks");
}

/// (3): a standing body is where it began the tick, so the candidate pushes as the shipped arm does.
#[test]
fn a_standing_body_still_pushes_on_the_first_frame() {
    for (slot, client) in IN_TOWER {
        assert_eq!(in_tower(NEW, slot), client.to_vec(), "client172612006_start_of_tick: the first three frames on the slot {slot:?}");
    }
}

/// (4): the ledger's own names, and the shipped value untouched.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_default_is_unchanged() {
    assert_eq!(ScheduledUnitFirstUpdate::from_calibration_name("client172612006_start_of_tick"), Some(NEW));
    assert_eq!(
        royalesim::state::Calib::shipped().scheduled_unit_first_update,
        SHIPPED,
        "the shipped value is client_creation_tick; the candidate is selectable by override alone"
    );
    let o: std::collections::BTreeMap<String, String> =
        [("spawner.SCHEDULED_UNIT_FIRST_UPDATE".to_string(), "\"client172612006_start_of_tick\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.scheduled_unit_first_update, NEW);
}
