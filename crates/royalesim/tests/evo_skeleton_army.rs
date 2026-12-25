//! THE EVO SKELETON ARMY (card.rs `ArmyDef`; state.rs `enqueue_with`, `army_deaths`, `army_spectrals`; combat.rs
//! `resolve`), against client 15.535.29 at level 11.
//!
//! THE MEASUREMENTS (sp-form-SkeletonArmy-evo-s0; Oracle's sp-esa-spectrals-s0):
//!   - the third play of an evolved Skeleton Army entry puts the form down (DarkElixirCost 2);
//!   - the play puts its 15 soldiers down and then the General, 1000 behind the tap (tap (9500, 11500), General
//!     (9500, 10500), side 0);
//!   - every soldier death while the General lives leaves one Spectral (hp 2) on the frame the soldier is first gone,
//!     near where it died, walking from that frame;
//!   - nothing ever targeted a Spectral (towers included), and a Zap left two of them at their 2 hp;
//!   - the General's death took every living Spectral on its own frame, and soldiers dying after it left none.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_skeleton_army`):
//!   - army_general_dropped -> `the_play_puts_its_general_down_behind_the_tap` red;
//!   - army_spectral_never -> `a_soldier_dying_while_the_general_lives_leaves_a_spectral` red;
//!   - army_spectrals_outlive_general -> `the_generals_death_takes_its_spectrals_and_ends_them` red;
//!   - spectral_takes_damage -> `a_spectral_takes_no_damage` red;
//!   - spectral_visible -> `nothing_targets_a_spectral` red;
//!   - obstacle_tag_unread -> `the_general_stands_on_its_point_through_its_deploy` red;
//!   - obstacle_tag_pushes_nothing -> `the_general_still_pushes_a_unit_off_it` red;
//!   - army_general_from_tap -> `the_general_is_laid_off_the_ring_centre` red (item 325, formation.ARMY_GENERAL_POINT);
//!   - spectrals_die_with_him -> `spectrals_outlive_their_general_by_a_tick` red (client 16.635);
//!   - spectrals_late_on_17456 -> `spectrals_go_with_their_general_on_the_17456_tables` red (client 17.456, RoyaleSim 0.1.74);
//!   - general_steers -> `the_general_walks_straight_at_a_unit_in_his_way` red (client 16.635);
//!   - army_general_unclamped -> `under_client16402_ring_clamps_a_back_row_generals_point_takes_the_soldiers_clamps` red
//!     (parity r85, formation.ARMY_GENERAL_CLAMP);
//!   - chain_hop_skips_spectral -> `on_the_17456_tables_a_chain_hop_takes_a_spectral_and_goes_on_from_it` red (client 17.456,
//!     RoyaleSim 0.1.75, combat.CHAIN_HOP_SPECTRAL);
//!   - client17456_measured_arms_dropped (client_arms.rs `client_overrides`: the 17.456 setups run the ledger's
//!     skips_invisible) -> `on_the_17456_tables_a_chain_hop_takes_a_spectral_and_goes_on_from_it` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{ArmyGeneralClamp, ArmyGeneralPoint, AvoidanceObstacleTag, BattleConfig, BattleState, CardTable, ChainHopSpectral};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const TAP: (i32, i32) = (9500, 11500);

