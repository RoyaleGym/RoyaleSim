//! pathfinding.HELD_PRESS_ROUTE: whether the press of a ground hero's button that holds it (CastTime > 0) drops the route
//! it walks (state.rs `start_ability`, `held_replan`).
//!
//! THE EVIDENCE (the ledger has the rows): client 15.535.29, every press after which the hero stood, 56 of 61: its route
//! read empty through the hold, and on its first walking frame its face pointed from its pre-move point at the centre of
//! a cell around it, the first node of a route planned afresh (sp-sk-souls-own-s0 t329: the Skeleton King after his cast,
//! from (14693, 16337) at (14750, 16750), where the engine walked on at its old waypoint (14750, 17750)).
//!
//! THE SCENE: the Monk (his button holds him 96 ticks: a 933 ms cast, then his deflect) put down at (3500, 12500) alone,
//! walked 38 ticks, then pressed; his facing on his first walking tick after the hold, the point he stood on before it,
//! and his facing the tick before the press.
//!
//! WHAT IS PINNED, and the plant that turns it red (held_press_route_kept):
//!   1. client16402_replanned_after_stand: the first walking tick's facing points from the Monk's previous point at the centre of a
//!      cell around it (500-unit cells), and differs from kept's; kept (the engine's, the vacuity check): the facing
//!      the tick before the press, his route's;
//!   2. both arms hold him the same 96 ticks (the hold itself is untouched);
//!   3. the shipped value is client16402_replanned_after_stand;
//!   4. client172612006_replanned_goal_dropped, which both 17.456 setups run (RoyaleSim 0.1.75, the one recorded 17.456 Monk whose
//!      deflect ended with his target in the band between his walking and standing reach): the press drops his route's goal
//!      cell too, so on the 17.456 table a Monk whose deflect ends with a Giant in that band attacks it without a step, where
//!      client16402_replanned_after_stand steps first. Plant: held_press_goal_kept.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, HeldPressRoute};
use royalesim::target::{in_attack_range, walking_own_radius};
use royalesim::{EntityId, Team};

/// The engine's heading arithmetic: d * 256 / isqrt(|d|^2) per axis, truncated.
fn heading(from: (i64, i64), to: (i64, i64)) -> (i64, i64) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let l = isqrt(dx * dx + dy * dy);
    (dx * 256 / l, dy * 256 / l)
}

/// The first walking tick's facing after the hold, the facing the tick before the press, the Monk's point before that
/// walking tick (native units) and the ticks from the press to it.
type Walk = ((i64, i64), (i64, i64), (i64, i64), u32);

