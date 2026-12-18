//! spawner.TUNNEL_REACHED = client16635_by_projection: when a unit under ground drops the next node of its route (state.rs
//! `tunnel_step`, move16402.rs `tunnel_node_reached`, whose unit test pins the arithmetic).
//!
//! THE LAW (clients 16.635 and 17.456): once what is left to the node along the segment, frozen where it began, is at most the
//! pathfinding speed; the distance, with its 1 of margin, drops a node straight ahead one unit early.
//!
//! THE SCENE: a Miner and a Goblin Drill played over the enemy's half, tile by tile: every track but a few is the same under both
//! arms (the recordings hold 2 frames of 2,585 that tell them apart, and none of these plays may). The two readings of the test
//! itself are pinned on `move16402::tunnel_node_reached`: a node ahead and off the segment's line, and one straight ahead.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="tunnel_reached_by_distance"' CARGO_TARGET_DIR=target/plant cargo test --test
//! tunnel_reached`): `tunnel_reached_by_distance`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, TunnelReached};
use royalesim::Team;

const NEW: TunnelReached = TunnelReached::Client16635ByProjection;
const OLD: TunnelReached = TunnelReached::ByDistance;

/// The points of blue's `card` on every tick it is under ground, played on (`x`, `y`), native.
fn track(arm: TunnelReached, card: &str, x: i32, y: i32) -> Vec<(i32, i32)> {
    let mut cfg = config_16635();
    cfg.calib.tunnel_reached = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, card, Vec2::new(x * K, y * K), None).expect("the play");
    let mut out = Vec::new();
    for _ in 0..120 {
        s.tick();
        let at = s.entities().find(|e| e.team == Team::Blue && e.tunnel_dest.is_some()).map(|e| (e.pos.x / K, e.pos.y / K));
        match at {
            Some(p) => out.push(p),
            None if !out.is_empty() => break,
            None => {}
        }
    }
    out
}

/// Plant: tunnel_reached_by_distance.
#[test]
fn a_node_is_reached_by_what_is_left_along_the_segment() {
    let at = |r: (i32, i32), seg: (i32, i32)| royalesim::move16402::tunnel_node_reached((9000, 20000), (9000 + r.0, 20000 + r.1), seg, 650, true);
    assert!(at((650, 300), (256, 0)), "650 along the segment, 716 off");
    assert!(!at((651, 0), (256, 0)), "651 straight ahead");
    assert!(!royalesim::move16402::tunnel_node_reached((9000, 20000), (9650, 20300), (256, 0), 650, false), "by distance");
}

#[test]
fn a_tunnellers_tracks_part_rarely() {
    let (mut same, mut parted) = (0, 0);
    for (card, xs) in [("Miner", 1500), ("GoblinDrill", 2500)] {
        for y in (17500..=29500).step_by(1000) {
            for x in (xs..=15500).step_by(1000) {
                let (new, old) = (track(NEW, card, x, y), track(OLD, card, x, y));
                assert!(new.len() > 3, "{card} on ({x}, {y}): the scene drifted: it dug nowhere");
                if new == old {
                    same += 1;
                } else {
                    parted += 1;
                }
            }
        }
    }
    assert!(parted * 5 < same, "{parted} of {} tracks part", same + parted);
}

#[test]
fn the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(TunnelReached::from_calibration_name("client16635_by_projection"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.tunnel_reached == NEW && c.tunnel_reached_projected());
    c.card_table = CardTable::Client15535;
    assert!(!c.tunnel_reached_projected());
}
