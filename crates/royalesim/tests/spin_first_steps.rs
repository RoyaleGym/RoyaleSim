//! A Hero Valkyrie's spin on client 16.635's table: what it sees, and how she walks in it (state.rs `spin_seek`, `spin_pass`, the move
//! pass's `spin_chase`).
//!
//! WHAT IS PINNED:
//!   1. combat.SPIN_PICK_NEWBORN = client16635_second_frame: a spin that waits begins on a Knight two ticks after the one he appears on;
//!   2. combat.SPIN_PRESS_STEP = client16635_chase_step: pressed as she strikes a Giant at the edge of her reach, she steps on the
//!      spin's first tick;
//!   3. combat.SPIN_DEAD_TARGET_STEP = client16635_walks_on: on the tick after her target dies she steps on the way she went, and
//!      turns to the next target after it;
//!   4. combat.SPIN_DEAD_TARGET_STEP = client172612006_stands_a_tick, run by both 17.456 setups (RoyaleSim 0.1.74, recorded 17.456
//!      battles: 3 of 3 such deaths): standing in her spin with her chain spent, on the tick after her target dies she takes the
//!      next and stands, and takes her first step on the tick after that, the step client16635_walks_on takes a tick earlier;
//!      client172612006_route_kept, which both 17.456 setups run since RoyaleSim 0.1.75, keeps that stand;
//!   5. combat.SPIN_DEAD_TARGET_STEP = client172612006_route_kept, run by both 17.456 setups (RoyaleSim 0.1.75, recorded 17.456
//!      battles: 3 Hero Valkyries): running at her chain's target when it dies, she walks on along her route on the tick after
//!      the death as client172612006_stands_a_tick does, and keeps that route through the pick that follows, and through her
//!      chain's end when the pick finds none, where client172612006_stands_a_tick clears it; a next target elsewhere still
//!      turns her on the tick after, and with none she walks on along the kept route on the tick after, on her heading and
//!      without the chain's speed, where client172612006_stands_a_tick plans afresh to the target the Target phase gives her.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test spin_first_steps`): `spin_sees_newborn`
//! (1), `spin_press_stands` (2), `spin_pick_before_move` (3), `spin_dead_target_steps_at_once` (4), `spin_route_cleared` (5),
//! `spin_kept_route_unwalked` (5), and `client17456_measured_arms_dropped` (client_arms.rs `client_overrides`: the 17.456
//! setups run the ledger's client16635_walks_on) (4, 5).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, SpinDeadTargetStep, SpinPickNewborn, SpinPressStep};
use royalesim::{EntityId, Team};

