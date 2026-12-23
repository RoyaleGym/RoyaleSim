//! THE HERO MEGA MINION (card.rs `WarpDef`, `AbilityEffect::Warp`, WARP_FIRST_STEP; state.rs `WarpBoard`, `warp_pass`,
//! the warp's step in the 16402 move pass, `land_warps`, `strike_after_fire`), at level 11.
//!
//! THE MEASUREMENTS (sp-form-MegaMinion-hero-s0; the press issued on t200, the cast t201-t204):
//!   - the hero stood on t205 and stepped 343, 742, 1144, 1557, 1159, 1548 and 682 on t206-t212 to the furthest of the
//!     lowest-max-hitpoint enemies (a Skeleton 7200 off), each step aimed at its centre after its own move;
//!   - it stood on that centre on t212, swung on t213 (progress 1500) and the Skeleton was gone on t214.
//!
//! Read off the table, not measured: the strike shot's damage (156 at level 1) and its crown share (25 %), the later
//! shots' crown share (50 %), the hiding until the strike, the button from 1500 ms after the hero's creation.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hero_mega_minion`):
//!   - ability_available_ignores_windows -> `its_button_waits_1500_ms_and_a_pick` red (the row reads available from the
//!     hero's first tick while the check refuses the press; common.rs `assert_buttons_agree`);
//!   - warp_swing_held_a_tick -> `the_warp_steps_up_to_its_speed_and_stands_on_its_pick` red;
//!   - mega_warp_keeps_shots -> `under_client16635_first_step_the_shots_at_him_are_lost_as_his_warp_starts` red;
//!   - warp_never -> `the_warp_steps_up_to_its_speed_and_stands_on_its_pick` and `its_strike_shot_takes_156` red;
//!   - warp_full_speed -> `the_warp_steps_up_to_its_speed_and_stands_on_its_pick` red;
//!   - warp_no_instant_hit -> the same red (the kill's tick);
//!   - strike_shot_unread -> `its_strike_shot_takes_156` red;
//!   - warp_law_unread -> `under_client16402_brake_and_return_the_warp_brakes_before_its_pick` and the return tests red;
//!   - warp_return_never -> `on_the_160402017_table_it_warps_back_the_tick_after_its_target_dies` red;
//!   - warp_ordinary_walk_unread -> `on_client_17456_each_warp_tick_takes_his_ordinary_step_first` and
//!     `on_client_17456_he_lands_back_where_his_first_step_left_him` red;
//!   - warp_return_on_time -> `on_client_17456_his_return_starts_a_tick_later` red;
//!   - warp_return_hidden_past_arrival -> `on_client_17456_his_return_hides_him_only_to_its_arrival` red;
//!   - client17456_measured_arms_dropped (client_arms.rs `client_overrides`: the 17.456 setups run the ledger's
//!     client16402_first_step_both_ways) -> `on_client_17456_his_return_hides_him_only_to_its_arrival` red.
//!
//! CLIENT 17.456 (combat.WARP_WALK_STEP and combat.WARP_RETURN_FREE = client172612006_ordinary_walk, combat.WARP_RETURN_START =
//! client172612006_tick_later; 12 recorded presses and 7 returns, 115 of 115 ticks to the unit): each warp tick he takes his
//! ordinary flier's step toward the goal cell of his own target, then the warp's step from there toward the pick's centre as
//! the tick's moves left it, unless he swings on the leg's first tick; he warps back to the point his first step left him on,
//! from his target's first frame gone + 2 or his landing + 73.
//!
//! combat.WARP_LAW = client16402_brake_and_return (client 16.402, parity's r63 census: 154 of 154 warp ticks of 10
//! presses): V from 0, + 400 a tick to 1500 unless the distance left is under V (V + 400) / 800, then - 400; the landing
//! when it covers the rest. The 16.635 row's return block: the tick after its target's first frame gone (7 of 7), or
//! its strike frame + 3500 ms + a tick with the target alive (1 case), it warps back by the same law to where it was
//! pressed (9 of 9).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::card::CardDb;
use royalesim::state::{BattleConfig, BattleState, CardTable, DeployError, WarpDropsShots, WarpHiding, WarpLaw, WarpPick, WarpReturnFree, WarpStrikeReveal, WarpWalkStep};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["MegaMinion", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
/// On blue's side, out of every red tower's reach.
const AT: (i32, i32) = (9000, 9000);

fn battle() -> BattleState {
    let mut cfg: BattleConfig = config();
    // combat.WARP_LAW = client16402_brake_and_return, and combat.WARP_WALK_STEP = client16402_walk_to_scanned_target (the
    // walk step that rides on the warp: that key's tests below).
    cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
    cfg.calib.warp_walk_step = WarpWalkStep::Client16402WalkToScannedTarget;
    battle_on(cfg)
}

/// `battle` on `cfg` (its table, its arms).
fn battle_on(mut cfg: BattleConfig) -> BattleState {
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s
}

/// Red `units` (card, point) put and held on their points, then the hero put at AT (created after them, so in the move
/// pass they step before it, as the client's Skeleton did) and held there for 40 ticks.
fn start(units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    start_in(battle(), units)
}

/// `start` in the battle `s`.
fn start_in(mut s: BattleState, units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    // Blue's princess towers down (its king wakes; its reach stops short of y 12000): no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let reds: Vec<(EntityId, Vec2)> = units
        .iter()
        .map(|(card, p)| (s.scenario_spawn_now(Team::Red, card, n(p.0, p.1), None).expect("a red unit"), n(p.0, p.1)))
        .collect();
    s.spawn_unit(Team::Blue, "MegaMinion_hero", n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MegaMinion_hero")[0].id;
    for _ in 0..40 {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        for (id, p) in &reds {
            assert!(s.debug_set_pos(*id, *p));
        }
        s.tick();
    }
    (s, hero, reds)
}

#[test]
fn the_warp_steps_up_to_its_speed_and_stands_on_its_pick() {
    // A red Knight 1200 ahead (1766 max hitpoints), in the hero's reach so it is attacking at the press and no walk step
    // rides on the warp (combat.WARP_WALK_STEP = client16402_walk_added: none while its swing is under way), and a red
    // Skeleton (81) held 7200 off on the ground, as the client's (a flier would share the hero's air and push it off its
    // centre): the pick is the Skeleton. After the cast and the trigger's tick the hero steps by combat.WARP_LAW =
    // client16402_brake_and_return: 400, 800, 1200, 1500, then 1100 (braking), 1500, and a last step onto the Minion's
    // centre (where the move pass has it, after its own step). It swings on the next tick, and the Minion is gone on the
    // one after.
    let mut cfg: BattleConfig = config();
    cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
    cfg.calib.warp_walk_step = WarpWalkStep::Client16402WalkAdded;
    let minion = (AT.0 - 4320, AT.1 + 5760);
    let (mut s, hero, reds) = start_in(battle_on(cfg), &[("Knight", (AT.0, AT.1 + 1200)), ("Skeleton", minion)]);
    let target = reds[1].0;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut steps = Vec::new();
    let mut prev = s.entity(hero).expect("the hero").pos;
    let (mut arrived, mut gone) = (None, None);
    for f in 0..30 {
        // Held until the hero stands on its pick; then let go, as the client's (a held Minion would push the hero off it).
        for (id, p) in reds.iter().filter(|_| arrived.is_none()) {
            if s.entity(*id).is_some() {
                assert!(s.debug_set_pos(*id, *p));
            }
        }
        s.tick();
        let now = s.entity(hero).expect("the hero").pos;
        let (dx, dy) = (((now.x - prev.x) / K) as i64, ((now.y - prev.y) / K) as i64);
        steps.push(isqrt(dx * dx + dy * dy));
        prev = now;
        match s.entity(target) {
            Some(t) if arrived.is_none() && t.pos == now => arrived = Some(f),
            None if gone.is_none() => gone = Some(f),
            _ => {}
        }
    }
    let first = steps.iter().position(|d| *d > 0).expect("the hero warps");
    let want = [400, 800, 1200, 1500, 1100, 1500];
    for (k, w) in want.iter().enumerate() {
        // Each step truncated to whole native units on each axis: a few units short of the law along a diagonal.
        assert!((steps[first + k] - w).abs() <= 3, "step {k}: {} for {w}: {steps:?}", steps[first + k]);
    }
    let a = arrived.expect("on the Minion's centre");
    assert_eq!(a, first + want.len(), "the seventh step lands it: {steps:?}");
    // Its swing on a + 1 (the instant hit), the Minion gone on a + 2 (measured: t212, t213, t214).
    assert_eq!(gone, Some(a + 2), "the Minion gone on the arrival + 2: {steps:?}");
}

#[test]
fn its_strike_shot_takes_156() {
    // A red Knight alone (held, its hitpoints not topped up): the warp's strike takes 156 on the hero's ladder, the shot
    // after it 122, its ordinary shot.
    let (mut s, hero, reds) = start(&[("Knight", (AT.0, AT.1 + 4000))]);
    let knight = reds[0].0;
    let db = s.cards().clone();
    let form = db.index("MegaMinion_hero").expect("the form");
    let (strike, plain) = (db.scaled(form, 11, 156).unwrap(), db.scaled(form, 11, 122).unwrap());
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut losses = Vec::new();
    for _ in 0..120 {
        assert!(s.debug_set_pos(knight, reds[0].1));
        let before = s.entity(knight).expect("the Knight").hp;
        s.tick();
        let after = s.entity(knight).expect("the Knight").hp;
        if after < before {
            losses.push(before - after);
        }
        let _ = hero;
    }
    assert!(losses.len() >= 2, "two shots in 120 ticks: {losses:?}");
    assert_eq!(losses[..2], [strike, plain], "the strike, then an ordinary shot: {losses:?}");
}

#[test]
fn its_button_waits_1500_ms_and_a_pick() {
    // Its button is refused before 1500 ms after its creation, and with no enemy troop to pick.
    let mut s = battle();
    s.spawn_unit(Team::Blue, "MegaMinion_hero", n(AT.0, AT.1), None).expect("the hero");
    s.scenario_spawn_now(Team::Red, "Knight", n(AT.0, AT.1 + 4000), None).expect("a red Knight");
    // The row reads the wait and the pick as the check does, every tick (RoyaleGym, 2026-10-05: it read available from
    // the hero's first tick while every press was refused).
    for _ in 0..20 {
        s.tick();
        assert_buttons_agree(&s, Team::Blue);
    }
    assert!(matches!(s.check_ability_button(Team::Blue, 0), Err(DeployError::AbilityNotReady)), "20 ticks after its creation");
    assert!(!s.ability_buttons(Team::Blue)[0].available, "the row: not ready 20 ticks after its creation");
    for _ in 0..15 {
        s.tick();
        assert_buttons_agree(&s, Team::Blue);
    }
    assert!(s.ability_buttons(Team::Blue)[0].available, "the row: ready with a Knight to pick");
    assert!(s.check_ability_button(Team::Blue, 0).is_ok(), "35 ticks after, with a Knight to pick");
    let mut t = battle();
    t.spawn_unit(Team::Blue, "MegaMinion_hero", n(AT.0, AT.1), None).expect("the hero");
    for _ in 0..40 {
        t.tick();
        assert_buttons_agree(&t, Team::Blue);
    }
    assert!(matches!(t.check_ability_button(Team::Blue, 0), Err(DeployError::AbilityNotReady)), "no enemy troop to pick");
    assert!(!t.ability_buttons(Team::Blue)[0].available, "the row: no enemy troop to pick");
}

/// A warp's run: the hero's steps from the press (native) and its points, `frames` ticks, the reds held until it stands on
/// `target` (then let go).
fn run_warp(s: &mut BattleState, hero: EntityId, reds: &[(EntityId, Vec2)], target: EntityId, frames: usize) -> (Vec<i64>, Vec<Vec2>, Option<usize>, Option<usize>) {
    let mut steps = Vec::new();
    let mut points = Vec::new();
    let mut prev = s.entity(hero).expect("the hero").pos;
    let (mut arrived, mut gone) = (None, None);
    for f in 0..frames {
        for (id, p) in reds.iter().filter(|_| arrived.is_none()) {
            if s.entity(*id).is_some() {
                assert!(s.debug_set_pos(*id, *p));
            }
        }
        s.tick();
        let now = s.entity(hero).expect("the hero").pos;
        let (dx, dy) = (((now.x - prev.x) / K) as i64, ((now.y - prev.y) / K) as i64);
        steps.push(isqrt(dx * dx + dy * dy));
        points.push(now);
        prev = now;
        match s.entity(target) {
            Some(t) if arrived.is_none() && t.pos == now => arrived = Some(f),
            None if gone.is_none() => gone = Some(f),
            _ => {}
        }
    }
    (steps, points, arrived, gone)
}

/// combat.WARP_LAW = client16402_brake_and_return on `the_warp_steps_up_to_its_speed_and_stands_on_its_pick`'s scene (the
/// Skeleton 7200 off): 400, 800, 1200, 1500, then 1100 (under 3562 left at 1500), 1500 (2200 left, over 2062 at 1100),
/// and the landing (700 left, under 3562). Plant: warp_law_unread.
#[test]
fn under_client16402_brake_and_return_the_warp_brakes_before_its_pick() {
    let mut cfg: BattleConfig = config();
    cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
    // the law's steps alone: client16402_walk_added with the Knight 1200 ahead, in reach, so the hero is attacking at the
    // press and no walk step rides on the warp (under_client16402_walk_added_*)
    cfg.calib.warp_walk_step = WarpWalkStep::Client16402WalkAdded;
    let minion = (AT.0 - 4320, AT.1 + 5760);
    let (mut s, hero, reds) = start_in(battle_on(cfg), &[("Knight", (AT.0, AT.1 + 1200)), ("Skeleton", minion)]);
    let target = reds[1].0;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (steps, _, arrived, _) = run_warp(&mut s, hero, &reds, target, 30);
    let first = steps.iter().position(|d| *d > 0).expect("the hero warps");
    let want = [400, 800, 1200, 1500, 1100, 1500];
    for (k, w) in want.iter().enumerate() {
        assert!((steps[first + k] - w).abs() <= 3, "step {k}: {} for {w}: {steps:?}", steps[first + k]);
    }
    assert_eq!(arrived, Some(first + want.len()), "the seventh step lands it: {steps:?}");
}

/// The 16.635 table's battle (its Hero Mega Minion row carries the return block, and no after crown share).
fn battle_017() -> BattleState {
    battle_017_with(|_| {})
}

/// The return on the target's death (client 16.402, sp-form-MegaMinion-hero-s0 on 160402017: the Skeleton gone on t215,
/// the first step back on t216, back on its press point by the same law): the Skeleton struck, the first step back
/// (400) the tick after its first frame gone, and the hero on AT, its press point. Plants: warp_return_never,
/// warp_law_unread.
#[test]
fn on_the_160402017_table_it_warps_back_the_tick_after_its_target_dies() {
    let minion = (AT.0 - 4320, AT.1 + 5760);
    let (mut s, hero, reds) = start_in(battle_017(), &[("Knight", (AT.0, AT.1 + 3000)), ("Skeleton", minion)]);
    let target = reds[1].0;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (steps, points, arrived, gone) = run_warp(&mut s, hero, &reds, target, 60);
    let (a, g) = (arrived.expect("it stands on the Skeleton"), gone.expect("the Skeleton dies"));
    assert!(g > a, "the Skeleton gone after the arrival: {a}, {g}");
    assert!((steps[g + 1] - 400).abs() <= 3, "the first step back, 400, on the tick after its first frame gone ({g}): {steps:?}");
    assert!(steps[g] < 100, "no step back on the first frame gone: {steps:?}");
    // its press point: where it stood when pressed (the first frames, before its first step out)
    let home = points[0];
    assert!(points[g + 1..].contains(&home), "back on its press point {home:?}: {points:?}");
}

/// The return with its target alive (client 16.402, liveplay-20261007-013601-A: the first step back on the strike frame
/// + 71): a lone Knight (1766) struck and alive; the first step back on the arrival + 72.
#[test]
fn on_the_160402017_table_it_warps_back_on_its_strike_frame_plus_3500_ms_with_its_target_alive() {
    let (mut s, hero, reds) = start_in(battle_017(), &[("Knight", (AT.0, AT.1 + 3000))]);
    let target = reds[0].0;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (steps, _, arrived, gone) = run_warp(&mut s, hero, &reds, target, 110);
    let a = arrived.expect("it stands on the Knight");
    assert!(gone.is_none_or(|g| g > a + 72), "the scene drifted: the Knight died ({gone:?})");
    let back = (a + 2..steps.len()).find(|&f| steps[f] >= 350).expect("it warps back");
    assert_eq!(back, a + 72, "the first step back on the arrival + 72: {steps:?}");
}

/// combat.WARP_WALK_STEP = client16402_walk_added (parity r80, live13: the first warp step's residual against the engine is the
/// hero's walk step in 3 of 3 walking presses, 0 in 2 of 2 attacking ones), on the brake scene (the Skeleton 7200 off): walking
/// at the press (the Knight 3000 ahead, out of its reach), the first point that differs is one walk step toward the Knight, and
/// it still lands on its pick, against the warp alone of a hero attacking at the press (the Knight 1200 ahead). Plant:
/// warp_walk_step_dropped.
#[test]
fn under_client16402_walk_added_each_warp_step_carries_its_walk_step() {
    let warp = |arm: WarpWalkStep, knight_y: i32| -> (Vec<Vec2>, Option<usize>) {
        let mut cfg: BattleConfig = config();
        cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
        cfg.calib.warp_walk_step = arm;
        let minion = (AT.0 - 4320, AT.1 + 5760);
        let (mut s, hero, reds) = start_in(battle_on(cfg), &[("Knight", (AT.0, AT.1 + knight_y)), ("Skeleton", minion)]);
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let (_, points, arrived, _) = run_warp(&mut s, hero, &reds, reds[1].0, 30);
        (points, arrived)
    };
    // attacking at the press, nothing rides on the warp: the warp alone
    let (old, a_old) = warp(WarpWalkStep::Client16402WalkAdded, 1200);
    let (new, a_new) = warp(WarpWalkStep::Client16402WalkAdded, 3000);
    let f = (0..old.len()).find(|&k| old[k] != new[k]).expect("client16402_walk_added: no walk step rode on the warp");
    let r = ((new[f].x - old[f].x) / K, (new[f].y - old[f].y) / K);
    let len2 = i64::from(r.0).pow(2) + i64::from(r.1).pow(2);
    assert!((55 * 55..=61 * 61).contains(&len2) && r.1 > 0, "the first difference is one walk step toward the Knight ahead: {r:?}");
    let (lo, ln) = (a_old.expect("the warp alone lands"), a_new.expect("client16402_walk_added lands"));
    assert_eq!(new[ln], old[lo], "it still lands on its pick");
}

/// combat.WARP_WALK_STEP = client16402_walk_to_scanned_target (parity r81, oracle sp-form-MegaMinion-hero-s0: the walk follows the
/// hero's own scan, the enemy it walked to, then the pick once nearer, and it lands on the warp alone's tick) on the oracle's
/// geometry: a Knight east, out of its reach (its walk target at the press), the pick a Skeleton west; the warp alone is
/// client16402_walk_added's with the Knight 1,200 ahead, attacking at the press. Plant: warp_walk_aims_held_route.
#[test]
fn under_client16402_walk_to_scanned_target_the_warp_walk_follows_its_own_scan() {
    let warp = |arm: WarpWalkStep, knight: (i32, i32)| -> (Vec<Vec2>, Option<usize>) {
        let mut cfg: BattleConfig = config();
        cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
        cfg.calib.warp_walk_step = arm;
        let (mut s, hero, reds) = start_in(battle_on(cfg), &[("Knight", knight), ("Skeleton", (AT.0 - 6663, AT.1 + 2123))]);
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let (_, points, arrived, _) = run_warp(&mut s, hero, &reds, reds[1].0, 30);
        (points, arrived)
    };
    let east = (AT.0 + 3364, AT.1 + 1144);
    let ahead = (AT.0, AT.1 + 1200);
    let (only, a_only) = warp(WarpWalkStep::Client16402WalkAdded, ahead);
    let (scan, a_scan) = warp(WarpWalkStep::Client16402WalkToScannedTarget, east);
    let f = (0..only.len()).find(|&k| only[k] != scan[k]).expect("client16402_walk_to_scanned_target: no walk rode on the warp");
    assert!((scan[f].x - only[f].x) / K > 50, "the first warp step's walk heads east, at the Knight: {:?}", (scan[f].x - only[f].x) / K);
    let (lo, ls) = (a_only.expect("the warp alone lands"), a_scan.expect("client16402_walk_to_scanned_target lands"));
    assert_eq!(ls, lo, "it lands on the warp alone's tick");
    assert_eq!(scan[ls], only[lo], "on its pick");
    // NOT VACUOUS: client16402_walk_added walks its held route throughout
    let (held, _) = warp(WarpWalkStep::Client16402WalkAdded, east);
    // the turn: once the Skeleton is the nearer the scan's walk heads west, where the held route's still heads east
    let step = |p: &[Vec2], k: usize| (p[k].x - p[k - 1].x) / K;
    let turn = (f + 1..ls).find(|&k| step(&scan, k) - step(&held, k) < -100);
    assert!(turn.is_some(), "NOT VACUOUS: no tick where the scan walks west of walk_added's held route: scan {scan:?} held {held:?}");
    // attacking at the press (the Knight 1,200 ahead, in its reach): its first warp step is the warp alone (live13: no walk on
    // the first warp tick of the 4 heroes attacking at the press)
    let (a_scan, a_only) = (warp(WarpWalkStep::Client16402WalkToScannedTarget, ahead).0, only.clone());
    let w = (1..a_only.len()).find(|&k| a_only[k] != a_only[0]).expect("the warp never moved");
    assert_eq!(a_scan[..=w], a_only[..=w], "attacking at the press: the first warp step is the warp alone");
}

/// `battle_017` with `tweak` applied to its config: the warp's walk and its return under the arms shipped to RoyaleSim 0.1.72,
/// which these scenes were measured for (their steps are the warp law's alone).
fn battle_017_with(tweak: impl FnOnce(&mut BattleConfig)) -> BattleState {
    let db = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
    cfg.calib.warp_walk_step = WarpWalkStep::Client16402WalkToScannedTarget;
    cfg.calib.warp_return_free = WarpReturnFree::Held;
    tweak(&mut cfg);
    battle_on(cfg)
}

/// The return scene of on_the_160402017_table_it_warps_back_the_tick_after_its_target_dies, a red Musketeer held 4,240 past the
/// Skeleton's point (its reach takes the hero there; it is no pick, its hitpoints above the Skeleton's), under combat.WARP_HIDING
/// = `hide` and WARP_STRIKE_REVEAL = `reveal`: per tick from the press, (the hero's step, its invisible bit, the Musketeer holds
/// it); the tick of its strike shot (its first projectile after it stands on the Skeleton) and W, its first step back.
fn return_rows(hide: WarpHiding, reveal: WarpStrikeReveal) -> (Vec<(i64, bool, bool)>, usize, usize) {
    let minion = (AT.0 - 4320, AT.1 + 5760);
    let s0 = battle_017_with(|c| {
        c.calib.warp_hiding = hide;
        c.calib.warp_strike_reveal = reveal;
    });
    let (mut s, hero, reds) = start_in(s0, &[("Knight", (AT.0, AT.1 + 3000)), ("Skeleton", minion), ("Musketeer", (minion.0, minion.1 + 4240))]);
    let (target, mus) = (reds[1].0, reds[2].0);
    let mine = |s: &BattleState| s.projectiles().iter().filter(|q| q.firer == Some(hero)).count();
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut known = mine(&s);
    let mut prev = s.entity(hero).expect("the hero").pos;
    let (mut rows, mut arrived, mut shot) = (Vec::new(), None, None);
    for f in 0..90 {
        for (k, (id, p)) in reds.iter().enumerate() {
            let Some(e) = s.entity(*id) else { continue };
            if k == 1 && arrived.is_some() {
                continue;
            }
            let full = e.max_hp;
            assert!(s.debug_set_pos(*id, *p));
            if k != 1 {
                assert!(s.debug_set_hp(*id, full));
            }
        }
        s.tick();
        let h = s.entity(hero).expect("the hero");
        let (dx, dy) = (((h.pos.x - prev.x) / K) as i64, ((h.pos.y - prev.y) / K) as i64);
        prev = h.pos;
        let held = s.entity(mus).is_some_and(|m| m.target == Some(hero));
        rows.push((isqrt(dx * dx + dy * dy), h.status_flags & 2 != 0, held));
        if arrived.is_none() && s.entity(target).is_some_and(|t| t.pos == h.pos) {
            arrived = Some(f);
        }
        let m = mine(&s);
        if arrived.is_some() && shot.is_none() && m > known {
            shot = Some(f);
        }
        known = m;
    }
    let a = arrived.unwrap_or_else(|| panic!("{hide:?} {reveal:?}: the scene drifted: it never stood on the Skeleton"));
    let f = shot.unwrap_or_else(|| panic!("{hide:?} {reveal:?}: the scene drifted: no strike shot"));
    let w = (a + 2..rows.len()).find(|&k| rows[k].0 >= 350).unwrap_or_else(|| panic!("{hide:?} {reveal:?}: the scene drifted: no step back: {rows:?}"));
    (rows, f, w)
}

/// Per tick from the press, on the 16.635 table under combat.WARP_DROPS_SHOTS = `arm`: (the hero's step, the homing shots
/// flying at him). He is held 6000 south of the red left princess tower, which shoots him, a red Skeleton held and topped up
/// 3500 east of him is his pick.
fn shots_at_warp(arm: WarpDropsShots) -> Vec<(i64, usize)> {
    use royalesim::entity::EntityKind;
    let mut s = battle_017_with(|c| c.calib.warp_drops_shots = arm);
    let tower = s.entities().filter(|e| e.team == Team::Red && e.kind == EntityKind::PrincessTower).min_by_key(|e| e.pos.x).expect("a red princess tower").pos;
    let me = (tower.x / K, tower.y / K - 6000);
    let sk_at = n(me.0 + 3500, me.1);
    let sk = s.scenario_spawn_now(Team::Red, "Skeleton", sk_at, None).expect("a red Skeleton");
    s.spawn_unit(Team::Blue, "MegaMinion_hero", n(me.0, me.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MegaMinion_hero")[0].id;
    // the Skeleton is held and topped up until his strike takes it, after the warp's first step that is read here
    let hold = |s: &mut BattleState| {
        let hh = s.entity(hero).expect("the hero").max_hp;
        assert!(s.debug_set_hp(hero, hh));
        if let Some(sh) = s.entity(sk).map(|e| e.max_hp) {
            assert!(s.debug_set_pos(sk, sk_at) && s.debug_set_hp(sk, sh));
        }
    };
    for _ in 0..60 {
        hold(&mut s);
        assert!(s.debug_set_pos(hero, n(me.0, me.1)));
        s.tick();
    }
    assert!(s.entity(sk).is_some(), "the scene drifted: the Skeleton died before the press");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut prev = s.entity(hero).expect("the hero").pos;
    let mut rows = Vec::new();
    for _ in 0..20 {
        hold(&mut s);
        s.tick();
        let h = s.entity(hero).expect("the hero");
        let (dx, dy) = (((h.pos.x - prev.x) / K) as i64, ((h.pos.y - prev.y) / K) as i64);
        prev = h.pos;
        rows.push((isqrt(dx * dx + dy * dy), s.projectiles().iter().filter(|q| q.target == hero && q.straight.is_none()).count()));
    }
    rows
}

/// combat.WARP_DROPS_SHOTS = client16635_first_step (recorded battles of client 16.635: 12 of 12 warps with shots in flight,
/// out and back): the tower's arrows flying at the hero as his warp takes its first step are gone on that tick; under kept
/// they fly on. Plant: mega_warp_keeps_shots.
#[test]
fn under_client16635_first_step_the_shots_at_him_are_lost_as_his_warp_starts() {
    assert_eq!(config().calib.warp_drops_shots, WarpDropsShots::Client16635FirstStep, "shipped");
    for (arm, lost) in [(WarpDropsShots::Client16635FirstStep, true), (WarpDropsShots::Kept, false)] {
        let rows = shots_at_warp(arm);
        let f = rows.iter().position(|r| r.0 >= 350).unwrap_or_else(|| panic!("{arm:?}: the scene drifted: no warp step: {rows:?}"));
        assert!(f > 0 && rows[f - 1].1 >= 1, "{arm:?}: the scene drifted: no arrow in flight at him before the warp: {rows:?}");
        assert_eq!(rows[f].1 == 0, lost, "{arm:?}: the arrows at him on the warp's first step {f}: {rows:?}");
    }
}

/// combat.WARP_HIDING = client16402_first_step_both_ways (client 16.402, parity r82, ob13: every holder let the returning hero go
/// on its first step + 1, 11 of 11 over 6 returns). Plant: warp_return_unhidden.
#[test]
fn under_client16402_first_step_both_ways_its_return_hides_it() {
    let (new, _, w) = return_rows(WarpHiding::Client16402FirstStepBothWays, WarpStrikeReveal::Client16402ShotPlus1);
    // under the shipped strike reveal (shot + 1) the Musketeer has not taken the hero back when its return starts (laptop
    // r104e), so the let-go on W + 1 is not read here; the return's hiding is
    assert!(new[w..w + 5].iter().all(|r| r.1), "client16402_first_step_both_ways: hidden from its first step back: {new:?}");
}

/// combat.WARP_STRIKE_REVEAL = client16402_shot_plus_1 (client 16.402, parity r82, ob13: 6 of 6 retakes on the strike + 2).
/// Plant: strike_reveal_on_shot.
#[test]
fn under_client16402_shot_plus_1_it_is_taken_on_its_strike_plus_2() {
    let taken = |r: &[(i64, bool, bool)], f: usize| (f..r.len()).find(|&k| r[k].2).unwrap_or_else(|| panic!("the Musketeer never takes the hero: {r:?}"));
    let (new, f, _) = return_rows(WarpHiding::Client16402FirstStepBothWays, WarpStrikeReveal::Client16402ShotPlus1);
    assert_eq!(taken(&new, f), f + 2, "client16402_shot_plus_1: taken on its strike + 2: {new:?}");
}

/// Since parity r82 (with_the_shot before it; client 15.535.29 keeps with_the_shot).
#[test]
fn the_shipped_warp_strike_reveal_is_client16402_shot_plus_1() {
    assert_eq!(royalesim::state::Calib::shipped().warp_strike_reveal, WarpStrikeReveal::Client16402ShotPlus1);
}

/// Under combat.WARP_PICK = `arm` (the 15.535.29 scene's warp): a red Skeleton A held 4,000 ahead of the hero before it comes, the
/// only enemy through its button's time; then a red Skeleton B put 7,200 off (the furthest of the lowest max hitpoints) and held;
/// with `kill_a`, A killed before the press. (A, B, the warp's target: the hero's first target after the press.)
fn warp_choice(arm: WarpPick, kill_a: bool) -> (EntityId, EntityId, Option<EntityId>) {
    let mut cfg: BattleConfig = config();
    cfg.calib.warp_law = WarpLaw::Client16402BrakeAndReturn;
    cfg.calib.warp_walk_step = WarpWalkStep::Client16402WalkToScannedTarget;
    cfg.calib.warp_pick = arm;
    let (mut s, hero, reds) = start_in(battle_on(cfg), &[("Skeleton", (AT.0, AT.1 + 4000))]);
    let (a, a_at) = reds[0];
    let b_at = n(AT.0 - 4320, AT.1 + 5760);
    let b = s.scenario_spawn_now(Team::Red, "Skeleton", b_at, None).expect("Skeleton B");
    for _ in 0..2 {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)) && s.debug_set_pos(a, a_at) && s.debug_set_pos(b, b_at));
        s.tick();
    }
    if kill_a {
        assert!(s.debug_set_hp(a, 0));
        assert!(s.debug_set_pos(b, b_at));
        s.tick();
        assert!(s.debug_set_pos(b, b_at));
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut prev = s.entity(hero).expect("the hero").pos;
    for _ in 0..30 {
        if s.entity(a).is_some() {
            assert!(s.debug_set_pos(a, a_at));
        }
        assert!(s.debug_set_pos(b, b_at));
        s.tick();
        let h = s.entity(hero).expect("the hero");
        let (dx, dy) = (i64::from((h.pos.x - prev.x) / K), i64::from((h.pos.y - prev.y) / K));
        if dx * dx + dy * dy > 300 * 300 {
            // its first warp step: the warp's target is the one it holds now
            return (a, b, h.target);
        }
        prev = h.pos;
    }
    panic!("{arm:?} kill_a {kill_a}: the scene drifted: the hero never warped");
}

/// combat.WARP_PICK = client16402_held_mark (client 16.402, parity r83, live13: 10 of 10 presses warped to the mark the hero held;
/// the press-time pick named 6 of 10). Plant: warp_pick_at_press.
#[test]
fn under_client16402_held_mark_the_warp_goes_to_the_mark_it_held_before_the_press() {
    let (a, _, new) = warp_choice(WarpPick::Client16402HeldMark, false);
    assert_eq!(new, Some(a), "client16402_held_mark: the warp did not go to the held mark A");
    // the mark gone: re-chosen, B
    let (_, b2, again) = warp_choice(WarpPick::Client16402HeldMark, true);
    assert_eq!(again, Some(b2), "client16402_held_mark: with A gone the mark was not re-chosen");
}

/// combat.WARP_RETURN_FREE = client16402_walks_and_retargets (client 16.402, parity r84, live14: the return's steps carried the
/// hero's walk on 55 of 72 ticks and 8 of 12 landings, landing a walk step off home; the engine landed on home 6 of 6), on the
/// return scene of on_the_160402017_table_it_warps_back_the_tick_after_its_target_dies with the Knight held (3000, 3000) off
/// its press point the whole run: out of its reach on every step of the return (4,100 or more; the warp picks the Skeleton,
/// the lowest max hitpoints, wherever the Knight stands), in its sight from the return's fourth tick, so its walk heads for
/// it; the Skeleton held until the hero stands on it. Plant: warp_return_held.
#[test]
fn under_client16402_walks_and_retargets_its_return_carries_its_walk() {
    let run = |arm: WarpReturnFree| {
        let minion = (AT.0 - 4320, AT.1 + 5760);
        let (mut s, hero, reds) = start_in(battle_017_with(|c| c.calib.warp_return_free = arm), &[("Knight", (AT.0 + 3000, AT.1 + 3000)), ("Skeleton", minion)]);
        let ((knight, kp), (target, tp)) = (reds[0], reds[1]);
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let (mut points, mut arrived, mut gone) = (Vec::new(), false, None);
        for f in 0..60 {
            if s.entity(knight).is_some() {
                assert!(s.debug_set_pos(knight, kp));
            }
            if !arrived && s.entity(target).is_some() {
                assert!(s.debug_set_pos(target, tp));
            }
            s.tick();
            let now = s.entity(hero).expect("the hero").pos;
            points.push(now);
            match s.entity(target) {
                Some(t) if t.pos == now => arrived = true,
                None if gone.is_none() => gone = Some(f),
                _ => {}
            }
        }
        (points, gone.unwrap_or_else(|| panic!("{arm:?}: the scene drifted: the Skeleton lives")))
    };
    let (held, g0) = run(WarpReturnFree::Held);
    let home = held[0];
    assert!(held[g0 + 1..].contains(&home), "the scene drifted: held does not land on its press point {home:?}: {held:?}");
    let (free, g1) = run(WarpReturnFree::Client16402WalksAndRetargets);
    assert_eq!(free[0], home, "the same press point under both arms");
    assert!(!free[g1 + 1..].contains(&home), "client16402_walks_and_retargets: the return still lands on its press point: {free:?}");
}

/// A hero Mega Minion of `side` held on `at` on the 17.456 table under its client's arms, every princess tower down, an enemy
/// `card` on `pick` (a building that shoots no flier) his only enemy in sight, and his button pressed: the battle, the hero,
/// the pick and P, the cast's first frame.
fn warp_17456(side: Team, at: (i32, i32), card: &str, pick: (i32, i32)) -> (BattleState, EntityId, EntityId, u32) {
    warp_17456_with(side, at, card, pick, |_| {})
}

/// `warp_17456` with `tweak` applied to the client's arms.
fn warp_17456_with(
    side: Team,
    at: (i32, i32),
    card: &str,
    pick: (i32, i32),
    tweak: impl FnOnce(&mut royalesim::state::Calib),
) -> (BattleState, EntityId, EntityId, u32) {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.calib = calib_17456();
    tweak(&mut cfg.calib);
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    let hero_form = vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0];
    cfg.forms = if side == Team::Blue { [hero_form, Vec::new()] } else { [Vec::new(), hero_form] };
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    let other = if side == Team::Blue { Team::Red } else { Team::Blue };
    let target = s.scenario_spawn_now(other, card, n(pick.0, pick.1), None).unwrap_or_else(|e| panic!("{card}: {e:?}"));
    let hero = s.scenario_spawn_now(side, "MegaMinion_hero", n(at.0, at.1), None).expect("the hero");
    for _ in 0..40 {
        let full = s.entity(target).expect("the pick").max_hp;
        assert!(s.debug_set_pos(hero, n(at.0, at.1)) && s.debug_set_hp(target, full));
        s.tick();
    }
    assert_eq!(s.entity(hero).and_then(|e| e.target), Some(target), "the scene drifted: the pick is not his own target");
    assert!(s.debug_set_pos(hero, n(at.0, at.1)));
    s.scenario_set_elixir_milli(side, 10_000);
    let p = s.tick_count();
    s.press_ability_button(side, 0).expect("the press");
    (s, hero, target, p)
}

/// The hero's points from P + 4 (his trigger's tick, on which he stands) for `frames` ticks, the pick topped up.
fn warp_points(s: &mut BattleState, hero: EntityId, target: EntityId, p: u32, frames: usize) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    while out.len() < frames {
        if let Some(full) = s.entity(target).map(|e| e.max_hp) {
            assert!(s.debug_set_hp(target, full));
        }
        s.tick();
        if s.tick_count() > p + 4 {
            let at = s.entity(hero).expect("the hero").pos;
            out.push((at.x / K, at.y / K));
        }
    }
    out
}

