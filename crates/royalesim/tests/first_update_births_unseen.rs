//! spawner.SPAWNED_FIRST_STEP = client172612006_births_unseen: on the tables of client 16.635 and newer the creation-tick update of a death
//! spawn, a periodic emission and an Evo Skeletons copy does not meet the units made during the tick after its walk
//! began (state.rs `first_update` / `births_unseen`, `Calib::first_update_hides_births`), and the tick's copies step
//! apart.
//!
//! THE LAW, measured on client 17.456 (parity r118, the per-tick unit records of 42 recorded 17.456 battles):
//!   - a Red Tombstone at (8500, 21500) emitted a wave's first Skeleton and was killed on the same tick. The emitted
//!     Skeleton stood on (8437, 19936) on its first frame, one step past the emission point (8500, 20000) and pushed 1
//!     off the living Tombstone; the four death Skeletons stood on (8437, 19937), on top of it, unpushed. The engine
//!     (client16402_same_tick) stepped them and then pushed each 150 off the emitted Skeleton: (8542, 20044);
//!   - two Evo Skeletons copies made on one tick, each overlapping the other, were each pushed 150 off the enemy it
//!     overlapped alone; the engine summed the other copy into the push. Twice, in two battles.
//!
//! The reference engine registers a unit made inside a pass with its visit at once, over the tick's index as the tick's
//! pre-pass built it, and the index holds none of the tick's newborns.
//!
//! THE SCENES (the 17.456 table under its client's arms, levels 16):
//!   A. A Red Tombstone put down at (8500, 21500), as in the recorded battle. A first run finds the tick E of its third
//!      emission (its second wave's first Skeleton). The scene runs again to E - 1, the Tombstone is set to 10 hitpoints
//!      and tick E runs: a shot kills the Tombstone in that tick's damage pass, after the Move phase's emission. (One whose
//!      own drain ended on the tick would be dead before its wave, and push nothing: tests/births_in_hit_order.rs.)
//!   B. Two Blue Evo Skeletons of one group, put down deployed and held 400 apart at (8800, 8000) and (9200, 8000), each
//!      1,487 from a Red Giant held beside it at (7400, 8500) and (10600, 8500): in reach, not in contact. The two hit
//!      on one tick, and on the next their copies are made 1,000 ahead of where each then stands (the copies overlap
//!      each other as their hitters do; each is out of contact with every other unit, its own hitter touching it at
//!      1,000), and each copy has its Giant in reach, so it takes no step.
//!
//! WHAT IS PINNED:
//!   1. scene A under the candidate: the emitted Skeleton on (8437, 19936) and the four death Skeletons on (8437,
//!      19937), the client's own first frames;
//!   2. scene A under client16402_same_tick (the vacuity check): the emitted Skeleton on (8437, 19936) and the four on
//!      (8542, 20044), the engine's reading in the recorded battle;
//!   3. scene B under the candidate: each copy stands within 1 of the point it was made on (its own hitter's touch);
//!      under client16402_same_tick (the vacuity check) the two copies push each other apart;
//!   4. on the 16.635 table the candidate hides the births too (scene A, the four death Skeletons on top of the emitted
//!      one), and client16402_same_tick pushes them apart;
//!   5. the arm reads by its ledger name, the ledger ships it (RoyaleSim 0.1.73), and it hides births on no table older
//!      than the 16.635 one.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! first_update_births_unseen`):
//!   * `first_update_sees_births` -- the candidate's creation-tick update meets the tick's newborns: (1), (3), (4) and (5)
//!     go red; (2) stays green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, SpawnedFirstStep};
use royalesim::{EntityId, Team};

/// The arm every client's battles ran to RoyaleSim 0.1.72.
const SHIPPED: SpawnedFirstStep = SpawnedFirstStep::SameTick;
const CANDIDATE: SpawnedFirstStep = SpawnedFirstStep::Client172612006BirthsUnseen;
const T17: CardTable = CardTable::Client172612006;
const T16: CardTable = CardTable::Client160635007Nov03;

/// Scene A: the recorded battle's Red Tombstone, and the first frames the client showed.
const TOMB: (i32, i32) = (8500, 21500);
const EMITTED: (i32, i32) = (8437, 19936);
const MEMBERS: (i32, i32) = (8437, 19937);
/// The engine's reading of the same tick under client16402_same_tick (the recorded battle's trace).
const MEMBERS_PUSHED: (i32, i32) = (8542, 20044);

/// Scene B: the two hitters and their Giants.
const H1: (i32, i32) = (8800, 8000);
const H2: (i32, i32) = (9200, 8000);
const G1: (i32, i32) = (7400, 8500);
const G2: (i32, i32) = (10600, 8500);
/// A copy is made EVO_COPY_AHEAD_MILLI ahead of its hitter: + y for Blue.
const AHEAD: i32 = 1000;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn native(v: Vec2) -> (i32, i32) {
    (v.x / K, v.y / K)
}

