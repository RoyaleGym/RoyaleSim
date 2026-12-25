//! combat.DASH_STAND_RETARGET = client172612006_kept_within_reach_plus_1000: a dasher's stand ends when its new target stands
//! too far off (state.rs `phase_target_with`, DASH_STAND_RETARGET_MARGIN).
//!
//! THE LAW, measured on client 17.456: a target change in the stand keeps the stand for a new target within DashMaxRange +
//! 1000 + that target's radius, centre to centre. Past it the new target is dropped on its tick and the stand ends; the
//! next tick takes a target with no stand running. A recorded Bandit dropped the King's tower 8,447 off (limit 8,400);
//! recorded stands went on for troops up to 6,873 off (limit 7,500) and a princess tower 7,400 off (limit 8,000). The
//! margin is the reference engine's.
//!
//! THE SCENE, on the 17.456 table: a Blue Bandit (or a Boss Bandit, whose dash columns are the same) straight below a red
//! tower, a red Knight held 5,200 to her side, inside her dash's trigger, so her stand for him begins. On the
//! sixth tick the Knight is put at 0 hitpoints, and the tower is the one enemy left in her sight.
//!
//! WHAT IS PINNED:
//!   1. a princess tower 7,400 and 8,000 off: she dashes at it on the tick client16402_kept_to_mark dashes; at 8,001 not;
//!   2. the King's tower 8,400 off: she dashes on that tick too; at 8,401 and at the recorded 8,447 she has no target on the
//!      tick the old arm takes it, takes it on the next, and walks; client16402_kept_to_mark dashes at 8,447;
//!   3. both 17.456 setups name the arm.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test dash_far_retarget`):
//!   * `dash_far_retarget_kept` -- the new arm keeps the stand for a target at any distance: (1) and (2) go red.
//!   * `client17456_measured_arms_dropped` (client_arms.rs `client_overrides`) -- (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DashStandRetarget};
use royalesim::{EntityId, Team};

const NEW: DashStandRetarget = DashStandRetarget::Client172612006KeptWithinReachPlus1000;
const OLD: DashStandRetarget = DashStandRetarget::Client16402KeptToMark;
const KING: usize = 0;
const LEFT_PRINCESS: usize = 1;
/// Longer than a stand and its first dash steps, shorter than the walk into the trigger and a stand after it.
const TICKS: u32 = 24;

/// What she did: her target after each tick, the tower, the Knight, the tick of her first dash step, and whether she moved
/// on each tick.
struct Seen {
    targets: Vec<Option<EntityId>>,
    tower: EntityId,
    knight: EntityId,
    dash: Option<u32>,
    moved: Vec<bool>,
}

/// The tick before which the Knight is put at 0 hitpoints.
const KILL: u32 = 5;

fn run(who: &str, arm: DashStandRetarget, slot: usize, off: i32) -> Seen {
    let mut calib = calib_17456();
    calib.dash_stand_retarget = arm;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for k in [KING, LEFT_PRINCESS, 2].into_iter().filter(|k| *k != slot && *k != KING) {
        s.scenario_set_tower_hp(Team::Red, k, 0).expect("the other princess down");
    }
    s.tick();
    s.tick();
    let tower = s.tower_ids(Team::Red)[slot].expect("the tower");
    let tp = s.entity(tower).expect("it stands").pos;
    let me = Vec2::new(tp.x, tp.y - off * K);
    let side = if slot == KING { -5200 } else { 5200 };
    let kn = Vec2::new(me.x + side * K, me.y);
    let ids = s
        .scenario_spawn_batch(&[(Team::Red, "Knight", kn, None), (Team::Blue, who, me, None)])
        .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
    let (knight, her) = (ids[0], ids[1]);
    let (kmax, hmax) = (s.entity(knight).expect("the Knight").max_hp, s.entity(her).expect("the dasher").max_hp);
    let (mut targets, mut dash, mut moved) = (Vec::new(), None, Vec::new());
    for t in 0..TICKS {
        if t <= KILL && s.entity(knight).is_some() {
            assert!(s.debug_set_pos(knight, kn) && s.debug_set_hp(knight, if t == KILL { 0 } else { kmax }));
        }
        assert!(s.debug_set_hp(her, hmax));
        // The distance to the tower is exact as the Knight dies.
        if t <= KILL {
            assert!(s.debug_set_pos(her, me));
        }
        let from = s.entity(her).expect("the dasher").pos;
        s.tick();
        let e = s.entity(her).expect("the dasher");
        targets.push(e.target);
        let step2 = e.pos.dist2(from);
        if step2 > (400 * i64::from(K)).pow(2) && dash.is_none() {
            dash = Some(t);
        }
        moved.push(step2 > 0);
    }
    Seen { targets, tower, knight, dash, moved }
}

