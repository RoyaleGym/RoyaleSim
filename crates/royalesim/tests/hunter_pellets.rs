//! combat.FAN_AIM_TURN and combat.COLLISION_HITS: a Hunter's pellets (combat.rs `fire`'s fan, `fan_aim_table`,
//! `straight_hits`).
//!
//! THE LAWS, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows):
//!   * FAN_AIM_TURN = client16635_table_turn: a pellet's aim is the bearing to its target turned by the 1024 sine table,
//!     each axis truncated toward zero, then scaled to the 6500 range by its own length (521 of 521 seen aims);
//!   * COLLISION_HITS = client16635_first_unit: a pellet's test ends at its first hit, the units in reach taken in
//!     creation order (9 of 9 tests with two or more units in reach hit one).
//!
//! WHAT IS PINNED:
//!   1. `fan_aim_table` gives the client's ten aims of one measured volley (5e219b15 t1279: the far seat's Hunter on
//!      (3181, 13635), its target on (2695, 12529)), where `fan_aim` (exact_turn) misses the +7 pellet's by 5;
//!   2. a Hunter's volley in a scene aims its pellets at `fan_aim_table`'s points under client16635_table_turn, and the
//!      volley under exact_turn (the vacuity check) aims at least one elsewhere;
//!   3. a volley made beside two Knights, both within the creation-tick reach of its launch point: under
//!      client16635_first_unit every pellet hits the older Knight and none the younger; under every_unit_in_reach (the
//!      vacuity check) the younger is hit too;
//!   4. the shipped arms are exact_turn and every_unit_in_reach.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test hunter_pellets`):
//!   * `fan_aim_exact_turn` -- the new arm still turns exactly: (2) goes red;
//!   * `collision_hits_every_unit` -- the new arm still hits every unit in reach: (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::combat::fan_aim_table;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CollisionHits, FanAimTurn};
use royalesim::{EntityId, Team};

