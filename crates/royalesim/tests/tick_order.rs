//! THE TICK ORDER (calibration match.TICK_ORDER = client16402; lib.rs TICK_PHASES):
//! the order MEASURED on the live 16.402 captures -- every attack update before any
//! unit moves, the move updates one after the other in CREATION order, the per-unit
//! character update (deploy countdown) after the move pass -- and the three
//! transition rules the captures show:
//!
//!   1 -> 2  a unit entering its target's range never steps on the transition tick
//!           (819 ticks: 621 stood still, 198 were only pushed);
//!   2 -> 1  a unit whose target is gone walks the same tick (412 / 413);
//!   4 -> 1  a unit whose deploy time ends stands still that tick (398 / 445) and
//!           takes its first full step the next -- spawn + DeployTime / TICK_MS, where
//!           movement.DEPLOY_TIMING measured it.
//!
//! Plus the creation-order pass (a reused slot does not jump the queue), the
//! dying-unit visibility (movement.DYING_UNIT_VISIBILITY): a troop the buffered
//! damage kills this tick is seen by the movers before it and not by the movers
//! after it (99 : 5 versus 35 : 0 decidable live cases), and a melee kill read a
//! tick late: every unit decides its target before any strike lands, and the strikes
//! land together in Resolve, so a walker holds a target a strike killed through the
//! kill tick, and a unit killed on its own strike tick still strikes.
//!
//! Every number is read from cards.json / calibration.json. The legacy order is
//! run through the same key (`legacy_move_before_attack`) where a test shows the
//! rule discriminates.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant
//! cargo test --test tick_order`):
//!   phase_order            the legacy list forced under the shipped key
//!       -> entering_range_does_not_step_on_the_transition_tick,
//!          a_unit_finishing_its_deploy_stands_still_that_tick_and_steps_on_spawn_plus_deploy_time,
//!          the_phase_trace_is_the_orders_own_list
//!   slot_order_move_pass   the pass back to (spawn tick, slot)
//!       -> the_move_pass_runs_in_creation_order_not_slot_order
mod common;

use royalesim::entity::AttackPhase;
use royalesim::fixed::{milli, Vec2};
use royalesim::state::{BattleConfig, BattleState, Calib, DyingUnitVisibility, PathSearch, PostKillWait, TickOrder};
use royalesim::{EntityId, Team};
use common::*;

fn calib() -> Calib {
    Calib::shipped()
}

fn dt() -> i32 {
    calib().tick_ms
}

fn bare(cfg: BattleConfig) -> BattleState {
    BattleState::new(7, cfg)
}

fn with_calib(f: impl FnOnce(&mut Calib)) -> BattleConfig {
    let mut cfg = config();
    f(&mut cfg.calib);
    cfg
}

fn legacy_config() -> BattleConfig {
    with_calib(|c| c.tick_order = TickOrder::LegacyMoveBeforeAttack)
}

fn assert_shipped_arms() {
    let c = calib();
    assert_eq!(c.tick_order, TickOrder::Client16402, "the shipped order this file pins");
    assert_eq!(c.path_search, PathSearch::Client16402, "the sequential move pass this file pins");
    assert_eq!(c.dying_unit_visibility, DyingUnitVisibility::WholeTick, "the shipped visibility (the 2026-09-28 round 7 flip)");
}

/// Per post-tick frame: (position, attack phase) of `id`, for `n` ticks.
fn track(s: &mut BattleState, id: EntityId, n: u32) -> Vec<(Vec2, AttackPhase)> {
    let mut out = Vec::with_capacity(n as usize);
    for _ in 0..n {
        s.tick();
        let e = s.entity(id).expect("the tracked unit is alive");
        out.push((e.pos, e.attack_phase));
    }
    out
}

// ---------------------------------------------------------------------------
// 1 -> 2: entering range

/// A Blue Knight on Red's half walking +y at the Red left princess tower: the
/// frame it first winds up, and the frames around it.
fn knight_into_tower_range(cfg: BattleConfig) -> (Vec<(Vec2, AttackPhase)>, usize) {
    let mut s = bare(cfg);
    let a = s.arena().clone();
    let tower = a.princess_tower_pos(Team::Red, royalesim::arena::Lane::Left);
    let start = Vec2::new(tower.x, tower.y - milli(5500));
    assert!(a.is_passable_ground(start));
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", start, None).unwrap();
    let frames = track(&mut s, knight, 200);
    let k = frames.iter().position(|(_, ph)| *ph != AttackPhase::Idle).expect("the Knight never wound up on the tower");
    assert!(k >= 3, "vacuous: the Knight was in range from the start (k = {k})");
    assert!(frames[k - 1].0 != frames[k - 2].0, "vacuous: the Knight was not walking the tick before the transition");
    (frames, k)
}