/// Three recorded warps laid again, their picks standing still: each tick his ordinary step, then the warp's. The third's
/// pick (a building of radius 1000) stands in his reach, so he swings on the first tick and walks from the second. Plant:
/// warp_ordinary_walk_unread.
#[test]
fn on_client_17456_each_warp_tick_takes_his_ordinary_step_first() {
    type At = (i32, i32);
    let scenes: [(Team, At, &str, At, &[At]); 3] = [
        (Team::Blue, (4415, 15571), "Cannon", (5499, 20499), &[(4499, 16020), (4671, 16859), (4942, 18087), (5280, 19601), (5499, 20499)]),
        (
            Team::Blue,
            (13895, 18734),
            "Cannon",
            (10786, 23956),
            &[(13660, 19128), (13220, 19866), (12576, 20947), (11778, 22286), (11210, 23208), (10866, 23834), (10786, 23956)],
        ),
        (Team::Red, (14356, 12846), "Elixir Collector", (11500, 11500), &[(13995, 12676), (13217, 12332), (12143, 11788), (11500, 11500)]),
    ];
    for (side, at, card, pick, want) in scenes {
        let (mut s, hero, target, p) = warp_17456(side, at, card, pick);
        let got = warp_points(&mut s, hero, target, p, want.len() + 1);
        assert_eq!(got[0], at, "he stands on his trigger's tick");
        assert_eq!(&got[1..], want, "{side:?} from {at:?} to {pick:?}");
    }
}

