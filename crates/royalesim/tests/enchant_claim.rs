//! enchant.LAUNCH_TARGETS: which friends a Rune Giant's launch goes to (state.rs `enchant_pass_with`, `enchant_claim`,
//! `launch_due_enchants`).
//!
//! THE LAW, measured on client 16.635 (parity r102, Live's 16.635 battles; the ledger has the rows): his targets are not
//! the look's picks. On the claim tick, the tick before the launch, he gathers them anew: the nearest friends the look's
//! filter takes whose centre is closer than DistanceToBuff (8500) plus their own collision radius, as many as his free
//! places. 760 of 762 launches fit that, 633 the look's picks, and none the look's picks alone.
//!
//! THE SCENE: Blue's Rune Giant played at GIANT and three Blue Knights at A (2000 north of him), B (3000 east) and C
//! (5000 west), all held where they were played; his first look picks A and B (asserted). Then either A is killed (the
//! look's pick dead by the claim), or a fourth Knight is put down at D, 1414 south-west of him (a nearer friend by the
//! claim).
//! The targets of his first launch. WHAT IS PINNED:
//!   1. client16635_regathered_at_claim: A killed, the launch goes to B and C; the fourth Knight at D, to D and A;
//!   2. picked_at_look (the old arm, the vacuity check): to B alone; to A and B;
//!   3. the shipped arm is picked_at_look.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test enchant_claim`):
//!   * `enchant_claim_unread` -- the new arm still sends the look's picks: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, EnchantLaunchTargets};
use royalesim::{EntityId, Team};

const GIANT: (i32, i32) = (9000, 9000);
const A: (i32, i32) = (9000, 11000);
const B: (i32, i32) = (12000, 9000);
const C: (i32, i32) = (4000, 9000);
const D: (i32, i32) = (8000, 8000);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The live Blue `card` nearest `p`.
fn nearest(s: &BattleState, card: &str, p: (i32, i32)) -> EntityId {
    let q = at(p);
    s.entities()
        .filter(|v| v.team == Team::Blue && v.card == card)
        .min_by_key(|v| {
            let (dx, dy) = (i64::from(v.pos.x - q.x), i64::from(v.pos.y - q.y));
            dx * dx + dy * dy
        })
        .map(|v| v.id)
        .unwrap_or_else(|| panic!("a Blue {card}"))
}

/// Every unit of `held` put back where it was played (a dead one is skipped).
fn hold(s: &mut BattleState, held: &[(EntityId, (i32, i32))]) {
    for &(id, p) in held {
        let _ = s.debug_set_pos(id, at(p));
    }
}

/// What happens between the look and the claim.
#[derive(Clone, Copy)]
enum Change {
    /// The look's nearer pick, A, is killed.
    KillA,
    /// A fourth Knight is put down at D, nearer him than either pick.
    NearerD,
}

/// Under enchant.LAUNCH_TARGETS = `arm`: the scene's first launch, its targets sorted, and the Knights (A, B, C, D; D
/// None unless put down).
fn first_launch(arm: EnchantLaunchTargets, change: Change) -> (Vec<EntityId>, [Option<EntityId>; 4]) {
    let mut cfg = config();
    cfg.calib.enchant_launch_targets = arm;
    let mut s = BattleState::new(0, cfg);
    s.spawn_unit(Team::Blue, "GiantBuffer", at(GIANT), None).expect("play the Rune Giant");
    for p in [A, B, C] {
        s.spawn_unit(Team::Blue, "Knight", at(p), None).expect("play a Knight");
    }
    s.tick();
    let giant = nearest(&s, "GiantBuffer", GIANT);
    let (a, b, c) = (nearest(&s, "Knight", A), nearest(&s, "Knight", B), nearest(&s, "Knight", C));
    let mut held: Vec<(EntityId, (i32, i32))> = vec![(giant, GIANT), (a, A), (b, B), (c, C)];
    let mut looked = false;
    for _ in 0..40 {
        hold(&mut s, &held);
        s.tick();
        if !s.enchant_picks(giant).is_empty() {
            looked = true;
            break;
        }
    }
    assert!(looked, "the scene drifted: no look within 40 ticks");
    let mut picks = s.enchant_picks(giant).to_vec();
    picks.sort_unstable();
    let mut ab = [a, b];
    ab.sort_unstable();
    assert_eq!(picks, ab, "the look picks the two nearest Knights, A and B");
    let mut d = None;
    match change {
        Change::KillA => assert!(s.debug_set_hp(a, 0), "kill A"),
        Change::NearerD => {
            let id = s.scenario_spawn_now(Team::Blue, "Knight", at(D), None).expect("put the fourth Knight down");
            held.push((id, D));
            d = Some(id);
        }
    }
    for _ in 0..12 {
        hold(&mut s, &held);
        s.tick();
        let mut now: Vec<EntityId> = s.projectiles().iter().filter(|p| p.enchant.is_some()).map(|p| p.target).collect();
        if !now.is_empty() {
            now.sort_unstable();
            return (now, [Some(a), Some(b), Some(c), d]);
        }
    }
    panic!("{arm:?}: no launch within 12 ticks of the look");
}

/// Plant: enchant_claim_unread.
#[test]
fn under_client16635_regathered_at_claim_the_launch_goes_to_the_nearest_friends_on_the_claim_tick() {
    let (got, [_, b, c, _]) = first_launch(EnchantLaunchTargets::Client16635RegatheredAtClaim, Change::KillA);
    let mut want = [b.expect("B"), c.expect("C")];
    want.sort_unstable();
    assert_eq!(got, want, "client16635_regathered_at_claim: A killed after the look, the launch goes to B and C");
    let (got, [a, _, _, d]) = first_launch(EnchantLaunchTargets::Client16635RegatheredAtClaim, Change::NearerD);
    let mut want = [a.expect("A"), d.expect("D")];
    want.sort_unstable();
    assert_eq!(got, want, "client16635_regathered_at_claim: the Knight put down at D after the look is taken with A");
}

#[test]
fn under_picked_at_look_the_launch_goes_to_the_looks_picks() {
    let (got, [_, b, _, _]) = first_launch(EnchantLaunchTargets::PickedAtLook, Change::KillA);
    assert_eq!(got, [b.expect("B")], "picked_at_look (the vacuity check): A killed, the launch goes to B alone");
    let (got, [a, b, _, _]) = first_launch(EnchantLaunchTargets::PickedAtLook, Change::NearerD);
    let mut want = [a.expect("A"), b.expect("B")];
    want.sort_unstable();
    assert_eq!(got, want, "picked_at_look (the vacuity check): the look's picks A and B, D left out");
}

/// Since parity r102 for clients 16.402 and 16.635 (picked_at_look before it; client 15.535.29 keeps picked_at_look).
#[test]
fn the_shipped_arm_is_client16635_regathered_at_claim() {
    assert_eq!(
        royalesim::state::Calib::shipped().enchant_launch_targets,
        royalesim::state::EnchantLaunchTargets::Client16635RegatheredAtClaim
    );
    assert_eq!(config().calib.enchant_launch_targets, royalesim::state::EnchantLaunchTargets::Client16635RegatheredAtClaim);
}