/// `table` under its own client's arms, spawner.SPAWNED_FIRST_STEP = `arm`, levels 16.
fn config_for(table: CardTable, arm: SpawnedFirstStep) -> BattleConfig {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut c = BattleConfig::with_cards(db);
    c.calib = calib;
    assert_eq!(c.calib.card_table, table, "cards.CARD_TABLE names the table");
    c.calib.spawned_first_step = arm;
    c.card_level = [16, 16];
    c.tower_level = [16, 16];
    c
}

/// Scene A's battle: the Red Tombstone put down past the deploy lockout.
fn tomb_scene(table: CardTable, arm: SpawnedFirstStep) -> (BattleState, EntityId) {
    let mut s = BattleState::new(0, config_for(table, arm));
    past_deploy_lockout(&mut s);
    let tomb = s.scenario_spawn_now(Team::Red, "Tombstone", n(TOMB), None).expect("the Tombstone");
    (s, tomb)
}

/// Newborns by (team_seq, id), in creation order.
type Born = Vec<(u32, EntityId)>;

/// The Red Skeletons on the board that were not in `before`: (periodic, death), each sorted by creation order.
fn newborns(s: &BattleState, before: &[EntityId]) -> (Born, Born) {
    let mut periodic = Vec::new();
    let mut death = Vec::new();
    for e in s.entities().filter(|e| e.team == Team::Red && e.card == "Skeleton" && !before.contains(&e.id)) {
        if e.spawned_by.is_some() {
            periodic.push((e.team_seq, e.id));
        } else {
            death.push((e.team_seq, e.id));
        }
    }
    periodic.sort();
    death.sort();
    (periodic, death)
}

/// The tick count after the tick on which the Tombstone's third periodic Skeleton appears (its second wave's first).
fn third_emission_tick(table: CardTable, arm: SpawnedFirstStep) -> u32 {
    let (mut s, _) = tomb_scene(table, arm);
    let mut seen = 0;
    for _ in 0..400 {
        let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.tick();
        let (periodic, _) = newborns(&s, &before);
        seen += periodic.len();
        if seen >= 3 {
            assert_eq!(seen, 3, "scene: two periodic Skeletons on one tick");
            return s.tick_count();
        }
    }
    panic!("{arm:?}: the scene drifted: the Tombstone did not emit three Skeletons within 400 ticks");
}

/// Scene A: (the emitted Skeleton's first frame, the four death Skeletons' first frames), native.
fn emit_and_die(table: CardTable, arm: SpawnedFirstStep) -> ((i32, i32), Vec<(i32, i32)>) {
    let e = third_emission_tick(table, arm);
    let (mut s, tomb) = tomb_scene(table, arm);
    while s.tick_count() + 1 < e {
        s.tick();
    }
    assert!(s.entity(tomb).is_some(), "{arm:?}: the scene drifted: the Tombstone died before its third emission");
    assert!(s.debug_set_hp(tomb, 10));
    let shooter = s.scenario_spawn_now(Team::Blue, "Musketeer", n((2000, 4000)), None).expect("a shooter far off");
    s.scenario_projectile_in_flight(shooter, Some(tomb), n(TOMB), n(TOMB)).expect("the shot");
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.tick();
    assert_eq!(s.tick_count(), e);
    assert!(s.entity(tomb).is_none(), "{arm:?}: the scene drifted: the Tombstone lived through the shot");
    let (periodic, death) = newborns(&s, &before);
    assert_eq!(periodic.len(), 1, "{arm:?}: the scene drifted: the Tombstone did not emit on its death tick");
    assert_eq!(death.len(), 4, "{arm:?}: the scene drifted: not the Tombstone's four death Skeletons");
    let at = |id: EntityId| native(s.entity(id).expect("a newborn").pos);
    (at(periodic[0].1), death.iter().map(|&(_, id)| at(id)).collect())
}

/// (1) Plant: first_update_sees_births.
#[test]
fn a_tombstones_death_skeletons_stand_on_the_skeleton_it_emitted_on_the_same_tick() {
    let (emitted, members) = emit_and_die(T17, CANDIDATE);
    assert_eq!(emitted, EMITTED, "client172612006_births_unseen: the emitted Skeleton's first frame");
    assert_eq!(members, vec![MEMBERS; 4], "client172612006_births_unseen: the death Skeletons met the emitted one (the client's: unpushed on it)");
}

/// (2)
#[test]
fn under_the_shipped_arm_the_death_skeletons_are_pushed_off_the_emitted_one() {
    let (emitted, members) = emit_and_die(T17, SHIPPED);
    assert_eq!(emitted, EMITTED, "client16402_same_tick: the emitted Skeleton's first frame");
    assert_eq!(members, vec![MEMBERS_PUSHED; 4], "client16402_same_tick: the death Skeletons are not where the engine put them in the recorded battle");
}

