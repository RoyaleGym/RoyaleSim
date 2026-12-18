//! THE FISHERMAN'S HOOK ON CLIENT 16.635: where its drag pulls the victim (combat.HOOK_DRAG_AIM =
//! client16635_fixed_at_landing; state.rs `hook_aim`, `step_hook_drags`) and what he does when its target dies
//! (combat.SPECIAL_LOST_TARGET = client16635_resets_then_takes; state.rs `special_step`, `phase_target_with`). The 16.635 table.
//!
//! THE LAWS, read on recorded 16.635 and 17.456 battles. The drag (36 of 37 recorded drags to the unit): as the hook takes the
//! victim at P0, v the thrower less P0 and L the integer root of v.v, the aim is P0 + v x (L - 200 - both radii) / L, each axis
//! truncated, and stays; on each later tick r, the integer root of the distance to it, at most the step ends the drag with no
//! move, else the victim moves (aim - p) x step / r, each axis truncated. A hook that takes a building stops where it stood before
//! its last step, and pulls the Fisherman there, 450 a tick, until he is within both radii of it. The lost target (11 of 11), L the first frame without
//! it: a hook in flight holds him through L + 1 and he takes his next target on L + 2; still winding up, on L + 1. On the tick he
//! takes one inside the hook's band he does not step, and the new wind-up starts.
//!
//! WHAT IS PINNED:
//!   1. every point of a Knight's drag from some 5,200 off, and of the Fisherman's own way to a Cannon, by the law worked here;
//!      thrower_each_tick takes another track;
//!   2. the target gone in the wind-up: the Fisherman holds the second Knight, in the band, on L + 1 and stands from L on; under
//!      takes_at_once he steps;
//!   3. the target gone with the hook in flight: none on L + 1, the second Knight on L + 2, standing throughout;
//!   4. the ledger ships both arms, and the two older tables play the ones before.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! fisherman_hook`): hook_aim_follows -> (1) red; hook_retarget_steps -> (2) and (3) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, HookDragAim, SpecialLostTarget};
use royalesim::{EntityId, Team};

const AIM: HookDragAim = HookDragAim::Client16635FixedAtLanding;
const OLD_AIM: HookDragAim = HookDragAim::ThrowerEachTick;
const LOST: SpecialLostTarget = SpecialLostTarget::Client16635ResetsThenTakes;
const OLD_LOST: SpecialLostTarget = SpecialLostTarget::TakesAtOnce;

type P = (i32, i32);

fn n(p: P) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn at(s: &BattleState, id: EntityId) -> P {
    let p = s.entity(id).expect("alive").pos;
    (p.x / K, p.y / K)
}

/// A level-11 battle on the 16.635 table, no princess tower standing, a blue Fisherman on `me`.
fn battle(aim: HookDragAim, lost: SpecialLostTarget, me: P) -> (BattleState, EntityId) {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.hook_drag_aim = aim;
    cfg.calib.special_lost_target = lost;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for team in [Team::Blue, Team::Red] {
        for k in [1, 2] {
            s.scenario_set_tower_hp(team, k, 0).expect("a princess tower down");
        }
    }
    s.tick();
    let f = s.scenario_spawn_now(Team::Blue, "Fisherman", n(me), None).expect("the Fisherman");
    (s, f)
}

const ME: P = (9000, 8000);

/// The points of a red Knight the hook takes from `from`, the one it is taken at first, and the Fisherman's point.
fn drag(aim: HookDragAim, from: P) -> (Vec<P>, P) {
    let (mut s, f) = battle(aim, LOST, ME);
    let k = s.scenario_spawn_now(Team::Red, "Knight", n(from), None).expect("the Knight");
    for _ in 0..80 {
        assert!(s.debug_set_pos(k, n(from)) && s.debug_set_pos(f, n(ME)));
        s.tick();
        let p = at(&s, k);
        // The hook sets him where it stands, up to its own step short of him; he walks far less.
        if (p.0 - from.0).abs() + (p.1 - from.1).abs() > 150 {
            let mut out = vec![p];
            loop {
                s.tick();
                let q = at(&s, k);
                if q == *out.last().expect("a point") {
                    return (out, at(&s, f));
                }
                out.push(q);
                assert!(out.len() < 40, "the scene drifted: the drag never ended: {out:?}");
            }
        }
    }
    panic!("the scene drifted: no hook landed");
}

