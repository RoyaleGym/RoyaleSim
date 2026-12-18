//! The first steps of three heroes out of what held them, on client 16.635's table.
//!
//! WHAT IS PINNED:
//!   1. combat.SIEGE_END_STEP = client16635_stands: a Hero Bowler who walked through his siege stands on the tick it ends and
//!      walks on the next;
//!   2. pathfinding.OWN_HOLD_ROUTE = client16635_dropped: a Hero Giant, and the mount a Hero Dark Prince leaves, hold no route through
//!      his slap's hold or its own, and plan afresh on the first tick they walk;
//!   3. combat.DASH_CHAIN_PRESS = client16635_waits_for_target: a Golden Knight pressed on the tick he takes his first target dashes a
//!      tick later than one who held it before;
//!   4. combat.DASH_CHAIN_END = client16635_one_tick_less: a Golden Knight's first swing after his chain comes a tick earlier.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test hero_first_steps`):
//! `siege_end_walks` (1), `slap_keeps_route` and `mount_keeps_route` (2), `chain_press_dashes_at_once` (3),
//! `chain_rests_two` (4).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DashChainEnd, DashChainPress, OwnHoldRoute, SiegeEndStep};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A battle on the 16.635 table whose Blue holds `card` first in its deck, as a hero when `form`, with `unit` on (3500, 9000) and
/// deployed, Blue's towers but the King gone.
fn battle(edit: impl FnOnce(&mut BattleConfig), card: &str, form: u8, unit: &str) -> (BattleState, EntityId) {
    let mut cfg = config_16635();
    edit(&mut cfg);
    let deck: Vec<String> = [card, "Knight", "Archers", "Skeletons", "Musketeer", "Minions", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![form, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a Blue tower");
    }
    s.spawn_unit(Team::Blue, unit, n(3500, 9000), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, unit)[0].id;
    for _ in 0..40 {
        s.tick();
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    (s, hero)
}

/// The ticks after the press on which a Hero Bowler alone on his lane next stepped 30 or more, past his siege's start.
fn bowlers_walk(arm: SiegeEndStep) -> u32 {
    let (mut s, hero) = battle(|c| c.calib.siege_end_step = arm, "Bowler", FORM_HERO, "Bowler_hero");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut slow = false;
    for k in 1..260 {
        let p = s.entity(hero).expect("the hero").pos;
        s.tick();
        let step = s.entity(hero).expect("the hero").pos.dist(p) / K;
        slow |= step < 15 && k > 20;
        if slow && step >= 30 {
            return k;
        }
    }
    panic!("{arm:?}: the scene drifted: he never walked again");
}

/// (1) Plant: siege_end_walks.
#[test]
fn a_hero_bowler_on_his_walk_stands_on_the_tick_his_siege_ends() {
    assert_eq!(bowlers_walk(SiegeEndStep::Client16635Stands), bowlers_walk(SiegeEndStep::Walks) + 1);
}

/// Through the hold of a Hero Giant's slap on a Knight beside him: the ticks he stood with a route and without one, and whether he
/// held a route again within three ticks of its end.
fn giants_hold(arm: OwnHoldRoute) -> (u32, u32, bool) {
    let (mut s, hero) = battle(|c| c.calib.own_hold_route = arm, "Giant", FORM_HERO, "Giant_hero");
    let at = s.entity(hero).expect("the Giant").pos.add(n(2500, 0));
    s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("a red Knight");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut with, mut without) = (0, 0);
    for _ in 0..40 {
        s.tick();
        let e = s.entity(hero).expect("the Giant");
        match (e.stun_ms > 0, e.route.is_empty()) {
            (true, false) => with += 1,
            (true, true) => without += 1,
            (false, r) if with + without > 5 => {
                let mut walks = !r;
                for _ in 0..3 {
                    s.tick();
                    walks |= !s.entity(hero).expect("the Giant").route.is_empty();
                }
                return (with, without, walks);
            }
            _ => {}
        }
    }
    panic!("{arm:?}: the scene drifted: no slap");
}

/// (2) Plant: slap_keeps_route.
#[test]
fn a_hero_giants_slap_drops_his_route() {
    let (with, without, walks) = giants_hold(OwnHoldRoute::Client16635Dropped);
    assert!(with == 0 && without > 10 && walks, "dropped: {with} ticks with a route, {without} without, and then he plans: {walks}");
    let (with, without, walks) = giants_hold(OwnHoldRoute::RouteKept);
    assert!(with > 10 && without == 0 && walks, "route_kept: {with} with, {without} without");
}

/// The mount a Hero Dark Prince leaves, over its first 40 ticks: the ticks it stood still with a route and without one. Its hold is
/// set tick by tick (`dismount_pass`), so it reads as standing, not as a stun.
fn mounts_hold(arm: OwnHoldRoute) -> (u32, u32) {
    let (mut s, hero) = battle(|c| c.calib.own_hold_route = arm, "DarkPrince", FORM_HERO, "DarkPrince_hero");
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut with, mut without, mut seen) = (0, 0, 0);
    let mut last: Option<Vec2> = None;
    for _ in 0..80 {
        s.tick();
        let Some(m) = s.entities().find(|e| e.team == Team::Blue && e.id != hero && !before.contains(&e.id) && !e.flying) else { continue };
        seen += 1;
        if seen > 40 {
            break;
        }
        if last == Some(m.pos) && seen > 2 {
            if m.route.is_empty() {
                without += 1;
            } else {
                with += 1;
            }
        }
        last = Some(m.pos);
    }
    assert!(seen > 10, "{arm:?}: the scene drifted: no mount");
    (with, without)
}

