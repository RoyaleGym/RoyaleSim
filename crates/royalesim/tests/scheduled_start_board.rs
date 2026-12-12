//! spawner.SCHEDULED_UNIT_FIRST_UPDATE = client172612006_start_of_tick: a Graveyard Skeleton's creation-tick update meets
//! the other units where they stood before the tick's walk (state.rs `materialise_released`, `first_update`,
//! `start_board_lay`, `start_board_dying`; `Scratch::pre`).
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
//! THE REFERENCE ENGINE'S BOARD, read for the arm's other neighbours (none of them is in the 17.456 set): its pre-pass
//! index holds every unit of the tick's snapshot at its start point, so a unit that dies later in the tick stands there
//! too, and a unit handed over during the tick takes no part in it until the next cleanup. So under the arm the tick's
//! dying bodies (spawner.FIRST_STEP_DYING_BODIES) and dying parents (the units whose death released a unit that takes
//! its first update, which every such update meets as avoidance blockers) meet the newborn on their start points, and a
//! unit made after the walk began (an emission at the end of Move) is not on the board at all.
//!
//! THE SCENES: the 17.456 table under its own arms, points as placed.
//!   * A Blue Graveyard cast on (7600, 10500) puts its first Skeleton on (4100, 10500). A Red Knight (radius 500, as the
//!     Skeleton's) walks south along x = 3500 toward Blue's left princess tower, 600 west of the slot. A first run with
//!     the Knight alone finds the tick on which its step takes it inside 1,000 of the slot; the Knight is then put down so
//!     that this step is the one the Skeleton is born on: it begins that tick out of contact and ends it inside, as the
//!     set's walker did. In the dying variant the Knight stands at 0 hitpoints for that tick: it takes its step and dies
//!     in the tick's Reap. The 17.456 table's spawner.FIRST_STEP_DYING_CONTACT, client15535_avoidance_only, has a first
//!     update meet a dying body in its avoidance scan alone, which pushes nothing; the dying variant selects pushed, so
//!     the point the body stands on shows on the newborn's first frame.
//!   * A Blue Tombstone on (4800, 8800) emits its first Skeleton about 700 east of the slot. A first run with each alone
//!     finds the tick its first unit is on the board; the two are then put down so that both are made on one tick: the
//!     emission at the end of the Move phase, the Graveyard's Skeleton at the end of the Reap.
//!   * A Red Elixir Golem (radius 600) walks south along x = 3500 from (3500, 12000), 600 west of the slot, and stands at
//!     0 hitpoints for the Skeleton's creation call: it dies in that call's Reap and releases its two halves, so it is the
//!     call's dying parent. Put down so that it has been on the board for c calls when that call ends (its first 20 in
//!     deploy); the scene is played for every c the cast leaves room for.
//!
//! WHAT IS PINNED:
//!   1. client172612006_start_of_tick: the Skeleton's first frame is its slot, and the push comes on its next frame;
//!   2. client_creation_tick (the shipped arm): the first frame already carries the push, pointing away from the Knight's
//!      moved point, at most the contact law's cap of 150;
//!   3. client172612006_start_of_tick against a standing body: a Skeleton born overlapping a crown tower is pushed on its
//!      first frame, the client 15.535.29 frames tests/scheduled_first_update.rs pins for client_creation_tick;
//!   4. the arm reads by its ledger name and the shipped value is unchanged;
//!   5. a walker dying on the creation tick (FIRST_STEP_DYING_CONTACT = pushed): under the candidate the Skeleton stands
//!      on its slot (the dying Knight on its start point); under client_creation_tick it is pushed off the dying Knight's
//!      moved point;
//!   6. a unit made after the walk began: under the candidate the Tombstone's new Skeleton is not on the board and the
//!      Graveyard's Skeleton stands on its slot; under client_creation_tick the emission pushes it on its first frame.
//!      The scene selects spawner.SPAWNED_FIRST_STEP = client16402_same_tick (the shipped value): the 17.456 arms carry
//!      client172612006_births_unseen since RoyaleSim 0.1.71, which leaves the tick's late units out of a released unit's
//!      first update under either value of this key, so only the shipped value tells this key's two arms apart;
//!   7. a dying parent: under the candidate the Skeleton's first frame (point and avoidance offset) with the Elixir Golem
//!      dying after c steps is client_creation_tick's with it dying after c - 1, whose walk ends where the candidate's
//!      began, for every c; client_creation_tick's frame changes with c (the Golem's moved point comes into the
//!      Skeleton's avoidance scan), so the test tells the two points apart;
//!   8. under the 17.456 arms as they are (spawner.SPAWNED_FIRST_STEP = client172612006_births_unseen), scene (6) leaves
//!      the Graveyard's Skeleton on its slot under client_creation_tick too: the births arm hides the emission. Under
//!      the candidate the start board leaves it out, as in (6).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! scheduled_start_board`):
//!   * `scheduled_first_update_reads_moved` -- the new arm's units still step on the moved board: (1), (5), (6) and (7)
//!     go red, (2), (3) and (4) stay green.
//!   * `scheduled_start_board_dying_moved` -- the dying bodies stay where the tick's walk left them: (5) goes red.
//!   * `scheduled_start_board_late_units_seen` -- a unit made after the walk began stays on the board where it stands:
//!     (6) and (8) go red ((8) in its run under the candidate).
//!   * `scheduled_start_board_parent_moved` -- the dying parents stay where the tick's walk left them: (7) goes red.
//!   * `first_update_sees_births` (tests/first_update_births_unseen.rs) -- the births arm meets the tick's newborns: (8)
//!     goes red (in its run under client_creation_tick).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{
    BattleConfig, BattleState, CardTable, FirstStepDyingContact, ScheduledUnitFirstUpdate, SpawnedFirstStep, TapSnap,
};
use royalesim::{EntityId, Team};

