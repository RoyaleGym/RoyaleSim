//! targeting.PROJECTILE_HOLD_SCOPE = client172612006_hit_started: on the tables of client 16.635 and newer a projectile troop in its attack
//! holds its target past its keep reach only once its hit has started (target.rs `holds_past_reach` /
//! `troop_cycle_start`, state.rs `Calib::troop_hold_needs_hit_started`).
//!
//! THE LAW, measured on client 17.456 (parity r117, the per-tick unit records of 42 recorded 17.456 battles): a
//! projectile attacker in its attack whose target stood past its keep reach (Range + both radii, + 25 for a troop) and
//! within + 500 on the start-of-tick positions let it go 31 of 31 at a cycle position (attack progress mod HitSpeed) of 0
//! or 50 when another enemy stood nearer in its sight (13) or the target stood past its sight (18), and kept it 421 of
//! 423 later in the cycle. The client's own case: a Minion launched at a Minion Giant inside its reach (progress 2,400,
//! HitSpeed 1,200); the Minion Giant flew on to 3,776, the keep reach 3,775; on the next tick the client took a Knight
//! 2,793 off, standing, its progress running on to 2,450. The engine (client_troop_in_attack) held the Minion Giant,
//! zeroed the swing and stepped toward it. The reference engine reads the same hit-started test for every projectile
//! attacker; targeting.TOWER_HOLD_HIT_STARTED reads it for the crown towers.
//!
//! THE SCENE (the 17.456 table under its client's arms, levels 16): Blue's Minion held on (9000, 9000), a red Knight A
//! held 3,000 above it (reach 2,500 + 500 + 500 = 3,500) and a red Knight B held at (16000, 9000), 7,000 off, out of the
//! Minion's sight (5,500 + 500 + 500), until the Minion launches at A (its phase Cooldown, its progress a whole
//! HitSpeed); `extra` more ticks so held; then A is put 3,526 above the Minion (keep reach 3,525: 1 past it, inside the
//! hold of 4,000) and B 2,000 to its right (inside its reach, nearer than A), and one tick runs, the Minion free. WHAT IS
//! PINNED (the Minion after that tick):
//!   1. under the candidate, on the launch's next tick (cycle position 0) the Minion takes B, stands, and its progress
//!      runs on by one tick (the client's 2,400 to 2,450); under client_troop_in_attack (the vacuity check) it holds A,
//!      zeroes its swing and steps toward A;
//!   2. one tick later in the cycle (50) the candidate takes B, client_troop_in_attack holds A;
//!   3. two ticks later (100) both hold A;
//!   4. on the 16.635 table the candidate lets A go at 0 too (RoyaleSim 0.1.73);
//!   5. the arm reads by its ledger name, the shipped value is client172612006_hit_started_buildings_too, and the test turns
//!      on no table older than the 16.635 one.
//!
//! client172612006_hit_started_buildings_too (state.rs `Calib::building_hold_needs_hit_started`): the same for a building that
//! shoots, idle or on its cycle's first tick. The recorded case, client 17.456: an X-Bow on (11500, 12500), idle, its target a
//! princess tower 13,342 off (reach 13,100, hold 13,600); a Goblin Hut put down on (9500, 23500), 11,180 off, was its target on
//! the same tick and lost its first hitpoints to it 14 ticks later, where the engine held the tower for the X-Bow's whole
//! life. WHAT IS PINNED:
//!   6. under the new arm that X-Bow takes the Goblin Hut on the first tick it stands there; under client172612006_hit_started
//!      it holds the tower through 60 ticks; with no Hut the new arm's X-Bow keeps taking the tower;
//!   7. in mid-cycle it keeps a Knight that steps past its keep reach with another inside it;
//!   8. the arm keeps the troops' half (1), and on the 16.635 table plays as client_troop_in_attack.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! projectile_hold_hit_started`):
//!   * `troop_hold_ignores_hit_started` -- the candidate's troop still holds at every cycle position: (1), (2) and (5) go
//!     red, (3) stays green.
//!   * `building_holds_idle` -- the new arm's building still holds to + 500 on every tick: (6) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, ProjectileHoldScope};
use royalesim::{EntityId, Team};

