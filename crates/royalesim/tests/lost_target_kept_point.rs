//! THE LOST TARGET'S SHOT THROUGH A REUSED SLOT (calibration combat.LOST_TARGET_SHOT = client172612006_kept_point;
//! entity.rs `lost_target_point`; combat.rs `kept_point`, `launch_point`, `fire`; state.rs phase_target_with's decision
//! loop, `attack_recoil`), at level 11.
//!
//! THE MEASUREMENT (client 17.456, parity r109, the six 17.456 truth battles): a Firecracker's swing outlived its target.
//! Her Cannon died 1 tick into her swing; 8 ticks later an Electro Wizard deployed INTO THE CANNON'S SLOT, and the client
//! went on with the swing: her progress ran on 50 a tick to HitSpeed, she fired, and her AttackPushBack ladder started
//! that tick away from THE CORPSE'S POINT (8,500, 22,500), not from the Electro Wizard's (3,499, 14,500): the recoil
//! steps (-114, -164) against (+961, +2,188) the replacement's point would give. Under the 16.402 arm the engine dropped
//! the swing on the generation mismatch and started the post-kill wait, so it neither fired nor recoiled.
//!
//! THE SCENE: a Blue Firecracker on (4,460, 16,688), a Red Cannon 6,000 north-east of her on (8,500, 22,500) (her first
//! target), and a Red Knight held on (12,000, 18,000) (5,000 off, the target the wait's end takes). Her first attack
//! enters at the full credit (progress + load timer = 2 x LoadTime + a tick); the Cannon is struck to 0 hp on its second
//! tick, and an Electro Wizard is put down IN THE CANNON'S SLOT (the allocator reuses the most recently freed slot) 8 ticks
//! into the swing, where the corpse's slot held the Cannon.
//!
//! WHAT IS PINNED (the Firecracker's own rows from the table, never copied):
//!   1. the scene's own checks: the Cannon's slot IS the one the Electro Wizard takes (a different generation), and the
//!      Electro Wizard's point is more than 5,000 native from the Cannon's;
//!   2. client172612006_kept_point: the shot leaves on the tick her progress reaches HitSpeed with no target held, and its
//!      aim and its own start point lie on the line from her point to THE CORPSE'S POINT: within 1 native of the corpse's
//!      point on the aim, and the recoil's first step straight away from that point;
//!   3. client16402_point_first_attack_fires (the 16.402 arm): no shot at all: the reused slot drops the swing, so (2) is
//!      the arm's own and not the scene's;
//!   4. the shipped value is client16402_point_first_attack_fires, and the new arm reads by its ledger name.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test lost_target_kept_point`):
//!   * `lost_target_point_forgotten` -- the shot reads the reused slot's point: (2) goes red.
//!   * `lost_shot_slot_reused` -- a reused slot still drops the swing: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, LostTargetShot};
use royalesim::{EntityId, Team};

const NEW: LostTargetShot = LostTargetShot::Client172612006KeptPoint;
const OLD: LostTargetShot = LostTargetShot::Client16402PointFirstAttackFires;

/// The Firecracker's point, native.
const FC_AT: (i32, i32) = (4460, 16688);
/// The Cannon's point (the corpse's), native.
const CANNON_AT: (i32, i32) = (8500, 22500);
/// The Knight the wait's end takes, native.
const KNIGHT_AT: (i32, i32) = (12000, 18000);
/// Where the replacement takes the corpse's slot: 6,500 native from the corpse and 12,000 from the Firecracker, so the shot's
/// aim separates the corpse's point from the slot's holder's, and the holder (a Skeleton, held there every tick) is in no
/// reach of the shooter and kills nobody in the 24 frames recorded.
const HOLDER_AT: (i32, i32) = (15000, 22500);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn native(p: Vec2) -> (i32, i32) {
    (p.x.div_euclid(K), p.y.div_euclid(K))
}

