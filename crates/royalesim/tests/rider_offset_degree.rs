//! rider.OFFSET_DEGREE: which whole degree of its mount's heading an arc rider's offset reads (formation.rs
//! `rider_arc_offset` and `rider_arc_offset_octant`, state.rs `arc_offset`; the Goblin Giant's two riders, SpawnRadius 900,
//! SpawnAngleShift -22, SpawnMaxAngle 90).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): the heading's
//! whole degree is read through the octant table of step 128 (`octant_degree`), not rounded. Where the two readings
//! part, 2017 of 2017 rider ticks stood on the octant arc, 0 on the rounded one.
//!
//! WHAT IS PINNED (level 11):
//!   1. the pure call at (122, -224): the octant arc lays the riders at -62 degrees, the rounded one at -61;
//!   2. client16635_heading_octant128: on a walk, every tick each rider stands where its Giant stood a tick before plus
//!      the octant arc at the Giant's facing of that tick, and on at least one tick that differs from the rounded arc;
//!   3. rounded (the old arm, the vacuity check): the same walks stand on the rounded arc;
//!   4. the shipped value is rounded.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test rider_offset_degree`):
//!   * `rider_degree_rounded` -- the new arm still rounds the heading: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::formation::{octant_degree, rider_arc_offset, rider_arc_offset_octant, rounded_degree};
use royalesim::state::{BattleConfig, BattleState, RiderOffsetDegree};
use royalesim::{EntityId, Team};

/// The level of the measured battles.
const LEVEL: i32 = 11;

/// The shipped config at level 11 with rider.OFFSET_DEGREE at `arm`.
fn with(arm: RiderOffsetDegree) -> BattleConfig {
    let mut c = config();
    c.card_level = [LEVEL, LEVEL];
    c.tower_level = [LEVEL, LEVEL];
    c.calib.rider_offset_degree = arm;
    c
}

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn native(p: Vec2) -> (i32, i32) {
    (p.x / K, p.y / K)
}

/// Rider k's arc offset at the mount heading `facing`, native, under `octant` or the rounded reading.
fn arc(facing: Vec2, k: i32, octant: bool) -> (i32, i32) {
    if octant {
        native(rider_arc_offset_octant(900 * K, facing, 2, k, -22, 90))
    } else {
        native(rider_arc_offset(900 * K, facing, 2, k, -22, 90))
    }
}

/// The riders of mount `m`, by rank (creation order).
fn riders(s: &BattleState, m: EntityId) -> Vec<EntityId> {
    let mut r: Vec<(u32, EntityId)> = s.entities().filter(|e| e.attached_to == Some(m)).map(|e| (e.team_seq, e.id)).collect();
    r.sort();
    r.into_iter().map(|(_, id)| id).collect()
}

/// A Goblin Giant of `team` played at `p` (native) under `arm`, 90 ticks: per tick and rider, (its native offset from
/// where the Giant stood a tick before, the Giant's facing of the tick before).
fn ride(arm: RiderOffsetDegree, team: Team, p: (i32, i32)) -> Vec<((i32, i32), Vec2, i32)> {
    let mut s = BattleState::new(0, with(arm));
    s.spawn_unit(team, "GoblinGiant", at(p), None).expect("play the Goblin Giant");
    s.tick();
    let g = s.entities().find(|e| e.card == "GoblinGiant" && e.team == team).map(|e| e.id).expect("the Giant");
    let rs = riders(&s, g);
    assert_eq!(rs.len(), 2, "two riders");
    let (mut prev_pos, mut prev_facing) = (s.entity(g).expect("the Giant").pos, s.entity(g).expect("the Giant").facing);
    let mut out = Vec::new();
    for t in 1..=90u32 {
        s.tick();
        let Some(gv) = s.entity(g) else { panic!("the scene drifted: the Giant died on its tick {t}") };
        for (k, rid) in rs.iter().enumerate() {
            let r = s.entity(*rid).unwrap_or_else(|| panic!("rider {k} died on tick {t}"));
            out.push((native(r.pos.sub(prev_pos)), prev_facing, k as i32));
        }
        (prev_pos, prev_facing) = (gv.pos, gv.facing);
    }
    out
}

/// The walks: a Blue and a Red Giant off their lanes' middles, so the route turns them through several headings.
const WALKS: [(Team, (i32, i32)); 4] = [(Team::Blue, (9500, 10500)), (Team::Red, (8500, 21500)), (Team::Blue, (6500, 6500)), (Team::Red, (11500, 25500))];

#[test]
fn the_octant_arc_reads_a_heading_of_minus_61_point_4_degrees_as_minus_62() {
    let h = Vec2::new(122, -224);
    assert_eq!((octant_degree(h), rounded_degree(h)), (298, 299), "the two readings of (122, -224)");
    for k in 0..2 {
        assert_ne!(arc(h, k, true), arc(h, k, false), "rider {k}: the arcs at (122, -224) part");
    }
}

/// Plant: rider_degree_rounded.
#[test]
fn under_client16635_heading_octant128_every_rider_stands_on_the_octant_arc() {
    let mut parted = 0;
    for (team, p) in WALKS {
        for (t, (got, facing, k)) in ride(RiderOffsetDegree::Client16635HeadingOctant128, team, p).into_iter().enumerate() {
            assert_eq!(got, arc(facing, k, true), "{team:?} {p:?}: rider {k} on row {t}, the Giant's facing {facing:?} a tick before");
            if arc(facing, k, true) != arc(facing, k, false) {
                parted += 1;
            }
        }
    }
    assert!(parted > 0, "vacuous: no walk faced a heading whose two readings part; move the walks");
}

#[test]
fn under_rounded_every_rider_stands_on_the_rounded_arc() {
    for (team, p) in WALKS {
        for (t, (got, facing, k)) in ride(RiderOffsetDegree::Rounded, team, p).into_iter().enumerate() {
            assert_eq!(got, arc(facing, k, false), "{team:?} {p:?}: rider {k} on row {t}, the Giant's facing {facing:?} a tick before");
        }
    }
}

/// Since parity r102 for clients 16.402 and 16.635 (rounded before it; client 15.535.29 keeps rounded).
#[test]
fn the_shipped_arm_is_client16635_heading_octant128() {
    assert_eq!(
        royalesim::state::Calib::shipped().rider_offset_degree,
        royalesim::state::RiderOffsetDegree::Client16635HeadingOctant128
    );
    assert_eq!(config().calib.rider_offset_degree, royalesim::state::RiderOffsetDegree::Client16635HeadingOctant128);
}