/// The arm every client's battles ran to RoyaleSim 0.1.72.
const SHIPPED: ProjectileHoldScope = ProjectileHoldScope::ClientTroopInAttack;
const CANDIDATE: ProjectileHoldScope = ProjectileHoldScope::Client172612006HitStarted;
const T17: CardTable = CardTable::Client172612006;
const T16: CardTable = CardTable::Client160635007Nov03;

const MINION_AT: (i32, i32) = (9000, 9000);
const A_INSIDE: (i32, i32) = (9000, 12000);
/// The keep reach on a Knight: Range 2,500 + LOGIC_RANGE_EXTENSION_TO_KEEP_TARGET 25 + radii 500 and 500 = 3,525.
const A_PAST: (i32, i32) = (9000, 9000 + 3526);
const B_AWAY: (i32, i32) = (16000, 9000);
const B_NEAR: (i32, i32) = (11000, 9000);
const HIT_SPEED: i32 = 1200;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// `table` under its own client's arms, targeting.PROJECTILE_HOLD_SCOPE = `arm`, levels 16.
fn config_for(table: CardTable, arm: ProjectileHoldScope) -> BattleConfig {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut c = BattleConfig::with_cards(db);
    c.calib = calib;
    assert_eq!(c.calib.card_table, table, "cards.CARD_TABLE names the table");
    c.calib.projectile_hold_scope = arm;
    c.card_level = [16, 16];
    c.tower_level = [16, 16];
    c
}

/// What the Minion did on the measured tick.
#[derive(Debug)]
struct After {
    /// it targets Knight A (held) or Knight B (taken)
    held_a: bool,
    took_b: bool,
    /// it stood where it stood at the tick's start
    stood: bool,
    /// its attack progress before and after the tick
    progress: (i32, i32),
}

/// The scene under `arm` on `table`: the Minion launches at A, `extra` ticks pass, A is put 1 past the keep reach and B
/// inside the reach, nearer; the Minion after one free tick.
fn after_launch(table: CardTable, arm: ProjectileHoldScope, extra: u32) -> After {
    let mut s = BattleState::new(0, config_for(table, arm));
    past_deploy_lockout(&mut s);
    let minion = s.scenario_spawn_now(Team::Blue, "Minions", n(MINION_AT), None).expect("the Minion");
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(A_INSIDE), None).expect("Knight A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(B_AWAY), None).expect("Knight B");
    let max = s.entity(a).expect("Knight A").max_hp;
    let hold = |s: &mut BattleState, minion_at: Option<Vec2>, a_at: Vec2, b_at: Vec2| {
        if let Some(m) = minion_at {
            assert!(s.debug_set_pos(minion, m));
        }
        for (k, at) in [(a, a_at), (b, b_at)] {
            assert!(s.debug_set_pos(k, at));
            assert!(s.debug_set_hp(k, max));
        }
    };
    let target = |s: &BattleState| s.entity(minion).expect("the Minion").target;
    let mut launched = false;
    for _ in 0..200 {
        hold(&mut s, Some(n(MINION_AT)), n(A_INSIDE), n(B_AWAY));
        s.tick();
        let e = s.entity(minion).expect("the Minion");
        if e.target == Some(a) && e.attack_phase == AttackPhase::Cooldown {
            assert!(
                e.attack_ms > 0 && e.attack_ms % HIT_SPEED == 0,
                "{arm:?}: the scene drifted: the launch tick's progress {} is not a whole HitSpeed",
                e.attack_ms
            );
            launched = true;
            break;
        }
    }
    assert!(launched, "{arm:?}: the scene drifted: the Minion never launched at Knight A");
    for _ in 0..extra {
        hold(&mut s, Some(n(MINION_AT)), n(A_INSIDE), n(B_AWAY));
        s.tick();
        assert_eq!(target(&s), Some(a), "{arm:?}: the scene drifted: the Minion let Knight A go inside its reach");
    }
    hold(&mut s, Some(n(MINION_AT)), n(A_PAST), n(B_NEAR));
    let before = s.entity(minion).expect("the Minion").attack_ms;
    assert_eq!(before % HIT_SPEED, extra as i32 * 50, "{arm:?}: the scene drifted: the cycle position at the Target phase");
    s.tick();
    let e = s.entity(minion).expect("the Minion");
    let t: Option<EntityId> = e.target;
    After { held_a: t == Some(a), took_b: t == Some(b), stood: e.pos == n(MINION_AT), progress: (before, e.attack_ms) }
}