#[test]
fn entering_range_does_not_step_on_the_transition_tick() {
    // Plant: phase_order. Under the measured order the attack update sees the
    // start-of-tick position: the tick the Knight winds up it does not step (621 of
    // the 819 live transition ticks stood still, the rest were only pushed). Under the
    // legacy order it steps into range and winds up in one tick, one frame earlier.
    assert_shipped_arms();
    let (frames, k) = knight_into_tower_range(config());
    assert_eq!(frames[k].1, AttackPhase::Windup);
    assert_eq!(frames[k].0, frames[k - 1].0, "the Knight stepped on the tick it started winding up (frame {k})");
    // and the whole windup is spent standing (a Knight in Windup is held by the pass)
    let load = card_stat(&bare(config()), "Knight").load_time_ms;
    let windup_ticks = ((load + dt() - 1) / dt()) as usize;
    for j in k..(k + windup_ticks - 1).min(frames.len() - 1) {
        assert_eq!(frames[j].0, frames[k].0, "the Knight moved during its windup (frame {j})");
    }
    let (legacy, kl) = knight_into_tower_range(legacy_config());
    assert_eq!(kl + 1, k, "the legacy order winds up one frame earlier (frame {kl} vs {k})");
    assert_ne!(legacy[kl].0, legacy[kl - 1].0, "the legacy order steps into range and winds up on one tick");
    assert_eq!(legacy[kl].0, frames[k].0, "both orders wind up at the same spot; only the tick differs");
}

// ---------------------------------------------------------------------------
// 2 -> 1: the target dies

