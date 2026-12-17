//! THE HERO BALLOON (card.rs `AbilityEffect::Throw`; state.rs `throw_pass`, `throw_pick`), against client 15.535.29 at
//! level 11.
//!
//! THE MEASUREMENTS (Oracle's sp-balloon-g6000-s0, -g4500-s0, -g2500d-s0 and -failsafe-s0; the press's first frame P):
//!   - the button's throw appears on P + 3, 250 ahead of the Balloon at the closest enemy ground troop (g6000: the
//!     Balloon at (10060, 8820) on P + 3, an Ice Golemite standing at (11722, 14451): the throw at (10130, 9059));
//!   - it moves from P + 4 at 201 native a tick for 12 ticks, then 243, 274, 299 and 320 for 3 ticks each, each step
//!     truncated in native units ((10186, 9251) on P + 4);
//!   - it lands on P + 27 there (5,990 away): the Skeletrooper appears on the golem's point, hp 473, deploying 10
//!     frames, and the golem loses 263 on that frame (the trooper's landing area, 103 at level 1); on client 16.635 the
//!     trooper is pushed 150 off the point on that frame and the blow lands two frames later (spawner.THROWN_UNIT_FIRST_UPDATE,
//!     combat.THROW_LANDING_BLOW), as the scenes run;
//!   - a pick killed in flight leaves its last point as the aim (g2500d: the trooper there on schedule);
//!   - with no enemy ground troop within 6500 one throw appears on P + 4 on the Balloon's own point and the trooper
//!     lands there on P + 5 (failsafe).
//!
//! THE SCENES hold the Balloon at the g6000 point it had on P + 3, and the golem where it stood.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hero_balloon`):
//!   - throw_never -> `the_throw_lands_on_the_golem_on_p_plus_27` red;
//!   - throw_speed_flat -> `the_throw_lands_on_the_golem_on_p_plus_27` red;
//!   - throw_failsafe_on_time -> `with_nothing_in_reach_the_trooper_drops_on_the_balloon_on_p_plus_5` red;
//!   - throw_pick_troops_only -> `under_client16402_ground_targets_edge_in_radius_it_throws_at_a_cannon_and_past_the_radius` red;
//!   - thrown_first_update_next_tick -> `under_client16635_landing_tick_the_trooper_is_pushed_off_its_pick_on_its_landing_frame`
//!     red;
//!   - throw_blow_on_the_aim -> `the_landing_blow_is_cast_from_where_the_trooper_stands` red;
//!   - throw_blow_on_landing -> `under_client16635_landing_plus_2_the_landing_blow_strikes_two_ticks_after_the_landing` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, ThrowLandingBlow, ThrownUnitFirstUpdate};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Balloon", "Knight", "Archer", "Giant", "Valkyrie", "HogRider", "Fireball", "Zap"];
/// The Balloon on P + 3 in sp-balloon-g6000-s0, and the golem there.
const BALLOON: (i32, i32) = (10060, 8820);
const GOLEM: (i32, i32) = (11722, 14451);

fn battle() -> BattleState {
    battle_with(|_| {})
}

/// `battle()` with `f` applied to its config first.
fn battle_with(f: impl FnOnce(&mut BattleConfig)) -> BattleState {
    let mut cfg: BattleConfig = config();
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    f(&mut cfg);
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s
}

/// One frame: every Skeletrooper (point, hp, deploying), the first golem's hp and point, each golem's point, and the
/// Balloon's point (each where its own step of the tick left it: they are put back before every tick).
struct Frame {
    troopers: Vec<(Vec2, i32, bool)>,
    golem: Option<i32>,
    golems: Vec<Option<Vec2>>,
    balloon: Option<Vec2>,
}

/// The Balloon held at `balloon`, red Ice Golemites held at `golems` (none: nothing in reach), deployed; then the press
/// and `frames` frames from k = 0 (P + 1). `kill_at`: the frame before whose tick the first golem is struck to 0.
fn scene(balloon: (i32, i32), golems: &[(i32, i32)], frames: u32, kill_at: Option<u32>) -> Vec<Frame> {
    scene_with(|_| {}, balloon, golems, frames, kill_at)
}

