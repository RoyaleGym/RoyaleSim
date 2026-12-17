//! THE EVO SKELETON BARREL (card.rs `BarrelDef`; state.rs `barrel_pass`, `phase_reap`'s death bomb), against client
//! 15.535.29 at level 11.
//!
//! THE MEASUREMENTS (sp-form-SkeletonBalloon-evo-s0):
//!   - the third play of an evolved Skeleton Barrel entry is the form (DarkElixirCost 2); it has 665 hitpoints (260 at
//!     level 1);
//!   - a hit took it from 665 to 448 (under 75 %) on t974, and its first seven Skeletons appeared on t987;
//!   - it was gone on t1033, and its next seven appeared on t1045;
//!   - each seven in a ring about 1,480 from a point beside the barrel.
//!
//! Read off the table, not measured: the drop points' offsets ((-350, 450) and (350, 0) in the owner's frame) and the
//! drops' blow (no enemy stood under either).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_skeleton_barrel`):
//!   - evo_blow_a_tick_late -> `its_drops_blow_lands_on_the_tick_their_skeletons_appear` red.
//!   - barrel_drop_never -> `under_75_percent_it_drops_seven_skeletons_13_ticks_on` red.
//!   - barrel_point_before_move -> `under_client15535_after_move_the_drop_falls_a_step_further` red.
//!   - evo_barrel_drop_on_fuse -> `under_client16402_tick_later_both_drops_land_a_tick_later` red.
//!   - barrel_offset_x_turned -> `under_client16635_x_as_written_a_red_barrels_drops_keep_their_x` red.
//!   - area_spawn_facing_256 -> `under_client16635_unit_forward_an_evo_barrel_drops_skeletons_are_born_facing_forward_at_length_1`
//!     red.
//!   - barrel_extra_never_at_death -> `under_client16635_with_death_drop_a_barrel_killed_above_its_line_drops_both_containers`
//!     red.
//!
//! spawner.EVO_BARREL_DROP_TICK = client16402_tick_later (client 16.402, sp-form-SkeletonBalloon-evo-s0 on 160402017: t974 ->
//! t988, t1033 -> t1046): both drops a tick later.
//!
//! spawner.BARREL_DROP_POINT = client15535_after_move (item 306; sp-form-SkeletonBalloon-evo-s0 t987): the health-line
//! drop falls from the barrel's point after its step on the tick it is made, its seven Skeletons on the same tick, one
//! step (89 at its speed) further along its path than under status_phase.
//!
//! spawner.EVO_BARREL_OFFSET_FRAME = client16635_x_as_written (client 16.635, parity r91, live15n): a Red barrel's drops fall
//! at the offsets' x as written and their y turned with the side; owner_frame turns both.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const AT: (i32, i32) = (9500, 11500);

fn battle() -> BattleState {
    battle_with(royalesim::state::BarrelDropPoint::StatusPhase)
}

fn battle_with(arm: royalesim::state::BarrelDropPoint) -> BattleState {
    battle_at(arm, royalesim::state::EvoBarrelDropTick::Client16402TickLater)
}

