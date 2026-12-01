//! A KNOCKED UNIT HOLDING A CROWN TOWER DECIDES ITS TARGET AS ANY KNOCKED UNIT DOES (target.rs `decide`, the knocked early
//! return; targeting.KNOCKED_TARGET_HOLD = client16402_decides_on_ladder), on client 16.635's card table.
//!
//! THE LAW, measured on client 16.635 (parity r103, the oracle's il-mg-16635 set): a unit on a knock ladder (not stunned,
//! hooked or sliding out) that holds a crown tower keeps it within its keep reach (Range + 25 + both radii) and, past it,
//! takes the nearest enemy in sight, as with any other target. Of 18 ladders attacking a crown tower where that rule
//! predicts a switch, 14 switched on the predicted tick to the predicted enemy, 1 a tick later and 2 to another enemy; the
//! client kept the tower in none. The engine kept a held crown tower to the ladder's end (20 il-mg episodes where it took
//! the client's enemy 1 to 9 ticks late).
//!
//! THE SCENE: a blue Firecracker put 100 inside its attack reach of red's left princess tower; on its recoil ladder's first
//! tick a red Knight is put 3,000 east of it and held there. WHAT IS PINNED, per ladder tick, on the start-of-tick centre
//! distance past the keep reach:
//!   1. every tick within the keep reach holds the tower;
//!   2. the first tick past it takes the Knight, and the scene has such a tick (not vacuous);
//!   3. without the Knight the tower is held through the ladder (the rescan takes it again).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test knocked_crown_tower`):
//!   * `knocked_crown_tower_held` -- a knocked unit keeps a held crown tower to the ladder's end: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, KnockedTargetHold};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["Knight", "Firecracker", "Giant", "Musketeer", "MiniPekka", "HogRider", "Fireball", "Zap"];
/// Red's left princess tower, native.
const TOWER_AT: (i32, i32) = (3500, 25500);
/// targeting.LOGIC_RANGE_EXTENSION_TO_KEEP_TARGET, native.
const KEEP_EXTENSION: i64 = 25;

fn battle() -> BattleState {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s
}

/// One ladder tick: the start-of-tick centre distance to the tower past its keep reach (native) and the target after it.
type Row = (i64, Option<EntityId>);

/// The Firecracker's ladder ticks (`Row`s), with the Knight put beside it on the ladder's first tick when `knight`; and the
/// tower's id.
fn ladder(knight: bool) -> (EntityId, Option<EntityId>, Vec<Row>) {
    let mut s = battle();
    assert_eq!(s.config().calib.knocked_target_hold, KnockedTargetHold::Client16402DecidesOnLadder);
    let tower = s
        .entities()
        .filter(|v| v.team == Team::Red && v.kind == EntityKind::PrincessTower)
        .min_by_key(|v| (v.pos.x / K - TOWER_AT.0).abs() + (v.pos.y / K - TOWER_AT.1).abs())
        .map(|v| (v.id, v.pos, v.radius))
        .expect("red's left princess tower");
    let (tower, tp, tr) = tower;
    assert_eq!((tp.x / K, tp.y / K), TOWER_AT, "the scene drifted: the tower stands elsewhere");
    let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", Vec2::new(tp.x, tp.y - 6000 * K), Some(100_000)).expect("the Firecracker");
    let (range, fr) = {
        let f = s.entity(fc).expect("the Firecracker");
        (s.config().cards.get(f.card_idx).range as i64, f.radius as i64)
    };
    // 100 inside its attack reach of the tower
    let start = (range + fr + tr as i64) / K as i64 - 100;
    let at = Vec2::new(tp.x, tp.y - start as i32 * K);
    let (mut k, mut k_at) = (None, Vec2::default());
    let mut out = Vec::new();
    for _ in 0..300 {
        let (knocked, fp) = {
            let f = s.entity(fc).expect("the Firecracker");
            (f.push_active, f.pos)
        };
        if out.is_empty() && !knocked {
            assert!(s.debug_set_pos(fc, at));
        }
        if knocked && knight && k.is_none() {
            k_at = Vec2::new(fp.x + 3000 * K, fp.y);
            k = Some(s.scenario_spawn_now(Team::Red, "Knight", k_at, Some(100_000)).expect("the Knight"));
        }
        if let Some(kn) = k {
            assert!(s.debug_set_pos(kn, k_at));
        }
        let fp = s.entity(fc).expect("the Firecracker").pos;
        let (dx, dy) = ((tp.x - fp.x) as i64, (tp.y - fp.y) as i64);
        let past = (isqrt(dx * dx + dy * dy) - range - fr - tr as i64) / K as i64 - KEEP_EXTENSION;
        s.tick();
        if knocked {
            out.push((past, s.entity(fc).expect("the Firecracker").target));
        } else if !out.is_empty() {
            break;
        }
    }
    assert!(out.len() >= 3, "the scene drifted: the Firecracker never recoiled: {out:?}");
    (tower, k, out)
}

/// Plant: knocked_crown_tower_held.
#[test]
fn past_its_keep_reach_a_knocked_unit_lets_a_crown_tower_go_for_the_nearer_knight() {
    let (tower, knight, out) = ladder(true);
    let knight = knight.expect("the Knight");
    let first = out.iter().position(|&(p, _)| p > 0).expect("vacuous: the recoil never carried the Firecracker past its keep reach");
    assert!(out[..first].iter().filter(|&&(p, _)| p < 0).all(|&(_, t)| t == Some(tower)), "let the tower go within its keep reach: {out:?}");
    assert_eq!(out[first].1, Some(knight), "kept the tower on the first ladder tick past its keep reach: {out:?}");
}

#[test]
fn without_a_nearer_enemy_the_tower_is_held_through_the_ladder() {
    let (tower, _, out) = ladder(false);
    assert!(out.iter().any(|&(p, _)| p > 0), "the scene drifted: the recoil never carried the Firecracker past its keep reach: {out:?}");
    assert!(out.iter().all(|&(_, t)| t == Some(tower)), "lost the tower with no other enemy in sight: {out:?}");
}