const AT: (i32, i32) = (9000, 9000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A blue Hero Valkyrie deployed and held on AT, with `reds` held on their points for 40 ticks.
fn scene(edit: impl FnOnce(&mut BattleConfig), reds: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    let mut cfg = config_16635();
    edit(&mut cfg);
    let deck: Vec<String> = ["Valkyrie", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Valkyrie_hero", n(AT), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Valkyrie_hero")[0].id;
    let reds: Vec<(EntityId, Vec2)> = reds.iter().map(|(c, p)| (s.scenario_spawn_now(Team::Red, c, n(*p), None).expect("a red unit"), n(*p))).collect();
    for _ in 0..40 {
        hold(&mut s, &reds);
        assert!(s.debug_set_pos(hero, n(AT)));
        s.tick();
    }
    hold(&mut s, &reds);
    assert!(s.debug_set_pos(hero, n(AT)));
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    (s, hero, reds)
}

fn hold(s: &mut BattleState, reds: &[(EntityId, Vec2)]) {
    for (id, p) in reds {
        if let Some(full) = s.entity(*id).map(|e| e.max_hp) {
            assert!(s.debug_set_pos(*id, *p) && s.debug_set_hp(*id, full));
        }
    }
}

/// The tick the spin began, if it has.
fn began(s: &BattleState) -> Option<u64> {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    v["spins"][0]["began"].as_u64()
}

/// (1) Plant: spin_sees_newborn.
#[test]
fn a_spin_takes_a_unit_after_the_moves_of_its_second_frame() {
    for (arm, late) in [(SpinPickNewborn::Client16635SecondFrame, 2), (SpinPickNewborn::FirstFrame, 0)] {
        let (mut s, hero, _) = scene(|c| c.calib.spin_pick_newborn = arm, &[]);
        for _ in 0..10 {
            s.tick();
        }
        assert_eq!(began(&s), None, "the scene drifted: nobody to take");
        let at = s.entity(hero).expect("the hero").pos.add(n((0, 3500)));
        let first = u64::from(s.tick_count());
        s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("a red Knight");
        for _ in 0..4 {
            s.tick();
        }
        assert_eq!(began(&s), Some(first + late), "{arm:?}");
    }
}

/// (2) Plant: spin_press_stands.
#[test]
fn pressed_in_her_attack_she_steps_on_the_spins_first_tick() {
    for (arm, steps) in [(SpinPressStep::Client16635ChaseStep, true), (SpinPressStep::Stands, false)] {
        let giant = (9000, 11350);
        let (mut s, hero, reds) = scene(|c| c.calib.spin_press_step = arm, &[("Giant", giant)]);
        for _ in 0..5 {
            hold(&mut s, &reds);
            let p = s.entity(hero).expect("the hero").pos;
            let t = u64::from(s.tick_count());
            s.tick();
            if began(&s) == Some(t) {
                let moved = s.entity(hero).expect("the hero").pos.dist(p) / K;
                assert_eq!(moved > 60, steps, "{arm:?}: she moved {moved} on the spin's first tick");
                break;
            }
            assert!(s.debug_set_pos(hero, n(AT)));
        }
        assert!(began(&s).is_some(), "{arm:?}: the scene drifted: no spin");
    }
}

/// (3) Plant: spin_pick_before_move.
#[test]
fn after_her_targets_death_she_steps_on_before_she_turns() {
    let reds = [("Knight", (6500, 11500)), ("Giant", (12500, 12500))];
    for (arm, on) in [(SpinDeadTargetStep::Client16635WalksOn, true), (SpinDeadTargetStep::NextTarget, false)] {
        let (mut s, hero, reds) = scene(|c| c.calib.spin_dead_target_step = arm, &reds);
        let step = |s: &mut BattleState| {
            let p = s.entity(hero).expect("the hero").pos;
            s.tick();
            let q = s.entity(hero).expect("the hero").pos;
            ((q.x - p.x) / K, (q.y - p.y) / K)
        };
        let mut before = (0, 0);
        for _ in 0..8 {
            hold(&mut s, &reds);
            before = step(&mut s);
            if before.0 < -60 {
                break;
            }
        }
        assert!(before.0 < -60, "{arm:?}: the scene drifted: she does not run at the Knight: {before:?}");
        hold(&mut s, &reds);
        assert!(s.debug_set_hp(reds[0].0, 0));
        step(&mut s); // the tick he dies on
        let next = step(&mut s);
        assert_eq!(next.0 < 0, on, "{arm:?}: the step after his death: {next:?}");
        let turned = step(&mut s);
        assert!(turned.0 > 0, "{arm:?}: then she runs at the Giant: {turned:?}");
    }
}

#[test]
fn the_arms_ship_for_client_16635_and_newer() {
    let mut c = Calib::shipped();
    assert!(c.spin_skips_newborns() && c.spin_chases_in_reach() && c.spin_walks_on());
    c.card_table = CardTable::Client15535;
    assert!(!c.spin_skips_newborns() && !c.spin_chases_in_reach() && !c.spin_walks_on());
}

/// One run of (4) on the 17.456 table under its own setup, combat.SPIN_DEAD_TARGET_STEP = `arm` if given: a blue Hero Valkyrie held
/// on her point 40 ticks beside a red Knight 1500 to her right (her Range and his radius), then pressed; her chain begins on him
/// and reaches him at once, so it is spent and she stands under her spin. A red Giant held 6200 to her left is in her sight
/// (5500 and both radii) and out of her spin's circle (5500), so no chain takes him and he is the next target. Once she has stood two ticks the Knight is left at 1 hp
/// for the next hit to kill: her moves (native) on the tick he dies on, D, and on D + 1 and D + 2, and her target on D + 1.
fn stand_17456(arm: Option<SpinDeadTargetStep>) -> ([(i32, i32); 3], Option<EntityId>, EntityId, EntityId) {
    const HERO: (i32, i32) = (9000, 9000);
    const KNIGHT: (i32, i32) = (10500, 9000);
    const GIANT: (i32, i32) = (2800, 9000);
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib_17456());
    if let Some(a) = arm {
        cfg.calib.spin_dead_target_step = a;
    }
    let deck: Vec<String> = ["Valkyrie", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.spawn_unit(Team::Blue, "Valkyrie_hero", n(HERO), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Valkyrie_hero")[0].id;
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT), None).expect("a red Knight");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(GIANT), None).expect("a red Giant");
    let top = |s: &mut BattleState, id: EntityId, at: Option<(i32, i32)>| {
        let full = s.entity(id).expect("alive").max_hp;
        assert!(s.debug_set_hp(id, full));
        if let Some(p) = at {
            assert!(s.debug_set_pos(id, n(p)));
        }
    };
    for _ in 0..40 {
        top(&mut s, knight, Some(KNIGHT));
        top(&mut s, giant, Some(GIANT));
        top(&mut s, hero, Some(HERO));
        s.tick();
    }
    top(&mut s, knight, Some(KNIGHT));
    top(&mut s, giant, Some(GIANT));
    top(&mut s, hero, Some(HERO));
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let step = |s: &mut BattleState| {
        let p = s.entity(hero).expect("the hero").pos;
        s.tick();
        let q = s.entity(hero).expect("the hero").pos;
        ((q.x - p.x) / K, (q.y - p.y) / K)
    };
    let mut still = 0;
    for _ in 0..30 {
        top(&mut s, knight, Some(KNIGHT));
        top(&mut s, giant, Some(GIANT));
        top(&mut s, hero, None);
        let m = step(&mut s);
        let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
        let spent = v["spins"][0]["began"].is_u64() && v["spins"][0]["chaining"] == serde_json::Value::Bool(false);
        still = if spent && m == (0, 0) { still + 1 } else { 0 };
        if still == 2 {
            break;
        }
    }
    assert_eq!(still, 2, "{arm:?}: the scene drifted: she never stood in her spin with her chain spent");
    // Left at 1 hp, the Knight dies of the next hit he takes, in that tick's Resolve: D. (Put at 0 hp he would be
    // nobody's target from the next Target phase on, before any death.)
    assert!(s.debug_set_hp(knight, 1));
    let mut d = None;
    for _ in 0..10 {
        top(&mut s, giant, Some(GIANT));
        top(&mut s, hero, None);
        let m = step(&mut s);
        if s.entity(knight).is_none() {
            d = Some(m);
            break;
        }
        assert_eq!(m, (0, 0), "{arm:?}: the scene drifted: she left her point before the Knight died");
    }
    let d = d.unwrap_or_else(|| panic!("{arm:?}: the scene drifted: the Knight outlived 10 ticks at 1 hp"));
    top(&mut s, giant, Some(GIANT));
    let d1 = step(&mut s);
    let target = s.entity(hero).expect("the hero").target;
    top(&mut s, giant, Some(GIANT));
    let d2 = step(&mut s);
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    assert!(v["spins"][0]["began"].is_u64(), "{arm:?}: the scene drifted: her spin ended before D + 2");
    ([d, d1, d2], target, knight, giant)
}

