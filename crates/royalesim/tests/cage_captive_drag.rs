//! combat.CAGE_CAPTIVE_DRAG = client172612006_pull_centre: how an Evo Goblin Cage moves the troop it holds (state.rs
//! `cage_pass`; card.rs CAGE_PULL_CENTRE_Y, CAGE_HIDE_DISTANCE, CAGE_DRAG_MS).
//!
//! THE LAW, measured on client 17.456 (42 recorded battles, the four captures that reached the cage's point in
//! both records): in the hold before the drag the cage sets no point, so contact moves the captive; then five steps, the
//! n-th (L - 200) x sin(90 x 50 n / 300 degrees, whole) x 50 / 1048 / 300 from where it stands toward the cage's point, L
//! its distance at the capture from the pull centre, the cage's point moved 1,000 down the arena for both sides; then it is
//! put on the point. The 14 steps with no body in contact are exact to the unit: 13 of three bottom-side cages, 1 of a
//! top-side one. Six scenes recorded after it fit on both sides, 30 of 30 steps, 25 of them a top-side cage's: the pull centre
//! is NOT mirrored by side, so a top-side cage drags slower than its bottom-side twin ((4) below pins one capture of each).
//!
//! THE SCENE: a cage on its point, blue's princess towers down, and one red Knight let walk in from 3,700 to its side.
//!
//! WHAT IS PINNED:
//!   1. under the new arm each of the first four drag steps is the law's (computed here), for a blue cage and a red one,
//!      and the captive is on the cage's point on the tick the old arm puts it there;
//!   2. a captive set inside the cage's body in the hold is pushed out of it under the new arm and stands under the old;
//!   3. the arm reads by its ledger name; the shipped value is pinned_fitted_shares;
//!   4. the two recorded captures that are each other's reflection: the same Knight 3,412 in front of a cage on (3500, 18500)
//!      and on (3500, 13500) is dragged by (5, 86) first by the top side's, by (10, -165) by the bottom side's.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test cage_captive_drag`):
//!   * `cage_captive_pinned` -- the new arm pins and drags as the old one does: (1), (2) and (4) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::formation::sin1024;
use royalesim::state::{BattleState, Calib, CageCaptiveDrag};
use royalesim::{EntityId, Team};

const NEW: CageCaptiveDrag = CageCaptiveDrag::Client172612006PullCentre;
const OLD: CageCaptiveDrag = CageCaptiveDrag::PinnedFittedShares;
/// The last step to the first drag step: the hold (its 12 standing ticks, tests/evo_goblin_cage.rs).
const HOLD: usize = 12;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn isqrt(v: i64) -> i64 {
    royalesim::fixed::isqrt(v)
}

fn dist(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (x, y) = (i64::from(a.0 - b.0), i64::from(a.1 - b.1));
    isqrt(x * x + y * y)
}

fn at(s: &BattleState, id: EntityId) -> (i32, i32) {
    let p = s.entity(id).expect("alive").pos;
    (p.x / K, p.y / K)
}

/// `side`'s cage on `cage`, the other side's Knight held 3,700 to its right, then walking in for 40 ticks. `inside`: set
/// that far right of the cage's centre three ticks into the hold. The Knight's points and the index of its last step.
fn capture(arm: CageCaptiveDrag, side: Team, cage: (i32, i32), inside: Option<i32>) -> (Vec<(i32, i32)>, usize) {
    let mut cfg = config();
    cfg.calib.cage_captive_drag = arm;
    under_16635(&mut cfg);
    let (with, without) = (vec!["GoblinCage".to_string(), "Knight".to_string()], vec!["Knight".to_string()]);
    let blue = side == Team::Blue;
    cfg.decks = if blue { [with, without] } else { [without, with] };
    cfg.forms = if blue { [vec![1, 0], Vec::new()] } else { [Vec::new(), vec![1, 0]] };
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.spawn_unit(side, "GoblinCage_EV1", n(cage), None).expect("the cage");
    s.tick();
    let far = (cage.0 + 3700, cage.1);
    let other = if blue { Team::Red } else { Team::Blue };
    let knight = s.scenario_spawn_now(other, "Knight", n(far), None).expect("the Knight");
    for _ in 0..40 {
        assert!(s.debug_set_pos(knight, n(far)));
        s.tick();
    }
    let mut pts = vec![at(&s, knight)];
    let mut last = None;
    for k in 1..=40 {
        s.tick();
        pts.push(at(&s, knight));
        if last.is_none() && k > 1 && pts[k] == pts[k - 1] && pts[k - 1] != pts[k - 2] {
            last = Some(k - 1);
        }
        if let (Some(g), Some(x)) = (last, inside) {
            if k == g + 4 {
                let p = (cage.0 + x, cage.1);
                assert!(s.debug_set_pos(knight, n(p)));
                pts[k] = p;
            }
        }
    }
    (pts, last.expect("the scene drifted: the Knight never stopped"))
}

