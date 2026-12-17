//! A UNIT MADE ON A TICK AND THE UNITS THAT DIE ON IT: spawner.FIRST_STEP_DYING_CONTACT = client16635_hit_order,
//! targeting.NEWBORN_FIRST_TARGET = client16635_hit_order and spawner.SPECTRAL_FIRST_UPDATE = client16635_all_dead_static (state.rs
//! `phase_reap`, `raise_dead`, `still_dead`, `first_update`; combat.rs `resolve`, `lethal_hits`).
//!
//! THE LAW (client 16.635): the tick's damage lands hit by hit, and a death runs inside its hit. What a death leaves meets a unit a
//! LATER hit kills as the living one it is, and one an EARLIER hit killed as a body without motion: no push, no target, an
//! obstacle to its avoidance scan. What was made before the damage meets all of them alive, the Evo Skeleton Army's Spectrals,
//! made after it, none.
//!
//! WHAT IS PINNED:
//!   1. the recorded case: the sixteen of a red Evo Skeleton Army on their recorded points, ten ticks into their deploy, six
//!      soldiers dying on one tick beside a blue Ice Wizard. Five of the six Spectrals stand on their recorded first points, one of
//!      them past two nodes of its route that two of the dead cover (pathfinding.AVOIDANCE_DROPS; one drop puts it 6 off) (the
//!      sixth, its soldier on the arena's edge, is placed by another rule). Under the older arms two of the five stand elsewhere;
//!   2. a blue Tombstone and a red Knight 1,500 from it, both at 1 hitpoint, shot dead on one tick: the Tombstone first, its
//!      Skeletons take the Knight and are pushed by him; the Knight first, they take him in neither way, and he turns them;
//!   3. the older arms read both orders alike;
//!   5. one Zap that kills a Tombstone and a Knight made after it, whom its search finds first: the Skeletons are his to push, also
//!      when he holds an older slot;
//!   6. a Tombstone that runs out on the tick of a wave: the wave's Skeleton is pushed by it no more than its death's four;
//!   4. the arms' ledger names, the shipped values, and that the 16.402 table plays the older arms.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test births_in_hit_order`):
//!   * `second_drop_kept` -- an avoidance scan drops one node at the most: (1) goes red.
//!   * `spectral_dead_movers` -- the dead are walkers to the avoidance vote: (1) goes red.
//!   * `newborn_ignores_hit_order` -- every one of the tick's dead is dead to every newborn: (2) goes red.
//!   * `drain_lands_with_the_hits` -- a building's own drain kills it after the tick's attacks, and after its wave: (6) goes red.
//!   * `area_lands_by_slot` -- one area's hits land in the order the engine found its victims in: (5) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, FirstStepDyingContact, NewbornFirstTarget, SpawnedFirstStep, SpectralFirstUpdate};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The 16.635 table under the shipped ledger.
fn config_16635() -> BattleConfig {
    let db = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

fn cfg_with(new: bool) -> BattleConfig {
    let mut cfg = config_16635();
    if new {
        cfg.calib.first_step_dying_contact = FirstStepDyingContact::Client16635HitOrder;
        cfg.calib.newborn_first_target = NewbornFirstTarget::Client16635HitOrder;
        cfg.calib.spectral_first_update = SpectralFirstUpdate::Client16635AllDeadStatic;
    } else {
        cfg.calib.first_step_dying_contact = FirstStepDyingContact::Client15535AvoidanceOnly;
        cfg.calib.newborn_first_target = NewbornFirstTarget::Client15535TickSurvivors;
        cfg.calib.spectral_first_update = SpectralFirstUpdate::Client15535SameTickApart;
        cfg.calib.avoidance_drops = royalesim::state::AvoidanceDrops::OneAScan;
    }
    cfg.calib.spawned_first_step = SpawnedFirstStep::Client172612006BirthsUnseen;
    cfg
}

/// The sixteen in creation order, native, as the tick began.
const ARMY: [(i32, i32); 16] = [
    (16960, 19959),
    (17999, 21247),
    (17566, 22149),
    (17999, 19914),
    (17999, 18245),
    (17999, 19035),
    (17999, 17244),
    (17329, 19519),
    (17047, 17983),
    (16097, 17669),
    (16128, 18800),
    (15314, 19371),
    (16057, 19903),
    (16235, 20896),
    (17033, 18883),
    (17500, 20499),
];
/// The six that die, and where the Spectrals of the last five stand on their first frame.
const DEAD: [usize; 6] = [4, 8, 9, 10, 11, 14];
const BORN: [(i32, i32); 5] = [(17017, 17872), (16066, 17661), (16037, 18830), (15126, 19275), (16961, 18636)];

fn spectrals(new: bool) -> Vec<(i32, i32)> {
    let mut cfg = cfg_with(new);
    cfg.decks = [vec!["IceWizard".into(), "Zap".into()], vec!["SkeletonArmy".into(), "Knight".into()]];
    cfg.forms = [Vec::new(), vec![1, 0]];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.scenario_spawn_now(Team::Blue, "IceWizard", n(14832, 17611), None).expect("the Ice Wizard");
    s.spawn_unit(Team::Red, "SkeletonArmy_EV1", n(17500, 19500), None).expect("the play");
    let army = |s: &BattleState| {
        let mut v: Vec<EntityId> = s.entities().filter(|e| e.team == Team::Red && e.card.starts_with("SkeletonArmy_EV1") && !e.card.contains("Spectral")).map(|e| e.id).collect();
        v.sort_by_key(|id| s.entity(*id).expect("it lives").team_seq);
        v
    };
    for _ in 0..40 {
        if army(&s).len() == 16 {
            break;
        }
        s.tick();
    }
    for _ in 0..9 {
        s.tick();
    }
    let all = army(&s);
    assert_eq!(all.len(), 16, "the scene drifted: the army is sixteen");
    for (id, p) in all.iter().zip(ARMY) {
        assert!(s.debug_set_pos(*id, n(p.0, p.1)) && s.debug_set_avoid_offset(*id, 0));
    }
    for k in DEAD {
        assert!(s.debug_set_hp(all[k], 0));
    }
    s.tick();
    let mut born: Vec<_> = find_live(&s, Team::Red, "SkeletonArmy_EV1_Spectral").iter().map(|e| (e.id, (e.pos.x / K, e.pos.y / K))).collect();
    born.sort_by_key(|(id, _)| s.entity(*id).expect("it lives").team_seq);
    assert_eq!(born.len(), 6, "the scene drifted: six Spectrals");
    born[1..].iter().map(|b| b.1).collect()
}

/// (1) Plant: spectral_dead_movers.
#[test]
fn five_spectrals_stand_on_their_recorded_points_beside_the_ticks_dead() {
    assert_eq!(spectrals(true), BORN.to_vec());
    let old = spectrals(false);
    assert_eq!(old.iter().zip(BORN).filter(|(a, b)| *a != b).count(), 2, "the older arms: {old:?}");
}

/// pathfinding.AVOIDANCE_DROPS = client16635_one_an_obstacle: its name, the shipped value and the tables it acts on.
#[test]
fn each_dead_soldier_drops_the_node_it_covers_on_the_tables_of_client_16635_and_newer() {
    use royalesim::state::AvoidanceDrops;
    assert_eq!(AvoidanceDrops::from_calibration_name("client16635_one_an_obstacle"), Some(AvoidanceDrops::Client16635OneAnObstacle));
    assert_eq!(AvoidanceDrops::from_calibration_name("one_a_scan"), Some(AvoidanceDrops::OneAScan));
    let mut c = Calib::shipped();
    assert!(c.avoidance_drops == AvoidanceDrops::Client16635OneAnObstacle && c.each_obstacle_drops());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.each_obstacle_drops(), "{older:?}");
    }
}