/// combat.WARP_RETURN_START = client172612006_tick_later: his first step back on his landing + 73 with his target alive, and on
/// its first frame gone + 2 when it dies. Plant: warp_return_on_time.
#[test]
fn on_client_17456_his_return_starts_a_tick_later() {
    let step = |a: (i32, i32), b: (i32, i32)| isqrt(i64::from(b.0 - a.0).pow(2) + i64::from(b.1 - a.1).pow(2));
    let (mut s, hero, target, p) = warp_17456(Team::Red, (14356, 12846), "Elixir Collector", (11500, 11500));
    let pts = warp_points(&mut s, hero, target, p, 100);
    let landed = pts.iter().position(|q| *q == (11500, 11500)).expect("on the pick");
    let back = (landed + 1..pts.len()).find(|&k| step(pts[k - 1], pts[k]) > 300).expect("he warps back");
    assert_eq!(back, landed + 73, "his target alive: {pts:?}");
    let (mut s, hero, target, p) = warp_17456(Team::Red, (14356, 12846), "Elixir Collector", (11500, 11500));
    let pts = warp_points(&mut s, hero, target, p, landed + 8);
    assert_eq!(pts[landed], (11500, 11500));
    assert!(s.debug_set_hp(target, 0));
    s.tick();
    assert!(s.entity(target).is_none(), "the pick's first frame gone");
    let mut steps = Vec::new();
    let mut prev = s.entity(hero).expect("the hero").pos;
    for _ in 0..4 {
        s.tick();
        let now = s.entity(hero).expect("the hero").pos;
        steps.push(step((prev.x / K, prev.y / K), (now.x / K, now.y / K)));
        prev = now;
    }
    assert!(steps[0] < 100 && steps[1] > 300, "his first step back on the first frame gone + 2: {steps:?}");
}