/// The law's points from `p0` to a Fisherman on `o`: a Knight's step of 510, radii 500 and 500, DragMargin 200.
fn law(p0: P, o: P) -> Vec<P> {
    let (vx, vy) = (i64::from(o.0 - p0.0), i64::from(o.1 - p0.1));
    let len = isqrt(vx * vx + vy * vy);
    let aim = (i64::from(p0.0) + vx * (len - 1200) / len, i64::from(p0.1) + vy * (len - 1200) / len);
    let mut out = vec![p0];
    let (mut x, mut y) = (i64::from(p0.0), i64::from(p0.1));
    loop {
        let (dx, dy) = (aim.0 - x, aim.1 - y);
        let r = isqrt(dx * dx + dy * dy);
        if r <= 510 {
            return out;
        }
        (x, y) = (x + dx * 510 / r, y + dy * 510 / r);
        out.push((x as i32, y as i32));
    }
}

/// (1) Plant: hook_aim_follows.
#[test]
fn a_hooked_knight_is_pulled_to_the_point_fixed_at_the_catch() {
    let mut apart = 0;
    for from in [(10300, 13600), (7100, 13300), (11800, 12700), (9000, 13900)] {
        let (got, f) = drag(AIM, from);
        assert_eq!(f, ME, "the scene drifted: the Fisherman moved");
        assert!(got.len() > 4, "the scene drifted: a short drag: {got:?}");
        assert_eq!(got, law(got[0], ME), "client16635_fixed_at_landing from {from:?}");
        apart += usize::from(drag(OLD_AIM, from).0 != got);
    }
    assert!(apart > 0, "vacuous: thrower_each_tick takes the same four tracks");
}

/// The Fisherman's points from the tick his hook takes a red Cannon on `to`, and the point the hook stood on before that tick.
fn pulled(aim: HookDragAim, to: P) -> (Vec<P>, P) {
    let (mut s, f) = battle(aim, LOST, ME);
    let cannon = s.scenario_spawn_now(Team::Red, "Cannon", n(to), None).expect("the Cannon");
    let mut hook: Option<P> = None;
    let mut out = Vec::new();
    for _ in 0..120 {
        if hook.is_none() {
            assert!(s.debug_set_pos(f, n(ME)));
        }
        let top = s.entity(f).expect("him").max_hp;
        assert!(s.debug_set_hp(f, top));
        // His hook is the one shot at the Cannon.
        let flying = s.projectiles().iter().find(|p| p.target == cannon).map(|p| (p.pos.x.div_euclid(K), p.pos.y.div_euclid(K)));
        s.tick();
        if out.is_empty() {
            if let (Some(h), false) = (flying, s.projectiles().iter().any(|p| p.target == cannon)) {
                hook = Some(h);
                out.push(at(&s, f));
            }
        } else {
            let p = at(&s, f);
            if p == *out.last().expect("a point") {
                return (out, hook.expect("the hook's last point"));
            }
            out.push(p);
        }
    }
    panic!("the scene drifted: no pull, or no end to it: {out:?}");
}

/// (1) Plant: hook_aim_follows.
#[test]
fn a_fisherman_is_pulled_to_where_his_hook_took_the_cannon() {
    let mut apart = 0;
    for to in [(10300, 13600), (7100, 13300), (11800, 12700), (9000, 13900)] {
        let (got, h) = pulled(AIM, to);
        // 450 a tick at the hook until he is within his radius and the Cannon's of it.
        let (mut want, (mut x, mut y)) = (vec![ME], (i64::from(ME.0), i64::from(ME.1)));
        loop {
            let (dx, dy) = (i64::from(h.0) - x, i64::from(h.1) - y);
            let gap = isqrt(dx * dx + dy * dy);
            if gap <= 500 + 600 {
                break;
            }
            (x, y) = (x + dx * 450 / gap, y + dy * 450 / gap);
            want.push((x as i32, y as i32));
        }
        assert!(want.len() > 4, "the scene drifted: a short pull: {want:?}");
        assert_eq!(got, want, "client16635_fixed_at_landing to {to:?}, the hook on {h:?}");
        apart += usize::from(pulled(OLD_AIM, to).0 != got);
    }
    assert!(apart > 0, "vacuous: thrower_each_tick takes the same four tracks");
}

/// The target and point on each tick of the moment, and the second Knight.
type Lost = (Vec<(Option<EntityId>, P)>, EntityId);