/// One Skeleton of the Tombstone on its first frame: its point, the way it faces and its avoidance offset.
type Born = ((i32, i32), Vec2, i32);

/// A blue Tombstone at (9000, 12000) and a red Knight at (9600, 13500), each shot dead on the next tick, the first shot first.
fn tombstone_and_knight(new: bool, tombstone_first: bool) -> Vec<Born> {
    let mut s = BattleState::new(3, cfg_with(new));
    past_deploy_lockout(&mut s);
    let (tomb_at, knight_at) = (n(9000, 12000), n(9600, 13500));
    let tomb = s.scenario_spawn_now(Team::Blue, "Tombstone", tomb_at, None).expect("the Tombstone");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("the Knight");
    let blue = s.scenario_spawn_now(Team::Blue, "Musketeer", n(2000, 4000), None).expect("a shooter");
    let red = s.scenario_spawn_now(Team::Red, "Musketeer", n(2000, 28000), None).expect("a shooter");
    assert!(s.debug_set_hp(tomb, 1) && s.debug_set_hp(knight, 1));
    let mut shots = [(red, tomb, tomb_at), (blue, knight, knight_at)];
    if !tombstone_first {
        shots.reverse();
    }
    for (by, target, p) in shots {
        s.scenario_projectile_in_flight(by, Some(target), p, p).expect("the shot");
    }
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.tick();
    assert!(s.entity(tomb).is_none() && s.entity(knight).is_none(), "the scene drifted: both die on the tick");
    let born: Vec<Born> = s.entities().filter(|e| e.card == "Skeleton" && !before.contains(&e.id)).map(|e| ((e.pos.x / K, e.pos.y / K), e.facing, e.avoid_offset)).collect();
    assert_eq!(born.len(), 5, "the scene drifted: a wave's Skeleton and the death's four");
    born
}

