//! movement.SPAWN_PATHFIND_SURFACE_AVOIDANCE = client172612006_from_surface_plus_2: a Miner that comes up beside a body starts his
//! avoidance turn on the surfacing + 2 (state.rs `phase_path16402_for`, `surface_masked`).
//!
//! movement.SPAWN_PATHFIND_SURFACE_FACING = client172612006_faces_forward: he comes up facing his side's forward (state.rs
//! `surface`).
//!
//! MEASURED on client 17.456: 4 of 4 Miners that came up beside a body; the heading 55 of 55.
//!
//! THE SCENE: a Blue Miner played at (3500, 14500), a Red Knight held on a grid of points round it from before he comes up.
//!
//! WHAT IS PINNED:
//!   1. wherever the old arm turns him on his surfacing tick L, the new arm holds 0 on L and L + 1 and turns him on L + 2;
//!   2. faces_forward: (0, 256) on L, L + 1 and L + 2, and his turn is to the side away from the Knight; kept: his tunnel's;
//!   3. the arms read by their ledger names; the shipped values are from_surface_tick and kept.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="surface_avoidance_at_once"' CARGO_TARGET_DIR=target/plant cargo test --test
//! surface_avoidance`): the new arm still scans on L: (1) goes red. surface_facing_kept: he keeps his tunnel's heading: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, SpawnPathfindSurfaceAvoidance, SpawnPathfindSurfaceFacing};
use royalesim::Team;

const NEW: SpawnPathfindSurfaceAvoidance = SpawnPathfindSurfaceAvoidance::Client172612006FromSurfacePlus2;
const OLD: SpawnPathfindSurfaceAvoidance = SpawnPathfindSurfaceAvoidance::FromSurfaceTick;
const FORWARD: SpawnPathfindSurfaceFacing = SpawnPathfindSurfaceFacing::Client172612006FacesForward;
const AT: (i32, i32) = (3500, 14500);

/// The Miner's offset and heading on L, L + 1 and L + 2, the Knight held (dx, dy) native from his point.
fn surfaced(arm: SpawnPathfindSurfaceAvoidance, facing: SpawnPathfindSurfaceFacing, dx: i32, dy: i32) -> [(i32, Vec2); 3] {
    let mut calib = calib_17456();
    calib.spawn_pathfind_surface_avoidance = arm;
    calib.spawn_pathfind_surface_facing = facing;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    let mut s = BattleState::new(5, cfg);
    past_deploy_lockout(&mut s);
    let at = Vec2::new(AT.0 * K, AT.1 * K);
    let by = Vec2::new((AT.0 + dx) * K, (AT.1 + dy) * K);
    s.spawn_unit(Team::Blue, "Miner", at, None).expect("the Miner");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", by, None).expect("the Knight");
    let (mut up, mut out) = (false, Vec::new());
    for _ in 0..120 {
        let hp = s.entity(knight).expect("the Knight lives").max_hp;
        assert!(s.debug_set_pos(knight, by) && s.debug_set_hp(knight, hp));
        s.tick();
        let m = find_live(&s, Team::Blue, "Miner");
        let Some(m) = m.first() else { continue };
        up |= m.tunnel_dest.is_none();
        if up {
            out.push((m.avoid_offset, m.facing));
        }
        if out.len() == 3 {
            return [out[0], out[1], out[2]];
        }
    }
    panic!("the Miner never came up");
}

fn offsets(arm: SpawnPathfindSurfaceAvoidance, dx: i32, dy: i32) -> [i32; 3] {
    surfaced(arm, FORWARD, dx, dy).map(|r| r.0)
}

/// (1) Plant: surface_avoidance_at_once.
#[test]
fn a_miner_coming_up_beside_a_body_turns_two_ticks_later() {
    let mut seen = 0;
    for dx in [-600, -300, 0, 300, 600] {
        for dy in [400, 700, 1000] {
            let old = offsets(OLD, dx, dy);
            if old[0] == 0 {
                continue;
            }
            seen += 1;
            assert_eq!(old[0].abs(), 190, "({dx}, {dy}): the old arm's first turn");
            let new = offsets(NEW, dx, dy);
            assert_eq!((new[0], new[1], new[2].abs()), (0, 0, 190), "({dx}, {dy}): {new:?}");
        }
    }
    assert!(seen >= 2, "the scene drifted: the old arm turned him on {seen} points");
}

/// (2) Plant: surface_facing_kept.
#[test]
fn a_miner_comes_up_facing_forward() {
    for dx in [-500, 500] {
        let new = surfaced(NEW, FORWARD, dx, 500);
        assert!(new.iter().all(|r| r.1 == Vec2::new(0, 256)), "{dx}: {new:?}");
        assert_eq!(new[2].0, if dx < 0 { 190 } else { -190 }, "{dx}: {new:?}");
        let old = surfaced(NEW, SpawnPathfindSurfaceFacing::Kept, dx, 500);
        assert!(old[0].1.x < 0, "{dx}: the tunnel ran west: {old:?}");
    }
}

/// (3)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(SpawnPathfindSurfaceAvoidance::from_calibration_name("client172612006_from_surface_plus_2"), Some(NEW));
    assert_eq!(SpawnPathfindSurfaceAvoidance::from_calibration_name("from_surface_tick"), Some(OLD));
    assert_eq!(Calib::shipped().spawn_pathfind_surface_avoidance, OLD);
    assert_eq!(SpawnPathfindSurfaceFacing::from_calibration_name("client172612006_faces_forward"), Some(FORWARD));
    assert_eq!(SpawnPathfindSurfaceFacing::from_calibration_name("kept"), Some(SpawnPathfindSurfaceFacing::Kept));
    assert_eq!(Calib::shipped().spawn_pathfind_surface_facing, SpawnPathfindSurfaceFacing::Kept);
}