/// (4) Plants: spin_dead_target_steps_at_once, client17456_measured_arms_dropped.
#[test]
fn on_client_17456_standing_in_her_spin_she_stands_a_tick_on_the_next_target() {
    assert_eq!(calib_17456().spin_dead_target_step, SpinDeadTargetStep::Client172612006RouteKept, "17.456");
    assert_eq!(calib_17456_20261207().spin_dead_target_step, SpinDeadTargetStep::Client172612006RouteKept, "17.456-20261207");
    let (new, target, knight, giant) = stand_17456(None);
    // client172612006_route_kept keeps client172612006_stands_a_tick's stand: the 17.456 setups' arm and the 0.1.74 one agree.
    let (kept, kept_target, _, _) = stand_17456(Some(SpinDeadTargetStep::Client172612006StandsATick));
    assert_eq!(new, kept, "client172612006_route_kept moves as client172612006_stands_a_tick does");
    assert_eq!(target.is_some(), kept_target.is_some(), "and takes the next target as it does");
    assert_eq!(new[0], (0, 0), "she stands on the tick he dies on: {new:?}");
    assert_eq!(new[1], (0, 0), "client172612006_stands_a_tick: she stands on D + 1: {new:?}");
    assert!(target.is_some() && target != Some(knight), "she has taken the next target on D + 1: {target:?}");
    assert_eq!(target, Some(giant), "the next target is the Giant in her sight");
    let len = |m: (i32, i32)| isqrt(i64::from(m.0).pow(2) + i64::from(m.1).pow(2));
    assert!(len(new[2]) > 60, "client172612006_stands_a_tick: her first step on D + 2: {new:?}");
    let (old, _, _, _) = stand_17456(Some(SpinDeadTargetStep::Client16635WalksOn));
    assert_eq!(old[0], (0, 0), "client16635_walks_on: she stands on the tick he dies on: {old:?}");
    assert!(len(old[1]) > 60, "client16635_walks_on: her first step on D + 1: {old:?}");
    assert!((new[2].0 - old[1].0).abs() <= 2 && (new[2].1 - old[1].1).abs() <= 2, "the same step, a tick later: {new:?} {old:?}");
}