#[test]
fn a_knight_whose_skeleton_target_dies_walks_the_tick_after_it_is_gone() {
    // The Knight's own hit kills the Skeleton (buffered in Attack, applied in
    // Resolve, despawned in Reap): the Knight stands on the hit tick (still
    // attacking a live target when Path looks) and on the tick the Skeleton is gone
    // Target drops it, Attack runs on in Cooldown and Path walks it -- the 2 -> 1
    // transition and the walk in one tick (412 / 413). The LEGACY order walks one
    // tick later under the shipped attack cycle (its Move pass runs before the
    // Attack that leaves the cycle); the comment on `walks` below says why.
    for mut cfg in [config(), legacy_config()] {
        // combat.POST_KILL_RETARGET_WAIT pinned to none: under the shipped arm,
        // client16402_attack_finish (as under the measured list before it), a Knight waits
        // 6 ticks after its own kill before it walks, its attack progress being past 0 at
        // the kill. This test is about the TICK ORDER; the wait is pinned in
        // tests/test_post_kill_retarget_wait.py (the Knight, under both arms) and
        // tests/test_post_kill_retarget_condition.py (who waits under the shipped arm).
        cfg.calib.post_kill_wait = PostKillWait::None;
        let order = cfg.calib.tick_order;
        let mut s = bare(cfg);
        let knight_card = card_stat(&s, "Knight").clone();
        let skel_card = card_stat(&s, "Skeleton").clone();
        let k_at = t(900, 900);
        let s_at = Vec2::new(k_at.x, k_at.y - knight_card.range - skel_card.collision_radius);
        let knight = s.scenario_spawn_now(Team::Red, "Knight", k_at, None).unwrap();
        // The Skeleton is DEPLOYING through the whole scene (its DeployTime outlasts
        // the Knight's windup), so it stands where it was put: an active Skeleton
        // walks at the Knight and, under the game's contact law, shoves it before the
        // hit lands (the 15.535 Knight's 1200 reach gives it the room to do so).
        s.spawn_unit(Team::Blue, "Skeleton", s_at, None).unwrap();
        s.tick();
        let skel = find_live(&s, Team::Blue, "Skeleton")[0].id;
        assert!(s.debug_set_hp(skel, 1));
        assert!(s.entity(skel).unwrap().deploying && skel_card.deploy_time_ms > knight_card.load_time_ms + 2 * dt(), "scene: the Skeleton must still be deploying when the hit lands");
        assert!(knight_card.damage >= s.entity(skel).unwrap().hp, "data: one Knight hit kills a Skeleton");
        // per post-tick frame: the Knight's (pos, phase) and whether the Skeleton lives;
        // two more frames after the one it is first gone from
        let mut frames: Vec<(Vec2, AttackPhase, bool)> = Vec::new();
        while frames.len() < 60 && !matches!(frames.get(frames.len().wrapping_sub(4)), Some((_, _, false))) {
            s.tick();
            let e = s.entity(knight).unwrap();
            frames.push((e.pos, e.attack_phase, s.entity(skel).is_some()));
        }
        let gone = frames.iter().position(|f| !f.2).expect("the Skeleton never died");
        assert!(gone >= 2 && gone + 3 < frames.len(), "{order:?}: death at frame {gone} of {}", frames.len());
        assert_eq!(frames[gone].1, AttackPhase::Cooldown, "{order:?}: the hit that killed it landed on that tick");
        assert!(frames[..=gone].iter().all(|f| f.0 == frames[0].0), "{order:?}: the Knight moved while it had a live target in range");
        // WHICH TICK IT WALKS ON is the orders' own difference. Under the measured
        // order Attack runs first, drops the dead target and leaves the cycle, and
        // Path walks the unit in the same tick. Under the legacy order Move runs
        // FIRST and reads the phase the previous tick left: under the shipped cycle
        // that phase is still "attacking" on the hit tick (combat.ATTACK_CYCLE =
        // progress_credit has no cooldown STATE -- an attacking unit stands on the
        // hit tick too, Calib::attack_holds), so the legacy order walks one tick
        // later; under the
        // old windup arm its cooldown did not hold and both orders walked together.
        let walks = match (order, s.config().calib.attack_cycle) {
            (royalesim::state::TickOrder::LegacyMoveBeforeAttack, royalesim::state::AttackCycle::ProgressCredit) => gone + 2,
            _ => gone + 1,
        };
        assert!(walks + 1 < frames.len(), "{order:?}: only {} frames after the death", frames.len() - gone);
        assert!(frames[gone + 1..walks].iter().all(|f| f.0 == frames[gone].0), "{order:?}: the Knight walked before frame {walks}");
        assert_ne!(frames[walks].0, frames[gone].0, "{order:?}: the Knight did not walk on frame {walks}, its first tick free of the target");
        assert!(frames[walks].0.y < frames[gone].0.y, "{order:?}: a Red Knight walks -y toward Blue");
    }
}

// ---------------------------------------------------------------------------
// 4 -> 1: the deploy countdown

/// Deploy a Knight by command and record, per post-tick frame from the first it
/// exists in: (tick_count, deploy_ms, pos). Returns (S, D, frames) with S the
/// first frame and D = DeployTime / TICK_MS.
fn deployed_knight(cfg: BattleConfig) -> (u32, u32, Vec<(u32, i32, Vec2)>) {
    let mut s = bare(cfg);
    let d = (card_stat(&s, "Knight").deploy_time_ms / dt()) as u32;
    let at = t(900, 900);
    s.spawn_unit(Team::Blue, "Knight", at, None).unwrap();
    let mut frames = Vec::new();
    let mut id = None;
    for _ in 0..(d + 5) {
        s.tick();
        if id.is_none() {
            id = find_live(&s, Team::Blue, "Knight").first().map(|e| e.id);
        }
        if let Some(id) = id {
            let e = s.entity(id).unwrap();
            frames.push((s.tick_count(), e.deploy_ms, e.pos));
        }
    }
    (frames[0].0, d, frames)
}