const NEW: ScheduledUnitFirstUpdate = ScheduledUnitFirstUpdate::Client172612006StartOfTick;
const SHIPPED: ScheduledUnitFirstUpdate = ScheduledUnitFirstUpdate::ClientCreationTick;
/// The Graveyard's cast, and the Knight's start: due north of its walk's line, x = 3500.
const CAST: (i32, i32) = (7600, 10500);
const KNIGHT: (i32, i32) = (3500, 13000);
/// The Skeleton row the Graveyard puts down.
const SKELETON: &str = "Graveyard_rework_Skeleton";
/// The Tombstone of scene (6), and the Skeleton row it emits.
const TOMB: (i32, i32) = (4800, 8800);
const EMITTED: &str = "Skeleton";
/// The Elixir Golem of scene (7): its start, due north of the Knight's line.
const GOLEM: (i32, i32) = (3500, 12000);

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
    build(arm, None, None)
}

/// `state` with spawner.SPAWNED_FIRST_STEP = client16402_same_tick (the shipped value) for scene (6), where the 17.456
/// arms' client172612006_births_unseen would hide the emission under either arm of this key.
fn state_births_seen(arm: ScheduledUnitFirstUpdate) -> BattleState {
    build(arm, None, Some(SpawnedFirstStep::SameTick))
}

