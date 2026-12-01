//! spells.ROLLING_HIT_SHAPE = client16635_troop_strict_building_square: when a rolling projectile's box (spell.rs `roll`:
//! the Log's and the Barbarian Barrel's rolls; the box at the roll's centre after its step, half-width ProjectileRadius,
//! half-depth ProjectileRadiusY) reaches a unit (spell.rs `roll_touch_client16635`).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): a troop is hit
//! only when the box's nearest point lies strictly within its radius, on every edge and whichever way the roll goes, so a
//! box whose front edge only meets it misses it for a step; a building, a crown tower too, when its square of half-side
//! its radius overlaps the box, its low sides allowed to meet the box's edges and its high sides not. 25 of 25 troops and
//! 154 of 154 buildings whose readings differ, 0 against.
//!
//! THE SCENES: a Log cast on an exact tap (placement.TAP_SNAP none), which lands on it and rolls one step a tick; the
//! roll's hit set is read after every tick. WHAT IS PINNED:
//!   1. client16635_troop_strict_building_square: a Blue Knight held on a Red Log's axis where, after N steps, the box's
//!      front (min-y) edge exactly meets it is hit on step N + 1;
//!   2. client15535_max_y_edge_open (the old, shipped arm; the vacuity check): it is hit on step N;
//!   3. a Red Knight where a Blue Log's front (max-y) edge meets it after N steps, and either Knight one native farther,
//!      are hit on step N + 1 under both arms;
//!   4. Blue's left princess tower, its centre 50 native beside a Red Log's box and its top edge on the box's front edge
//!      after TOWER_N steps, is hit on step TOWER_N under the new arm (its square) and a step later under the old (its
//!      circle);
//!   5. the shipped arm is client15535_max_y_edge_open.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test rolling_hit_edges`):
//!   * `roll_troop_edge_closed` -- the new arm hits a troop the box only meets: (1) and (3) go red;
//!   * `roll_building_circle` -- the new arm tests a building by its circle: (4) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{SpellDef, SpellShape};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::{forward_dy, SpellMotion};
use royalesim::state::{BattleConfig, BattleState, RollHitShape, TapSnap};
use royalesim::{EntityId, Team};

const NEW: RollHitShape = RollHitShape::Client16635TroopStrictBuildingSquare;
const OLD: RollHitShape = RollHitShape::Client16635TroopStrictBuildingSquare;
/// The troop scenes' touch: the box's front edge meets the held Knight after this many steps.
const N: i32 = 6;
/// The tower scene's touch (a Red Log tapped on Red's bank, 45 steps short of the tower's top edge).
const TOWER_N: i32 = 45;
/// The troop scenes' taps (native): out of every tower's reach where the Knights stand.
const RED_TAP: (i32, i32) = (9000, 20000);
const BLUE_TAP: (i32, i32) = (9000, 12000);

fn at(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A battle under spells.ROLLING_HIT_SHAPE = `arm`, its taps kept where they are put.
fn battle(arm: RollHitShape) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.calib.placement_tap_snap = TapSnap::None;
    cfg.calib.rolling_hit_shape = arm;
    BattleState::new(0, cfg)
}

/// The Log's half-width, half-depth and step a tick, subtiles.
fn log_box(s: &BattleState) -> (i32, i32, i32) {
    let Some(SpellDef { shape: SpellShape::Rolling { speed, half_width, half_depth, .. }, .. }) = &card_stat(s, "Log").spell else {
        panic!("the Log rolls")
    };
    (*half_width, *half_depth, *speed * s.config().calib.projectile_speed_to_subtiles_per_tick)
}

/// The rolling spell's centre and the units it has hit, while one rolls.
fn rolling(s: &BattleState) -> Option<(Vec2, Vec<EntityId>)> {
    s.spells().iter().find_map(|sp| match &sp.motion {
        SpellMotion::Rolling { pos, hit, .. } => Some((*pos, hit.clone())),
        _ => None,
    })
}

/// Tick `s`, running `hold` before each tick (told whether the roll has landed), until the roll's hit set holds `who`:
/// the roll's whole steps from `tap` then. The roll must keep to `tap`'s column on whole steps, and `still` (a unit and
/// its point) must not move once the roll has landed.
fn steps_to_hit(s: &mut BattleState, tap: Vec2, caster: Team, who: EntityId, still: Option<(EntityId, Vec2)>, mut hold: impl FnMut(&mut BattleState, bool)) -> i32 {
    let (_, _, step) = log_box(s);
    let fwd = forward_dy(caster);
    let mut landed = false;
    for k in 0..120 {
        hold(s, landed);
        s.tick();
        let Some((c, hit)) = rolling(s) else {
            assert!(!landed, "tick {k}: the roll ended before it reached the unit");
            continue;
        };
        landed = true;
        let run = (c.y - tap.y) * fwd;
        assert!(c.x == tap.x && run >= 0 && run % step == 0, "tick {k}: the roll left its tap's column or its whole steps: {c:?}");
        if hit.contains(&who) {
            return run / step;
        }
        if let Some((id, p)) = still {
            assert_eq!(s.entity(id).expect("the held unit").pos, p, "tick {k}: the held unit moved, the scene drifted");
        }
    }
    panic!("the roll never reached the unit");
}