#[test]
fn a_unit_finishing_its_deploy_stands_still_that_tick_and_steps_on_spawn_plus_deploy_time() {
    // Plant: phase_order. Both orders take the first full step on frame S + D
    // (movement.DEPLOY_TIMING, spawn-anchored); the measured order shows deploy_ms = 0
    // one frame EARLIER than that step (the 4 -> 1 flip before the first displacement:
    // the countdown runs after the move pass), the legacy order on the same frame.
    assert_shipped_arms();
    let (s0, d, frames) = deployed_knight(config());
    assert!(d >= 2, "data: the Knight's DeployTime is {d} ticks");
    let first_step = frames.iter().position(|f| f.2 != frames[0].2).expect("the Knight never moved");
    assert_eq!(frames[first_step].0, s0 + d, "the first step is on frame spawn + DeployTime / TICK_MS");
    let flip = frames.iter().position(|f| f.1 == 0).expect("deploy_ms never reached 0");
    assert_eq!(frames[flip].0, s0 + d - 1, "the countdown ends one frame before the first step (after the move pass)");
    assert_eq!(frames[flip].2, frames[0].2, "the Knight stood still on the frame its deploy ended");
    assert_eq!(frames[0].1, card_stat(&bare(config()), "Knight").deploy_time_ms - dt(), "the spawn tick's own countdown already ran");
    // the first step is a full-length one: the Knight's per-tick speed (less the
    // per-axis truncation of the step law, under two native units), heading +y
    let step = frames[first_step].2.sub(frames[first_step - 1].2);
    let speed = card_stat(&bare(config()), "Knight").move_speed() * calib().speed_to_subtiles_per_tick;
    let len = royalesim::fixed::isqrt(step.len2()) as i32;
    assert!(step.y > 0 && len <= speed && len >= speed - 2 * royalesim::fixed::SUBTILE_PER_MILLITILE, "first step {step:?} (len {len}) vs speed {speed}");

    let (s1, d1, legacy) = deployed_knight(legacy_config());
    assert_eq!(d1, d);
    let first_step = legacy.iter().position(|f| f.2 != legacy[0].2).expect("the Knight never moved");
    assert_eq!(legacy[first_step].0, s1 + d, "the legacy order steps on the same frame");
    let flip = legacy.iter().position(|f| f.1 == 0).unwrap();
    assert_eq!(legacy[flip].0, s1 + d, "the legacy order flips and steps on one frame");
    assert_eq!(legacy[0].1, card_stat(&bare(config()), "Knight").deploy_time_ms, "the legacy order counted nothing on the spawn tick");
}

// ---------------------------------------------------------------------------
// the phase trace

#[test]
fn the_phase_trace_is_the_orders_own_list() {
    // Plant: phase_order (the trace shows the legacy list under the shipped key).
    for cfg in [config(), legacy_config()] {
        let want = expected_phases(&cfg.calib);
        let mut s = bare(cfg);
        s.set_phase_trace(true);
        s.tick();
        assert_eq!(s.phase_trace().unwrap(), want.as_slice());
    }
    assert_ne!(expected_phases(&config().calib), expected_phases(&legacy_config().calib));
}

// ---------------------------------------------------------------------------
// creation order

/// Two overlapping Blue Skeletons X then Y walking at the Red tower, after `free`
/// slots below them were freed in that order (X reuses the last freed one). The
/// positions of (X, Y) after 12 ticks.
fn skeleton_pair_after_freeing(free: usize) -> (Vec2, Vec2) {
    let mut s = bare(config());
    let r = card_stat(&s, "Skeleton").collision_radius;
    let back = t(900, 300);
    let mut fillers = Vec::new();
    for k in 0..free {
        fillers.push(s.scenario_spawn_now(Team::Blue, "Knight", Vec2::new(back.x + (k as i32) * 2 * r, back.y), None).unwrap());
    }
    for f in &fillers {
        assert!(s.debug_set_hp(*f, 0));
        s.tick();
        assert!(s.entity(*f).is_none(), "the filler died");
    }
    for _ in 0..(2 - free) {
        s.tick(); // the same tick count either way
    }
    let x0 = t(900, 900);
    let x = s.scenario_spawn_now(Team::Blue, "Skeleton", Vec2::new(x0.x - r * 6 / 10, x0.y), None).unwrap();
    let y = s.scenario_spawn_now(Team::Blue, "Skeleton", Vec2::new(x0.x + r * 6 / 10, x0.y + r * 3 / 10), None).unwrap();
    if free == 2 {
        assert!(x.index > y.index, "vacuous: X did not take the later-freed higher slot ({:?} vs {:?})", x, y);
    } else {
        assert!(x.index < y.index);
    }
    for _ in 0..12 {
        s.tick();
    }
    (s.entity(x).unwrap().pos, s.entity(y).unwrap().pos)
}