/// `battle_with` under spawner.EVO_BARREL_DROP_TICK = `drop`.
fn battle_at(arm: royalesim::state::BarrelDropPoint, drop: royalesim::state::EvoBarrelDropTick) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.calib.barrel_drop_point = arm;
    cfg.calib.evo_barrel_drop_tick = drop;
    cfg.decks = [vec!["SkeletonBalloon".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The form put at AT and held there, deployed; then `before(k)` before each of `frames` ticks may set its hp (Some)
/// or kill it; returns the barrel's id and, per frame, the blue Skeletons' points.
fn scene(frames: usize, before: impl FnMut(usize, &mut BattleState, EntityId)) -> (EntityId, Vec<Vec<Vec2>>, Vec<Option<i32>>) {
    scene_with(royalesim::state::BarrelDropPoint::StatusPhase, frames, before)
}

/// `scene` under spawner.BARREL_DROP_POINT = `arm`.
fn scene_with(arm: royalesim::state::BarrelDropPoint, frames: usize, before: impl FnMut(usize, &mut BattleState, EntityId)) -> (EntityId, Vec<Vec<Vec2>>, Vec<Option<i32>>) {
    scene_at(battle_with(arm), frames, before)
}

/// `scene` in the battle `s`.
fn scene_at(mut s: BattleState, frames: usize, mut before: impl FnMut(usize, &mut BattleState, EntityId)) -> (EntityId, Vec<Vec<Vec2>>, Vec<Option<i32>>) {
    s.spawn_unit(Team::Blue, "SkeletonBalloon_EV1", n(AT.0, AT.1), None).expect("the barrel");
    s.tick();
    let barrel = find_live(&s, Team::Blue, "SkeletonBalloon_EV1")[0].id;
    for _ in 0..25 {
        assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        s.tick();
    }
    let mut skel = Vec::new();
    let mut hp = Vec::new();
    for k in 0..frames {
        if s.entity(barrel).is_some() {
            assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        }
        before(k, &mut s, barrel);
        s.tick();
        skel.push(find_live(&s, Team::Blue, "Skeleton").iter().map(|e| e.pos).collect());
        hp.push(s.entity(barrel).map(|e| e.hp));
    }
    (barrel, skel, hp)
}

#[test]
fn the_third_play_is_the_evolved_barrel() {
    let mut s = battle();
    assert_eq!(s.evo_counters(Team::Blue)[0].cycles, 2, "the form's DarkElixirCost");
    let next = |s: &BattleState| -> String {
        let slot = s.hand(Team::Blue).iter().position(|c| *c == "SkeletonBalloon").expect("the barrel in hand");
        let p = s.resolve_play(Team::Blue, slot).expect("a play resolves");
        s.cards().get(p.card).name.clone()
    };
    for _ in 0..2 {
        assert_eq!(next(&s), "SkeletonBalloon", "a basic play");
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "SkeletonBalloon", n(14500, 3500)).expect("the play");
        for _ in 0..20 {
            s.tick();
        }
    }
    assert_eq!(next(&s), "SkeletonBalloon_EV1", "the third play is the form");
}

#[test]
fn under_75_percent_it_drops_seven_skeletons_13_ticks_on() {
    // Set to 448 of 665 before frame 5's tick: as a hit landing on the tick before (the client's t974).
    let (_, skel, hp) = scene(30, |k, s, b| {
        if k == 5 {
            assert!(s.debug_set_hp(b, 448));
        }
    });
    assert!(hp.iter().all(|h| h.is_some()), "the barrel lives");
    let first = skel.iter().position(|v| !v.is_empty()).expect("a drop");
    // spawner.EVO_BARREL_DROP_TICK = client16402_tick_later: a tick after client 15.535.29's 13th frame (t974 -> t987)
    assert_eq!(first, 5 + 13, "the Skeletons on the 14th frame from the hit's (client 16.402: t974 -> t988)");
    assert_eq!(skel[first].len(), 7, "seven");
    // A ring about 250 around the drop point, (-350, 450) from the barrel in the owner's frame: the client's seven of the
    // death drop stood 249-250 from their centre (sp-form-SkeletonBalloon-evo-s0 t1045).
    let c = n(AT.0 - 350, AT.1 + 450);
    for p in &skel[first] {
        let d = p.dist(c) / K;
        assert!((200..=300).contains(&d), "about 250 from the drop point: {d}");
    }
    assert!(skel[first..].iter().all(|v| v.len() <= 7), "one drop at the line, not one a tick");
}

#[test]
fn its_death_drops_seven_more_12_ticks_after() {
    // Under the line on frame 2 (the first drop), killed on frame 20.
    let (_, skel, hp) = scene(40, |k, s, b| {
        if k == 2 {
            assert!(s.debug_set_hp(b, 400));
        }
        if k == 20 {
            assert!(s.debug_set_hp(b, 0));
        }
    });
    let gone = hp.iter().position(|h| h.is_none()).expect("the barrel dies");
    assert_eq!(gone, 20, "gone on the killing frame");
    let more = (gone..skel.len()).find(|&k| skel[k].len() > skel[k - 1].len()).expect("the death drop");
    // spawner.EVO_BARREL_DROP_TICK = client16402_tick_later: a tick after client 15.535.29's 12 (t1033 -> t1045)
    assert_eq!(more, gone + 13, "its Skeletons 13 frames after (client 16.402: t1033 -> t1046)");
    assert_eq!(skel[more].len() - skel[more - 1].len(), 7, "seven more");
}

/// Plant: barrel_point_before_move. The barrel, put back on AT before each tick, steps once in it: under
/// client15535_after_move its health-line drop falls from that step's end, one step along its path from status_phase's.
#[test]
fn under_client15535_after_move_the_drop_falls_a_step_further() {
    use royalesim::state::BarrelDropPoint;
    let cut = |k: usize, s: &mut BattleState, b: EntityId| {
        if k == 5 {
            assert!(s.debug_set_hp(b, 448));
        }
    };
    let (_, old, _) = scene_with(BarrelDropPoint::StatusPhase, 30, cut);
    let (_, new, _) = scene_with(BarrelDropPoint::Client15535AfterMove, 30, cut);
    let first = |v: &Vec<Vec<Vec2>>| v.iter().position(|r| !r.is_empty()).expect("a drop");
    assert_eq!(first(&new), first(&old), "the ring's frame moved");
    let centre = |r: &[Vec2]| (r.iter().map(|p| p.x / K).sum::<i32>() / r.len() as i32, r.iter().map(|p| p.y / K).sum::<i32>() / r.len() as i32);
    let ((xo, yo), (xn, yn)) = (centre(&old[first(&old)]), centre(&new[first(&new)]));
    // NOT VACUOUS: the barrel steps in the drop's tick, its speed (90) toward the enemy side (Blue's +y): one step on
    let (dx, dy) = (xn - xo, yn - yo);
    let step2 = dx * dx + dy * dy;
    assert!(dy > 0 && (85 * 85..=95 * 95).contains(&step2), "client15535_after_move: the ring's centre moved ({dx}, {dy}), not one step on ({xo}, {yo} -> {xn}, {yn})");
}

/// spawner.EVO_BARREL_DROP_TICK = client16402_tick_later: the health line's Skeletons on the 14th frame from the hit's, the
/// death's 13 frames after its last (client 16.402: t974 -> t988, t1033 -> t1046). Plant: evo_barrel_drop_on_fuse.
#[test]
fn under_client16402_tick_later_both_drops_land_a_tick_later() {
    use royalesim::state::{BarrelDropPoint, EvoBarrelDropTick};
    let (_, skel, _) = scene_at(battle_at(BarrelDropPoint::StatusPhase, EvoBarrelDropTick::Client16402TickLater), 30, |k, s, b| {
        if k == 5 {
            assert!(s.debug_set_hp(b, 448));
        }
    });
    let first = skel.iter().position(|v| !v.is_empty()).expect("a drop");
    assert_eq!(first, 5 + 13, "the Skeletons on the 14th frame from the hit's (t974 -> t988)");
    let (_, skel, hp) = scene_at(battle_at(BarrelDropPoint::StatusPhase, EvoBarrelDropTick::Client16402TickLater), 40, |k, s, b| {
        if k == 2 {
            assert!(s.debug_set_hp(b, 400));
        }
        if k == 20 {
            assert!(s.debug_set_hp(b, 0));
        }
    });
    let gone = hp.iter().position(|h| h.is_none()).expect("the barrel dies");
    let more = (gone..skel.len()).find(|&k| skel[k].len() > skel[k - 1].len()).expect("the death drop");
    assert_eq!(more, gone + 13, "its Skeletons 13 frames after (t1033 -> t1046)");
}

/// A Red form held at AT under spawner.EVO_BARREL_OFFSET_FRAME = `arm` (the 15.535.29 scenes' drop point and tick), under
/// the line on frame 2 and killed on frame 20: the points of its health line's seven and of its death's seven, each on its
/// first frame.
fn red_drops(arm: royalesim::state::EvoBarrelOffsetFrame) -> (Vec<Vec2>, Vec<Vec2>) {
    use royalesim::state::{BarrelDropPoint, EvoBarrelDropTick};
    let mut cfg: BattleConfig = config();
    cfg.calib.barrel_drop_point = BarrelDropPoint::StatusPhase;
    cfg.calib.evo_barrel_drop_tick = EvoBarrelDropTick::Client16402TickLater;
    cfg.calib.evo_barrel_offset_frame = arm;
    cfg.decks = [vec!["Knight".into()], vec!["SkeletonBalloon".into(), "Knight".into()]];
    cfg.forms = [Vec::new(), vec![1, 0]];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Red, "SkeletonBalloon_EV1", n(AT.0, AT.1), None).expect("the barrel");
    s.tick();
    let barrel = find_live(&s, Team::Red, "SkeletonBalloon_EV1")[0].id;
    for _ in 0..25 {
        assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        s.tick();
    }
    let mut seen: Vec<EntityId> = Vec::new();
    let mut drops: Vec<Vec<Vec2>> = Vec::new();
    for k in 0..40 {
        if s.entity(barrel).is_some() {
            assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        }
        if k == 2 {
            assert!(s.debug_set_hp(barrel, 400));
        }
        if k == 20 {
            assert!(s.debug_set_hp(barrel, 0));
        }
        s.tick();
        let new: Vec<_> = find_live(&s, Team::Red, "Skeleton").into_iter().filter(|e| !seen.contains(&e.id)).collect();
        if !new.is_empty() {
            seen.extend(new.iter().map(|e| e.id));
            drops.push(new.iter().map(|e| e.pos).collect());
        }
    }
    assert_eq!(drops.len(), 2, "the scene drifted: {} drops", drops.len());
    (drops[0].clone(), drops[1].clone())
}

