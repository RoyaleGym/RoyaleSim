//! WHICH WAY A UNIT'S CHILD FACES AT BIRTH (spawner.DEPLOYING_CHILD_FACING; state.rs `child_facing_of`, `ghost_pair`), on the
//! tables of client 16.635 and newer.
//!
//! THE LAW, measured on recorded battles of client 16.635: a unit made by a unit on the board with a deploy time of the
//! spawn's own (a Furnace's spirit, an Evo Goblin Drill's hide Goblins) faces as its maker faces, and the two of an Evo Royal
//! Ghost's pair face the point they stand around: 301 of 301. Its first avoidance look is along that facing, so a unit beside
//! its first path turns it the other way.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! deploying_child_facing`):
//!   - spirit_faces_forward -> `a_furnaces_spirit_faces_as_the_furnace` and `a_hides_goblins_face_as_the_drill` red;
//!   - ghost_pair_faces_forward -> `a_ghosts_pair_faces_the_point_between_them` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, DeployingChildFacing};
use royalesim::{EntityId, Team};

const ARMS: [DeployingChildFacing; 2] = [DeployingChildFacing::Client16635Parents, DeployingChildFacing::OwnForward];

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn battle(arm: DeployingChildFacing, entry: &str) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec![entry.into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.deploying_child_facing = arm;
    under_16635(&mut cfg);
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The first unit `parent` makes: its facing and the parent's, both on its first frame.
fn first_child(s: &mut BattleState, parent: EntityId, mut each: impl FnMut(&mut BattleState), horizon: u32, skip: impl Fn(Vec2) -> bool) -> (Vec2, Vec2) {
    let mut seen: Vec<EntityId> = Vec::new();
    for _ in 0..horizon {
        each(s);
        s.tick();
        let born: Vec<(EntityId, Vec2, Vec2)> = s.entities().filter(|e| e.spawned_by == Some(parent) && !seen.contains(&e.id)).map(|e| (e.id, e.pos, e.facing)).collect();
        for (id, pos, facing) in born {
            seen.push(id);
            if !skip(pos) {
                return (facing, s.entity(parent).expect("the parent stands").facing);
            }
        }
    }
    panic!("no child in {horizon} ticks");
}

/// A Furnace walking off the arena's axis toward its lane: its first spirit. Plant: spirit_faces_forward.
#[test]
fn a_furnaces_spirit_faces_as_the_furnace() {
    for team in [Team::Blue, Team::Red] {
        for arm in ARMS {
            let mut s = battle(arm, "Knight");
            let at = if team == Team::Blue { n(9000, 9000) } else { n(9000, 23000) };
            s.spawn_unit(team, "FirespiritHut", at, None).expect("the Furnace");
            s.tick();
            let f = find_live(&s, team, "FirespiritHut")[0].id;
            let (child, parent) = first_child(&mut s, f, |_| (), 60, |_| false);
            assert!(parent.x != 0 && parent.y != 0, "{team:?}: the scene tests nothing: the Furnace faces along an axis ({parent:?})");
            let fwd = Vec2::new(0, if team == Team::Blue { 256 } else { -256 });
            assert_eq!(child, if arm == DeployingChildFacing::Client16635Parents { parent } else { fwd }, "{team:?}, {arm:?}");
        }
    }
    assert_eq!(config().calib.deploying_child_facing, DeployingChildFacing::Client16635Parents, "shipped");
}

/// An Evo Goblin Drill's building turned to a Golem beside it, then taken under its line: its hide's Goblins, on its row of the
/// arena, face as it does. Plant: spirit_faces_forward.
#[test]
fn a_hides_goblins_face_as_the_drill() {
    for arm in ARMS {
        let mut s = battle(arm, "GoblinDrill");
        let (at, gat) = (n(9000, 10000), n(11000, 11000));
        let d = s.scenario_spawn_now(Team::Blue, "units.GoblinDrill_EV1", at, None).expect("the drill's building");
        let g = s.scenario_spawn_now(Team::Red, "Golem", gat, None).expect("the Golem");
        let mut k = 0;
        let (child, parent) = first_child(
            &mut s,
            d,
            |s| {
                k += 1;
                let top = s.entity(g).expect("the Golem").max_hp;
                assert!(s.debug_set_pos(g, gat) && s.debug_set_hp(g, top));
                if k == 60 {
                    let max = s.entity(d).expect("the building").max_hp;
                    assert!(s.debug_set_hp(d, max * 60 / 100));
                }
            },
            120,
            |pos| pos.y != at.y,
        );
        assert!(parent.x > 0 && parent.y > 0, "the scene tests nothing: the building faces {parent:?}");
        assert_eq!(child, if arm == DeployingChildFacing::Client16635Parents { parent } else { Vec2::new(0, 256) }, "{arm:?}");
    }
}

/// An Evo Royal Ghost's first hit on a Golem off the axis: its pair stands 2000 to either side of the Golem, each member facing
/// the Golem's point, so the two face each other. Plant: ghost_pair_faces_forward.
#[test]
fn a_ghosts_pair_faces_the_point_between_them() {
    for arm in ARMS {
        let mut s = battle(arm, "Ghost");
        let (at, gat) = (n(9000, 9000), n(10000, 11000));
        s.spawn_unit(Team::Blue, "Ghost_EV1", at, None).expect("the Ghost");
        let g = s.scenario_spawn_now(Team::Red, "Golem", gat, None).expect("the Golem");
        let mut pair = None;
        for _ in 0..150 {
            let top = s.entity(g).expect("the Golem").max_hp;
            assert!(s.debug_set_pos(g, gat) && s.debug_set_hp(g, top));
            s.tick();
            let of = |card: &str| find_live(&s, Team::Blue, card).first().map(|e| (e.pos, e.facing));
            if let (Some(l), Some(r)) = (of("Ghost_EV1_Summon_Left"), of("Ghost_EV1_Summon_Right")) {
                pair = Some((l, r));
                break;
            }
        }
        let ((lp, lf), (rp, rf)) = pair.expect("the pair");
        if arm == DeployingChildFacing::OwnForward {
            assert_eq!((lf, rf), (Vec2::new(0, 256), Vec2::new(0, 256)), "the old arm");
            continue;
        }
        let toward = |p: Vec2, f: Vec2, q: Vec2| {
            let (dx, dy) = (i64::from((q.x - p.x) / K), i64::from((q.y - p.y) / K));
            let len = royalesim::fixed::isqrt(dx * dx + dy * dy);
            assert!((i64::from(f.x) - dx * 256 / len).abs() <= 2 && (i64::from(f.y) - dy * 256 / len).abs() <= 2, "{p:?} faces {f:?}, not {q:?}");
        };
        toward(lp, lf, rp);
        toward(rp, rf, lp);
        assert!(lf.x != 0 && lf.y != 0, "the scene tests nothing: the pair stands along an axis");
    }
}
