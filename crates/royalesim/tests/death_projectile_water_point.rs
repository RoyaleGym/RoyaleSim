//! spawner.DEATH_PROJECTILE_WATER_POINT: where the single ground unit a death projectile releases (the Phoenix's
//! PhoenixEgg; card.rs `death_projectile`) stands when its death point's own half-cell is water (state.rs
//! `death_shot_land_point`).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set and Live's 16.635 battles; the ledger
//! has the rows): both eggs dropped on the river stood on the water ejection's nearest land of their death point
//! (move16402.rs `nearest_land`: the point + (500 k - 2250, 500 j + 250), native, the first octagonal minimum on land),
//! (1951, 16918) on (1701, 17168) and (6440, 15193) on (6190, 14943); the nearest dry half-cell's centre missed them by
//! 95 and 202. The 17 eggs dropped on land stood on their death point under both readings.
//!
//! THE SCENE (tests/phoenix_egg.rs's): a Blue Phoenix put on a point and killed at once, nothing near it; its death
//! projectile's point and its egg's first point, in native units. WHAT IS PINNED:
//!   1. client16635_nearest_land: an egg dropped on the river stands on `nearest_land` of its death point, on land, and on
//!      the two measured points when the Phoenix dies where it was put; half_cell_centre (the old arm, the vacuity check)
//!      puts it elsewhere;
//!   2. an egg dropped on land stands on its death point under both arms;
//!   3. the shipped arm is half_cell_centre.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test death_projectile_water_point`):
//!   * `egg_water_half_centre` -- the new arm still takes the nearest dry half-cell's centre: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleState, DeathProjectileWaterPoint};
use royalesim::Team;

/// One drop: the death projectile's point, the egg's first point, `nearest_land` of the death point (all native), and
/// whether the death point and the egg's point are on land (Arena::is_valid_position).
struct EggDrop {
    death: (i32, i32),
    egg: (i32, i32),
    land: (i32, i32),
    death_dry: bool,
    egg_dry: bool,
}

/// Under spawner.DEATH_PROJECTILE_WATER_POINT = `arm`: a Blue Phoenix put on `at` (native) and killed at once.
fn egg_drop(arm: DeathProjectileWaterPoint, at: (i32, i32)) -> EggDrop {
    let mut cfg = config();
    cfg.calib.death_projectile_water_point = arm;
    let mut s = BattleState::new(7, cfg);
    let phoenix = s.cards().index("Phoenix").expect("the Phoenix loads");
    let p = s.scenario_spawn_now(Team::Blue, "Phoenix", Vec2::new(at.0 * K, at.1 * K), None).expect("the Phoenix");
    assert!(s.debug_set_hp(p, 0));
    let mut death: Option<(i32, i32)> = None;
    for _ in 0..10 {
        s.tick();
        if death.is_none() {
            death = s.spells().iter().find_map(|sp| match &sp.motion {
                SpellMotion::Flight { aim, .. } if sp.card == phoenix && sp.team == Team::Blue => Some((aim.x / K, aim.y / K)),
                _ => None,
            });
        }
        let Some(egg) = find_live(&s, Team::Blue, "PhoenixEgg").first().map(|e| (e.pos.x / K, e.pos.y / K)) else { continue };
        let d = death.expect("the scene drifted: an egg with no death projectile seen");
        let a = &s.config().arena;
        let land = royalesim::move16402::nearest_land(d.0, d.1, a.cols, a.rows, |c, r| a.cell_bits(c, r) & a.bit_water != 0);
        let death_dry = a.is_valid_position(Vec2::new(d.0 * K, d.1 * K));
        let egg_dry = a.is_valid_position(Vec2::new(egg.0 * K, egg.1 * K));
        return EggDrop { death: d, egg, land, death_dry, egg_dry };
    }
    panic!("the scene drifted: no egg in 10 ticks");
}

/// spawner.DEATH_PROJECTILE_WATER_POINT = client16635_nearest_land (client 16.635, parity r102: 2 of 2 eggs dropped on the
/// river): a Phoenix killed over the river, on each measured death point, leaves its egg on `nearest_land` of its death
/// point; under half_cell_centre (the vacuity check) the egg stands elsewhere. Plant: egg_water_half_centre.
#[test]
fn under_client16635_nearest_land_an_egg_dropped_on_the_river_stands_on_the_nearest_land_of_its_death_point() {
    for (at, measured) in [((6440, 15193), (6190, 14943)), ((1951, 16918), (1701, 17168))] {
        let new = egg_drop(DeathProjectileWaterPoint::Client16635NearestLand, at);
        assert!(!new.death_dry, "the scene drifted: the Phoenix put on {at:?} died on land, on {:?}", new.death);
        assert_eq!(new.egg, new.land, "client16635_nearest_land: the egg of a death on {:?} is not on its nearest land", new.death);
        assert!(new.egg_dry, "client16635_nearest_land: the egg stands on water, on {:?}", new.egg);
        if new.death == at {
            assert_eq!(new.egg, measured, "client16635_nearest_land: the egg of a death on {at:?} is not on the client's point");
        }
        let old = egg_drop(DeathProjectileWaterPoint::HalfCellCentre, at);
        assert_eq!(old.death, new.death, "the scene drifted: the arms moved the death point");
        assert_ne!(old.egg, new.egg, "half_cell_centre (the vacuity check): its egg stands on the nearest land too, {:?}", old.egg);
    }
}

#[test]
fn an_egg_dropped_on_land_stands_on_its_death_point_under_both_arms() {
    for arm in [DeathProjectileWaterPoint::HalfCellCentre, DeathProjectileWaterPoint::Client16635NearestLand] {
        let d = egg_drop(arm, (9000, 11000));
        assert!(d.death_dry, "the scene drifted: the death point {:?} is on water", d.death);
        assert_eq!(d.egg, d.death, "{arm:?}: the egg of a death on land moved off its death point");
    }
}

/// Since parity r102 for clients 16.402 and 16.635 (half_cell_centre before it; client 15.535.29 keeps
/// half_cell_centre).
#[test]
fn the_shipped_arm_is_client16635_nearest_land() {
    assert_eq!(
        royalesim::state::Calib::shipped().death_projectile_water_point,
        royalesim::state::DeathProjectileWaterPoint::Client16635NearestLand
    );
    assert_eq!(config().calib.death_projectile_water_point, royalesim::state::DeathProjectileWaterPoint::Client16635NearestLand);
}