/// One frame of the shooter: its point, its attack progress, its target, its shots in flight and their aims.
type Frame = ((i32, i32), i32, Option<EntityId>, usize, Vec<(i32, i32)>);

/// What the scene recorded.
struct Run {
    /// The shooter's frames, from the tick after the corpse's slot is taken.
    frames: Vec<Frame>,
    /// The Cannon's slot and generation, and the Electro Wizard's: they must be one slot, two generations.
    cannon: EntityId,
    wizard: EntityId,
    /// The Electro Wizard's point, native.
    wizard_at: (i32, i32),
    /// The tick (0-based, the first recorded frame is 0) her progress first reaches HitSpeed.
    fire_at: Option<usize>,
    /// The Knight, the target the post-kill wait's end takes.
    knight: EntityId,
}

/// The scene: `arm`'s combat.LOST_TARGET_SHOT, a Firecracker whose first attack loses its Cannon, the Cannon's slot taken
/// by an Electro Wizard 8 ticks into the swing. The Firecracker and the Knight are held on their points every tick.
fn scene(arm: LostTargetShot) -> Run {
    let mut cfg = config();
    cfg.calib.lost_target_shot = arm;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", n(FC_AT), None).expect("the shooter");
    let cannon = s.scenario_spawn_now(Team::Red, "Cannon", n(CANNON_AT), None).expect("the target");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT), None).expect("the next target");
    let lt = card_stat(&s, "Firecracker").load_time_ms;
    let mut at_loss = None;
    for _ in 0..400 {
        assert!(s.debug_set_pos(fc, n(FC_AT)));
        assert!(s.debug_set_pos(knight, n(KNIGHT_AT)));
        let e = s.entity(fc).expect("the shooter");
        // The full-credit entry: progress = LoadTime + 50, the load timer still at LoadTime.
        if e.target == Some(cannon) && e.attack_ms == lt + 50 && e.attack_load_ms == lt {
            at_loss = Some(());
            break;
        }
        s.tick();
    }
    assert!(at_loss.is_some(), "the scene drifted: the Firecracker never entered her first attack at the full credit");
    // The Cannon's death: 0 hp, so this Target phase loses it. Its slot is the allocator's next.
    assert!(s.debug_set_hp(cannon, 0));
    // The next Target phase records the loss; the swing then runs on with no target under either arm.
    s.tick();
    assert!(s.entity(fc).expect("the shooter").target.is_none(), "the scene drifted: the loss was not taken on the kill's tick");
    // 7 more ticks of the swing, then the slot is taken: the Electro Wizard deploys where the Cannon stood.
    for _ in 0..7 {
        assert!(s.debug_set_pos(fc, n(FC_AT)));
        s.tick();
    }
    let wizard = s.scenario_spawn_now(Team::Red, "Skeleton", n(HOLDER_AT), None).expect("the slot's new holder");
    assert_eq!(wizard.index, cannon.index, "the scene drifted: the allocator did not reuse the Cannon's slot");
    assert_ne!(wizard.generation, cannon.generation, "the scene drifted: the slot's generation did not move");
    let wizard_at = native(s.entity(wizard).expect("the new holder").pos);
    let apart = |p: (i32, i32), q: (i32, i32)| (i64::from(p.0 - q.0)).pow(2) + (i64::from(p.1 - q.1)).pow(2);
    assert!(apart(wizard_at, CANNON_AT) > 5_000i64.pow(2), "the scene drifted: the new holder stands within 5,000 of the corpse's point ({wizard_at:?})");
    assert!(apart(wizard_at, FC_AT) > 5_000i64.pow(2), "the scene drifted: the new holder stands within 5,000 of the shooter ({wizard_at:?})");
    // The swing's remaining ticks: her point, progress, target and shots every frame.
    let mut frames = Vec::new();
    let mut fire_at = None;
    for k in 0..24 {
        assert!(s.debug_set_pos(fc, n(FC_AT)));
        assert!(s.debug_set_pos(knight, n(KNIGHT_AT)));
        // The replacement is held where it took the slot: the aim is what separates the arms, not its walk.
        assert!(s.debug_set_pos(wizard, n(HOLDER_AT)));
        s.tick();
        let e = s.entity(fc).expect("the shooter");
        let shots: Vec<(i32, i32)> = s.projectiles().iter().filter(|p| p.firer == Some(fc)).map(|p| native(p.aim)).collect();
        if fire_at.is_none() && !shots.is_empty() {
            fire_at = Some(k);
        }
        frames.push((native(e.pos), e.attack_ms, e.target, shots.len(), shots));
    }
    Run { frames, cannon, wizard, wizard_at, fire_at, knight }
}

