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
use royalesim::combat::{splash_passing_sq, DamageBuffer};
use royalesim::entity::{Entities, EntityKind, SpatialHash, SpawnInit};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CircleReach, DeathBlastCrownReach};
use royalesim::spell::SpellMotion;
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

/// What a deploying red Knight `short` (native) inside the edge of a blue Fireball's circle loses.
fn lost(circle: CircleReach, short: i32) -> i32 {
    // out of every blue tower's reach
    let at = n(9500, 20500);
    let mut s = battle(circle, DeathBlastCrownReach::Client16635SquareStrict);
    let radius = match &card_stat(&s, "Fireball").spell.as_ref().expect("a spell").shape {
        royalesim::card::SpellShape::Projectile { hit: Some(h), .. } => h.radius,
        _ => panic!("the Fireball's shape"),
    };
    s.spawn_unit(Team::Blue, "Fireball", at, None).expect("the Fireball");
    // It flies some 28 ticks: the Knight, put down 12 in, still deploys (20 ticks) as it lands.
    for _ in 0..12 {
        s.tick();
    }
    // the point it comes down on, the tap snapped
    let aim = s.spells().iter().find_map(|x| if let SpellMotion::Flight { aim, .. } = x.motion { Some(aim) } else { None }).expect("in flight");
    let p = Vec2::new(aim.x + radius + card_stat(&s, "Knight").collision_radius - short * K, aim.y);
    s.spawn_unit(Team::Red, "Knight", p, None).expect("the Knight");
    s.tick();
    let k = find_live(&s, Team::Red, "Knight")[0].id;
    assert!(s.entity(k).expect("the Knight").deploying, "he deploys, so he stands where he is put");
    for _ in 0..30 {
        assert!(s.debug_set_pos(k, p));
        s.tick();
        let e = s.entity(k).expect("the Knight lives");
        if e.hp < e.max_hp {
            return e.max_hp - e.hp;
        }
    }
    0
}

/// Whether a splash of 2000 takes a unit of radius 500 `short` (native) inside its edge, queried as a battle under `circle` does.
fn splashed(circle: CircleReach, short: i32) -> bool {
    let calib = battle(circle, DeathBlastCrownReach::Client16635SquareStrict).config().calib.clone();
    let mut ents = Entities::new();
    ents.spawn(SpawnInit {
        team: Team::Red,
        kind: EntityKind::Troop,
        card: 0,
        level: 1,
        pos: n(9000 + 2500 - short, 13000),
        hp: 100,
        shield: 0,
        damage: 1,
        death_damage: 0,
        radius: 500 * K,
        mass: Some(1),
        speed: 0,
        flying: false,
        deploy_ms: 0,
        spawn_tick: 0,
    });
    let mut hash = SpatialHash::new(18_000 * K, 32_000 * K, 1000 * K).with_strict_circles(calib.circles_are_strict());
    hash.rebuild(&ents);
    let (mut out, mut nb) = (DamageBuffer::default(), Vec::new());
    splash_passing_sq(&ents, &hash, Team::Blue, n(9000, 13000), 2000 * K, true, true, 10, 100, calib.crown_rounding, &mut out, &mut nb, None, None, false);
    !out.hits.is_empty()
}

/// Plant: circle_edge_inside.
#[test]
fn a_unit_on_a_circles_edge_is_not_taken() {
    // How far inside the edge a unit must stand, at the least, to be taken.
    let spell = |arm: CircleReach| (-3..=60).find(|short| lost(arm, *short) > 0);
    let splash = |arm: CircleReach| (-3..=60).find(|short| splashed(arm, *short));
    let (new, old) = (CircleReach::Client16635Strict, CircleReach::EdgeTaken);
    assert_eq!((spell(new), spell(old)), (Some(1), Some(0)), "a Fireball, the new arm and the old");
    assert_eq!((splash(new), splash(old)), (Some(1), Some(0)), "a splash, the new arm and the old");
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