/// Under `arm`: its `Walk`.
fn first_walk(arm: HeldPressRoute) -> Walk {
    let mut cfg: BattleConfig = config();
    cfg.calib.held_press_route = arm;
    let deck: Vec<String> = ["Monk", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"].iter().map(|s| s.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(15, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Monk", Vec2::new(3500 * K, 12500 * K)).expect("the play");
    for _ in 0..38 {
        s.tick();
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let m = find_live(&s, Team::Blue, "Monk")[0].id;
    let before = s.entity(m).expect("the Monk").facing;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let p = s.tick_count();
    for _ in 0..200 {
        let at = s.entity(m).expect("the Monk").pos;
        s.tick();
        let e = s.entity(m).expect("the Monk");
        if e.pos != at && s.tick_count() > p + 5 {
            let f = e.facing;
            return ((f.x as i64, f.y as i64), (before.x as i64, before.y as i64), ((at.x / K) as i64, (at.y / K) as i64), s.tick_count() - p);
        }
    }
    panic!("{arm:?}: the scene drifted: the Monk never walked again");
}

/// Plant: held_press_route_kept.
#[test]
fn a_held_heros_press_plans_its_route_afresh() {
    let (kept, kept_before, _, kept_hold) = first_walk(HeldPressRoute::Kept);
    // NOT VACUOUS: the engine's arm walks on along its route.
    assert_eq!(kept, kept_before, "kept: the first walking tick's facing is not the route's");
    let (fresh, _, at, fresh_hold) = first_walk(HeldPressRoute::Client16402ReplannedAfterStand);
    assert_eq!(fresh_hold, kept_hold, "the hold moved: kept {kept_hold}, client16402_replanned_after_stand {fresh_hold}");
    assert_ne!(fresh, kept, "client16402_replanned_after_stand: the first walking tick's facing is kept's ({kept:?})");
    let (col, row) = (at.0 / 500, at.1 / 500);
    let around: Vec<(i64, i64)> = (-1..=1).flat_map(|dr| (-1..=1).map(move |dc| ((col + dc) * 500 + 250, (row + dr) * 500 + 250))).collect();
    assert!(
        around.iter().any(|c| heading(at, *c) == fresh),
        "client16402_replanned_after_stand: the first walking tick's facing {fresh:?} points at no cell around {at:?}"
    );
}

#[test]
fn the_shipped_value_is_client16402_replanned_after_stand() {
    assert_eq!(Calib::shipped().held_press_route, HeldPressRoute::Client16402ReplannedAfterStand, "parity r76");
}

/// Under `arm`: a Blue Little Prince played on (3500, 9500), walking his lane, pressed: the route's length after every tick of
/// his stand, his first walking tick's facing, his point before it (native) and the ticks from the press to it.
fn lp_stand(arm: HeldPressRoute) -> (Vec<usize>, (i64, i64), (i64, i64), u32) {
    let mut cfg: BattleConfig = config();
    cfg.calib.held_press_route = arm;
    let deck: Vec<String> = ["LittlePrince", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"].iter().map(|s| s.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(15, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "LittlePrince", Vec2::new(3500 * K, 9500 * K)).expect("the play");
    for _ in 0..40 {
        s.tick();
    }
    let lp = find_live(&s, Team::Blue, "LittlePrince")[0].id;
    assert!(!s.entity(lp).expect("him").route.is_empty(), "the scene drifted: he walks no route");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let p = s.tick_count();
    let mut lens = Vec::new();
    for _ in 0..200 {
        let at = s.entity(lp).expect("him").pos;
        s.tick();
        let e = s.entity(lp).expect("him");
        if e.pos != at && s.tick_count() > p + 5 {
            return (lens, (e.facing.x as i64, e.facing.y as i64), ((at.x / K) as i64, (at.y / K) as i64), s.tick_count() - p);
        }
        lens.push(e.route.len());
    }
    panic!("{arm:?}: the scene drifted: he never walked again");
}

/// pathfinding.HELD_PRESS_ROUTE = client16402_replanned_after_stand (client 16.402, parity r76, live13: 472 of 477 Little Prince
/// presses empty through the stand, 422 stepping at a fresh first node): his route stays empty through the stand and his first
/// step points at a cell around him. Plant: held_press_route_stand_plans.
#[test]
fn under_client16402_replanned_after_stand_a_little_prince_holds_no_route_through_his_stand() {
    let (lens, face, at, _) = lp_stand(HeldPressRoute::Client16402ReplannedAfterStand);
    assert!(!lens.is_empty(), "the scene drifted: no stand");
    assert!(lens.iter().all(|&n| n == 0), "client16402_replanned_after_stand: a route inside the stand: {lens:?}");
    let (col, row) = (at.0 / 500, at.1 / 500);
    let around: Vec<(i64, i64)> = (-1..=1).flat_map(|dr| (-1..=1).map(move |dc| ((col + dc) * 500 + 250, (row + dr) * 500 + 250))).collect();
    assert!(around.iter().any(|c| heading(at, *c) == face), "his first step {face:?} points at no cell around {at:?}");
}

/// Under `arm` on the 17.456 table with its own setup: a Blue Monk played on (3500, 12500) attacks a red Knight put 1600 ahead of
/// him (so his walking reach is settled), walks on once the Knight is gone, and is pressed while he walks; a red Giant is put
/// down at once straight ahead, at the middle of the band between his walking reach (Range + the Giant's radius) and his
/// standing reach (Range + both radii), and held there. Whether the Monk moved between the press and his first attack, and
/// the ticks from the press to that attack.
fn deflect_end_17456(arm: HeldPressRoute) -> (bool, u32) {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib_17456());
    cfg.calib.held_press_route = arm;
    let deck: Vec<String> = ["Monk", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|s| s.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(15, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Monk", Vec2::new(3500 * K, 12500 * K)).expect("the play");
    for _ in 0..30 {
        s.tick();
    }
    let m = find_live(&s, Team::Blue, "Monk")[0].id;
    let top = |s: &mut BattleState, id: EntityId| {
        let full = s.entity(id).expect("alive").max_hp;
        assert!(s.debug_set_hp(id, full));
    };
    // A Knight to attack, so the Monk's walking reach is settled (a ground troop that has never attacked walks for reach).
    let at = s.entity(m).expect("the Monk").pos;
    let kp = Vec2::new(at.x, at.y + 1600 * K);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kp, None).expect("a red Knight");
    let mut attacked = false;
    for _ in 0..60 {
        top(&mut s, m);
        top(&mut s, knight);
        assert!(s.debug_set_pos(knight, kp));
        s.tick();
        if s.entity(m).expect("the Monk").attack_phase != AttackPhase::Idle {
            attacked = true;
            break;
        }
    }
    assert!(attacked, "{arm:?}: the scene drifted: the Monk never attacked the Knight");
    assert!(s.debug_set_hp(knight, 0));
    let mut walked = 0;
    for _ in 0..60 {
        top(&mut s, m);
        let p = s.entity(m).expect("the Monk").pos;
        s.tick();
        let e = s.entity(m).expect("the Monk");
        walked = if e.pos != p && !e.route.is_empty() { walked + 1 } else { 0 };
        if walked == 3 {
            break;
        }
    }
    assert_eq!(walked, 3, "{arm:?}: the scene drifted: the Monk does not walk on a route after the Knight");
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let p = s.tick_count();
    let e = s.entity(m).expect("the Monk");
    let (at, own) = (e.pos, e.radius);
    let card = card_stat(&s, "Monk").clone();
    let calib = s.config().calib.clone();
    let giant_radius = card_stat(&s, "Giant").collision_radius;
    let (walk, stand) = (card.range + walking_own_radius(&calib, &card, own) + giant_radius, card.range + own + giant_radius);
    assert!(walk < stand, "the scene drifted: no band between the walking reach {walk} and the standing one {stand}");
    let gp = Vec2::new(at.x, at.y + (walk + stand) / 2);
    let giant = s.scenario_spawn_now(Team::Red, "Giant", gp, None).expect("a red Giant");
    let gr = s.entity(giant).expect("the Giant").radius;
    assert!(
        in_attack_range(&calib, at, card.range, own, gp, gr) && !in_attack_range(&calib, at, card.range, walking_own_radius(&calib, &card, own), gp, gr),
        "the scene drifted: the Giant is not in the band"
    );
    let mut moved = false;
    for _ in 0..200 {
        top(&mut s, m);
        top(&mut s, giant);
        assert!(s.debug_set_pos(giant, gp));
        let before = s.entity(m).expect("the Monk").pos;
        s.tick();
        let e = s.entity(m).expect("the Monk");
        moved |= e.pos != before;
        if e.attack_phase != AttackPhase::Idle && s.tick_count() > p + 5 {
            return (moved, s.tick_count() - p);
        }
    }
    panic!("{arm:?}: the scene drifted: the Monk never attacked after his deflect");
}

/// (4) Plants: held_press_goal_kept, client17456_measured_arms_dropped.
#[test]
fn on_client_17456_a_monk_whose_deflect_ends_with_his_target_in_the_band_attacks_without_a_step() {
    assert_eq!(calib_17456().held_press_route, HeldPressRoute::Client172612006ReplannedGoalDropped, "17.456");
    assert_eq!(calib_17456_20261207().held_press_route, HeldPressRoute::Client172612006ReplannedGoalDropped, "17.456-20261207");
    let (moved, at) = deflect_end_17456(HeldPressRoute::Client172612006ReplannedGoalDropped);
    assert!(!moved, "client172612006_replanned_goal_dropped: he stepped before his first attack after the deflect (on press + {at})");
    // NOT VACUOUS: the 0.1.74 arm keeps his goal cell, reads him as a walker and steps first.
    let (old_moved, old_at) = deflect_end_17456(HeldPressRoute::Client16402ReplannedAfterStand);
    assert!(old_moved, "client16402_replanned_after_stand: he attacked without a step (on press + {old_at})");
    assert!(at < old_at, "the attack comes earlier without the step: press + {at} against press + {old_at}");
}