/// `scene` with `f` applied to the battle's config first.
fn scene_with(f: impl FnOnce(&mut BattleConfig), balloon: (i32, i32), golems: &[(i32, i32)], frames: u32, kill_at: Option<u32>) -> Vec<Frame> {
    let mut s = battle_with(f);
    s.spawn_unit(Team::Blue, "Balloon_hero", n(balloon.0, balloon.1), None).expect("the hero");
    for g in golems {
        s.spawn_unit_resolved(Team::Red, "IceGolemite", n(g.0, g.1), None).expect("a golem");
    }
    s.tick();
    let hero = find_live(&s, Team::Blue, "Balloon_hero")[0].id;
    let ids: Vec<(EntityId, Vec2)> = golems
        .iter()
        .map(|g| (s.entities().find(|e| e.team == Team::Red && e.card == "IceGolemite" && e.pos == n(g.0, g.1)).expect("the golem where it was put").id, n(g.0, g.1)))
        .collect();
    let hold = |s: &mut BattleState| {
        if s.entity(hero).is_some() {
            assert!(s.debug_set_pos(hero, n(balloon.0, balloon.1)));
        }
        for (id, p) in &ids {
            if s.entity(*id).is_some() {
                assert!(s.debug_set_pos(*id, *p));
            }
        }
    };
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    assert!(s.entities().all(|e| !e.deploying), "the scene is still deploying");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut out = Vec::new();
    for k in 0..frames {
        if kill_at == Some(k) {
            assert!(s.debug_set_hp(ids[0].0, 0));
        }
        hold(&mut s);
        s.tick();
        let troopers = s.entities().filter(|e| e.card == "SkeletonTrooper").map(|e| (e.pos, e.hp, e.deploying)).collect();
        let golems = ids.iter().map(|(id, _)| s.entity(*id).map(|e| e.pos)).collect();
        out.push(Frame { troopers, golem: ids.first().and_then(|(id, _)| s.entity(*id)).map(|e| e.hp), golems, balloon: s.entity(hero).map(|e| e.pos) });
    }
    out
}

/// P + d is frame k = d - 1.
fn at(d: usize) -> usize {
    d - 1
}

#[test]
fn the_throw_lands_on_the_golem_on_p_plus_27() {
    let f = scene(BALLOON, &[GOLEM], 45, None);
    let land = at(27);
    assert!(f[land - 1].troopers.is_empty(), "nothing before P + 27");
    // The throw homes on the golem's point where its step of the landing tick left it (it stood still in the client,
    // attacking; here it walks a step each tick before it is put back).
    let at = f[land].golems[0].expect("the golem stands");
    assert!(at.dist(n(GOLEM.0, GOLEM.1)) < 100 * K, "one golem step from its point");
    assert_eq!(f[land].troopers.len(), 1, "one Skeletrooper on L");
    let (spot, hp, deploying) = f[land].troopers[0];
    assert_eq!((hp, deploying), (473, true), "the Skeletrooper at 473, deploying");
    // spawner.THROWN_UNIT_FIRST_UPDATE = client16635_landing_tick: landed on the golem's point, it is pushed one capped step
    // (150) off it toward blue's back on L; combat.THROW_LANDING_BLOW = client16635_landing_plus_2: the blow (263) on L + 2.
    let (dx, dy) = ((spot.x - at.x) / K, (spot.y - at.y) / K);
    assert!((145 * 145..=155 * 155).contains(&(dx * dx + dy * dy)) && dy < 0, "on L one capped step off the golem's point toward blue's back: ({dx}, {dy})");
    let lost = |k: usize| f[k - 1].golem.unwrap() - f[k].golem.unwrap();
    assert!(lost(land) < 263 && lost(land + 2) >= 263, "the landing blow (263) on L + 2, not L: L {}, L + 2 {}", lost(land), lost(land + 2));
    for (k, fr) in f.iter().enumerate().skip(land).take(10) {
        assert!(fr.troopers[0].2, "deploying on its frame {}", k - land + 1);
    }
    assert!(!f[land + 10].troopers[0].2, "deployed on its 11th frame");
}