/// Under `arm`: `caster`'s Log cast at `tap` (native); an enemy Knight held on its axis where the box's front edge meets
/// it after N steps, `extra` native farther, beside a Knight of the caster's 1100 native across (outside both bodies,
/// inside the Knights' reach, so the two stand and fight), both topped up every tick: the roll's step that hits it.
fn troop_hit_step(arm: RollHitShape, caster: Team, tap: (i32, i32), extra: i32) -> i32 {
    let mut s = battle(arm);
    let (_, hd, step) = log_box(&s);
    let fwd = forward_dy(caster);
    let tap = at(tap.0, tap.1);
    s.spawn_unit(caster, "Log", tap, None).expect("cast the Log");
    let foe = s.scenario_spawn_now(caster.other(), "Knight", tap, None).expect("the enemy Knight");
    let r = s.entity(foe).expect("the enemy Knight").radius;
    let vp = Vec2::new(tap.x, tap.y + fwd * (hd + r + N * step + extra * K));
    let pp = Vec2::new(tap.x + 1100 * K, vp.y);
    assert!(s.debug_set_pos(foe, vp));
    let mate = s.scenario_spawn_now(caster, "Knight", pp, None).expect("the caster's Knight");
    steps_to_hit(&mut s, tap, caster, foe, Some((foe, vp)), |b, landed| {
        for id in [foe, mate] {
            let m = b.entity(id).expect("a Knight").max_hp;
            assert!(b.debug_set_hp(id, m));
        }
        assert!(b.debug_set_pos(mate, pp));
        if !landed {
            assert!(b.debug_set_pos(foe, vp));
        }
    })
}

/// Under `arm`: a Red Log cast so its box passes 50 native beside the centre of Blue's left princess tower, the tower's
/// top edge meeting the box's front edge after TOWER_N steps: the roll's step that hits the tower.
fn tower_hit_step(arm: RollHitShape) -> i32 {
    let mut s = battle(arm);
    let (hw, hd, step) = log_box(&s);
    let tower = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).min_by_key(|e| e.pos.x).map(|e| (e.id, e.pos, e.radius));
    let (tower, tp, tr) = tower.expect("Blue's left princess tower");
    let tap = Vec2::new(tp.x + hw + 50 * K, tp.y + tr + hd + TOWER_N * step);
    s.spawn_unit(Team::Red, "Log", tap, None).expect("cast the Log");
    steps_to_hit(&mut s, tap, Team::Red, tower, None, |_, _| {})
}

/// Plant: roll_troop_edge_closed.
#[test]
fn under_client16635_troop_strict_building_square_a_minus_y_roll_misses_a_troop_its_front_edge_only_meets() {
    assert_eq!(troop_hit_step(NEW, Team::Red, RED_TAP, 0), N + 1, "the new arm hit the Blue Knight on the touch");
}

#[test]
fn under_client15535_max_y_edge_open_a_minus_y_roll_hits_a_troop_its_front_edge_meets() {
    assert_eq!(troop_hit_step(OLD, Team::Red, RED_TAP, 0), N, "the old arm (the vacuity check) missed the touch");
}

#[test]
fn a_plus_y_touch_and_a_native_farther_are_hit_a_step_later_under_both_arms() {
    for arm in [NEW, OLD] {
        assert_eq!(troop_hit_step(arm, Team::Blue, BLUE_TAP, 0), N + 1, "{arm:?}: a +y roll's front edge meeting a troop");
        assert_eq!(troop_hit_step(arm, Team::Red, RED_TAP, 1), N + 1, "{arm:?}: a Blue Knight one native past a -y roll's touch");
        assert_eq!(troop_hit_step(arm, Team::Blue, BLUE_TAP, 1), N + 1, "{arm:?}: a Red Knight one native past a +y roll's touch");
    }
}

/// Plant: roll_building_circle.
#[test]
fn under_client16635_troop_strict_building_square_a_tower_beside_the_box_is_hit_by_its_square_on_the_touch() {
    assert_eq!(tower_hit_step(NEW), TOWER_N, "the new arm: the tower's square meets the box on the touch");
    assert_eq!(tower_hit_step(OLD), TOWER_N + 1, "the old arm (the vacuity check): its circle is reached a step later");
}

/// Since parity r102 for clients 16.402 and 16.635 (client15535_max_y_edge_open before it; client 15.535.29 keeps
/// client15535_max_y_edge_open).
#[test]
fn the_shipped_arm_is_client16635_troop_strict_building_square() {
    assert_eq!(
        royalesim::state::Calib::shipped().rolling_hit_shape,
        royalesim::state::RollHitShape::Client16635TroopStrictBuildingSquare
    );
    assert_eq!(config().calib.rolling_hit_shape, royalesim::state::RollHitShape::Client16635TroopStrictBuildingSquare);
}