const BLUE: [&str; 8] = ["Hunter", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const RED: [&str; 8] = ["Giant", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The fan's offsets in creation order, degrees (combat.rs `FAN_STEP_DEG`).
const OFFSETS: [i64; 10] = [0, 7, -7, 14, -14, 21, -21, 28, -28, 35];

/// A battle past the deploy lockout with both keys at `turn` and `hits`.
fn state(turn: FanAimTurn, hits: CollisionHits) -> BattleState {
    let mut cfg = config();
    cfg.decks = [BLUE.iter().map(|c| c.to_string()).collect(), RED.iter().map(|c| c.to_string()).collect()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.fan_aim_turn = turn;
    cfg.calib.collision_hits = hits;
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s
}

/// (1)
#[test]
fn the_table_turn_gives_the_clients_aims_of_a_measured_volley() {
    let (src, tgt) = (n(3181, 13635), n(2695, 12529));
    let client = [(566, 7684), (1311, 7405), (-141, 8046), (2089, 7227), (-798, 8493), (2875, 7141), (-1396, 9015), (3665, 7152), (-1924, 9607), (4446, 7259)];
    for (k, &(x, y)) in client.iter().enumerate() {
        assert_eq!(fan_aim_table(src, tgt, 6500 * K, OFFSETS[k], Team::Red), n(x, y), "pellet {k} ({} degrees)", OFFSETS[k]);
    }
}

/// The aims of the first volley of a blue Hunter on (9000, 10000) at a red Giant on (10313, 13017) under `arm`, with the
/// Hunter's and the Giant's positions on the tick before it (the start of the volley's tick).
fn volley_aims(arm: FanAimTurn) -> (Vec<Vec2>, Vec2, Vec2) {
    let mut s = state(arm, CollisionHits::EveryUnitInReach);
    let hunter = s.scenario_spawn_now(Team::Blue, "Hunter", n(9000, 10000), None).expect("the Hunter");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(10313, 13017), None).expect("the Giant");
    for _ in 0..200 {
        assert!(s.debug_set_pos(hunter, n(9000, 10000)));
        assert!(s.debug_set_pos(giant, n(10313, 13017)));
        let (src, tgt) = (s.entity(hunter).expect("the Hunter").pos, s.entity(giant).expect("the Giant").pos);
        s.tick();
        let aims: Vec<Vec2> = s.projectiles().iter().filter(|p| p.firer == Some(hunter) && p.straight.is_some()).map(|p| p.aim).collect();
        if !aims.is_empty() {
            return (aims, src, tgt);
        }
    }
    panic!("{arm:?}: the scene drifted: the Hunter fired no volley in 200 ticks");
}

/// (2) Plant: fan_aim_exact_turn.
#[test]
fn under_client16635_table_turn_a_volley_aims_at_the_table_turns_points() {
    let (aims, src, tgt) = volley_aims(FanAimTurn::Client16635TableTurn);
    assert_eq!(aims.len(), OFFSETS.len(), "a volley of ten pellets, none spent on its creation tick");
    for (k, a) in aims.iter().enumerate() {
        assert_eq!(*a, fan_aim_table(src, tgt, 6500 * K, OFFSETS[k], Team::Blue), "pellet {k}");
    }
    let (old, _, _) = volley_aims(FanAimTurn::ExactTurn);
    assert_ne!(old, aims, "exact_turn aims the same volley at the same points (vacuous otherwise)");
}

/// The hitpoints the older and the younger red Knight lose on the tick of a blue Hunter's first volley under `arm`: the
/// Hunter on (9000, 18000), the Knights on (9000, 19300) and (9400, 19000), both within 950 + their radius of the
/// volley's launch point: past the river (a ground unit is refused on its water, 15000 to 17000) and out of every blue
/// tower's reach. Every hitpoint is put back before each tick.
fn knights_loss(arm: CollisionHits) -> (i32, i32) {
    let mut s = state(FanAimTurn::ExactTurn, arm);
    let hunter = s.scenario_spawn_now(Team::Blue, "Hunter", n(9000, 18000), None).expect("the Hunter");
    let older = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 19300), None).expect("the older Knight");
    let younger = s.scenario_spawn_now(Team::Red, "Knight", n(9400, 19000), None).expect("the younger Knight");
    let full = |s: &BattleState, id: EntityId| s.entity(id).expect("alive").hp;
    let (hh, ho, hy) = (full(&s, hunter), full(&s, older), full(&s, younger));
    for _ in 0..200 {
        for (id, at, hp) in [(hunter, n(9000, 18000), hh), (older, n(9000, 19300), ho), (younger, n(9400, 19000), hy)] {
            assert!(s.debug_set_pos(id, at));
            assert!(s.debug_set_hp(id, hp));
        }
        s.tick();
        let (lo, ly) = (ho - full(&s, older), hy - full(&s, younger));
        if lo > 0 || ly > 0 {
            return (lo, ly);
        }
    }
    panic!("{arm:?}: the scene drifted: the Hunter's volley hit neither Knight in 200 ticks");
}

/// (3) Plant: collision_hits_every_unit.
#[test]
fn under_client16635_first_unit_each_pellet_hits_one_knight() {
    let (older, younger) = knights_loss(CollisionHits::Client16635FirstUnit);
    assert!(older > 0 && younger == 0, "new: the older Knight lost {older}, the younger {younger}");
    let (o, y) = knights_loss(CollisionHits::EveryUnitInReach);
    assert!(o > 0 && y > 0, "old: the older Knight lost {o}, the younger {y} (vacuous otherwise)");
    assert_eq!(older, o, "the older Knight takes the whole volley under both arms");
}

/// Since parity r102 for clients 16.402 and 16.635 (exact_turn before it; client 15.535.29 keeps exact_turn).
#[test]
fn the_shipped_arm_is_client16635_table_turn() {
    assert_eq!(royalesim::state::Calib::shipped().fan_aim_turn, royalesim::state::FanAimTurn::Client16635TableTurn);
    assert_eq!(config().calib.fan_aim_turn, royalesim::state::FanAimTurn::Client16635TableTurn);
}

/// (4) combat.COLLISION_HITS ships at every_unit_in_reach (client16635_first_unit is a candidate until scored).
#[test]
fn the_shipped_arm_is_every_unit_in_reach() {
    assert_eq!(Calib::shipped().collision_hits, CollisionHits::EveryUnitInReach);
    assert_eq!(config().calib.collision_hits, CollisionHits::EveryUnitInReach);
}