#[test]
fn the_move_pass_runs_in_creation_order_not_slot_order() {
    // Plant: slot_order_move_pass. X is created before Y in both runs; in one of
    // them X reuses a freed slot ABOVE Y's. The sequential pass (unit i sees units
    // before it already moved) must give the same positions either way.
    assert_shipped_arms();
    let (xa, ya) = skeleton_pair_after_freeing(0);
    let (xb, yb) = skeleton_pair_after_freeing(2);
    assert_ne!(xa, ya, "vacuous: the pair did not separate");
    assert_eq!(xa, xb, "X's walk depends on which slot it got");
    assert_eq!(ya, yb, "Y's walk depends on which slot X got");
}

#[test]
fn a_reloaded_battle_keeps_the_creation_order() {
    // creation_seq is state: a snapshot taken after a slot reuse resumes the same
    // pass order (the hash sequence matches for 30 ticks).
    let mut s = bare(config());
    let r = card_stat(&s, "Skeleton").collision_radius;
    let fillers: Vec<EntityId> = (0..2).map(|k| s.scenario_spawn_now(Team::Blue, "Knight", Vec2::new(t(900, 300).x + k * 2 * r, t(900, 300).y), None).unwrap()).collect();
    for f in fillers {
        assert!(s.debug_set_hp(f, 0));
        s.tick();
    }
    let x0 = t(900, 900);
    let x = s.scenario_spawn_now(Team::Blue, "Skeleton", Vec2::new(x0.x - r * 6 / 10, x0.y), None).unwrap();
    let y = s.scenario_spawn_now(Team::Blue, "Skeleton", Vec2::new(x0.x + r * 6 / 10, x0.y + r * 3 / 10), None).unwrap();
    assert!(x.index > y.index, "vacuous: no slot reuse");
    s.tick();
    let blob = s.save();
    let mut l = BattleState::load(&blob).expect("format 12 loads");
    assert_eq!(l.state_hash(), s.state_hash());
    for k in 0..30 {
        s.tick();
        l.tick();
        assert_eq!(s.state_hash(), l.state_hash(), "diverged {k} ticks after the reload");
    }
}

// ---------------------------------------------------------------------------
// dying-unit visibility

/// Three Blue Skeletons S1, S2, S3 (created in that order) held every tick at
/// spots a Knight's range away from a Red Knight, S2 dead ahead of it and S1 / S3
/// overlapping S2 from either side; the Knight's first hit lands on S2 at tick T.
/// Returns the positions of (S1, S3) after tick T, and whether S2 was gone by
/// then, with S2's hp forced to `s2_hp` before every tick (a Knight's hit kills
/// a Skeleton at any level, so the surviving run needs a padded one).
fn crowd_around_a_landing_hit(cfg: BattleConfig, s2_hp: i32) -> ((Vec2, Vec2), bool, u32) {
    let mut s = bare(cfg);
    let knight_card = card_stat(&s, "Knight").clone();
    let r = card_stat(&s, "Skeleton").collision_radius;
    let k_at = t(900, 900);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", k_at, None).unwrap();
    let ahead = knight_card.range + r; // edge of the Knight's range
    let spots = |k: Vec2| [Vec2::new(k.x - r * 12 / 10, k.y - ahead), Vec2::new(k.x, k.y - ahead), Vec2::new(k.x + r * 12 / 10, k.y - ahead)];
    let sp = spots(k_at);
    let s1 = s.scenario_spawn_now(Team::Blue, "Skeleton", sp[0], None).unwrap();
    let s2 = s.scenario_spawn_now(Team::Blue, "Skeleton", sp[1], None).unwrap();
    let s3 = s.scenario_spawn_now(Team::Blue, "Skeleton", sp[2], None).unwrap();
    // overlaps: S1-S2 and S2-S3 by 0.8 r, S1-S3 none (2.4 r apart)
    assert!(sp[0].dist2(sp[1]) < (2 * r as i64) * (2 * r as i64) && sp[0].dist2(sp[2]) > (2 * r as i64) * (2 * r as i64));
    let hold = |s: &mut BattleState| {
        let k = s.entity(knight).unwrap().pos;
        let sp = spots(k);
        for (id, p) in [(s1, sp[0]), (s2, sp[1]), (s3, sp[2])] {
            assert!(s.debug_set_pos(id, p));
        }
    };
    // T: the tick the Knight's windup on S2 completes
    let mut t_fire = None;
    for k in 0..40u32 {
        hold(&mut s);
        assert!(s.debug_set_hp(s2, s2_hp)); // nothing but the kill reads it
        let before = s.entity(knight).unwrap();
        if k > 0 {
            assert_eq!(before.target, Some(s2), "the Knight's target is S2 (tick {k})");
        }
        let was_windup = before.attack_phase == AttackPhase::Windup;
        s.tick();
        let after = s.entity(knight).unwrap().attack_phase;
        if was_windup && after == AttackPhase::Cooldown {
            t_fire = Some(k);
            break;
        }
    }
    let t_fire = t_fire.expect("the Knight never fired");
    let gone = s.entity(s2).is_none();
    ((s.entity(s1).unwrap().pos, s.entity(s3).unwrap().pos), gone, t_fire)
}