/// (1) Plant: troop_hold_ignores_hit_started.
#[test]
fn on_the_launchs_next_tick_the_candidate_takes_the_nearer_knight_and_its_swing_runs_on() {
    let r = after_launch(T17, CANDIDATE, 0);
    assert!(r.took_b, "client172612006_hit_started: the Minion held Knight A 1 past its keep reach at cycle position 0: {r:?}");
    assert!(r.stood, "client172612006_hit_started: the Minion moved on its switch: {r:?}");
    assert_eq!(r.progress.1, r.progress.0 + 50, "client172612006_hit_started: the swing did not run on (the client's 2,400 to 2,450)");
    // Vacuity: the shipped arm holds A there, as the engine did in the client's case.
    let old = after_launch(T17, SHIPPED, 0);
    assert!(old.held_a, "client_troop_in_attack: the Minion let Knight A go at cycle position 0 (vacuous otherwise): {old:?}");
    assert!(!old.stood && old.progress.1 == 0, "client_troop_in_attack: the hold no longer zeroes the swing and steps: {old:?}");
}

/// (2) Plant: troop_hold_ignores_hit_started.
#[test]
fn one_tick_into_the_cycle_the_candidate_still_lets_go() {
    let r = after_launch(T17, CANDIDATE, 1);
    assert!(r.took_b && r.stood, "client172612006_hit_started: the Minion held Knight A at cycle position 50: {r:?}");
    let old = after_launch(T17, SHIPPED, 1);
    assert!(old.held_a, "client_troop_in_attack: the Minion let Knight A go at cycle position 50: {old:?}");
}

/// (3)
#[test]
fn two_ticks_into_the_cycle_both_arms_hold() {
    for arm in [CANDIDATE, SHIPPED] {
        let r = after_launch(T17, arm, 2);
        assert!(r.held_a, "{arm:?}: the Minion let Knight A go at cycle position 100: {r:?}");
    }
}

/// (4)
#[test]
fn on_the_16635_table_the_candidate_lets_go_too() {
    let r = after_launch(T16, CANDIDATE, 0);
    assert!(r.took_b && r.stood, "client172612006_hit_started on the 16.635 table: the Minion held Knight A: {r:?}");
}

/// (5) Plant: troop_hold_ignores_hit_started.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_older_tables_play_the_old_one() {
    assert_eq!(ProjectileHoldScope::from_calibration_name("client172612006_hit_started"), Some(CANDIDATE));
    assert_eq!(royalesim::state::Calib::shipped().projectile_hold_scope, BUILDINGS, "the shipped value");
    let o: std::collections::BTreeMap<String, String> =
        [("targeting.PROJECTILE_HOLD_SCOPE".to_string(), "\"client172612006_hit_started\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.projectile_hold_scope, CANDIDATE);
    assert!(c.troop_hold_needs_hit_started(), "on the shipped table (16.635) the test reads");
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        let mut o = c.clone();
        o.card_table = older;
        assert!(!o.troop_hold_needs_hit_started(), "{older:?}: the test reads on no table older than the 16.635 one");
    }
    let mut c17 = c.clone();
    c17.card_table = T17;
    assert!(c17.troop_hold_needs_hit_started(), "on the 17.456 table the test reads");
    c17.projectile_hold_scope = SHIPPED;
    assert!(!c17.troop_hold_needs_hit_started(), "client_troop_in_attack holds at every cycle position on the 17.456 table");
}

const BUILDINGS: ProjectileHoldScope = ProjectileHoldScope::Client172612006HitStartedBuildingsToo;

/// A blue X-Bow on (11500, 12500), blue's princess towers down, the red right princess tower 13,342 off its target: what it
/// targets on each of the `ticks` after a red Goblin Hut is put down on (9500, 23500) (or not): the tower, the hut, or neither.
fn xbow_targets(table: CardTable, arm: ProjectileHoldScope, hut: bool, ticks: u32) -> Vec<char> {
    let mut s = BattleState::new(0, config_for(table, arm));
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    let bow = s.scenario_spawn_now(Team::Blue, "Xbow", n((11500, 12500)), None).expect("the X-Bow");
    let tower = s.entities().find(|e| e.team == Team::Red && e.pos == n((14500, 25500))).expect("the red right princess tower").id;
    for _ in 0..40 {
        s.tick();
    }
    let e = s.entity(bow).expect("the X-Bow");
    assert_eq!((e.target, e.attack_phase), (Some(tower), AttackPhase::Idle), "{arm:?}: the scene drifted: the X-Bow does not idle at the tower");
    let hut = hut.then(|| s.scenario_spawn_now(Team::Red, "GoblinHut", n((9500, 23500)), None).expect("the Goblin Hut"));
    (0..ticks)
        .map(|_| {
            s.tick();
            match s.entity(bow).expect("the X-Bow").target {
                t if t == Some(tower) => 't',
                t if t.is_some() && t == hut => 'h',
                _ => '-',
            }
        })
        .collect()
}