fn battle() -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["SkeletonArmy".into(), "Knight".into()], vec!["Knight".into(), "Zap".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The form played at TAP and ticked until its units have deployed: the battle, the soldiers' ids and the General's.
fn army() -> (BattleState, Vec<EntityId>, EntityId) {
    let mut s = battle();
    s.spawn_unit(Team::Blue, "SkeletonArmy_EV1", n(TAP.0, TAP.1), None).expect("the play");
    s.tick();
    for _ in 0..30 {
        s.tick();
    }
    let soldiers: Vec<EntityId> = find_live(&s, Team::Blue, "SkeletonArmy_EV1").iter().map(|e| e.id).collect();
    let general = find_live(&s, Team::Blue, "SkeletonArmy_EV1_General")[0].id;
    (s, soldiers, general)
}

fn spectrals(s: &BattleState) -> Vec<(EntityId, Vec2, i32, bool, i32)> {
    find_live(s, Team::Blue, "SkeletonArmy_EV1_Spectral").iter().map(|e| (e.id, e.pos, e.hp, e.deploying, e.status_flags)).collect()
}

#[test]
fn the_third_play_is_the_evolved_army() {
    let mut s = battle();
    assert_eq!(s.evo_counters(Team::Blue)[0].cycles, 2, "the form's DarkElixirCost");
    let next = |s: &BattleState| -> String {
        let slot = s.hand(Team::Blue).iter().position(|c| *c == "SkeletonArmy").expect("the army in hand");
        let p = s.resolve_play(Team::Blue, slot).expect("a play resolves");
        s.cards().get(p.card).name.clone()
    };
    for _ in 0..2 {
        assert_eq!(next(&s), "SkeletonArmy", "a basic play");
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "SkeletonArmy", n(14500, 3500)).expect("the play");
        for _ in 0..20 {
            s.tick();
        }
    }
    assert_eq!(next(&s), "SkeletonArmy_EV1", "the third play is the form");
}

#[test]
fn the_play_puts_its_general_down_behind_the_tap() {
    let mut s = battle();
    s.spawn_unit(Team::Blue, "SkeletonArmy_EV1", n(TAP.0, TAP.1), None).expect("the play");
    s.tick();
    let soldiers = find_live(&s, Team::Blue, "SkeletonArmy_EV1");
    let generals = find_live(&s, Team::Blue, "SkeletonArmy_EV1_General");
    assert_eq!((soldiers.len(), generals.len()), (15, 1), "15 soldiers and one General");
    // Put down 1000 behind the tap, in the owner's frame. The client holds it there through its deploy (12 frames on
    // (9500, 10500) exactly); the engine lets the soldiers' contact push it on its first tick (37 native here): its
    // row's AVOIDANCE_AS_OBSTACLE is not read (open).
    let off = generals[0].pos.dist(n(TAP.0, TAP.1 - 1000)) / K;
    assert!(off <= 50, "1000 behind the tap, in the owner's frame: {:?}, {off} off", generals[0].pos);
    assert!(soldiers.iter().all(|e| e.team_seq < generals[0].team_seq), "the General after the soldiers");
}

#[test]
fn a_soldier_dying_while_the_general_lives_leaves_a_spectral() {
    let (mut s, soldiers, _) = army();
    let victim = soldiers[0];
    let at = s.entity(victim).expect("the soldier").pos;
    assert!(s.debug_set_hp(victim, 0));
    s.tick();
    assert!(s.entity(victim).is_none(), "the soldier is gone");
    let sp = spectrals(&s);
    assert_eq!(sp.len(), 1, "one Spectral on the frame the soldier is first gone");
    let (_, pos, hp, deploying, _) = sp[0];
    assert_eq!((hp, deploying), (2, false), "hp 2 at level 11, walking from its first frame");
    assert!(pos.dist(at) < 200 * K, "where the soldier died: {:?} from {:?}", pos, at);
}

#[test]
fn the_generals_death_takes_its_spectrals_and_ends_them() {
    let (mut s, soldiers, general) = army();
    for v in &soldiers[..2] {
        assert!(s.debug_set_hp(*v, 0));
    }
    s.tick();
    assert_eq!(spectrals(&s).len(), 2, "two Spectrals");
    assert!(s.debug_set_hp(general, 0));
    s.tick();
    assert!(s.entity(general).is_none() && spectrals(&s).is_empty(), "the General's death takes both on its own frame");
    assert!(s.debug_set_hp(soldiers[2], 0));
    s.tick();
    assert!(spectrals(&s).is_empty(), "a soldier dying after the General leaves none");
}