#[test]
fn a_unit_dying_this_tick_is_seen_by_earlier_movers_and_not_by_later_ones() {
    // movement.DYING_UNIT_VISIBILITY. Two runs identical up to the hit tick except
    // S2's hp: at 1 the Knight's hit dooms it. S1 (before S2 in creation order) is
    // pushed by S2 in both runs; S3 (after it) is pushed by S2 only when it lives.
    // Under `whole_tick` S3 is pushed in both. The creation-order law runs under its arm BY NAME: whole_tick ships
    // since the 2026-09-28 round 7 flip.
    assert_shipped_arms();
    let sturdy = 100 * card_stat(&bare(config()), "Knight").damage;
    let order = with_calib(|c| c.dying_unit_visibility = DyingUnitVisibility::CreationOrderBeforeVictim);
    let ((s1_live, s3_live), gone_live, t_live) = crowd_around_a_landing_hit(order.clone(), sturdy);
    let ((s1_dead, s3_dead), gone_dead, t_dead) = crowd_around_a_landing_hit(order, 1);
    assert!(!gone_live && gone_dead, "vacuous: S2 must survive the hit when padded and die at 1 hp");
    assert_eq!(t_live, t_dead, "the two runs fire on the same tick");
    assert_eq!(s1_live, s1_dead, "S1, before the victim in creation order, still saw it");
    assert_ne!(s3_live, s3_dead, "S3, after the victim in creation order, was still pushed by it");
    let whole = with_calib(|c| c.dying_unit_visibility = DyingUnitVisibility::WholeTick);
    let ((w1_live, w3_live), _, _) = crowd_around_a_landing_hit(whole.clone(), sturdy);
    let ((w1_dead, w3_dead), gone, _) = crowd_around_a_landing_hit(whole, 1);
    assert!(gone);
    assert_eq!(w1_live, w1_dead);
    assert_eq!(w3_live, w3_dead, "under whole_tick every mover sees the dying unit");
    assert_eq!(s3_live, w3_live, "the live run is the same under both candidates");
}

/// A Red Knight; a Blue Skeleton S2 held at a Skeleton's range from it, so both attack; a Blue Skeleton W held
/// 2.4 radii behind S2 on the same line, walking at the Knight with S2 inside its look circle every tick. S2's hp
/// is forced to `s2_hp` before every tick. Returns W's avoidance offset after each tick, up to and including the
/// tick the Knight's first hit lands on S2 (the last entry), and whether S2 was gone by then.
fn walker_behind_a_melee_kill(cfg: BattleConfig, s2_hp: i32) -> (Vec<i32>, bool) {
    let mut s = bare(cfg);
    let skel = card_stat(&s, "Skeleton").clone();
    let r = skel.collision_radius;
    let knight = s.scenario_spawn_now(Team::Red, "Knight", t(900, 900), None).unwrap();
    let ahead = skel.range + r;
    let spots = |k: Vec2| (Vec2::new(k.x, k.y - ahead), Vec2::new(k.x, k.y - ahead - r * 24 / 10));
    let (s2_at, w_at) = spots(s.entity(knight).unwrap().pos);
    let s2 = s.scenario_spawn_now(Team::Blue, "Skeleton", s2_at, None).unwrap();
    let w = s.scenario_spawn_now(Team::Blue, "Skeleton", w_at, None).unwrap();
    let mut offsets = Vec::new();
    for k in 0..40u32 {
        let (s2_at, w_at) = spots(s.entity(knight).unwrap().pos);
        assert!(s.debug_set_pos(s2, s2_at) && s.debug_set_pos(w, w_at));
        assert!(s.debug_set_hp(s2, s2_hp)); // nothing but the kill reads it
        let before = s.entity(knight).unwrap();
        if k > 0 {
            assert_eq!(before.target, Some(s2), "the Knight's target is S2 (tick {k})");
        }
        let was_windup = before.attack_phase == AttackPhase::Windup;
        s.tick();
        offsets.push(s.entity(w).expect("W lives").avoid_offset);
        if was_windup && s.entity(knight).unwrap().attack_phase == AttackPhase::Cooldown {
            return (offsets, s.entity(s2).is_none());
        }
    }
    panic!("the Knight never fired");
}

