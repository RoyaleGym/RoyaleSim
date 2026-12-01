//! targeting.TOWER_HOLD_HIT_STARTED = client16635_king_too: the King tower's hold past its bare reach early in its attack
//! cycle (target.rs `decide`, the projectile-hold branch's `cycle_start`).
//!
//! THE EVIDENCE (the ledger has the rows): client 16.635, the oracle's il-mg-16635 set and Live's 16.635 battles, every
//! King tower Target phase whose held target stood past Range + both radii and within + 500 on the tick before: let go
//! at every cycle position 0 or 50 (12 of 12), kept at every later one (110 of 110).
//!
//! THE SCENE: Blue's King woken, a red Knight held 100 inside its reach (Range 7,000 + the King's radius + the Knight's)
//! straight north of it until the King fires at it, kept there `extra` more ticks, then put 200 past the reach (still
//! within its hold of 500 past it) and one tick run. WHAT IS PINNED (the King's target after that tick):
//!   1. client16635_king_too: one tick into the cycle the King lets the Knight go; client16402_after_first_tick (the
//!      shipped arm, the vacuity check) holds it there;
//!   2. on the launch's next tick both arms let it go (targeting.LAUNCH_BEYOND_POSITION's judgement); two ticks into the
//!      cycle both hold it;
//!   3. a princess tower under client16635_king_too keeps the shipped arm's rule (let go one tick into its cycle, held
//!      from two);
//!   4. the shipped arm is client16402_after_first_tick.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test king_hold_cycle_start`):
//!   * `king_hold_ignores_cycle_start` -- the new arm still leaves the King out: (1) goes red.
mod common;

use common::*;
use royalesim::entity::{AttackPhase, EntityKind};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, ChaseHoldScope, TowerHoldHitStarted};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Under targeting.TOWER_HOLD_HIT_STARTED = `arm`: whether Blue's King (`king`) or its right princess tower still targets
/// a red Knight one tick after the Knight is put past the tower's reach, the Knight kept inside until the tower fires at it
/// and for `extra` ticks after.
fn held_at_cycle(arm: TowerHoldHitStarted, king: bool, extra: u32) -> bool {
    let mut cfg: BattleConfig = config();
    cfg.calib.tower_hold_hit_started = arm;
    // a crown tower is not a walker: the chase hold past round sight never keeps its target (tests/launch_beyond_position.rs)
    cfg.calib.chase_hold_scope = ChaseHoldScope::Client15535WalkersOnly;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    let (tower, inside, past) = if king {
        s.scenario_set_king_wake(Team::Blue, Some(10_000)).expect("an awake King");
        let id = s
            .entities()
            .find(|e| e.team == Team::Blue && e.kind == EntityKind::KingTower)
            .map(|e| e.id)
            .expect("Blue's King");
        let at = s.entity(id).expect("the King").pos;
        let reach = 7000 * K + s.entity(id).expect("the King").radius + card_stat(&s, "Knight").collision_radius;
        (id, Vec2::new(at.x, at.y + reach - 100 * K), Vec2::new(at.x, at.y + reach + 200 * K))
    } else {
        let id = s
            .entities()
            .filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower)
            .max_by_key(|e| e.pos.x)
            .map(|e| e.id)
            .expect("Blue's right princess tower");
        // tests/launch_beyond_position.rs's scene: 8,920 off, then 9,046 (reach 9,000)
        (id, n(8500, 13100), n(8400, 13180))
    };
    let knight = s.scenario_spawn_now(Team::Red, "Knight", inside, None).expect("the Knight");
    let hold = |s: &mut BattleState, p: Vec2| {
        assert!(s.debug_set_pos(knight, p));
        let max = s.entity(knight).expect("the Knight").max_hp;
        assert!(s.debug_set_hp(knight, max));
    };
    for _ in 0..200 {
        hold(&mut s, inside);
        s.tick();
        let t = s.entity(tower).expect("the tower");
        if t.target == Some(knight) && t.attack_phase == AttackPhase::Cooldown {
            for _ in 0..extra {
                hold(&mut s, inside);
                s.tick();
            }
            hold(&mut s, past);
            s.tick();
            return s.entity(tower).expect("the tower").target == Some(knight);
        }
    }
    panic!("{arm:?}: the scene drifted: the tower never fired at the Knight");
}

/// targeting.TOWER_HOLD_HIT_STARTED = client16635_king_too: one tick into its cycle the King lets a target past its bare
/// reach go, where the shipped client16402_after_first_tick (the vacuity check) holds it. Plant:
/// king_hold_ignores_cycle_start.
#[test]
fn under_client16635_king_too_the_king_lets_go_one_tick_into_its_cycle() {
    assert!(
        !held_at_cycle(TowerHoldHitStarted::Client16635KingToo, true, 1),
        "client16635_king_too: the King held the Knight past its reach one tick into its cycle"
    );
    assert!(
        held_at_cycle(TowerHoldHitStarted::Client16402AfterFirstTick, true, 1),
        "client16402_after_first_tick: the King let the Knight go one tick into its cycle (vacuous otherwise)"
    );
}

/// On the launch's next tick the launch's own judgement lets the Knight go under both arms; from the cycle's second tick
/// both hold it to + 500.
#[test]
fn the_king_lets_go_after_its_launch_and_holds_later_under_both_arms() {
    for arm in [TowerHoldHitStarted::Client16635KingToo, TowerHoldHitStarted::Client16402AfterFirstTick] {
        assert!(!held_at_cycle(arm, true, 0), "{arm:?}: the King held the Knight on its launch's next tick");
        assert!(held_at_cycle(arm, true, 2), "{arm:?}: a started cycle let the Knight go");
    }
}

/// A princess tower keeps the shipped arm's rule under client16635_king_too.
#[test]
fn under_client16635_king_too_a_princess_tower_keeps_the_shipped_rule() {
    assert!(
        !held_at_cycle(TowerHoldHitStarted::Client16635KingToo, false, 1),
        "client16635_king_too: the princess tower held the Knight past its reach one tick into its cycle"
    );
    assert!(
        held_at_cycle(TowerHoldHitStarted::Client16635KingToo, false, 2),
        "client16635_king_too: the princess tower's started cycle let the Knight go"
    );
}

/// Since parity r102 for clients 16.402 and 16.635 (client16402_after_first_tick before it; client 15.535.29 keeps
/// every_tick).
#[test]
fn the_shipped_arm_is_client16635_king_too() {
    assert_eq!(
        royalesim::state::Calib::shipped().tower_hold_hit_started,
        royalesim::state::TowerHoldHitStarted::Client16635KingToo
    );
    assert_eq!(config().calib.tower_hold_hit_started, royalesim::state::TowerHoldHitStarted::Client16635KingToo);
}