/// Scene B under `arm`: for each copy of the first tick with copies, (the point it was made on, its first frame), native.
fn copies_of_one_tick(arm: SpawnedFirstStep) -> Vec<((i32, i32), (i32, i32))> {
    let mut s = BattleState::new(0, config_for(T17, arm));
    past_deploy_lockout(&mut s);
    let form = s.cards().index("Skeletons_EV1").expect("the Evo Skeletons form loads on the 17.456 table");
    // As a copy (`scenario_spawn_copy`): the two Evo Skeletons form one group, as one play's do, and copy on their hits.
    let ids = s
        .scenario_spawn_copy(&[
            (Team::Blue, "Skeletons_EV1", n(H1), None, None),
            (Team::Blue, "Skeletons_EV1", n(H2), None, None),
            (Team::Red, "Giant", n(G1), None, None),
            (Team::Red, "Giant", n(G2), None, None),
        ])
        .unwrap_or_else(|(k, e)| panic!("scene: spawn {k}: {e:?}"));
    let (a, b, g1, g2) = (ids[0], ids[1], ids[2], ids[3]);
    let giant_hp = s.entity(g1).expect("Giant 1").max_hp;
    let hold = |s: &mut BattleState| {
        for (id, at) in [(a, H1), (b, H2), (g1, G1), (g2, G2)] {
            assert!(s.debug_set_pos(id, n(at)));
        }
        for g in [g1, g2] {
            assert!(s.debug_set_hp(g, giant_hp));
        }
    };
    for _ in 0..200 {
        hold(&mut s);
        let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.tick();
        let copies: Vec<EntityId> = s.entities().filter(|e| e.card_idx == form && !before.contains(&e.id)).map(|e| e.id).collect();
        if copies.is_empty() {
            continue;
        }
        assert_eq!(copies.len(), 2, "{arm:?}: the scene drifted: the two hitters' copies did not come on one tick");
        let made: Vec<(i32, i32)> = [a, b]
            .iter()
            .map(|h| {
                let p = native(s.entity(*h).expect("a hitter lives").pos);
                (p.0, p.1 + AHEAD)
            })
            .collect();
        assert!((made[1].0 - made[0].0).abs() < 1000, "{arm:?}: the scene drifted: the copies were made out of contact: {made:?}");
        return copies
            .iter()
            .map(|c| {
                let at = native(s.entity(*c).expect("a copy").pos);
                let m = *made.iter().min_by_key(|m| (m.0 - at.0).abs() + (m.1 - at.1).abs()).expect("a made point");
                let e = s.entity(*c).expect("a copy");
                assert!(e.target == Some(g1) || e.target == Some(g2), "{arm:?}: the scene drifted: a copy has no Giant on its first frame");
                (m, at)
            })
            .collect();
    }
    panic!("{arm:?}: the scene drifted: no copy within 200 ticks");
}

/// (3) Plant: first_update_sees_births.
#[test]
fn the_copies_of_one_tick_do_not_push_each_other() {
    for (made, at) in copies_of_one_tick(CANDIDATE) {
        let (dx, dy) = (at.0 - made.0, at.1 - made.1);
        assert!(dx.abs() <= 1 && dy.abs() <= 1, "client172612006_births_unseen: a copy made on {made:?} stands on {at:?}: the other copy pushed it");
    }
    // Vacuity: under client16402_same_tick the copies meet and push each other apart.
    let old = copies_of_one_tick(SHIPPED);
    assert!(
        old.iter().any(|(made, at)| (at.0 - made.0).abs() + (at.1 - made.1).abs() >= 20),
        "client16402_same_tick: the copies did not push each other (vacuous otherwise): {old:?}"
    );
}

/// (4)
#[test]
fn on_the_16635_table_the_candidate_hides_the_births_too() {
    let near = |r: &((i32, i32), Vec<(i32, i32)>)| r.1.iter().all(|m| (m.0 - r.0 .0).abs() + (m.1 - r.0 .1).abs() <= 2);
    let new = emit_and_die(T16, CANDIDATE);
    assert!(near(&new), "client172612006_births_unseen on the 16.635 table: a death Skeleton stands off the emitted one: {new:?}");
    let old = emit_and_die(T16, SHIPPED);
    assert!(old.1.iter().all(|m| (m.0 - old.0 .0).abs() + (m.1 - old.0 .1).abs() >= 100), "client16402_same_tick: the death Skeletons were not pushed off the emitted one: {old:?}");
}

/// (5) Plant: first_update_sees_births.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_older_tables_play_the_old_one() {
    assert_eq!(SpawnedFirstStep::from_calibration_name("client172612006_births_unseen"), Some(CANDIDATE));
    assert_eq!(royalesim::state::Calib::shipped().spawned_first_step, CANDIDATE, "the shipped value");
    let o: std::collections::BTreeMap<String, String> =
        [("spawner.SPAWNED_FIRST_STEP".to_string(), "\"client172612006_births_unseen\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.spawned_first_step, CANDIDATE);
    assert!(c.spawned_first_step_now(), "the candidate takes the first update on the creation tick");
    assert!(c.first_update_hides_births(), "on the shipped table (16.635) the births are hidden");
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        let mut o = c.clone();
        o.card_table = older;
        assert!(!o.first_update_hides_births(), "{older:?}: the births are hidden on no table older than the 16.635 one");
    }
    let mut c17 = c.clone();
    c17.card_table = T17;
    assert!(c17.first_update_hides_births(), "on the 17.456 table the births are hidden");
    c17.spawned_first_step = SHIPPED;
    assert!(!c17.first_update_hides_births(), "client16402_same_tick meets the births on the 17.456 table");
}