/// (2), (3) Plant: newborn_ignores_hit_order.
#[test]
fn a_death_spawn_meets_the_living_that_a_later_hit_kills_and_the_dead_of_an_earlier_one() {
    let seen = |new: bool, tombstone_first: bool| {
        let mut v: Vec<((i32, i32), i32)> = tombstone_and_knight(new, tombstone_first).iter().map(|b| (b.0, b.2)).collect();
        v.sort();
        v
    };
    // The Skeleton of the Tombstone's wave, made before the two hits, and the four its death leaves. Alive, the Knight is their
    // target and pushes them; dead, he is neither, and turns them.
    let (met, turned) = (((8850, 13500), 0), ((8960, 13580), -190));
    assert_eq!(seen(true, true), vec![met; 5], "the Tombstone's hit first");
    assert_eq!(seen(true, false), [vec![met], vec![turned; 4]].concat(), "the Knight's hit first");
    let old = seen(false, true);
    assert_eq!(old, [vec![((8810, 13580), -190)], vec![turned; 4]].concat(), "the older arms: he is neither to any of them, and turns all");
    assert_eq!(old, seen(false, false), "the older arms read no order");
}

/// A red Tombstone at (9000, 20000) and a red Knight put down after it on (9400, 19100), beside the point its Skeletons come out
/// on, both killed by one blue Zap: the Skeletons its death leaves, on their first frame. The Zap's search finds the Knight first,
/// who stands a row below it. `reused`: he also stands in the slot of a unit made before the Tombstone and dead since. `knight`:
/// is he there at all?
fn one_zap(reused: bool, knight: bool) -> Vec<Born> {
    let mut s = BattleState::new(3, cfg_with(true));
    past_deploy_lockout(&mut s);
    let (tomb_at, knight_at) = (n(9000, 20000), n(9400, 19100));
    let filler = reused.then(|| s.scenario_spawn_now(Team::Red, "Musketeer", n(2000, 28000), None).expect("the filler"));
    let tomb = s.scenario_spawn_now(Team::Red, "Tombstone", tomb_at, None).expect("the Tombstone");
    if let Some(f) = filler {
        assert!(s.debug_set_hp(f, 0));
    }
    s.tick();
    let kn = knight.then(|| s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("the Knight"));
    if let Some(k) = kn {
        assert_eq!(k.index < tomb.index, reused, "the scene drifted: the Knight's slot {k:?}, the Tombstone's {tomb:?}");
    }
    s.spawn_unit(Team::Blue, "Zap", n(9200, 19600), None).expect("a blue Zap");
    for _ in 0..6 {
        // (enough for the Tombstone's own drain, not for the Zap)
        assert!(s.debug_set_hp(tomb, 30));
        if let Some(k) = kn {
            assert!(s.debug_set_hp(k, 30) && s.debug_set_pos(k, knight_at));
        }
        let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.tick();
        if s.entity(tomb).is_none() {
            assert!(!kn.is_some_and(|k| s.entity(k).is_some()), "the scene drifted: the Knight lives");
            return s.entities().filter(|e| e.card == "Skeleton" && !before.contains(&e.id)).map(|e| ((e.pos.x / K, e.pos.y / K), e.facing, e.avoid_offset)).collect();
        }
    }
    panic!("the scene drifted: the Zap never struck");
}

