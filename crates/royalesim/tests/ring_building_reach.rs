//! AN EVO TESLA RING'S REACH TO A BUILDING -- calibration spells.RING_BUILDING_REACH, state.rs `ring_pass`.
//!
//! THE READING (client 16.635, parity r102, the oracle's il-mg-16635 set): the three Cannons an Evo Tesla's ring took were
//! taken on the first tick the ring's radius passed strictly beyond their square of half-side 600 (their collision
//! radius), 3 of 3; the disc of radius plus 600 gives the client's tick for 1 of 3. The old arm,
//! radius_plus_target_radius, reads a building as a disc, as it reads a troop.
//!
//! THE SCENE: a blue Evo Tesla gone under at (6000, 11000); a red Knight held 2000 north of it (the Tesla's nearest
//! enemy, so its shots go there) and a red Cannon held at (+2500, +3500) from it, out of the crown towers' reach, both
//! topped up every tick. The ring passes the Cannon's square (1900 and 2900 off its corner, 3467) on age 900 ms and its
//! disc (4301 less its 600) on age 950 ms.
//!
//! PLANTS:
//!   * `ring_building_disc` -- the new arm still reads a building as a disc:
//!     `under_client16635_building_square_strict_the_ring_takes_a_cannon_by_its_square` goes red.
//!     RUSTFLAGS='--cfg clash_plant="ring_building_disc"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test ring_building_reach
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, RingBuildingReach};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A blue Evo Tesla put down at (6000, 11000) at level 11 under `arm` and left 40 ticks to deploy and go under; its id
/// and point (native).
fn tesla(arm: RingBuildingReach) -> (BattleState, EntityId, (i32, i32)) {
    let mut cfg: BattleConfig = config();
    cfg.calib.ring_building_reach = arm;
    cfg.decks = [vec!["Tesla".into(), "Knight".into()], vec!["Knight".into(), "Cannon".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Tesla_EV1", n(6000, 11000), None).expect("the Tesla");
    s.tick();
    let id = find_live(&s, Team::Blue, "Tesla_EV1")[0].id;
    for _ in 0..40 {
        s.tick();
    }
    let p = s.entity(id).expect("the Tesla").pos;
    (s, id, (p.x / K, p.y / K))
}

/// The tick the Tesla first holds a target, and the first tick after it on which the red Cannon lost the ring's 148
/// (its lifetime's drain beside it).
fn taken(arm: RingBuildingReach) -> (usize, usize) {
    let (mut s, t, (x, y)) = tesla(arm);
    let (kp, cp) = (n(x, y + 2000), n(x + 2500, y + 3500));
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kp, None).expect("a red Knight");
    let cannon = s.scenario_spawn_now(Team::Red, "Cannon", cp, None).expect("a red Cannon");
    let ktop = s.entity(knight).expect("the Knight").max_hp;
    let ctop = s.entity(cannon).expect("the Cannon").max_hp;
    let mut up = None;
    for f in 0..120 {
        assert!(s.debug_set_pos(knight, kp));
        assert!(s.debug_set_pos(cannon, cp));
        assert!(s.debug_set_hp(knight, ktop));
        assert!(s.debug_set_hp(cannon, ctop));
        s.tick();
        if up.is_none() && s.entity(t).expect("the Tesla").target.is_some() {
            up = Some(f);
        }
        let lost = ctop - s.entity(cannon).expect("the Cannon held alive").hp;
        if let Some(u) = up {
            if (148..=160).contains(&lost) {
                return (u, f);
            }
        }
    }
    panic!("the ring never took the red Cannon");
}

/// Plant: ring_building_disc.
#[test]
fn under_client16635_building_square_strict_the_ring_takes_a_cannon_by_its_square() {
    let (up, new) = taken(RingBuildingReach::Client16635BuildingSquareStrict);
    assert!((up + 10..=up + 25).contains(&new), "the ring takes the Cannon {} ticks after the pop-up", new - up);
    // Vacuity: the old arm's disc takes it a tick later (age 950 ms against the square's 900).
    let (up_old, old) = taken(RingBuildingReach::RadiusPlusTargetRadius);
    assert_eq!(up_old, up, "the same pop-up under both arms");
    assert_eq!(old, new + 1, "client16635_building_square_strict takes the Cannon by its square a tick before the disc");
}

/// Since parity r102 for clients 16.402 and 16.635 (radius_plus_target_radius before it; client 15.535.29 keeps
/// radius_plus_target_radius).
#[test]
fn the_shipped_arm_is_client16635_building_square_strict() {
    assert_eq!(
        royalesim::state::Calib::shipped().ring_building_reach,
        royalesim::state::RingBuildingReach::Client16635BuildingSquareStrict
    );
    assert_eq!(config().calib.ring_building_reach, royalesim::state::RingBuildingReach::Client16635BuildingSquareStrict);
}