#[test]
fn a_troop_killed_before_the_move_pass_stays_a_moving_blocker_under_whole_tick() {
    // movement.DYING_UNIT_VISIBILITY = whole_tick (parity's item 59, from sweep-SkeletonArmy t252). S2, attacking, is a
    // MOVING blocker with its heading zeroed in W's look circle, so W's running offset only decays, and on the tick the
    // Knight's melee hit kills it the offset decays as before: the dying troop is met as it was. (Client 15.535.29 met it
    // as a STATIC obstacle there, the offset refreshed by 20: client_doomed_static, removed in RoyaleSim 0.1.62.)
    assert_shipped_arms();
    let sturdy = 100 * card_stat(&bare(config()), "Knight").damage;
    let whole = with_calib(|c| c.dying_unit_visibility = DyingUnitVisibility::WholeTick);
    let (whole_live, gone_live) = walker_behind_a_melee_kill(whole.clone(), sturdy);
    let (whole_dead, gone_dead) = walker_behind_a_melee_kill(whole, 1);
    assert!(!gone_live && gone_dead, "vacuous: S2 must survive the hit when padded and die at 1 hp");
    let n = whole_dead.len();
    assert!(n >= 3 && whole_live.len() == n, "the two runs fire on one tick");
    let before = whole_dead[n - 2];
    assert!(before.abs() >= 20, "vacuous: W carries no running offset into the kill tick ({before})");
    assert_eq!(whole_dead[n - 1].abs(), before.abs() - 10, "whole_tick: a moving blocker leaves the offset to decay");
}

// ---------------------------------------------------------------------------
// a melee kill, read a tick late

const KILL_DECK: [&str; 8] = ["Knight", "Archers", "Giant", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];