/// (6) Plant: building_holds_idle.
#[test]
fn an_idle_x_bow_lets_its_far_tower_go_for_an_enemy_in_its_reach() {
    for table in [T17, CardTable::Client172612006Dec07] {
        let new = xbow_targets(table, BUILDINGS, true, 60);
        assert!(new.iter().all(|t| *t == 'h'), "{table:?}: {new:?}");
        let old = xbow_targets(table, CANDIDATE, true, 60);
        assert!(old.iter().all(|t| *t == 't'), "client172612006_hit_started: {old:?}");
        let alone = xbow_targets(table, BUILDINGS, false, 60);
        assert!(alone.iter().all(|t| *t == 't'), "with nothing else in reach the rescan takes the tower again: {alone:?}");
    }
}

/// A blue Cannon with Knight A held inside its reach until a shot leaves, `extra` more ticks, then A 1 past its keep reach and
/// B nearer: does the Cannon keep A on the next tick?
fn cannon_keeps(arm: ProjectileHoldScope, extra: u32) -> bool {
    let mut s = BattleState::new(0, config_for(T17, arm));
    past_deploy_lockout(&mut s);
    let at = (9000, 6500);
    let cannon = s.scenario_spawn_now(Team::Blue, "Cannon", n(at), None).expect("the Cannon");
    let a = s.scenario_spawn_now(Team::Red, "Knight", n((9000, 10500)), None).expect("Knight A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n((17000, 6500)), None).expect("Knight B");
    let keep = 5500 + 600 + 500 + 25;
    let hold = |s: &mut BattleState, a_at: (i32, i32), b_at: (i32, i32)| {
        for (id, p) in [(a, a_at), (b, b_at)] {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_hp(id, top) && s.debug_set_pos(id, n(p)));
        }
        let top = s.entity(cannon).expect("the Cannon").max_hp;
        assert!(s.debug_set_hp(cannon, top));
    };
    for _ in 0..100 {
        hold(&mut s, (9000, 10500), (17000, 6500));
        s.tick();
        let e = s.entity(cannon).expect("the Cannon");
        if e.target == Some(a) && e.attack_phase == AttackPhase::Cooldown {
            for _ in 0..extra {
                hold(&mut s, (9000, 10500), (17000, 6500));
                s.tick();
            }
            hold(&mut s, (9000, 6500 + keep + 1), (12000, 6500));
            s.tick();
            return s.entity(cannon).expect("the Cannon").target == Some(a);
        }
    }
    panic!("the scene drifted: the Cannon never shot at Knight A");
}

/// (7) Plant: building_holds_idle.
#[test]
fn a_cannon_keeps_a_target_past_its_reach_only_once_its_hit_has_started() {
    assert_eq!([0, 1, 2, 5].map(|k| cannon_keeps(BUILDINGS, k)), [false, false, true, true], "at progress mod HitSpeed 0, 50, 100, 250");
    assert_eq!([1, 2, 5].map(|k| cannon_keeps(CANDIDATE, k)), [true; 3], "client172612006_hit_started holds a building's on every tick");
}

/// (8)
#[test]
fn the_buildings_arm_keeps_the_troops_half_and_the_16635_table() {
    let r = after_launch(T17, BUILDINGS, 0);
    assert!(r.took_b && r.stood, "{r:?}");
    assert!(after_launch(T16, BUILDINGS, 0).held_a);
    assert!(xbow_targets(T16, BUILDINGS, true, 60).iter().all(|t| *t == 't'), "the 16.635 table's X-Bow holds its tower");
    assert_eq!(ProjectileHoldScope::from_calibration_name("client172612006_hit_started_buildings_too"), Some(BUILDINGS));
}