#[test]
fn a_pick_killed_in_flight_leaves_its_point_as_the_aim() {
    let f = scene(BALLOON, &[GOLEM], 32, Some(10));
    assert!(f[at(27)].golem.is_none() && f[at(27) - 1].troopers.is_empty());
    // Struck to 0 before frame 10's tick, the golem takes no step on it and dies where it was put back: its last point.
    assert_eq!(f[at(27)].troopers.iter().map(|t| t.0).collect::<Vec<_>>(), vec![n(GOLEM.0, GOLEM.1)], "on the point the golem died on, on schedule");
}

#[test]
fn the_nearer_troop_is_picked() {
    // A second golem 2000 nearer than the first, beside the line: the throw goes to it, and lands sooner.
    let near = (GOLEM.0 - 2000, GOLEM.1 - 1500);
    let f = scene(BALLOON, &[GOLEM, near], 45, None);
    let k = f.iter().position(|x| !x.troopers.is_empty()).expect("a landing");
    let (g, t) = (f[k].golems[1].expect("the nearer golem stands"), f[k].troopers[0].0);
    let (dx, dy) = ((t.x - g.x) / K, (t.y - g.y) / K);
    assert!((145 * 145..=155 * 155).contains(&(dx * dx + dy * dy)), "on the nearer golem (one capped step off its point on L): ({dx}, {dy})");
    assert!(k < at(27), "sooner than the far one's P + 27: frame {k}");
}

#[test]
fn with_nothing_in_reach_the_trooper_drops_on_the_balloon_on_p_plus_5() {
    let f = scene(BALLOON, &[], 12, None);
    assert!(f[at(5) - 1].troopers.is_empty(), "nothing before P + 5");
    // The failsafe's throw appears on P + 4 where the Balloon's step of that tick left it, and lands there.
    let at4 = f[at(4)].balloon.expect("the Balloon flies");
    assert!(at4.dist(n(BALLOON.0, BALLOON.1)) < 100 * K, "one Balloon step from its point");
    assert_eq!(f[at(5)].troopers.iter().map(|t| t.0).collect::<Vec<_>>(), vec![at4], "on the Balloon's point");
    assert!(f[at(5)..].iter().all(|x| x.troopers.len() == 1), "one throw only");
}

#[test]
fn the_hero_balloon_drops_the_base_balloons_bomb() {
    // Its DeathSpawnCharacter, BalloonHero_Bomb, is a BalloonBomb row that changes display columns only: a red Knight held
    // under the Balloon takes the same blow on the same tick after either Balloon's death.
    let blow = |card: &str| -> Vec<i32> {
        let mut s = battle();
        s.spawn_unit_resolved(Team::Blue, card, n(BALLOON.0, BALLOON.1), None).expect("the Balloon");
        s.spawn_unit_resolved(Team::Red, "Knight", n(BALLOON.0, BALLOON.1 + 600), None).expect("a Knight");
        s.tick();
        let b = find_live(&s, Team::Blue, card)[0].id;
        let k = find_live(&s, Team::Red, "Knight")[0].id;
        for _ in 0..30 {
            assert!(s.debug_set_pos(b, n(BALLOON.0, BALLOON.1)));
            assert!(s.debug_set_pos(k, n(BALLOON.0, BALLOON.1 + 600)));
            s.tick();
        }
        assert!(s.debug_set_hp(b, 0));
        let mut hp = Vec::new();
        for _ in 0..90 {
            if s.entity(k).is_some() {
                assert!(s.debug_set_pos(k, n(BALLOON.0, BALLOON.1 + 600)));
            }
            s.tick();
            hp.push(s.entity(k).map_or(0, |e| e.hp));
        }
        hp
    };
    let (hero, base) = (blow("Balloon_hero"), blow("Balloon"));
    assert!(base.windows(2).any(|w| w[1] < w[0]), "the base Balloon's bomb lands on the Knight: {base:?}");
    assert_eq!(hero, base, "the hero's bomb is the base's, tick for tick");
}

