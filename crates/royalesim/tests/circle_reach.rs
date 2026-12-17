//! THE EDGE OF A CIRCLE AND A DEATH BLAST AT A CROWN TOWER (spells.CIRCLE_REACH = client16635_strict; spell.rs `impact`,
//! combat.rs `splash_passing_sq`: combat.DEATH_BLAST_CROWN_REACH = client16635_square_strict; state.rs `blow_pass`), on the
//! tables of client 16.635 and newer.
//!
//! THE LAW, measured on recorded battles of client 16.635: a unit exactly a circle's radius and its own away is not inside (5 of
//! 5), and a death blast reaches a crown tower by its square, as a spell does (a Golem dying 3,048 from a princess tower's
//! centre and 1,633 from its square took its blow off it).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! circle_reach`):
//!   - circle_edge_inside -> `a_unit_on_a_circles_edge_is_not_taken` red;
//!   - golem_blast_disc -> `a_golems_blast_reaches_a_crown_tower_by_its_square` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CircleReach, DeathBlastCrownReach};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn battle(circle: CircleReach, blast: DeathBlastCrownReach) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.circle_reach = circle;
    cfg.calib.death_blast_crown_reach = blast;
    under_16635(&mut cfg);
    BattleState::new(7, cfg)
}

/// What a deploying red Knight `short` (native) inside the edge of a blue circle loses: a Fireball's (a spell's impact), or a
/// killed Golem's blast (a splash).
fn lost(circle: CircleReach, golem: bool, short: i32) -> i32 {
    // a tile's centre, where a spell lands as tapped, out of every blue tower's reach
    let at = n(9500, 20500);
    let mut s = battle(circle, DeathBlastCrownReach::Client16635SquareStrict);
    let radius = match &card_stat(&s, "Fireball").spell.as_ref().expect("a spell").shape {
        royalesim::card::SpellShape::Projectile { hit: Some(h), .. } => h.radius,
        _ => panic!("the Fireball's shape"),
    };
    let radius = if golem { card_stat(&s, "Golem").death_damage_radius } else { radius };
    let p = Vec2::new(at.x + radius + card_stat(&s, "Knight").collision_radius - short * K, at.y);
    let golem_id = golem.then(|| s.scenario_spawn_now(Team::Blue, "Golem", at, None).expect("the Golem"));
    if !golem {
        s.spawn_unit(Team::Blue, "Fireball", at, None).expect("the Fireball");
    }
    // The Fireball flies some 28 ticks: the Knight, put down 12 in, still deploys (20 ticks) as it lands.
    for _ in 0..if golem { 3 } else { 12 } {
        if let Some(g) = golem_id {
            assert!(s.debug_set_pos(g, at));
        }
        s.tick();
    }
    let k = s.scenario_spawn_now(Team::Red, "Knight", p, None).expect("the Knight");
    if let Some(g) = golem_id {
        assert!(s.debug_set_pos(g, at) && s.debug_set_hp(g, 0));
    }
    for _ in 0..if golem { 5 } else { 30 } {
        assert!(s.debug_set_pos(k, p));
        s.tick();
        let e = s.entity(k).expect("the Knight lives");
        if e.hp < e.max_hp {
            return e.max_hp - e.hp;
        }
    }
    0
}

/// Plant: circle_edge_inside.
#[test]
fn a_unit_on_a_circles_edge_is_not_taken() {
    // How far inside the edge a unit must stand, at the least, to be taken.
    let edge = |arm: CircleReach, golem: bool| (-3..=60).find(|short| lost(arm, golem, *short) > 0);
    for golem in [true, false] {
        assert_eq!((edge(CircleReach::Client16635Strict, golem), edge(CircleReach::EdgeTaken, golem)), (Some(1), Some(0)), "golem {golem}: the new arm and the old");
    }
    assert_eq!(config().calib.circle_reach, CircleReach::Client16635Strict, "shipped");
}

/// A blue Golem dead (2155, 2155) from the red left princess tower, 3,048 from its centre and 1,633 from its square. Plant:
/// golem_blast_disc.
#[test]
fn a_golems_blast_reaches_a_crown_tower_by_its_square() {
    let hit = |arm: DeathBlastCrownReach, off: i32| {
        let mut s = battle(CircleReach::Client16635Strict, arm);
        let t = s.entities().find(|e| e.team == Team::Red && e.kind == EntityKind::PrincessTower && e.pos.x < n(9000, 0).x).map(|e| (e.id, e.pos)).expect("the tower");
        let g = s.scenario_spawn_now(Team::Blue, "Golem", Vec2::new(t.1.x + off * K, t.1.y - off * K), None).expect("the Golem");
        assert!(s.debug_set_hp(g, 0));
        let hp = s.entity(t.0).expect("the tower").hp;
        for _ in 0..4 {
            s.tick();
        }
        hp - s.entity(t.0).expect("the tower").hp
    };
    let (square, disc) = (DeathBlastCrownReach::Client16635SquareStrict, DeathBlastCrownReach::Disc);
    assert!(hit(square, 2155) > 0, "by the square");
    assert_eq!(hit(disc, 2155), 0, "the old arm: past the disc");
    assert_eq!(hit(square, 2000), hit(disc, 2000), "nearer, both reach it");
    assert_eq!(hit(square, 2500), 0, "the square 2,121 away");
    assert_eq!(config().calib.death_blast_crown_reach, square, "shipped");
}