#[test]
fn a_spectral_takes_no_damage() {
    let (mut s, soldiers, _) = army();
    assert!(s.debug_set_hp(soldiers[0], 0));
    s.tick();
    let (id, pos, _, _, _) = spectrals(&s)[0];
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.deploy(Team::Red, "Zap", pos).expect("a red Zap on it");
    let mut hit_a_soldier = false;
    for _ in 0..10 {
        let before: Vec<i32> = soldiers[1..].iter().filter_map(|v| s.entity(*v)).map(|e| e.hp).collect();
        s.tick();
        let after: Vec<i32> = soldiers[1..].iter().filter_map(|v| s.entity(*v)).map(|e| e.hp).collect();
        hit_a_soldier |= after.len() < before.len() || after.iter().zip(&before).any(|(a, b)| a < b);
        assert_eq!(s.entity(id).map(|e| e.hp), Some(2), "the Spectral keeps its 2 hp");
    }
    assert!(hit_a_soldier, "the Zap landed: a soldier beside it was hit");
}

#[test]
fn nothing_targets_a_spectral() {
    let (mut s, soldiers, _) = army();
    for v in &soldiers {
        assert!(s.debug_set_hp(*v, 0));
    }
    s.tick();
    let sp = spectrals(&s);
    assert_eq!(sp.len(), soldiers.len(), "a Spectral for every soldier");
    assert!(sp.iter().all(|x| x.4 & 2 != 0), "every Spectral invisible to enemies from its first frame");
    // A red Knight put 900 beyond the Spectrals' middle, away from the General 1000 behind the tap: the Spectrals are
    // its closest enemies. Held there with its hp topped up (the Spectrals strike it), it never takes one.
    let n_sp = sp.len() as i32;
    let mid = Vec2::new(sp.iter().map(|x| x.1.x).sum::<i32>() / n_sp, sp.iter().map(|x| x.1.y).sum::<i32>() / n_sp);
    let at = mid.add(n(0, 900));
    s.spawn_unit_resolved(Team::Red, "Knight", at, None).expect("a red Knight");
    s.tick();
    let k = find_live(&s, Team::Red, "Knight")[0].id;
    let ids: Vec<EntityId> = sp.iter().map(|x| x.0).collect();
    for _ in 0..60 {
        assert!(s.debug_set_pos(k, at) && s.debug_set_hp(k, 1766), "the Knight held");
        s.tick();
        let t = s.entity(k).and_then(|e| e.target);
        assert!(!t.is_some_and(|t| ids.contains(&t)), "the Knight never targets a Spectral: {t:?}");
    }
}