/// The Balloon held at BALLOON with one Red `red` held at `pt` under targeting.THROW_PICK = `arm`, then the press: the first
/// frame k (P + k + 1) a Skeletrooper stands, and its point; and the red's radius, native.
fn first_trooper(arm: royalesim::state::ThrowPick, red: &str, pt: (i32, i32)) -> (usize, Vec2, i32) {
    let mut cfg: BattleConfig = config();
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.throw_pick = arm;
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.spawn_unit(Team::Blue, "Balloon_hero", n(BALLOON.0, BALLOON.1), None).expect("the hero");
    s.spawn_unit_resolved(Team::Red, red, n(pt.0, pt.1), None).expect("the red");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Balloon_hero")[0].id;
    let (target, radius) = s.entities().find(|e| e.team == Team::Red && e.card == red).map(|e| (e.id, e.radius / K)).expect("the red");
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(hero, n(BALLOON.0, BALLOON.1)));
        if s.entity(target).is_some() {
            assert!(s.debug_set_pos(target, n(pt.0, pt.1)));
        }
    };
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for k in 0..45 {
        hold(&mut s);
        s.tick();
        if let Some(t) = s.entities().find(|e| e.card == "SkeletonTrooper") {
            return (k as usize, t.pos, radius);
        }
    }
    panic!("no trooper in 45 frames");
}

/// targeting.THROW_PICK = client16402_ground_targets_edge_in_radius (client 16.402, parity's r73 census: the throw at a
/// Cannon 2 of 2, at a troop 6928 off, within 6500 and its radius, 1 of 1; the engine's at neither): a Cannon 4,000 off and
/// an Ice Golemite past the radius by half its own draw the throw (the trooper far from the Balloon, after the failsafe's
/// P + 5). Plant: throw_pick_troops_only (both get the failsafe on the Balloon on P + 5).
#[test]
fn under_client16402_ground_targets_edge_in_radius_it_throws_at_a_cannon_and_past_the_radius() {
    use royalesim::state::ThrowPick as P;
    let (_, _, golem_r) = first_trooper(P::Client16402GroundTargetsEdgeInRadius, "IceGolemite", (BALLOON.0 - 3000, BALLOON.1));
    assert!(golem_r >= 200, "precondition: the golem's radius ({golem_r})");
    let past = (BALLOON.0 - (6500 + golem_r / 2), BALLOON.1);
    let cannon = (BALLOON.0 + 1600, BALLOON.1 + 3600);
    let far = |p: Vec2| (p.x / K - BALLOON.0).abs().max((p.y / K - BALLOON.1).abs()) > 1000;
    for (red, pt) in [("Cannon", cannon), ("IceGolemite", past)] {
        let (k, p, _) = first_trooper(P::Client16402GroundTargetsEdgeInRadius, red, pt);
        assert!(k > at(5) && far(p), "client16402_ground_targets_edge_in_radius, {red}: no throw at it (k {k}, {p:?})");
    }
}

/// spawner.THROWN_UNIT_FIRST_UPDATE: the g6000 scene (one standing Ice Golemite) under `arm`: the first frame a Skeletrooper
/// stands (L), and the frames.
fn first_update_scene(arm: ThrownUnitFirstUpdate) -> (usize, Vec<Frame>) {
    let f = scene_with(|c| c.calib.thrown_unit_first_update = arm, BALLOON, &[GOLEM], 32, None);
    let land = f.iter().position(|x| !x.troopers.is_empty()).unwrap_or_else(|| panic!("{arm:?}: the scene drifted: no landing"));
    assert!(land + 1 < f.len(), "{arm:?}: the scene drifted: the landing on frame {land}");
    (land, f)
}