/// The kill scenes: Knights on Blue's half, out of every tower's reach, at level 11, past the deploy lockout. A Red
/// Knight of 100 hitpoints is the victim; a Blue Knight 1,500 short of it kills it with its first blow.
fn kill_battle() -> BattleState {
    let mut cfg = config();
    cfg.decks = [KILL_DECK.iter().map(|c| c.to_string()).collect(), KILL_DECK.iter().map(|c| c.to_string()).collect()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s
}

fn kill_knight(s: &mut BattleState, team: Team, p: (i32, i32), hp: Option<i32>) -> EntityId {
    s.scenario_spawn_now(team, "Knight", Vec2::new(milli(p.0), milli(p.1)), hp).expect("a Knight")
}

/// Tick until `v` is gone.
fn tick_until_gone(s: &mut BattleState, v: EntityId, max: u32) {
    for _ in 0..max {
        s.tick();
        if s.entity(v).is_none() {
            return;
        }
    }
    panic!("the scene drifted: the victim stood {max} ticks");
}

#[test]
fn a_walker_reads_a_melee_kill_a_tick_late() {
    // The striker created before the walker: the walker decided on the kill tick before the strike landed, so it still
    // holds the victim as the tick ends. (Client 15.535.29 read such a kill on the kill tick, 11 of 11: its sequential
    // order, match.TICK_ORDER = client_sequential_strike, removed in RoyaleSim 0.1.62; the 16.402 corpus a frame late,
    // 104 of 112.)
    assert_shipped_arms();
    let mut s = kill_battle();
    kill_knight(&mut s, Team::Blue, (9000, 12100), None);
    let w = kill_knight(&mut s, Team::Blue, (9000, 9000), None);
    let v = kill_knight(&mut s, Team::Red, (9000, 13600), Some(100));
    tick_until_gone(&mut s, v, 80);
    assert_eq!(s.entity(w).expect("the walker").target, Some(v), "the kill reaches the walker a tick late");
}

#[test]
fn a_unit_killed_on_its_own_strike_tick_still_strikes() {
    // Blue's Knight created first, both Knights in reach of each other from their first tick, so both blows fall on one
    // tick and Blue's kills: the Red Knight's lands too (3 of 3 on the 16.402 corpus).
    assert_shipped_arms();
    let mut s = kill_battle();
    let k = kill_knight(&mut s, Team::Blue, (9000, 12100), None);
    let v = kill_knight(&mut s, Team::Red, (9000, 13600), Some(100));
    tick_until_gone(&mut s, v, 80);
    let e = s.entity(k).expect("Blue's Knight");
    assert!(e.hp < e.max_hp, "the Red Knight killed on its own strike tick did not strike: Blue's Knight at {} of {}", e.hp, e.max_hp);
}

#[test]
fn every_candidate_runs_the_scripted_battle_deterministically_and_the_orders_differ() {
    let scripted = |f: fn(&mut Calib)| {
        let mut cfg = scripted_config();
        f(&mut cfg.calib);
        cfg
    };
    let shipped = scripted(|_| {});
    let legacy = scripted(|c| c.tick_order = TickOrder::LegacyMoveBeforeAttack);
    let whole = scripted(|c| c.dying_unit_visibility = DyingUnitVisibility::WholeTick);
    // The crowd invariant is asserted on the SHIPPED order only. Its limits are the
    // live corpus' own overlap runs with margin (tests/common CLIENT16402_TOLERANCE),
    // measured under the shipped tick order and contact law; the other two arms here
    // are refuted foils, and holding a foil to a bound measured on the arm that
    // replaced it says nothing about either. They are still run, and still checked for
    // determinism and for being a different battle -- which is what this test is for.
    // (Measured 2026-09-22: the shipped order's worst >100 % overlap run is 56 ticks
    // against the limit of 60, unmoved by formation.GROUND_DEPLOY_POINT; the legacy
    // order's is 55 without that key and 68 with it, a 3600-tick battle diverging from
    // a one-native-unit change to where a Skeleton Army lands.)
    for (cfg, invariants) in [(shipped.clone(), true), (legacy.clone(), false), (whole.clone(), false)] {
        let a = run_scripted_with(cfg.clone(), 0xC1A5, invariants, None);
        let b = run_scripted_with(cfg, 0xC1A5, false, None);
        assert!(a.hashes.len() > 1000);
        assert_eq!(a.hashes, b.hashes);
        assert!(a.final_state.is_done());
    }
    // the two orders are different battles, compared TICK BY TICK rather than at the end:
    // two battles can converge on the same final hash having taken different routes, and an
    // end-state comparison would call that "the same battle" and stop watching.
    let a = run_scripted_with(shipped, 0xC1A5, false, None);
    let b = run_scripted_with(legacy, 0xC1A5, false, None);
    assert!(
        a.hashes.iter().zip(&b.hashes).any(|(x, y)| x != y),
        "the legacy order ran the same battle as the measured one, tick for tick"
    );

    // THE TWO VISIBILITIES ARE ASKED ON THE BUILT CROWD, NOT ON THE SCRIPTED BATTLE.
    // `dying_unit_visibility` only shows when something dies while another unit is resolving
    // in the same tick, and whether the scripted battle contains such a moment is luck: with
    // the opening deploy lockout in place it does not, and the two arms run bit-identical for
    // all 3601 ticks. That was measured, not assumed --
    //
    //     lockout 0,  either retarget arm : first divergence at tick 970
    //     lockout 90, either retarget arm : never diverge
    //
    // -- so the lockout hid it and the retarget rule had nothing to do with it. The built
    // crowd kills fifteen skeletons under a Giant and separates the arms at tick 75, the same
    // tick at 200, 400 and 800 ticks of run.
    let vis = |v| {
        let mut c = config();
        c.calib.dying_unit_visibility = v;
        c
    };
    let x = common::run_crowd_full(vis(DyingUnitVisibility::CreationOrderBeforeVictim), 200);
    let y = common::run_crowd_full(vis(DyingUnitVisibility::WholeTick), 200);
    assert!(
        x.hashes.iter().zip(&y.hashes).any(|(p, q)| p != q),
        "whole_tick ran the same battle as creation_order_before_victim, so this arm is          unobservable in the scenario and the comparison is watching nothing"
    );
}