/// The old arm's run: it takes the tower and dashes on its stand's schedule. The tick it takes it and the tick it dashes.
fn old_schedule(who: &str, slot: usize, off: i32) -> (usize, u32) {
    let s = run(who, OLD, slot, off);
    assert_eq!(s.targets[KILL as usize - 1], Some(s.knight), "{who}: precondition: the Knight is her target: {:?}", s.targets);
    let took = s.targets.iter().position(|t| *t == Some(s.tower)).unwrap_or_else(|| panic!("{who}: the scene drifted: she never took the tower {off} off: {:?}", s.targets));
    let dash = s.dash.unwrap_or_else(|| panic!("{who}: the scene drifted: client16402_kept_to_mark did not dash at the tower {off} off"));
    assert!(took < dash as usize, "{who}: precondition: the change falls inside the stand");
    (took, dash)
}

fn kept(who: &str, slot: usize, off: i32) {
    let (_, dash) = old_schedule(who, slot, off);
    assert_eq!(run(who, NEW, slot, off).dash, Some(dash), "{who}, slot {slot}, {off} off: the stand runs on to its dash");
}

fn dropped(who: &str, slot: usize, off: i32) {
    let (took, _) = old_schedule(who, slot, off);
    let s = run(who, NEW, slot, off);
    assert_eq!(s.targets[took], None, "{who}, slot {slot}, {off} off: the target is dropped on its tick: {:?}", s.targets);
    assert_eq!(s.targets[took + 1], Some(s.tower), "{who}, slot {slot}, {off} off: the next tick takes it with no stand: {:?}", s.targets);
    assert_eq!(s.dash, None, "{who}, slot {slot}, {off} off: she dashed");
    assert!(s.moved[took + 1] || s.moved[took + 2], "{who}, slot {slot}, {off} off: she walks");
}

/// (1) Plant: dash_far_retarget_kept.
#[test]
fn a_stand_is_kept_for_a_princess_tower_to_8000_and_ended_past_it() {
    for who in ["Assassin", "BossBandit"] {
        kept(who, LEFT_PRINCESS, 7400);
        kept(who, LEFT_PRINCESS, 8000);
        dropped(who, LEFT_PRINCESS, 8001);
    }
}

/// (2) Plant: dash_far_retarget_kept.
#[test]
fn a_stand_is_kept_for_the_kings_tower_to_8400_and_ended_past_it() {
    for who in ["Assassin", "BossBandit"] {
        kept(who, KING, 8400);
        dropped(who, KING, 8401);
        dropped(who, KING, 8447);
    }
}

/// (3) Plant: client17456_measured_arms_dropped.
#[test]
fn both_17456_setups_name_the_arm_and_the_ledger_keeps_the_old_one() {
    assert_eq!(DashStandRetarget::from_calibration_name("client172612006_kept_within_reach_plus_1000"), Some(NEW));
    assert_eq!(Calib::shipped().dash_stand_retarget, OLD);
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.dash_stand_retarget, NEW);
    }
}