/// movement.AVOIDANCE_OBSTACLE_TAG: the General's row sets AVOIDANCE_AS_OBSTACLE. Client 15.535.29 held it on its point,
/// 1000 behind the tap, through every overlapped tick of its deploy (93 of 93 over four scenes), where the soldiers'
/// contact pushes the engine's under the old arm. Plant: obstacle_tag_unread.
#[test]
fn the_general_stands_on_its_point_through_its_deploy() {
    for (arm, still) in [(AvoidanceObstacleTag::Client15535UnpushedObstacle, true), (AvoidanceObstacleTag::NotRead, false)] {
        let mut cfg: BattleConfig = config();
        cfg.calib.avoidance_obstacle_tag = arm;
        cfg.decks = [vec!["SkeletonArmy".into(), "Knight".into()], vec!["Knight".into(), "Zap".into()]];
        cfg.forms = [vec![1, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::new(7, cfg);
        past_deploy_lockout(&mut s);
        assert!(s.config().cards.get(s.cards().index("SkeletonArmy_EV1_General").expect("the General loads")).avoidance_as_obstacle, "the General's row carries the tag");
        s.spawn_unit(Team::Blue, "SkeletonArmy_EV1", n(TAP.0, TAP.1), None).expect("the play");
        s.tick();
        let g = find_live(&s, Team::Blue, "SkeletonArmy_EV1_General")[0].id;
        let start = s.entity(g).expect("the General").pos;
        let mut moved = false;
        for _ in 0..18 {
            s.tick();
            let e = s.entity(g).expect("the General");
            if !e.deploying {
                break;
            }
            moved |= e.pos != start;
        }
        assert_eq!(!moved, still, "{arm:?}: the General moved while deploying: {moved}");
    }
}

/// movement.AVOIDANCE_OBSTACLE_TAG: the General still pushes its neighbours. Client 15.535.29,
/// sp-form-SkeletonArmy-evo-s0 t920: the soldiers inside both radii stood where its push puts them (one 176 off with the
/// General out of its scan). A soldier made 450 behind the deploying General counts it among the units that push it, the
/// push pointing away from it, against the same scene with the General removed first. Plant: obstacle_tag_pushes_nothing.
#[test]
fn the_general_still_pushes_a_unit_off_it() {
    let mut pushes = Vec::new();
    for general in [true, false] {
        let mut cfg: BattleConfig = config();
        cfg.calib.avoidance_obstacle_tag = AvoidanceObstacleTag::Client15535UnpushedObstacle;
        cfg.decks = [vec!["SkeletonArmy".into(), "Knight".into()], vec!["Knight".into(), "Zap".into()]];
        cfg.forms = [vec![1, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::new(7, cfg);
        past_deploy_lockout(&mut s);
        s.spawn_unit(Team::Blue, "SkeletonArmy_EV1", n(TAP.0, TAP.1), None).expect("the play");
        s.tick();
        let g = find_live(&s, Team::Blue, "SkeletonArmy_EV1_General")[0].id;
        let gp = s.entity(g).expect("the General").pos;
        if !general {
            assert!(s.debug_set_hp(g, 0), "the General removed");
            s.tick();
            assert!(s.entity(g).is_none(), "the General is gone");
        }
        let p = s.scenario_spawn_now(Team::Blue, "SkeletonArmy_EV1", gp.add(n(0, -450)), None).expect("the probe soldier");
        s.tick();
        let e = s.entity(p).expect("the probe");
        pushes.push((e.push_neighbours, e.push_applied));
        if general {
            assert_eq!(s.entity(g).expect("the General").pos, gp, "the General was moved by contact");
        }
    }
    assert_eq!(pushes[0].0, pushes[1].0 + 1, "the General is not among the probe's pushers (with, without): {pushes:?}");
    assert!(pushes[0].1.y < pushes[1].1.y, "the General's push does not point away from it (with, without): {pushes:?}");
}

/// formation.ARMY_GENERAL_POINT = client15535_ground_point (item 325): the General is laid off the soldiers' ring centre, the
/// play's point moved one native unit by formation.GROUND_DEPLOY_POINT (x on the left half, y for side 1). Client 15.535.29:
/// sp-il-b5e2 t2981, side 1 tapped on (3500, 17500), the General on (3499, 18499); sp-ec-SkeletonArmy t732, side 0 on the
/// left half, on (3499, 8500). Read on the play's first frame with the General held (movement.AVOIDANCE_OBSTACLE_TAG's client
/// arm: it stands on its point through its deploy). Plant: army_general_from_tap.
#[test]
fn the_general_is_laid_off_the_ring_centre() {
    let general_at = |arm: ArmyGeneralPoint, team: Team, tap: (i32, i32)| -> (i32, i32) {
        let mut cfg: BattleConfig = config();
        cfg.calib.army_general_point = arm;
        cfg.calib.avoidance_obstacle_tag = AvoidanceObstacleTag::Client15535UnpushedObstacle;
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::new(7, cfg);
        past_deploy_lockout(&mut s);
        s.spawn_unit(team, "SkeletonArmy_EV1", n(tap.0, tap.1), None).expect("the play");
        s.tick();
        let g = find_live(&s, team, "SkeletonArmy_EV1_General")[0].pos;
        (g.x / K, g.y / K)
    };
    let new = ArmyGeneralPoint::Client15535GroundPoint;
    assert_eq!(general_at(new, Team::Red, (3500, 17500)), (3499, 18499), "side 1 on the left half (sp-il-b5e2 t2981)");
    assert_eq!(general_at(new, Team::Blue, (3500, 9500)), (3499, 8500), "side 0 on the left half (sp-ec-SkeletonArmy t732)");
    assert_eq!(general_at(new, Team::Blue, TAP), (9500, 10500), "side 0 on the right half: as off the tap");
    // NOT VACUOUS: the old arm lays it off the play's point.
    assert_eq!(general_at(ArmyGeneralPoint::Tap, Team::Red, (3500, 17500)), (3500, 18500), "tap: side 1 on the left half");
}

/// formation.ARMY_GENERAL_CLAMP = client16402_ring_clamps (client 16.402, parity r85, live14: 3 of 3 back-row plays stood the
/// General on the soldiers' clamp, the engine past the arena's edge; 15 of 15 other plays unchanged). Plant:
/// army_general_unclamped.
#[test]
fn under_client16402_ring_clamps_a_back_row_generals_point_takes_the_soldiers_clamps() {
    let general_at = |arm: ArmyGeneralClamp, team: Team, tap: (i32, i32)| -> (i32, i32) {
        let mut cfg: BattleConfig = config();
        cfg.calib.army_general_point = ArmyGeneralPoint::Client15535GroundPoint;
        cfg.calib.army_general_clamp = arm;
        cfg.calib.avoidance_obstacle_tag = AvoidanceObstacleTag::Client15535UnpushedObstacle;
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::new(7, cfg);
        past_deploy_lockout(&mut s);
        s.spawn_unit(team, "SkeletonArmy_EV1", n(tap.0, tap.1), None).expect("the play");
        s.tick();
        let g = find_live(&s, team, "SkeletonArmy_EV1_General")[0].pos;
        (g.x / K, g.y / K)
    };
    let new = ArmyGeneralClamp::Client16402RingClamps;
    assert_eq!(general_at(new, Team::Blue, (9500, 500)), (9500, 250), "side 0 on its back row: the column's 0, then the margin (20261017-013417-A)");
    assert_eq!(general_at(new, Team::Red, (8500, 31500)), (8499, 31000), "side 1 on its back row: the column's own y 1000 (20261018-165456-A)");
    // a play inside its column: the clamp binds nothing
    assert_eq!(general_at(new, Team::Blue, TAP), (9500, 10500), "a play inside its column");
}

/// Since parity r85.
#[test]
fn the_shipped_general_takes_the_ring_clamps() {
    assert_eq!(royalesim::state::Calib::shipped().army_general_clamp, ArmyGeneralClamp::Client16402RingClamps);
}

/// The form on the 16.635 table, `edit` applied to its config, ticked until its units have deployed: the battle, the
/// soldiers' ids and the General's.
fn army_16635(edit: impl FnOnce(&mut BattleConfig)) -> (BattleState, Vec<EntityId>, EntityId) {
    army_on(CardTable::Client160635007Nov03, edit)
}

/// As `army_16635` on `table`, under that table's client's calibration (`calib_for_table`: the 17.456 tables take their
/// client's overrides).
fn army_on(table: CardTable, edit: impl FnOnce(&mut BattleConfig)) -> (BattleState, Vec<EntityId>, EntityId) {
    let db = royalesim::card::CardDb::load_table(table).unwrap_or_else(|e| panic!("{table:?}: {e}"));
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    edit(&mut cfg);
    cfg.decks = [vec!["SkeletonArmy".into(), "Knight".into()], vec!["Knight".into(), "Zap".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "SkeletonArmy_EV1", n(TAP.0, TAP.1), None).expect("the play");
    for _ in 0..31 {
        s.tick();
    }
    let soldiers: Vec<EntityId> = find_live(&s, Team::Blue, "SkeletonArmy_EV1").iter().map(|e| e.id).collect();
    let general = find_live(&s, Team::Blue, "SkeletonArmy_EV1_General")[0].id;
    (s, soldiers, general)
}

/// movement.AVOIDANCE_OBSTACLE_TAG = client16635_no_scans: the General runs no avoidance scan, so a Cannon standing in his
/// way turns him nowhere; under client15535_unpushed_obstacle he steers round it. Plant: general_steers.
#[test]
fn the_general_walks_straight_at_a_unit_in_his_way() {
    let turned = |arm: AvoidanceObstacleTag| -> usize {
        let (mut s, _, general) = army_16635(|c| c.calib.avoidance_obstacle_tag = arm);
        let from = s.entity(general).expect("the General").pos;
        s.scenario_spawn_now(Team::Blue, "Cannon", from.add(n(250, 1500)), None).expect("a blue Cannon");
        let mut turned = 0;
        for _ in 0..30 {
            s.tick();
            turned += usize::from(s.entity(general).expect("the General").avoid_offset != 0);
        }
        turned
    };
    assert_eq!(turned(AvoidanceObstacleTag::Client16635NoScans), 0);
    assert!(turned(AvoidanceObstacleTag::Client15535UnpushedObstacle) > 0, "the scene drifted: nothing in his way under the old arm");
    assert_eq!(royalesim::state::Calib::shipped().avoidance_obstacle_tag, AvoidanceObstacleTag::Client16635NoScans);
}

/// spawner.SPECTRALS_AFTER_GENERAL = client16635_next_tick: a General dead on t leaves his Spectrals on the board through t, where
/// they were, and takes them on t + 1; under with_him they go with him. On the 16.635 table client172612006_with_him, the
/// shipped arm, plays as client16635_next_tick. Plant: spectrals_die_with_him.
#[test]
fn spectrals_outlive_their_general_by_a_tick() {
    use royalesim::state::SpectralsAfterGeneral as Arm;
    for (arm, left) in [(Arm::Client16635NextTick, 3), (Arm::Client172612006WithHim, 3), (Arm::WithHim, 0)] {
        let (mut s, soldiers, general) = army_16635(|c| c.calib.spectrals_after_general = arm);
        for &k in &soldiers[..3] {
            assert!(s.debug_set_hp(k, 0));
        }
        s.tick();
        assert_eq!(spectrals(&s).len(), 3, "{arm:?}: three soldiers, three Spectrals");
        s.tick();
        assert!(s.debug_set_hp(general, 0));
        s.tick();
        assert!(s.entity(general).is_none(), "the General is gone");
        assert_eq!(spectrals(&s).len(), left, "{arm:?}: on his own tick");
        s.tick();
        assert_eq!(spectrals(&s).len(), 0, "{arm:?}: on the tick after");
    }
    let c = royalesim::state::Calib::shipped();
    assert_eq!(c.card_table, CardTable::Client160635007Nov03);
    assert!(c.spectrals_after_general == Arm::Client172612006WithHim && c.spectrals_fall_late());
}

/// spawner.SPECTRALS_AFTER_GENERAL = client172612006_with_him (RoyaleSim 0.1.74), shipped and run by both 17.456 setups: on
/// either 17.456 table a General dead on t takes his living Spectrals on t, as in 10 of 10 recorded 17.456 deaths; the
/// 16.635 table keeps them through t and takes them on t + 1. Under client16635_next_tick the 17.456 tables keep them too.
/// Plant: spectrals_late_on_17456.
#[test]
fn spectrals_go_with_their_general_on_the_17456_tables() {
    use royalesim::state::SpectralsAfterGeneral as Arm;
    let scenes = [
        (CardTable::Client172612006, None, 0),
        (CardTable::Client172612006Dec07, None, 0),
        (CardTable::Client160635007Nov03, None, 3),
        (CardTable::Client172612006, Some(Arm::Client16635NextTick), 3),
    ];
    for (table, arm, left) in scenes {
        let (mut s, soldiers, general) = army_on(table, |c| {
            assert_eq!(c.calib.card_table, table);
            assert_eq!(c.calib.spectrals_after_general, Arm::Client172612006WithHim, "{table:?}: the arm its setup runs");
            if let Some(arm) = arm {
                c.calib.spectrals_after_general = arm;
            }
        });
        for &k in &soldiers[..3] {
            assert!(s.debug_set_hp(k, 0));
        }
        for _ in 0..3 {
            s.tick();
            if spectrals(&s).len() == 3 {
                break;
            }
        }
        assert_eq!(spectrals(&s).len(), 3, "{table:?} {arm:?}: three soldiers, three Spectrals");
        s.tick();
        assert!(s.debug_set_hp(general, 0));
        s.tick();
        assert!(s.entity(general).is_none(), "{table:?} {arm:?}: the General is gone");
        assert_eq!(spectrals(&s).len(), left, "{table:?} {arm:?}: on his own tick");
        s.tick();
        assert_eq!(spectrals(&s).len(), 0, "{table:?} {arm:?}: on the tick after");
    }
    for c in [calib_17456(), calib_17456_20261207()] {
        assert!(c.spectrals_after_general == Arm::Client172612006WithHim && !c.spectrals_fall_late(), "{:?}", c.card_table);
    }
}

/// combat.CHAIN_HOP_SPECTRAL's scene, on `table` under its setup's calibration (`calib_for_table`), `arm` over it when given:
/// the army's first soldier killed, leaving a Spectral; soldier A held on P, the Spectral 800 east of it and soldier B 1,000
/// south of it (the recorded hop chose between 908 and 938; the wider margin here outlasts a step of the tick's Move), both
/// soldiers topped up so no hit kills one (a death would leave a second Spectral), the army's other units held 7,000 off; a
/// red Electro Dragon (ChainedHitRadius 4000) held 3,000 north of A, so his shot takes A and its hop chooses between the
/// Spectral and B. Returns every red shot's target in the order first seen, with the shot's point on that tick (a hop is
/// first seen on its release tick, standing on the unit it went on from while it waits); A's, the Spectral's and B's points
/// and ids; and the Spectral's hitpoints before the shot and the lowest it read after (-1 once it is gone).
#[allow(clippy::type_complexity)]
fn chain_through_spectral(table: CardTable, arm: Option<ChainHopSpectral>) -> (Vec<(EntityId, Vec2)>, [Vec2; 3], [EntityId; 3], (i32, i32)) {
    let (mut s, soldiers, general) = army_on(table, |c| {
        if let Some(arm) = arm {
            c.calib.chain_hop_spectral = arm;
        }
    });
    assert!(s.debug_set_hp(soldiers[0], 0));
    for _ in 0..3 {
        s.tick();
        if spectrals(&s).len() == 1 {
            break;
        }
    }
    let sp = spectrals(&s);
    assert_eq!(sp.len(), 1, "{table:?} {arm:?}: one soldier, one Spectral");
    let (spectral, hp_before) = (sp[0].0, sp[0].2);
    let (a, b) = (soldiers[1], soldiers[2]);
    let p = n(9500, 10500);
    let at = [p, p.add(n(800, 0)), p.add(n(0, -1000))];
    let far = n(2000, 12000);
    let dragon_at = p.add(n(0, 3000));
    let others: Vec<EntityId> = soldiers[3..].iter().copied().chain([general]).collect();
    let hold = |s: &mut BattleState, dragon: Option<EntityId>| {
        for (id, pos) in [(a, at[0]), (spectral, at[1]), (b, at[2])] {
            assert!(s.debug_set_pos(id, pos), "{table:?} {arm:?}: {id:?} held");
        }
        assert!(s.debug_set_hp(a, 5000) && s.debug_set_hp(b, 5000), "{table:?} {arm:?}: both soldiers topped up");
        for &k in &others {
            let _ = s.debug_set_pos(k, far);
        }
        if let Some(d) = dragon {
            assert!(s.debug_set_pos(d, dragon_at) && s.debug_set_hp(d, 5000), "{table:?} {arm:?}: the dragon held");
        }
    };
    hold(&mut s, None);
    s.tick();
    hold(&mut s, None);
    let dragon = s.scenario_spawn_now(Team::Red, "ElectroDragon", dragon_at, None).expect("a red Electro Dragon");
    let mut seen: Vec<(EntityId, Vec2)> = Vec::new();
    let mut lowest = hp_before;
    for _ in 0..150 {
        hold(&mut s, Some(dragon));
        s.tick();
        lowest = lowest.min(s.entity(spectral).map_or(-1, |e| e.hp));
        for q in s.projectiles().iter().filter(|q| q.team == Team::Red) {
            if !seen.iter().any(|(t, _)| *t == q.target) {
                seen.push((q.target, q.pos));
            }
        }
    }
    (seen, at, [a, spectral, b], (hp_before, lowest))
}

/// combat.CHAIN_HOP_SPECTRAL = client172612006_takes_spectral (RoyaleSim 0.1.75), run by both 17.456 setups: on either 17.456
/// table the Electro Dragon's hop from soldier A goes to the Spectral 800 off rather than to soldier B 1,000 off, deals it
/// nothing, and the next hop goes on from the Spectral's point to B, as every hop of the one recorded 17.456 chain through
/// Spectrals did; under skips_invisible, which the ledger keeps, the 17.456 table and the 16.635 table both hop from A to B
/// and never to the Spectral. Plants: chain_hop_skips_spectral, client17456_measured_arms_dropped.
#[test]
fn on_the_17456_tables_a_chain_hop_takes_a_spectral_and_goes_on_from_it() {
    assert_eq!(royalesim::state::Calib::shipped().chain_hop_spectral, ChainHopSpectral::SkipsInvisible, "the ledger keeps skips_invisible");
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.chain_hop_spectral, ChainHopSpectral::Client172612006TakesSpectral, "{:?}", c.card_table);
    }
    let near = |q: Vec2, at: Vec2| q.dist(at) <= 200 * K;
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let (seen, at, [a, spectral, b], (before, lowest)) = chain_through_spectral(table, None);
        let targets: Vec<EntityId> = seen.iter().map(|x| x.0).collect();
        assert_eq!(targets, vec![a, spectral, b], "{table:?}: the shot on A, its hop on the Spectral, the next on B: {seen:?}");
        assert!(near(seen[1].1, at[0]), "{table:?}: the hop to the Spectral goes from A's point: {seen:?} {at:?}");
        assert!(near(seen[2].1, at[1]), "{table:?}: the hop to B goes from the Spectral's point: {seen:?} {at:?}");
        assert_eq!(lowest, before, "{table:?}: the Spectral keeps its hitpoints");
    }
    for (table, arm) in [(CardTable::Client172612006, Some(ChainHopSpectral::SkipsInvisible)), (CardTable::Client160635007Nov03, None)] {
        let (seen, at, [a, _, b], _) = chain_through_spectral(table, arm);
        let targets: Vec<EntityId> = seen.iter().map(|x| x.0).collect();
        assert_eq!(targets, vec![a, b], "{table:?} {arm:?}: the shot on A and its hop on B, the Spectral passed over: {seen:?}");
        assert!(near(seen[1].1, at[0]), "{table:?} {arm:?}: the hop to B goes from A's point: {seen:?} {at:?}");
    }
}