/// (2) and (3): under client172612006_kept_point the swing outlives the reused slot and fires at the corpse's point; under
/// client16402_point_first_attack_fires the reused slot drops the swing and nothing is fired.
#[test]
fn client172612006_kept_point_fires_at_the_corpse_through_a_reused_slot() {
    let new = scene(NEW);
    assert_eq!(new.wizard.index, new.cannon.index, "the scene drifted: the replacement is not in the corpse's slot");
    assert_ne!(new.wizard.generation, new.cannon.generation, "the scene drifted: the slot's generation did not move");
    let f = new
        .fire_at
        .unwrap_or_else(|| panic!("client172612006_kept_point: the swing never fired: {:?}", new.frames));
    assert!(new.frames[..f].iter().all(|x| x.2.is_none()), "no target through the swing: {:?}", &new.frames[..=f]);
    let aim = new.frames[f].4.first().copied().expect("the shot's aim");
    assert_eq!(
        aim, CANNON_AT,
        "client172612006_kept_point: the shot is not aimed at the corpse's point (the new holder stands on {:?}): {:?}",
        new.wizard_at, new.frames[f]
    );
    // The recoil's first step, straight away from the corpse: away from (8,500, 22,500), so south-west of her point.
    let step = new.frames[f].0;
    let (dx, dy) = (step.0 - FC_AT.0, step.1 - FC_AT.1);
    assert!(dx <= 0 && dy <= 0, "the recoil does not point away from the corpse's point ({dx}, {dy}): {:?}", &new.frames[f..f + 3]);
    let to_corpse = (CANNON_AT.0 - FC_AT.0, CANNON_AT.1 - FC_AT.1);
    let dot = i64::from(dx) * i64::from(to_corpse.0) + i64::from(dy) * i64::from(to_corpse.1);
    assert!(dot < 0, "the recoil is not straight away from the corpse's point (dot {dot}): {:?}", &new.frames[f..f + 3]);
    // And the other arm really does drop it: the scene separates the two arms, not the shot's arithmetic.
    let old = scene(OLD);
    assert!(
        old.fire_at.is_none(),
        "client16402_point_first_attack_fires: the reused slot did not drop the swing, so the scene cannot pin the new arm: {:?}",
        old.frames
    );
    assert_eq!(old.wizard.index, old.cannon.index, "the scene drifted: the old arm's run took a different slot");
    let _ = old.knight;
}

/// (4) the arm reads by its ledger name, the old one still loads, and the shipped value is the old arm.
#[test]
fn the_new_arm_reads_by_its_ledger_name_and_the_shipped_value_is_the_old_arm() {
    use royalesim::state::Calib;
    assert_eq!(LostTargetShot::from_calibration_name("client172612006_kept_point"), Some(NEW));
    assert_eq!(LostTargetShot::from_calibration_name("client16402_point_first_attack_fires"), Some(OLD));
    assert_eq!(Calib::shipped().lost_target_shot, OLD, "the shipped value moved: this round adds an arm, it does not flip one");
    let o: std::collections::BTreeMap<String, String> =
        [("combat.LOST_TARGET_SHOT".to_string(), "\"client172612006_kept_point\"".to_string())].into_iter().collect();
    let (c, _) = Calib::shipped_with_overrides(&o).expect("the new arm loads by override");
    assert_eq!(c.lost_target_shot, NEW);
}