/// spawner.EVO_BARREL_OFFSET_FRAME = client16635_x_as_written (client 16.635, parity r91, live15n: a Red barrel's 5 health-line
/// drops each 700 left of the owner's frame's point, its death drops 620 to 760 right): a Red barrel's two drops fall
/// (-350, -450) and (350, 0) from it, where under owner_frame (the vacuity check) they fall (350, -450) and (-350, 0). The
/// health line's seven stand in a ring about 250 round its point; the death's ring is centred within 150 of its point from
/// AT (the barrel takes its step, 90 toward its tower, on its death tick; the two arms' points lie 700 apart). Plant:
/// barrel_offset_x_turned.
#[test]
fn under_client16635_x_as_written_a_red_barrels_drops_keep_their_x() {
    use royalesim::state::EvoBarrelOffsetFrame;
    let ring = |r: &[Vec2], (x, y): (i32, i32)| r.len() == 7 && r.iter().all(|p| (200..=300).contains(&(p.dist(n(x, y)) / K)));
    let centred = |r: &[Vec2], (x, y): (i32, i32)| {
        let (cx, cy) = (r.iter().map(|p| p.x / K).sum::<i32>() / r.len() as i32, r.iter().map(|p| p.y / K).sum::<i32>() / r.len() as i32);
        r.len() == 7 && (cx - x).pow(2) + (cy - y).pow(2) <= 150 * 150
    };
    let (line, death) = red_drops(EvoBarrelOffsetFrame::Client16635XAsWritten);
    assert!(ring(&line, (AT.0 - 350, AT.1 - 450)), "the health line's seven about 250 from (-350, -450): {line:?}");
    assert!(centred(&death, (AT.0 + 350, AT.1)), "the death's seven round (350, 0): {death:?}");
    let (line, death) = red_drops(EvoBarrelOffsetFrame::OwnerFrame);
    assert!(ring(&line, (AT.0 + 350, AT.1 - 450)), "owner_frame: the health line's seven about 250 from (350, -450): {line:?}");
    assert!(centred(&death, (AT.0 - 350, AT.1)), "owner_frame: the death's seven round (-350, 0): {death:?}");
}