/// The 17.456 table under its own arms, `arm` selected; `contact`: spawner.FIRST_STEP_DYING_CONTACT, else the table's own;
/// `births`: spawner.SPAWNED_FIRST_STEP, else the table's own.
fn build(arm: ScheduledUnitFirstUpdate, contact: Option<FirstStepDyingContact>, births: Option<SpawnedFirstStep>) -> BattleState {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    if let Some(c) = contact {
        cfg.calib.first_step_dying_contact = c;
    }
    if let Some(b) = births {
        cfg.calib.spawned_first_step = b;
    }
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

/// The contact distance of two rows, native: their two collision radii.
fn contact_of(s: &BattleState, a: &str, b: &str) -> i64 {
    i64::from((card_stat(s, a).collision_radius + card_stat(s, b).collision_radius) / K)
}

/// The contact distance of the Knight and the Skeleton, native.
fn contact(s: &BattleState) -> i64 {
    contact_of(s, "Knight", SKELETON)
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
    /// The Knight's point before the Skeleton's creation call, and after it (None: it died in that call).
    knight: ((i32, i32), Option<(i32, i32)>),
    /// The Knight alone's point after the same step (`knight_walk`): where the creation call's walk leaves it.
    walked: (i32, i32),
    /// The Skeleton's first three frames.
    frames: Vec<(i32, i32)>,
}

/// The Graveyard cast, and the Knight put down so that the step that takes it into contact with the first slot is the
/// Skeleton's creation call. `dies`: the Knight stands at 0 hitpoints for that call, takes its step and dies in its Reap,
/// under FIRST_STEP_DYING_CONTACT = pushed.
fn scene(arm: ScheduledUnitFirstUpdate, dies: bool) -> Seen {
    let (born, slot) = bare(arm);
    assert_eq!(slot, (CAST.0 - 3500, CAST.1), "the scene drifted: the first slot");
    let walk = knight_walk(born);
    let s0 = if dies { build(arm, Some(FirstStepDyingContact::Pushed), None) } else { state(arm) };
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
            let id = knight.expect("the Knight is down");
            before = native(s.entity(id).unwrap().pos);
            if dies {
                assert!(s.debug_set_hp(id, 0), "the Knight is alive before the creation call");
            }
        }
        s.tick();
    }
    let knight = knight.expect("the Knight is down");
    let after = s.entity(knight).map(|v| native(v.pos));
    assert_eq!(after.is_none(), dies, "the scene drifted: the Knight is dead after the creation call only in the dying variant");
    let id = skeleton(&s).expect("the scene drifted: the Skeleton is not born on its bare call");
    let mut frames = vec![native(s.entity(id).unwrap().pos)];
    for _ in 0..2 {
        s.tick();
        frames.push(native(s.entity(id).expect("the Skeleton died").pos));
    }
    Seen { slot, knight: (before, after), walked: walk[step], frames }
}

/// The scene's own law: the Knight begins the creation call out of contact with the slot and ends it inside (a dying
/// Knight where the same step leaves it alone).
fn check_crossing(seen: &Seen) {
    let (before, after) = seen.knight;
    let after = after.unwrap_or(seen.walked);
    assert!(dist(before, seen.slot) >= 1000, "the scene drifted: the Knight began the creation call in contact, {before:?}");
    assert!(dist(after, seen.slot) < 1000, "the scene drifted: the Knight ended the creation call out of contact, {after:?}");
}

/// The push a first frame carries off its slot points away from `from`, and is at most the contact cap of 150.
fn check_pushed_away(first: (i32, i32), slot: (i32, i32), from: (i32, i32), what: &str) {
    let push = (first.0 - slot.0, first.1 - slot.1);
    let away = (slot.0 - from.0, slot.1 - from.1);
    assert_ne!(push, (0, 0), "client_creation_tick: the first frame carries the push ({what})");
    assert!(dist(first, slot) <= 150, "client_creation_tick: the push {push:?} is past the contact cap ({what})");
    assert!(push.0 as i64 * away.0 as i64 + push.1 as i64 * away.1 as i64 > 0, "client_creation_tick: the push {push:?} points toward {what}");
}

/// (1): the candidate leaves the Skeleton on its slot on its first frame; the push comes on the next.
/// Plant: scheduled_first_update_reads_moved.
#[test]
fn a_graveyard_skeleton_meets_a_walker_where_it_began_the_tick() {
    let seen = scene(NEW, false);
    check_crossing(&seen);
    assert_eq!(seen.frames[0], seen.slot, "client172612006_start_of_tick: the first frame is the slot, as the set's Skeleton on its first frame");
    assert_ne!(seen.frames[1], seen.slot, "client172612006_start_of_tick: the contact push comes on the next frame");
}