/// spawner.THROWN_UNIT_FIRST_UPDATE = client16635_landing_tick (client 16.635, parity r99, the oracle's il-mg-16635 set: 14 of
/// 14 landings onto or beside a unit stood 150 off the landing point on their first frame, the pick unmoved; the engine's on
/// it until the next tick): the trooper takes its first update on its landing tick, so landing on the golem's point it is
/// pushed one capped step (150) off it toward its own side's back (blue's -y, the separation's direction for two bodies on
/// one point) on L, the golem standing where its own step left it; on L + 1 it is pushed on. Plant:
/// thrown_first_update_next_tick (it stands on the golem's point on L).
#[test]
fn under_client16635_landing_tick_the_trooper_is_pushed_off_its_pick_on_its_landing_frame() {
    let (l1, new) = first_update_scene(ThrownUnitFirstUpdate::Client16635LandingTick);
    let golem = new[l1].golems[0].expect("the golem stands on L");
    let (spot, _, deploying) = new[l1].troopers[0];
    assert!(deploying, "the trooper deploys on L");
    let (dx, dy) = ((spot.x - golem.x) / K, (spot.y - golem.y) / K);
    let d2 = dx * dx + dy * dy;
    assert!(
        (145 * 145..=155 * 155).contains(&d2) && dy < 0,
        "client16635_landing_tick: on L the trooper does not stand one capped step off the golem's point toward blue's back: ({dx}, {dy})"
    );
    assert_ne!(new[l1 + 1].troopers[0].0, spot, "client16635_landing_tick: the trooper was not pushed on L + 1");
}

/// Since parity r99 for clients 16.402 and 16.635.
#[test]
fn the_shipped_arm_is_client16635_landing_tick() {
    assert_eq!(
        royalesim::state::Calib::shipped().thrown_unit_first_update,
        royalesim::state::ThrownUnitFirstUpdate::Client16635LandingTick
    );
    assert_eq!(config().calib.thrown_unit_first_update, royalesim::state::ThrownUnitFirstUpdate::Client16635LandingTick);
}

/// combat.THROW_LANDING_BLOW: the g6000 scene under `arm`: the first frame a Skeletrooper stands (L), and the golem's
/// hitpoint loss on L, L + 1 and L + 2.
fn landing_blow(arm: ThrowLandingBlow) -> (usize, [i32; 3]) {
    let f = scene_with(|c| c.calib.throw_landing_blow = arm, BALLOON, &[GOLEM], 32, None);
    let land = f.iter().position(|x| !x.troopers.is_empty()).unwrap_or_else(|| panic!("{arm:?}: the scene drifted: no landing"));
    assert!(land >= 1 && land + 2 < f.len(), "{arm:?}: the scene drifted: the landing on frame {land}");
    for (k, x) in f.iter().enumerate().skip(land).take(3) {
        assert_eq!(x.troopers.len(), 1, "{arm:?}: the trooper does not stand from L (frame {k})");
    }
    let hp = |k: usize| f[k].golem.unwrap_or_else(|| panic!("{arm:?}: the scene drifted: the golem died by frame {k}"));
    (land, [hp(land - 1) - hp(land), hp(land) - hp(land + 1), hp(land + 1) - hp(land + 2)])
}

/// combat.THROW_LANDING_BLOW = client16635_landing_plus_2 (client 16.635, parity r99, the oracle's il-mg-16635 set: 14 of 14
/// landings with an enemy in the blow lost it two ticks after the landing): the trooper stands from L; the golem's loss on
/// L + 2 (the blow) is its biggest of L, L + 1 and L + 2 (it survives it at level 11). Plant: throw_blow_on_landing.
#[test]
fn under_client16635_landing_plus_2_the_landing_blow_strikes_two_ticks_after_the_landing() {
    let (_, new) = landing_blow(ThrowLandingBlow::Client16635LandingPlus2);
    assert!(new[2] > new[0].max(new[1]), "client16635_landing_plus_2: the blow did not strike on L + 2 (losses on L, L + 1, L + 2: {new:?})");
}