/// (2) Plant: mount_keeps_route.
#[test]
fn a_left_mounts_hold_drops_its_route() {
    let (dw, dn) = mounts_hold(OwnHoldRoute::Client16635Dropped);
    let (kw, kn) = mounts_hold(OwnHoldRoute::RouteKept);
    assert!(dn >= kn + 5 && kw >= dw + 5, "standing with a route, without: dropped ({dw}, {dn}), route_kept ({kw}, {kn})");
}

/// The ticks from the press to a Golden Knight's first swing at the Giant his one dash struck.
fn knights_swing(arm: DashChainEnd) -> u32 {
    let (mut s, hero) = battle(|c| c.calib.dash_chain_end = arm, "GoldenKnight", 0, "GoldenKnight");
    let at = s.entity(hero).expect("the Golden Knight").pos.add(n(0, 4500));
    let giant = s.scenario_spawn_now(Team::Red, "Giant", at, None).expect("a red Giant");
    s.tick();
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for k in 1..60 {
        assert!(s.debug_set_pos(giant, at));
        s.tick();
        let e = s.entity(hero).expect("the Golden Knight");
        if e.attack_phase != AttackPhase::Idle {
            return k;
        }
    }
    panic!("{arm:?}: the scene drifted: he never swung");
}

/// (4) Plant: chain_rests_two.
#[test]
fn a_golden_knight_swings_two_ticks_after_his_chain() {
    assert_eq!(knights_swing(DashChainEnd::Client16635OneTickLess) + 1, knights_swing(DashChainEnd::ClientNoTargetTwoTicks));
}

/// The ticks from the press to a Golden Knight's first dash step at a Giant held 4000 in front of him (he is held on his point until
/// the press), a red Zap put down on him and the press made `delay` ticks after it (None: no Zap, the Giant his target well before
/// the press). The Zap's stun takes his target; on
/// the tick it lets him go he takes the Giant again, and a press that fires then finds him with no target as the tick began.
fn first_dash(arm: DashChainPress, delay: Option<u32>) -> Option<u32> {
    let (mut s, hero) = battle(|c| c.calib.dash_chain_press = arm, "GoldenKnight", 0, "GoldenKnight");
    let home = s.entity(hero).expect("the Golden Knight").pos;
    let at = home.add(n(0, 4000));
    let giant = s.scenario_spawn_now(Team::Red, "Giant", at, None).expect("a red Giant");
    for _ in 0..8 {
        assert!(s.debug_set_pos(giant, at) && s.debug_set_hp(giant, 3000) && s.debug_set_pos(hero, home));
        s.tick();
    }
    if delay.is_some() {
        let p = s.entity(hero).expect("the Golden Knight").pos;
        s.spawn_unit(Team::Red, "Zap", p, None).expect("the Zap");
    }
    let wait = delay.unwrap_or(0);
    for k in 0..wait + 40 {
        if k < wait {
            assert!(s.debug_set_pos(hero, home)); // he waits where he stood, 4000 from the Giant
        }
        if k == wait {
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            if s.press_ability_button(Team::Blue, 0).is_err() {
                return None; // refused under the hold
            }
        }
        assert!(s.debug_set_pos(giant, at) && s.debug_set_hp(giant, 3000));
        let p = s.entity(hero).expect("the Golden Knight").pos;
        s.tick();
        if k >= wait && s.entity(hero).expect("the Golden Knight").pos.dist(p) / K > 300 {
            return Some(k - wait);
        }
    }
    panic!("{arm:?} ({delay:?}): the scene drifted: he never dashed");
}

/// (3) Plant: chain_press_dashes_at_once.
#[test]
fn a_golden_knight_pressed_as_he_takes_a_target_dashes_a_tick_later() {
    let (new, old) = (DashChainPress::Client16635WaitsForTarget, DashChainPress::DashesNextTick);
    let held = first_dash(new, None);
    assert!(held.is_some() && held == first_dash(old, None), "a target held before the press: {held:?}");
    let gaps: Vec<i32> = (0..24)
        .filter_map(|d| match (first_dash(new, Some(d)), first_dash(old, Some(d))) {
            (Some(a), Some(b)) => Some(a as i32 - b as i32),
            _ => None,
        })
        .collect();
    assert!(gaps.iter().all(|g| (0..=1).contains(g)) && gaps.contains(&1), "{gaps:?}");
}

#[test]
fn the_arms_ship_for_client_16635_and_newer() {
    let mut c = Calib::shipped();
    assert!(c.siege_end_stands() && c.own_hold_drops_route() && c.chain_press_waits() && c.dash_chain_end == DashChainEnd::Client16635OneTickLess);
    c.card_table = CardTable::Client15535;
    c.older_tables_keep_their_arms();
    assert!(!c.siege_end_stands() && !c.own_hold_drops_route() && !c.chain_press_waits() && c.dash_chain_end == DashChainEnd::ClientNoTargetTwoTicks);
}
