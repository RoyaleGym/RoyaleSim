//! spawner.TROOP_SLIDE_END -- where a dying troop's slide-ring member's slide ends beside an arena edge, and how many
//! moves it makes there (state.rs `slide_end_points`, `slide_end_inset_on`, `troop_inset_moves`, `phase_reap`).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set and Live's 16.635 battles: 30 of 30 Lava
//! Pups whose ring point lay past 250 from a side edge): under client16635_arena_inset_250 a dying troop's ring point is
//! kept 250 native inside every arena edge, as a container's is (spawner.CONTAINER_SLIDE_END). The member is born one step
//! toward the kept point and makes floor(|end - death point| / 250) - 1 moves toward it, so it stops short of the point
//! when its last whole step does not reach it. A ring point inside the inset keeps spawner.DEATH_SLIDE_STOP's count. Under
//! ring_point (the old arm) the end is the bare ring point and an edge Pup makes its 9 moves on to the arena's own clamp.
//!
//! WHAT IS PINNED, on a Blue Lava Hound killed on the first tick at R (its 0-degree Pup's ring point past the right edge's
//! inset) and at L (its 180-degree Pup's past the left edge's):
//!   1. the right edge: under the new arm that Pup's end is (17750, y), it makes floor((17750 - x) / 250) - 1 moves (4)
//!      and rests short of the end, inside the inset; under ring_point (the vacuity check) its end is 2500 out, it makes
//!      9 moves and rests past the inset;
//!   2. the left edge: under the new arm that Pup's end is (250, y), it makes floor((x - 250) / 250) - 1 moves (4) and
//!      rests inside the inset; under ring_point it makes 9 and rests past the inset;
//!   3. the Pups whose ring points lie inside the inset slide the same under both arms;
//!   4. the shipped arm is ring_point.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! troop_slide_end`):
//!   * `troop_slide_end_uninset` -- the new arm keeps the bare ring point: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, DeathSlideAim, DeathSlideBirth, DeathSlideStop, DeathSpawnPushback, TroopSlideEnd};
use royalesim::{EntityId, Team};

const NEW: TroopSlideEnd = TroopSlideEnd::Client16635ArenaInset250;
const OLD: TroopSlideEnd = TroopSlideEnd::Client16635ArenaInset250;

/// Where the Lava Hound is killed: its 0-degree Pup's ring point (x + 2500) lies past 17750, as 9204802f t947's at x 16278
/// did; x is set mid-way between two counts, (17750 - x) / 250 = 5.5.
const R: (i32, i32) = (16375, 11400);
/// Its mirror case on the left: the 180-degree Pup's ring point (x - 2500) lies past 250, as 3770b7a0 t2187's at x 1645
/// did; (x - 250) / 250 = 5.5.
const L: (i32, i32) = (1625, 11404);

/// The Pups in creation order sit at 300, 240, 180, 120, 60 and 0 degrees (tests/death_slide_stop.rs).
const PUP_180: usize = 2;
const PUP_0: usize = 5;

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn native(v: Vec2) -> (i32, i32) {
    (v.x / K, v.y / K)
}

/// One Pup's slide: its end point, the moves it made (the ticks after the death tick up to the one its slide ended on)
/// and where it stood then, native.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slide {
    end: (i32, i32),
    moves: usize,
    rest: (i32, i32),
}

/// A Blue Lava Hound put at `p` and killed on the first tick, under spawner.TROOP_SLIDE_END = `arm` and the shipped slide
/// arms: the death point and each Pup's slide, in creation order.
fn slides(arm: TroopSlideEnd, p: (i32, i32)) -> ((i32, i32), Vec<Slide>) {
    let mut cfg = config();
    {
        let c = &cfg.calib;
        assert_eq!(c.death_spawn_pushback, DeathSpawnPushback::ClientRingSlide, "the shipped spawner.DEATH_SPAWN_PUSHBACK");
        assert_eq!(c.death_slide_aim, DeathSlideAim::FixedEndPoint, "the shipped spawner.DEATH_SLIDE_AIM");
        assert_eq!(c.death_slide_birth, DeathSlideBirth::StepTowardEnd, "the shipped spawner.DEATH_SLIDE_BIRTH");
        assert_eq!(c.death_slide_stop, DeathSlideStop::MoveCount, "the shipped spawner.DEATH_SLIDE_STOP");
    }
    cfg.calib.troop_slide_end = arm;
    let mut s = BattleState::new(7, cfg);
    let id = s.scenario_spawn_now(Team::Blue, "LavaHound", at(p), None).expect("the Lava Hound");
    assert!(s.debug_set_hp(id, 0));
    s.tick();
    assert!(s.entity(id).is_none(), "the Lava Hound died on the first tick");
    let mut m: Vec<(u32, EntityId)> = find_live(&s, Team::Blue, "LavaPups").into_iter().filter(|e| e.spawned_by.is_none()).map(|e| (e.team_seq, e.id)).collect();
    m.sort();
    let ids: Vec<EntityId> = m.into_iter().map(|(_, id)| id).collect();
    assert_eq!(ids.len(), 6, "the Lava Hound left six Pups");
    let centre = native(s.entity(ids[0]).expect("a Pup").death_slide_centre);
    let ends: Vec<(i32, i32)> = ids.iter().map(|k| native(s.entity(*k).expect("a Pup").death_slide_end)).collect();
    let mut out: Vec<Option<(usize, (i32, i32))>> = vec![None; ids.len()];
    for n in 1..=20 {
        s.tick();
        for (k, pup) in ids.iter().enumerate() {
            let e = s.entity(*pup).expect("a Pup died mid-slide");
            if out[k].is_none() && e.death_slide_radius == 0 {
                out[k] = Some((n, native(e.pos)));
            }
        }
    }
    let got = out
        .into_iter()
        .zip(ends)
        .enumerate()
        .map(|(k, (o, end))| {
            let (moves, rest) = o.unwrap_or_else(|| panic!("Pup {k} still slides after 20 ticks"));
            Slide { end, moves, rest }
        })
        .collect();
    (centre, got)
}