/// His home is the point his first step out left him on: (4412, 15630) for the first recorded warp above, whose press stood him
/// on (4415, 15571), and the press's point where he swung on that tick. He lands on it to the unit, and not on the press's
/// point, from which his next ordinary step would pass it. Plant: warp_ordinary_walk_unread.
#[test]
fn on_client_17456_he_lands_back_where_his_first_step_left_him() {
    for (side, at, card, pick, home) in [
        (Team::Blue, (4415, 15571), "Cannon", (5499, 20499), (4412, 15630)),
        (Team::Red, (14356, 12846), "Elixir Collector", (11500, 11500), (14356, 12846)),
    ] {
        let (mut s, hero, target, p) = warp_17456(side, at, card, pick);
        let pts = warp_points(&mut s, hero, target, p, 110);
        let landed = pts.iter().position(|q| *q == pick).expect("on the pick");
        let back = &pts[landed + 70..];
        assert!(back.contains(&home), "{side:?}: back on {home:?}: {back:?}");
        assert!(at == home || !back.contains(&at), "{side:?}: he lands on the press's point: {back:?}");
    }
}

/// combat.WARP_HIDING = client172612006_hidden_to_arrival, run by both 17.456 setups (RoyaleSim 0.1.74, recorded 17.456 battles:
/// a return of 7 steps was retaken by an Electro Spirit on its arrival + 1, where the strike buff's 500 ms hid him to its first
/// step + 10). The return of `on_client_17456_his_return_starts_a_tick_later` (his target alive), his invisible bit read each
/// tick (status_flags bit 1, asked for the next tick's targeting): under the setup's own arm he is hidden from W, his first
/// step back, through the tick before A, his arrival home, and seen from A on (taken from A + 1); under
/// client16402_first_step_both_ways he is still hidden on A. Plants: warp_return_hidden_past_arrival,
/// client17456_measured_arms_dropped.
#[test]
fn on_client_17456_his_return_hides_him_only_to_its_arrival() {
    assert_eq!(calib_17456().warp_hiding, WarpHiding::Client172612006HiddenToArrival, "17.456");
    assert_eq!(calib_17456_20261207().warp_hiding, WarpHiding::Client172612006HiddenToArrival, "17.456-20261207");
    let home = (14356, 12846);
    let step = |a: (i32, i32), b: (i32, i32)| isqrt(i64::from(b.0 - a.0).pow(2) + i64::from(b.1 - a.1).pow(2));
    let run = |arm: Option<WarpHiding>| {
        let (mut s, hero, target, p) = warp_17456_with(Team::Red, home, "Elixir Collector", (11500, 11500), |c| {
            if let Some(a) = arm {
                c.warp_hiding = a;
            }
        });
        let mut rows: Vec<((i32, i32), bool)> = Vec::new();
        while rows.len() < 110 {
            if let Some(full) = s.entity(target).map(|e| e.max_hp) {
                assert!(s.debug_set_hp(target, full));
            }
            s.tick();
            if s.tick_count() > p + 4 {
                let h = s.entity(hero).expect("the hero");
                rows.push(((h.pos.x / K, h.pos.y / K), h.status_flags & 2 != 0));
            }
        }
        let landed = rows.iter().position(|r| r.0 == (11500, 11500)).unwrap_or_else(|| panic!("{arm:?}: never on the pick: {rows:?}"));
        let w = (landed + 1..rows.len()).find(|&k| step(rows[k - 1].0, rows[k].0) > 300).unwrap_or_else(|| panic!("{arm:?}: he never warps back: {rows:?}"));
        let a = (w..rows.len()).find(|&k| rows[k].0 == home).unwrap_or_else(|| panic!("{arm:?}: never home: {rows:?}"));
        (rows, w, a)
    };
    let (new, w, a) = run(None);
    assert!(a > w && a < w + 8, "the scene drifted: a return of {} steps, not inside the buff's time: {new:?}", a - w + 1);
    assert!(new[w..a].iter().all(|r| r.1), "hidden from his first step back to his arrival: {new:?}");
    assert!(!new[a].1, "client172612006_hidden_to_arrival: seen from his arrival + 1: {new:?}");
    let (old, w0, a0) = run(Some(WarpHiding::Client16402FirstStepBothWays));
    assert_eq!((w0, a0), (w, a), "the same return under both arms");
    assert!(old[w..=a].iter().all(|r| r.1), "client16402_first_step_both_ways: still hidden on his arrival + 1: {old:?}");
}