/// The scene of one red golem held on GOLEM and the hero's press on the 16.635 table under `arm`, with a red Knight held on
/// `knight` from the 11th frame: the trooper's point and the golem's on the landing frame, and what the Knight loses two
/// frames on.
fn bystander(arm: ThrowLandingBlow, kat: Option<Vec2>) -> (Vec2, Vec2, i32) {
    let mut s = battle_with(|c| {
        c.calib.throw_landing_blow = arm;
        under_16635(c);
    });
    s.spawn_unit(Team::Blue, "Balloon_hero", n(BALLOON.0, BALLOON.1), None).expect("the hero");
    s.spawn_unit_resolved(Team::Red, "IceGolemite", n(GOLEM.0, GOLEM.1), None).expect("the golem");
    s.tick();
    let (hero, golem) = (find_live(&s, Team::Blue, "Balloon_hero")[0].id, find_live(&s, Team::Red, "IceGolemite")[0].id);
    let hold = |s: &mut BattleState| assert!(s.debug_set_pos(hero, n(BALLOON.0, BALLOON.1)) && s.debug_set_pos(golem, n(GOLEM.0, GOLEM.1)));
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut knight, mut land) = (None, None);
    for k in 0..40usize {
        hold(&mut s);
        if let Some(kat) = kat {
            if k == 10 {
                knight = Some(s.scenario_spawn_now(Team::Red, "Knight", kat, None).expect("the Knight"));
            }
            if let Some(id) = knight {
                assert!(s.debug_set_pos(id, kat));
            }
        }
        let hp = |s: &BattleState| knight.and_then(|id| s.entity(id)).map_or(0, |e| e.hp);
        let before = hp(&s);
        s.tick();
        let trooper = s.entities().find(|e| e.card == "SkeletonTrooper").map(|e| e.pos);
        if let (None, Some(p)) = (land, trooper) {
            land = Some((k, p, s.entity(golem).expect("the golem").pos));
        }
        if let Some((l, p, g)) = land {
            if k == l + 2 {
                return (p, g, before - hp(&s));
            }
        }
    }
    panic!("no landing");
}

/// combat.THROW_LANDING_BLOW = client16635_landing_plus_2_where_it_stands (client 16.635, a recorded trooper pushed 150 as it
/// landed, its blow on a princess tower only its second point reaches): the blow (2000 and the Knight's 500) is cast from where
/// the trooper stands after its landing tick, 150 off the golem it came down on, so it takes a Knight 2575 from the golem on
/// that side, whom the old arm's passes. Plant: throw_blow_on_the_aim.
#[test]
fn the_landing_blow_is_cast_from_where_the_trooper_stands() {
    let (p, g, _) = bystander(ThrowLandingBlow::Client16635WhereItStands, None);
    let (dx, dy) = ((p.x - g.x) / K, (p.y - g.y) / K);
    let d = f64::from(dx * dx + dy * dy).sqrt();
    assert!((140.0..160.0).contains(&d), "the scene: the trooper pushed ({dx}, {dy}) off the golem");
    let kat = n(g.x / K + (f64::from(dx) * 2575.0 / d) as i32, g.y / K + (f64::from(dy) * 2575.0 / d) as i32);
    let (new, old) = (bystander(ThrowLandingBlow::Client16635WhereItStands, Some(kat)).2, bystander(ThrowLandingBlow::Client16635LandingPlus2, Some(kat)).2);
    assert!(new - old > 100, "the Knight's loss on L + 2: {new} against {old}");
}

/// Since RoyaleSim 0.1.73 for client 16.635 and newer (client16635_landing_plus_2 before it and on the older tables).
#[test]
fn the_shipped_arm_is_client16635_landing_plus_2_where_it_stands() {
    assert_eq!(config().calib.throw_landing_blow, ThrowLandingBlow::Client16635WhereItStands);
}