/// What one run of (5) gives: her moves (native) on the tick after her chain's target died, D + 1, and on D + 2; after D + 1, the
/// length of her route, whether her chain runs on, whether she walks on along her kept route (`SpinRun::coasted`), and her target.
struct Coast {
    d1: (i32, i32),
    d2: (i32, i32),
    route: usize,
    chaining: bool,
    coasted: bool,
    target: Option<EntityId>,
}

/// One run of (5) on the 17.456 table under its own setup, combat.SPIN_DEAD_TARGET_STEP = `arm`: a blue Hero Valkyrie held on her
/// point 40 ticks, a red Knight held 4000 straight to her left (in her spin's circle, 5500, out of her Range), and with `giant`
/// a red Giant held 4610 up and to her right, farther, so her chain begins on the Knight and she runs at him on a route
/// along her own row. Once she runs he is put at 0 hp; the tick he dies on is D. With no Giant the target the Target phase
/// gives her after the chain's end is the red tower up her lane, so a fresh plan heads up the arena, off the row her kept
/// route runs along: a Knight up and to her left (as at 5500, 12000) puts the kept route and that fresh plan on the same
/// diagonal step, and D + 2 cannot tell them apart.
fn coast_17456(arm: SpinDeadTargetStep, giant: bool) -> Coast {
    const HERO: (i32, i32) = (9000, 9000);
    const KNIGHT: (i32, i32) = (5000, 9000);
    const GIANT: (i32, i32) = (12000, 12500);
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib_17456());
    cfg.calib.spin_dead_target_step = arm;
    let deck: Vec<String> = ["Valkyrie", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.spawn_unit(Team::Blue, "Valkyrie_hero", n(HERO), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Valkyrie_hero")[0].id;
    let mut reds = vec![(s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT), None).expect("a red Knight"), n(KNIGHT))];
    if giant {
        reds.push((s.scenario_spawn_now(Team::Red, "Giant", n(GIANT), None).expect("a red Giant"), n(GIANT)));
    }
    for _ in 0..40 {
        hold(&mut s, &reds);
        assert!(s.debug_set_pos(hero, n(HERO)));
        s.tick();
    }
    hold(&mut s, &reds);
    assert!(s.debug_set_pos(hero, n(HERO)));
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let step = |s: &mut BattleState| {
        let p = s.entity(hero).expect("the hero").pos;
        s.tick();
        let q = s.entity(hero).expect("the hero").pos;
        ((q.x - p.x) / K, (q.y - p.y) / K)
    };
    let mut run = (0, 0);
    for _ in 0..8 {
        hold(&mut s, &reds);
        run = step(&mut s);
        if run.0 < -60 {
            break;
        }
    }
    assert!(run.0 < -60, "{arm:?}: the scene drifted: she does not run at the Knight: {run:?}");
    assert!(!s.entity(hero).expect("the hero").route.is_empty(), "{arm:?}: the scene drifted: she runs at the Knight on no route");
    hold(&mut s, &reds[1..]);
    assert!(s.debug_set_hp(reds[0].0, 0));
    step(&mut s); // D
    assert!(s.entity(reds[0].0).is_none(), "{arm:?}: the scene drifted: the Knight outlived D");
    hold(&mut s, &reds[1..]);
    let d1 = step(&mut s);
    let e = s.entity(hero).expect("the hero");
    let (route, target) = (e.route.len(), e.target);
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    let chaining = v["spins"][0]["chaining"] == serde_json::Value::Bool(true);
    let coasted = v["spins"][0]["coasted"] == serde_json::Value::Bool(true);
    hold(&mut s, &reds[1..]);
    let d2 = step(&mut s);
    Coast { d1, d2, route, chaining, coasted, target }
}