/// Plant: troop_slide_end_uninset.
#[test]
fn under_client16635_arena_inset_250_an_edge_pup_stops_after_its_whole_steps_to_the_kept_end() {
    let (c, new) = slides(NEW, R);
    assert!((c.0 - R.0).abs() <= 50 && (c.1 - R.1).abs() <= 50, "the Lava Hound died at {c:?}, not near {R:?}");
    let pup = new[PUP_0];
    assert_eq!(pup.end, (17750, c.1), "client16635_arena_inset_250: the 0-degree Pup's end is its ring point kept 250 inside the right edge");
    let want = ((17750 - c.0) / 250 - 1) as usize;
    assert_eq!(want, 4, "the scene: floor((17750 - {}) / 250) - 1", c.0);
    assert_eq!(pup.moves, want, "client16635_arena_inset_250: the 0-degree Pup's moves");
    assert!((17501..17750).contains(&pup.rest.0), "client16635_arena_inset_250: the 0-degree Pup rests at {:?}, not short of the kept end inside the inset", pup.rest);
    // Vacuity: ring_point aims it at the bare ring point 2500 out and slides it its 9 moves past the inset.
    let (c_old, old) = slides(OLD, R);
    assert_eq!(c_old, c, "the death point does not depend on the arm");
    assert_eq!(old[PUP_0].end, (c.0 + 2500, c.1), "ring_point: the 0-degree Pup's end is its bare ring point");
    assert_eq!(old[PUP_0].moves, 9, "ring_point: the 0-degree Pup's moves");
    assert!(old[PUP_0].rest.0 > 17750, "ring_point: the 0-degree Pup rests at {:?}, inside the inset", old[PUP_0].rest);
}

/// Plant: troop_slide_end_uninset.
#[test]
fn under_client16635_arena_inset_250_the_left_edge_pup_slides_to_the_kept_end() {
    let (c, new) = slides(NEW, L);
    assert!((c.0 - L.0).abs() <= 50 && (c.1 - L.1).abs() <= 50, "the Lava Hound died at {c:?}, not near {L:?}");
    let pup = new[PUP_180];
    assert_eq!(pup.end, (250, c.1), "client16635_arena_inset_250: the 180-degree Pup's end is its ring point kept 250 inside the left edge");
    let want = ((c.0 - 250) / 250 - 1) as usize;
    assert_eq!(want, 4, "the scene: floor(({} - 250) / 250) - 1", c.0);
    assert_eq!(pup.moves, want, "client16635_arena_inset_250: the 180-degree Pup's moves");
    assert!((250..500).contains(&pup.rest.0), "client16635_arena_inset_250: the 180-degree Pup rests at {:?}, not inside the inset", pup.rest);
    // Vacuity: ring_point slides it its 9 moves on to the arena's clamp.
    let (_, old) = slides(OLD, L);
    assert_eq!(old[PUP_180].end, (c.0 - 2500, c.1), "ring_point: the 180-degree Pup's end is its bare ring point");
    assert_eq!(old[PUP_180].moves, 9, "ring_point: the 180-degree Pup's moves");
    assert!(old[PUP_180].rest.0 < 250, "ring_point: the 180-degree Pup rests at {:?}, inside the inset", old[PUP_180].rest);
}

#[test]
fn the_pups_whose_ring_points_lie_inside_the_inset_slide_the_same_under_both_arms() {
    for (p, edge) in [(R, PUP_0), (L, PUP_180)] {
        let (_, new) = slides(NEW, p);
        let (_, old) = slides(OLD, p);
        for k in (0..6).filter(|k| *k != edge) {
            assert_eq!(new[k], old[k], "the death at {p:?}: Pup {k}'s slide differs between the arms");
        }
    }
}

/// Since parity r102 for clients 16.402 and 16.635 (ring_point before it; client 15.535.29 keeps ring_point).
#[test]
fn the_shipped_arm_is_client16635_arena_inset_250() {
    assert_eq!(
        royalesim::state::Calib::shipped().troop_slide_end,
        royalesim::state::TroopSlideEnd::Client16635ArenaInset250
    );
    assert_eq!(config().calib.troop_slide_end, royalesim::state::TroopSlideEnd::Client16635ArenaInset250);
}