/// Since parity r91 (owner_frame before it; client 15.535.29 keeps owner_frame).
#[test]
fn the_shipped_arm_is_client16635_x_as_written() {
    use royalesim::state::{Calib, EvoBarrelOffsetFrame};
    assert_eq!(Calib::shipped().evo_barrel_offset_frame, EvoBarrelOffsetFrame::Client16635XAsWritten, "spawner.EVO_BARREL_OFFSET_FRAME ships client16635_x_as_written");
    assert_eq!(config().calib.evo_barrel_offset_frame, EvoBarrelOffsetFrame::Client16635XAsWritten);
}

/// The form put at AT and held there under spawner.AREA_SPAWN_FACING = `arm` (the shipped drop tick), set to 448 of 665 on its
/// 25th frame: the facing of each Skeleton of the health line's drop on its first frame.
fn drop_facings(arm: royalesim::state::AreaSpawnFacing) -> Vec<Vec2> {
    let mut cfg: BattleConfig = config();
    cfg.calib.area_spawn_facing = arm;
    cfg.decks = [vec!["SkeletonBalloon".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "SkeletonBalloon_EV1", n(AT.0, AT.1), None).expect("the barrel");
    s.tick();
    let barrel = find_live(&s, Team::Blue, "SkeletonBalloon_EV1")[0].id;
    for k in 0..80 {
        if s.entity(barrel).is_some() {
            assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        }
        if k == 25 {
            assert!(s.debug_set_hp(barrel, 448));
        }
        s.tick();
        let sk: Vec<Vec2> = find_live(&s, Team::Blue, "Skeleton").iter().map(|e| e.facing).collect();
        if !sk.is_empty() {
            return sk;
        }
    }
    panic!("the scene drifted: no drop in 80 frames");
}

/// spawner.AREA_SPAWN_FACING = client16635_unit_forward (client 16.635, parity r96, the oracle's il-mg-16635 set: 588 of 588
/// Evo-barrel-drop Skeletons' first frames at (0, +-1)): the health line's drop's seven Blue Skeletons are born facing (0, 1);
/// Plant: area_spawn_facing_256 ((0, 256)).
#[test]
fn under_client16635_unit_forward_an_evo_barrel_drops_skeletons_are_born_facing_forward_at_length_1() {
    use royalesim::state::AreaSpawnFacing as A;
    let new = drop_facings(A::Client16635UnitForward);
    assert!(new.len() == 7 && new.iter().all(|f| *f == Vec2::new(0, 1)), "client16635_unit_forward: {new:?}");
}

/// The form held at AT, killed from full hitpoints on frame 5, under spawner.EVO_BARREL_EXTRA_AT_DEATH = `arm` (the 15.535.29
/// scenes' drop point and tick): the Skeletons of the first frame that holds any.
fn one_blow(arm: royalesim::state::EvoBarrelExtraAtDeath) -> Vec<Vec2> {
    use royalesim::state::{BarrelDropPoint, EvoBarrelDropTick};
    let mut cfg: BattleConfig = config();
    cfg.calib.barrel_drop_point = BarrelDropPoint::StatusPhase;
    cfg.calib.evo_barrel_drop_tick = EvoBarrelDropTick::Client16402TickLater;
    cfg.calib.evo_barrel_extra_at_death = arm;
    cfg.decks = [vec!["SkeletonBalloon".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let (_, skel, hp) = scene_at(s, 40, |k, s, b| {
        if k == 5 {
            assert!(s.debug_set_hp(b, 0));
        }
    });
    assert_eq!(hp.iter().position(|h| h.is_none()), Some(5), "the scene drifted: the barrel not gone on the killing frame");
    assert!(skel[..5].iter().all(|v| v.is_empty()), "the scene drifted: a drop before the death");
    skel.into_iter().find(|v| !v.is_empty()).expect("the death drop")
}

/// spawner.EVO_BARREL_EXTRA_AT_DEATH = client16635_with_death_drop (client 16.635, parity r96, the oracle's il-mg-16635 set: 19
/// of 19 barrels that died before their line's drop released 14 Skeletons in two rings): killed from full hitpoints by one
/// blow, the barrel drops seven around AT + (-350, 450) (the line's container) and seven around AT + (350, 0) (the death's);
/// Plant: barrel_extra_never_at_death (the death's seven alone).
#[test]
fn under_client16635_with_death_drop_a_barrel_killed_above_its_line_drops_both_containers() {
    use royalesim::state::EvoBarrelExtraAtDeath as E;
    let ring = |v: &[Vec2], c: (i32, i32), lo: i32, hi: i32| v.iter().filter(|p| (lo..=hi).contains(&(p.dist(n(c.0, c.1)) / K))).count();
    let extra = (AT.0 - 350, AT.1 + 450);
    let death = (AT.0 + 350, AT.1);
    let new = one_blow(E::Client16635WithDeathDrop);
    assert_eq!(new.len(), 14, "client16635_with_death_drop: {} Skeletons at death", new.len());
    // within 400 of each nominal point: the barrel steps ~90 on its death tick (Move before Reap), each ring's members lie
    // 160 .. 340 from their own point and at least 492 from the other's
    assert_eq!(ring(&new, extra, 0, 400), 7, "client16635_with_death_drop: the line container's ring around {extra:?}");
    assert_eq!(ring(&new, death, 0, 400), 7, "client16635_with_death_drop: the death container's ring around {death:?}");
}

/// Since parity r96 for clients 16.402 and 16.635 (line_only before it; client 15.535.29 keeps line_only).
#[test]
fn the_shipped_arm_is_client16635_with_death_drop() {
    assert_eq!(
        royalesim::state::Calib::shipped().evo_barrel_extra_at_death,
        royalesim::state::EvoBarrelExtraAtDeath::Client16635WithDeathDrop
    );
    assert_eq!(config().calib.evo_barrel_extra_at_death, royalesim::state::EvoBarrelExtraAtDeath::Client16635WithDeathDrop);
}

/// Per frame from 0, whether blue Skeletons stand and what a red Knight held 1500 ahead of the barrel lost, under
/// spawner.EVO_BARREL_BLOW_TICK = `arm`: the barrel (`form`) set to `hp` of its hitpoints before frame 5 (0 kills it).
fn blow(arm: royalesim::state::EvoBarrelBlowTick, form: &str, hp: i32) -> (usize, Vec<(usize, i32)>) {
    let mut cfg: BattleConfig = config();
    cfg.calib.evo_barrel_blow_tick = arm;
    under_16635(&mut cfg);
    cfg.decks = [vec!["SkeletonBalloon".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, form, n(AT.0, AT.1), None).expect("the barrel");
    s.tick();
    let barrel = find_live(&s, Team::Blue, form)[0].id;
    for _ in 0..25 {
        assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        s.tick();
    }
    let kat = n(AT.0, AT.1 + 1500);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kat, None).expect("the Knight");
    let (mut born, mut lost) = (None, Vec::new());
    for k in 0..30usize {
        if s.entity(barrel).is_some() {
            assert!(s.debug_set_pos(barrel, n(AT.0, AT.1)));
        }
        if k == 5 {
            assert!(s.debug_set_hp(barrel, hp));
        }
        assert!(s.debug_set_pos(knight, kat));
        let before = s.entity(knight).expect("the Knight lives").hp;
        s.tick();
        let after = s.entity(knight).expect("the Knight lives").hp;
        if after < before {
            lost.push((k, before - after));
        }
        if born.is_none() && !find_live(&s, Team::Blue, "Skeleton").is_empty() {
            born = Some(k);
        }
    }
    (born.expect("its Skeletons came"), lost)
}

/// spawner.EVO_BARREL_BLOW_TICK (clients 16.635 and 17.456, recorded battles: 86 of 86 victims): a Knight 1500 from the barrel
/// loses the drop's blow on the first frame of its Skeletons, from the drop at the health line as from the one at its death; the
/// base barrel's a frame after its own. Plant: evo_blow_a_tick_late.
#[test]
fn its_drops_blow_lands_on_the_tick_their_skeletons_appear() {
    use royalesim::state::EvoBarrelBlowTick::{Client16635WithTheUnits as With, TickAfterTheUnits as After};
    assert_eq!(config().calib.evo_barrel_blow_tick, With, "shipped");
    for hp in [448, 0] {
        let (born, lost) = blow(With, "SkeletonBalloon_EV1", hp);
        let (born_old, lost_old) = blow(After, "SkeletonBalloon_EV1", hp);
        assert!(!lost.is_empty() && lost.len() == lost_old.len(), "hp {hp}: {lost:?} against {lost_old:?}");
        assert_eq!(born, born_old, "hp {hp}: the Skeletons come on one frame under both arms");
        assert_eq!(lost[0].0, born, "hp {hp}: the blow with the Skeletons: {lost:?}");
        assert_eq!((lost_old[0].0, lost_old[0].1), (born + 1, lost[0].1), "hp {hp}: the old arm's, a frame later, the same blow");
    }
    let (born, lost) = blow(With, "SkeletonBalloon", 0);
    assert_eq!(lost.first().map(|l| l.0), Some(born + 1), "the base barrel's blow: {lost:?}");
}