/// (5) Plants: spin_route_cleared, spin_kept_route_unwalked, client17456_measured_arms_dropped.
#[test]
fn on_client_17456_her_walk_on_pick_keeps_her_route() {
    assert_eq!(calib_17456().spin_dead_target_step, SpinDeadTargetStep::Client172612006RouteKept, "17.456");
    assert_eq!(calib_17456_20261207().spin_dead_target_step, SpinDeadTargetStep::Client172612006RouteKept, "17.456-20261207");
    let len = |m: (i32, i32)| isqrt(i64::from(m.0).pow(2) + i64::from(m.1).pow(2));
    // A next target: the Giant.
    let kept = coast_17456(SpinDeadTargetStep::Client172612006RouteKept, true);
    let cleared = coast_17456(SpinDeadTargetStep::Client172612006StandsATick, true);
    assert!(kept.d1.0 < 0 && len(kept.d1) > 60, "client172612006_route_kept: on D + 1 she walks on the way she ran: {:?}", kept.d1);
    assert_eq!(kept.d1, cleared.d1, "the walk-on step is client172612006_stands_a_tick's");
    assert!(kept.target.is_some() && kept.target == cleared.target, "both take the next target on D + 1: {:?} {:?}", kept.target, cleared.target);
    // NOT VACUOUS: client172612006_stands_a_tick clears the route at the pick.
    assert_eq!(cleared.route, 0, "client172612006_stands_a_tick: the pick clears her route");
    assert!(kept.route > 0, "client172612006_route_kept: her route outlives the pick");
    assert!(kept.d2.0 > 0 && cleared.d2.0 > 0, "a next target elsewhere turns her on D + 2 under both: {:?} {:?}", kept.d2, cleared.d2);
    assert!(!kept.coasted && !cleared.coasted, "a chain that runs on walks no kept route");
    // No next target: the chain ends at the pick.
    let kept = coast_17456(SpinDeadTargetStep::Client172612006RouteKept, false);
    let cleared = coast_17456(SpinDeadTargetStep::Client172612006StandsATick, false);
    assert_eq!(kept.d1, cleared.d1, "the walk-on step is client172612006_stands_a_tick's");
    assert!(!kept.chaining && !cleared.chaining, "the scene drifted: her chain runs on with nobody left in its circle");
    assert_eq!(cleared.route, 0, "client172612006_stands_a_tick: the chain's end clears her route");
    assert!(kept.route > 0, "client172612006_route_kept: her route outlives the chain's end");
    assert!(kept.coasted && !cleared.coasted, "client172612006_route_kept alone walks on along the route she kept");
    // NOT VACUOUS: on D + 2 she walks on along the kept route, on d1's heading and slower than d1 (her chain buff is off; the
    // spin's own speed buff, held while it lasts, still counts), asking no path to the target the Target phase gives her;
    // client172612006_stands_a_tick plans afresh to it, up the arena to the red tower of her lane, off her kept route's row.
    assert!(cleared.d2.1 > 40, "the scene drifted: client172612006_stands_a_tick's fresh plan does not head up the arena: {:?}", cleared.d2);
    assert_ne!(kept.d2, cleared.d2, "client172612006_route_kept: D + 2 is not a fresh plan's step: {:?} {:?}", kept.d2, cleared.d2);
    let dot = i64::from(kept.d1.0) * i64::from(kept.d2.0) + i64::from(kept.d1.1) * i64::from(kept.d2.1);
    assert!(
        dot * 1000 >= 707 * len(kept.d1) * len(kept.d2),
        "client172612006_route_kept: on D + 2 she keeps on along d1's heading (within 45 degrees): {:?} {:?}",
        kept.d1,
        kept.d2
    );
    assert!(
        len(kept.d2) >= 40 && len(kept.d2) < len(kept.d1),
        "client172612006_route_kept: on D + 2 she walks, without the chain's speed: {:?} {:?}",
        kept.d1,
        kept.d2
    );
}