/// (5) Plant: area_lands_by_slot.
#[test]
fn one_areas_victims_die_in_the_order_they_were_made_whatever_slot_they_hold() {
    let (in_order, alone) = (one_zap(false, true), one_zap(false, false));
    assert_eq!((in_order.len(), alone.len()), (4, 4), "the scene drifted: {in_order:?} {alone:?}");
    assert!(in_order.iter().all(|b| b.2 == 0 && b.0 != alone[0].0), "the Knight, alive as they come out, pushes them and turns none: {in_order:?}, alone {alone:?}");
    assert_eq!(one_zap(true, true), in_order);
}

/// A blue Tombstone at (9000, 12000) of level 16, alone: the first-frame points of the Skeletons that come on the tick of its
/// second wave, its hitpoints run out on that tick (`out`) or not.
fn wave(out: bool) -> Vec<(i32, i32)> {
    let run = |drained_at: Option<u32>| {
        let mut cfg = cfg_with(true);
        cfg.card_level = [16, 16];
        let mut s = BattleState::new(3, cfg);
        past_deploy_lockout(&mut s);
        let tomb = s.scenario_spawn_now(Team::Blue, "Tombstone", n(9000, 12000), None).expect("the Tombstone");
        for k in 0..400 {
            if drained_at == Some(k) {
                assert!(s.debug_set_hp(tomb, 1));
            }
            let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
            s.tick();
            let born: Vec<(i32, i32)> = s.entities().filter(|e| e.card == "Skeleton" && !before.contains(&e.id)).map(|e| (e.pos.x / K, e.pos.y / K)).collect();
            if !born.is_empty() && (drained_at.is_none() || drained_at == Some(k)) {
                assert_eq!(s.entity(tomb).is_none(), drained_at.is_some(), "the scene drifted");
                return (k, born);
            }
        }
        panic!("the scene drifted: no wave");
    };
    let (at, born) = run(None);
    if out {
        run(Some(at)).1
    } else {
        born
    }
}

/// (6) Plant: drain_lands_with_the_hits.
#[test]
fn a_tombstone_that_runs_out_on_its_waves_tick_pushes_none_of_its_skeletons() {
    let (pushed, out) = (wave(false), wave(true));
    assert_eq!((pushed.len(), out.len()), (1, 5), "the scene drifted: {pushed:?} {out:?}");
    assert!(out.iter().all(|p| *p == out[0]), "all five on one point: {out:?}");
    assert_eq!((pushed[0].0 - out[0].0, pushed[0].1 - out[0].1), (0, 1), "a living one, at both radii, pushes by 1");
}

/// (4)
#[test]
fn the_arms_read_by_their_ledger_names() {
    assert_eq!(FirstStepDyingContact::from_calibration_name("client16635_hit_order"), Some(FirstStepDyingContact::Client16635HitOrder));
    assert_eq!(NewbornFirstTarget::from_calibration_name("client16635_hit_order"), Some(NewbornFirstTarget::Client16635HitOrder));
    assert_eq!(SpectralFirstUpdate::from_calibration_name("client16635_all_dead_static"), Some(SpectralFirstUpdate::Client16635AllDeadStatic));
    let c = Calib::shipped();
    assert!(c.births_meet_hit_order() && c.newborns_aim_in_hit_order() && c.spectrals_meet_the_dead() && c.holds_the_dead());
    for table in [CardTable::Client15535, CardTable::Client160402017Install] {
        let mut c = Calib::shipped();
        c.card_table = table;
        assert!(!c.births_meet_hit_order() && !c.newborns_aim_in_hit_order() && !c.spectrals_meet_the_dead() && !c.holds_the_dead(), "{table:?}");
    }
}