/// (2): the shipped arm reads the Knight's moved point and pushes the Skeleton on its first frame, away from the Knight.
#[test]
fn the_shipped_arm_pushes_the_skeleton_off_the_walkers_moved_point() {
    let seen = scene(SHIPPED, false);
    check_crossing(&seen);
    let moved = seen.knight.1.expect("the Knight survives the creation call");
    check_pushed_away(seen.frames[0], seen.slot, moved, "the Knight");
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

/// (5): a walker that dies on the creation tick stands on the start board where it began the tick, as a surviving one
/// does; under client_creation_tick its moved point pushes the Skeleton (spawner.FIRST_STEP_DYING_BODIES =
/// client16402_seen, the 17.456 table's value, and FIRST_STEP_DYING_CONTACT = pushed, the scene's), which is the scene's
/// precondition.
/// Plants: scheduled_start_board_dying_moved, scheduled_first_update_reads_moved.
#[test]
fn a_walker_dying_on_the_creation_tick_meets_the_skeleton_where_it_began() {
    let shipped = scene(SHIPPED, true);
    check_crossing(&shipped);
    check_pushed_away(shipped.frames[0], shipped.slot, shipped.walked, "the dying Knight's moved point");
    let new = scene(NEW, true);
    check_crossing(&new);
    assert_eq!(new.frames[0], new.slot, "client172612006_start_of_tick: the dying Knight meets the Skeleton on its start point, out of contact");
}

/// The Tombstone alone: (the tick call after its placement its first Skeleton is on the board in, that Skeleton's first
/// frame).
fn bare_emission() -> (u32, (i32, i32)) {
    let mut s = state_births_seen(SHIPPED);
    s.scenario_spawn_now(Team::Blue, "Tombstone", n(TOMB), None).expect("the Tombstone");
    for k in 1..400u32 {
        s.tick();
        if let Some(v) = s.entities().find(|v| v.team == Team::Blue && v.card == EMITTED) {
            return (k, native(v.pos));
        }
    }
    panic!("the scene drifted: the Tombstone emitted nothing in 400 ticks");
}

/// Scene (6): the Graveyard cast and the Tombstone put down so that the Tombstone's first Skeleton and the Graveyard's
/// first are made on one tick call. (The slot, the emission's first frame, the Graveyard Skeleton's first frame.)
/// `births_seen`: spawner.SPAWNED_FIRST_STEP = client16402_same_tick, else the 17.456 arms' own (births_unseen).
fn emission_scene(arm: ScheduledUnitFirstUpdate, births_seen: bool) -> ((i32, i32), (i32, i32), (i32, i32)) {
    let (born, slot) = bare(arm);
    let (emitted, point) = bare_emission();
    let total = born.max(emitted);
    let (cast_at, tomb_at) = (total + 1 - born, total + 1 - emitted);
    let mut s = if births_seen { state_births_seen(arm) } else { state(arm) };
    for k in 1..=total {
        if k == cast_at {
            s.spawn_unit(Team::Blue, "Graveyard", n(CAST), None).expect("cast the Graveyard");
        }
        if k == tomb_at {
            s.scenario_spawn_now(Team::Blue, "Tombstone", n(TOMB), None).expect("the Tombstone");
        }
        s.tick();
    }
    let id = skeleton(&s).expect("the scene drifted: the Graveyard's Skeleton is not born on the common call");
    let emission = s.entities().find(|v| v.team == Team::Blue && v.card == EMITTED).map(|v| native(v.pos));
    assert_eq!(emission, Some(point), "the scene drifted: the emission is not made on the common call, on its bare point");
    (slot, point, native(s.entity(id).unwrap().pos))
}

/// (6): a unit made after the walk began (the Tombstone's Skeleton, emitted at the end of the Move phase) is not on the
/// start board; under client_creation_tick it pushes the Graveyard's Skeleton on its first frame.
/// Plants: scheduled_start_board_late_units_seen, scheduled_first_update_reads_moved.
#[test]
fn a_unit_made_after_the_walk_began_is_not_on_the_start_board() {
    let s = state(NEW);
    let (slot, point, first) = emission_scene(NEW, true);
    assert!(dist(point, slot) < contact_of(&s, EMITTED, SKELETON), "the scene drifted: the emission {point:?} is out of contact with the slot");
    assert!(dist(TOMB, slot) >= contact_of(&s, "Tombstone", SKELETON), "the scene drifted: the Tombstone itself is in contact with the slot");
    assert_eq!(first, slot, "client172612006_start_of_tick: the emission made after the walk began is not on the board");
    let (_, _, shipped) = emission_scene(SHIPPED, true);
    check_pushed_away(shipped, slot, point, "the emission");
}

/// (8): under the 17.456 arms as they are, spawner.SPAWNED_FIRST_STEP = client172612006_births_unseen hides the emission
/// from the Graveyard Skeleton's first update under client_creation_tick, and under the candidate the start board leaves
/// it out, as a unit made after the walk began.
/// Plants: first_update_sees_births (the client_creation_tick run), scheduled_start_board_late_units_seen (the
/// candidate's run).
#[test]
fn under_the_17456_arms_the_births_arm_hides_the_emission_under_client_creation_tick_too() {
    assert_eq!(state(SHIPPED).config().calib.spawned_first_step, SpawnedFirstStep::Client172612006BirthsUnseen, "the 17.456 arms");
    for arm in [SHIPPED, NEW] {
        let (slot, point, first) = emission_scene(arm, false);
        assert_ne!(point, slot, "the scene drifted: the emission stands on the slot");
        assert_eq!(first, slot, "{arm:?} under client172612006_births_unseen: the emission is not met");
    }
}

/// Scene (7): the Graveyard cast, and a Red Elixir Golem put down so that it has taken `steps` calls when the Skeleton's
/// creation call `born` ends, at 0 hitpoints for that call: it dies in its Reap and releases its halves. The Graveyard
/// Skeleton's first frame: (its point, its avoidance offset).
fn parent_scene(arm: ScheduledUnitFirstUpdate, steps: u32, born: u32) -> ((i32, i32), i32) {
    let at = born + 1 - steps;
    let mut s = state(arm);
    s.spawn_unit(Team::Blue, "Graveyard", n(CAST), None).expect("cast the Graveyard");
    let mut golem = None;
    for k in 1..=born {
        if k == at {
            golem = Some(s.scenario_spawn_now(Team::Red, "ElixirGolem", n(GOLEM), None).expect("the Elixir Golem"));
        }
        if k == born {
            let id = golem.expect("the Elixir Golem is down");
            assert!(s.debug_set_hp(id, 0), "the scene drifted: the Elixir Golem died before the creation call");
        }
        s.tick();
    }
    assert!(s.entity(golem.expect("the Elixir Golem is down")).is_none(), "the scene drifted: the Elixir Golem outlived the creation call");
    let halves = s.entities().filter(|v| v.team == Team::Red && v.card == "ElixirGolem2").count();
    assert_eq!(halves, 2, "the scene drifted: the Elixir Golem's death released {halves} halves");
    let id = skeleton(&s).expect("the scene drifted: the Skeleton is not born on its bare call");
    let v = s.entity(id).unwrap();
    (native(v.pos), v.avoid_offset)
}

/// (7): a dying parent stands in the Skeleton's creation-tick update where it began the tick. Under the candidate the
/// Skeleton's first frame with the Elixir Golem dying after c steps is client_creation_tick's with it dying after c - 1
/// (the moved point of that walk is the start point of the candidate's), for every c; client_creation_tick's own frame
/// changes with c somewhere, so the moved point and the start point read differently there.
/// Plants: scheduled_start_board_parent_moved, scheduled_first_update_reads_moved.
#[test]
fn a_dying_parent_meets_the_skeleton_where_it_began() {
    let (born, _) = bare(NEW);
    assert_eq!(bare(SHIPPED).0, born, "the scene drifted: the arms put the first Skeleton down on different calls");
    // shipped[k]: client_creation_tick with the Golem dying after k + 1 steps.
    let shipped: Vec<((i32, i32), i32)> = (1..=born).map(|c| parent_scene(SHIPPED, c, born)).collect();
    let moves: Vec<u32> = (2..=born).filter(|&c| shipped[c as usize - 1] != shipped[c as usize - 2]).collect();
    assert!(!moves.is_empty(), "the scene drifted: the dying Elixir Golem never reaches the Skeleton's avoidance scan ({:?})", shipped.last());
    for c in 2..=born {
        let before = c - 1;
        assert_eq!(
            parent_scene(NEW, c, born),
            shipped[c as usize - 2],
            "client172612006_start_of_tick: the Golem dying after {c} steps meets the Skeleton as client_creation_tick's after {before} \
             (client_creation_tick's frame changes at {moves:?})"
        );
    }
}