/// The Fisherman's target and point on L .. L + 5, his first Knight killed by a Zap so that L is the first frame without it: in the
/// wind-up, or with the hook in flight; and the second Knight, in the band all along, farther than the first.
fn loses(lost: SpecialLostTarget, thrown: bool) -> Lost {
    (0..80).find_map(|cast| loses_to_the_zap(lost, thrown, cast)).expect("the scene drifted: no Zap lands in the moment")
}

/// `loses` with the Zap cast before tick `cast`; None when it kills at another moment.
fn loses_to_the_zap(lost: SpecialLostTarget, thrown: bool, cast: usize) -> Option<Lost> {
    let (mut s, f) = battle(AIM, lost, ME);
    let (a_at, b_at) = ((9000, 13300), (10500, 13600));
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(a_at), None).expect("the first Knight");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(b_at), None).expect("the second Knight");
    let mut stood = 0;
    for k in 0..100 {
        if k == cast {
            // In its radius of the first Knight, out of it of the second.
            s.spawn_unit(Team::Blue, "Zap", n((7300, 12300)), None).expect("the Zap");
        }
        assert!(s.debug_set_pos(a, n(a_at)) && s.debug_set_pos(b, n(b_at)) && s.debug_set_hp(a, 1));
        let (flew, was) = (!s.projectiles().is_empty(), at(&s, f));
        s.tick();
        let flies = !s.projectiles().is_empty();
        if s.entity(a).is_none() {
            if if thrown { !(flew && flies) } else { flew || flies || stood < 5 } {
                return None;
            }
            let mut out = Vec::new();
            for k in 0..6 {
                if k > 0 {
                    assert!(s.debug_set_pos(b, n(b_at)));
                    s.tick();
                }
                out.push((s.entity(f).expect("him").target.filter(|t| s.entity(*t).is_some()), at(&s, f)));
            }
            return Some((out, b));
        }
        stood = if at(&s, f) == was && s.entity(f).expect("him").target == Some(a) { stood + 1 } else { 0 };
    }
    None
}

/// (2) Plant: hook_retarget_steps.
#[test]
fn a_target_lost_in_the_wind_up_is_replaced_on_the_next_tick_without_a_step() {
    let (f, b) = loses(LOST, false);
    assert_eq!(f[0].0, None, "L: {f:?}");
    assert!(f[1..].iter().all(|x| x.0 == Some(b)), "client16635_resets_then_takes: the second Knight from L + 1: {f:?}");
    assert!(f.iter().all(|x| x.1 == f[0].1), "client16635_resets_then_takes: he stands: {f:?}");
    let (f, _) = loses(OLD_LOST, false);
    assert_ne!(f[1].1, f[0].1, "takes_at_once: he steps on L + 1: {f:?}");
}

/// (3) Plant: hook_retarget_steps.
#[test]
fn a_target_lost_under_the_flying_hook_leaves_him_a_tick_without_one() {
    let (f, b) = loses(LOST, true);
    assert_eq!((f[0].0, f[1].0), (None, None), "client16635_resets_then_takes: none on L and L + 1: {f:?}");
    assert!(f[2..].iter().all(|x| x.0 == Some(b)), "client16635_resets_then_takes: the second Knight from L + 2: {f:?}");
    assert!(f.iter().all(|x| x.1 == f[0].1), "client16635_resets_then_takes: he stands: {f:?}");
    let (f, _) = loses(OLD_LOST, true);
    assert_ne!(f[1].1, f[0].1, "takes_at_once: he steps on L + 1: {f:?}");
}

/// (4)
#[test]
fn the_ledger_ships_both_arms_and_the_older_tables_play_the_ones_before() {
    assert_eq!(HookDragAim::from_calibration_name("client16635_fixed_at_landing"), Some(AIM));
    assert_eq!(HookDragAim::from_calibration_name("thrower_each_tick"), Some(OLD_AIM));
    assert_eq!(SpecialLostTarget::from_calibration_name("client16635_resets_then_takes"), Some(LOST));
    assert_eq!(SpecialLostTarget::from_calibration_name("takes_at_once"), Some(OLD_LOST));
    let mut c = Calib::shipped();
    assert_eq!((c.hook_drag_aim, c.special_lost_target), (AIM, LOST));
    for (table, on) in [(CardTable::Client160635007Nov03, true), (CardTable::Client172612006, true), (CardTable::Client172612006Dec07, true), (CardTable::Client15535, false), (CardTable::Client160402017Install, false)] {
        c.card_table = table;
        assert_eq!((c.hook_aim_fixed(), c.special_loss_waits()), (on, on), "{table:?}");
    }
}