/// (1) Plant: cage_captive_pinned.
#[test]
fn each_drag_step_is_an_eased_share_of_the_distance_from_the_pull_centre_for_both_sides() {
    for (side, cage) in [(Team::Blue, (9500, 12500)), (Team::Red, (9500, 19500))] {
        let (old, g0) = capture(OLD, side, cage, None);
        let (pts, g) = capture(NEW, side, cage, None);
        assert_eq!((g, pts[g]), (g0, old[g0]), "{side:?}: the capture itself moved");
        let length = dist(pts[g], (cage.0, cage.1 - 1000));
        for k in 1..=4usize {
            let here = pts[g + HOLD + k - 1];
            let angle = (k as i32 * 50) * 100_000 / 300 * 90 / 100_000;
            let step = (length - 200) * i64::from(sin1024(angle)) * 50 / 1048 / 300;
            let left = dist(here, cage);
            let want = (
                here.0 + (i64::from(cage.0 - here.0) * step / left) as i32,
                here.1 + (i64::from(cage.1 - here.1) * step / left) as i32,
            );
            assert_eq!(pts[g + HOLD + k], want, "{side:?}: drag step {k} from {here:?}, length {length}: {pts:?}");
        }
        assert_ne!(pts[g + HOLD + 2], old[g + HOLD + 2], "{side:?}: the scene tells the arms apart");
        assert_eq!((pts[g + 18], old[g + 18]), (cage, cage), "{side:?}: on the point");
    }
}

/// (2) Plant: cage_captive_pinned.
#[test]
fn contact_moves_a_captive_in_the_hold() {
    let cage = (9500, 12500);
    let (pts, g) = capture(NEW, Team::Blue, cage, Some(400));
    assert_eq!(pts[g + 4], (9900, 12500), "set inside the cage's body");
    for k in g + 5..=g + 8 {
        assert_eq!((pts[k].0 - pts[k - 1].0, pts[k].1), (150, 12500), "pushed out at the cap on {k}: {pts:?}");
    }
    let (old, g) = capture(OLD, Team::Blue, cage, Some(400));
    assert!(old[g + 5..=g + 8].iter().all(|p| *p == old[g]), "the old arm pins it on its grab point: {old:?}");
}

/// (3)
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_ledger_ships_it() {
    assert_eq!(CageCaptiveDrag::from_calibration_name("client172612006_pull_centre"), Some(NEW));
    assert_eq!(CageCaptiveDrag::from_calibration_name("pinned_fitted_shares"), Some(OLD));
    assert_eq!(Calib::shipped().cage_captive_drag, NEW);
}

/// A native point, or a step.
type P = (i32, i32);

/// `side`'s cage on `cage` takes the other side's Knight, held on `at_point` until the hold: the point he is taken on (one step on),
/// his next five steps and where he is after the last.
fn drag_from(side: Team, cage: P, at_point: P) -> (P, Vec<P>, P) {
    let mut cfg = config();
    cfg.calib.cage_captive_drag = NEW;
    under_16635(&mut cfg);
    let (with, without) = (vec!["GoblinCage".to_string(), "Knight".to_string()], vec!["Knight".to_string()]);
    let blue = side == Team::Blue;
    cfg.decks = if blue { [with, without] } else { [without, with] };
    cfg.forms = if blue { [vec![1, 0], Vec::new()] } else { [Vec::new(), vec![1, 0]] };
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.spawn_unit(side, "GoblinCage_EV1", n(cage), None).expect("the cage");
    s.tick();
    let other = if blue { Team::Red } else { Team::Blue };
    let knight = s.scenario_spawn_now(other, "Knight", n(at_point), None).expect("the Knight");
    for _ in 0..120 {
        let e = s.entity(knight).expect("the Knight");
        let (top, held) = (e.max_hp, e.stun_ms > 0);
        assert!(s.debug_set_hp(knight, top));
        if held {
            let mut pts = vec![at(&s, knight)];
            for _ in 0..40 {
                s.tick();
                let p = at(&s, knight);
                if p != *pts.last().expect("a point") {
                    pts.push(p);
                }
                if pts.len() == 7 {
                    break;
                }
            }
            return (pts[0], pts.windows(2).take(5).map(|w| (w[1].0 - w[0].0, w[1].1 - w[0].1)).collect(), *pts.last().expect("a point"));
        }
        assert!(s.debug_set_pos(knight, n(at_point)));
        s.tick();
    }
    panic!("the scene drifted: the cage never took the Knight");
}

/// `drag_from` with him taken on `taken`: held one step short of it.
fn recorded(side: Team, cage: P, taken: P) -> (Vec<P>, P) {
    let past = drag_from(side, cage, taken).0;
    let (on, steps, end) = drag_from(side, cage, (2 * taken.0 - past.0, 2 * taken.1 - past.1));
    assert_eq!(on, taken, "the scene drifted: where the cage took him");
    (steps, end)
}

/// (4) Plant: cage_captive_pinned.
#[test]
fn the_top_sides_cage_drags_slower_than_the_bottom_sides_as_recorded() {
    let (top, end) = recorded(Team::Red, (3500, 18500), (3289, 15094));
    assert_eq!(top, [(5, 86), (10, 173), (15, 254), (19, 308), (21, 345)], "the top side's");
    assert_eq!(end, (3500, 18500), "then it is put on the point");
    let (bottom, end) = recorded(Team::Blue, (3500, 13500), (3289, 16905));
    assert_eq!(bottom, [(10, -165), (20, -331), (30, -483), (36, -586), (41, -656)], "the bottom side's");
    assert_eq!(end, (3500, 13500));
}
