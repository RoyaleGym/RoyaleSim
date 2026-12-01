//! A STRIKE SPARES A UNIT UNDER GROUND (combat.rs `resolve`, `untouchable_now`; movement.SPAWN_PATHFIND_BODY =
//! untouchable).
//!
//! A direct strike lands in Resolve with the tick's other hits, and Resolve drops a hit on a unit under ground by the
//! one test (`untouchable_now`). (The older client's sequential order, match.TICK_ORDER = client_sequential_strike,
//! removed in RoyaleSim 0.1.62, landed a strike in its unit's own turn, which once took hp off a Miner under ground.)
//!
//! WHAT IS PINNED: `a_spin_spares_a_miner_under_ground`. A Valkyrie spins at a Knight with a Miner held under ground at
//! the Knight's centre. The Knight loses hp to every spin and the Miner none.
//!
//! PLANT (regression): tunnel_targetable (state.rs `underground_immune` and the other SPAWN_PATHFIND_BODY reads: a unit
//! under ground is an ordinary body) -> `a_spin_spares_a_miner_under_ground` red (the spin's splash, which collects the
//! Miner, lands on it).
//!   RUSTFLAGS='--cfg clash_plant="tunnel_targetable"' CARGO_TARGET_DIR=target/plant cargo test --test strike_under_ground
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, SpawnPathfindBody};
use royalesim::Team;

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Every card and tower at level 11.
fn level11(mut cfg: BattleConfig) -> BattleConfig {
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg
}

/// The shipped arm of the key the scene stands on, asserted.
fn shipped() -> BattleConfig {
    let cfg = level11(config());
    assert_eq!(cfg.calib.spawn_pathfind_body, SpawnPathfindBody::Untouchable, "the shipped movement.SPAWN_PATHFIND_BODY");
    cfg
}

/// A Red Miner's tap on the Blue side, far from the scene's own route: the Miner is held under ground by hand.
const MINER_TAP: (i32, i32) = (9000, 9500);

// ---------------------------------------------------------------------------
// a spin and a Miner under ground

/// A Blue Valkyrie and a Red Knight 1,500 apart, inside each other's reach. The Valkyrie spins on ticks 3, 33 and 63
/// of the 70, and the Knight lives through them.
const VALKYRIE_AT: (i32, i32) = (9000, 12000);
const KNIGHT3_AT: (i32, i32) = (9000, 13500);
const STRIKE_TICKS: u32 = 70;

/// The Knight's hp and the Miner's (hp, max hp, under ground) after each tick. The Miner is played before the first
/// tick and held under ground at the Knight's centre: after every tick it is put back there. Its walk steps it 650 a
/// tick toward its route's next node, by the Red King, which it never reaches, so it never comes up.
fn spin() -> (Vec<i32>, Vec<(i32, i32, bool)>) {
    let mut s = BattleState::new(0, shipped());
    s.scenario_spawn_now(Team::Blue, "Valkyrie", at(VALKYRIE_AT), None).expect("place the Valkyrie");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", at(KNIGHT3_AT), None).expect("place the Knight");
    s.spawn_unit(Team::Red, "Miner", at(MINER_TAP), None).expect("play the Miner");
    let (mut hp, mut miner) = (Vec::new(), Vec::new());
    for _ in 0..STRIKE_TICKS {
        s.tick();
        let k = s.entity(knight).expect("the scene drifted: the Knight died");
        hp.push(k.hp);
        let m = find_live(&s, Team::Red, "Miner");
        let m = m.first().expect("the Miner is on the board");
        miner.push((m.hp, m.max_hp, m.tunnel_dest.is_some()));
        let (id, to) = (m.id, k.pos);
        assert!(s.debug_set_pos(id, to));
    }
    (hp, miner)
}

/// Plant: tunnel_targetable.
#[test]
fn a_spin_spares_a_miner_under_ground() {
    let (knight, miner) = spin();
    let spins = knight.windows(2).filter(|w| w[1] < w[0]).count();
    assert!(spins >= 3, "the scene drifted: the Knight was struck {spins} times");
    assert!(miner.iter().all(|m| m.2), "the scene drifted: the Miner came up");
    let lost = miner.iter().map(|m| m.1 - m.0).max().unwrap_or(0);
    assert_eq!(lost, 0, "the Miner under ground at the Knight's centre lost {lost} hitpoints to the spins");
}
