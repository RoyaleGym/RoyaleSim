//! WHAT A DEATH LEAVES, AND HOW IT STANDS AND FACES ON ITS FIRST FRAME (state.rs `phase_reap`): spawner.RAM_HEADING =
//! client16635_own_heading, spawner.DEATH_CHILD_FACING = client16635_forward_without_deploy and rider.DISMOUNT_FIRST_UPDATE =
//! client16635_none.
//!
//! THE EVIDENCE (the ledger has the cases): client 16.635's recorded battles. Four Battle Rams that died frozen, without a target,
//! laid their Barbarians along their own heading; four Night Witches' Bats took their first avoidance turn as they looked along
//! their side's forward; the Spear Goblins of a dead Goblin Giant stood on their riders' points, unpushed, 18 of 18.
//!
//! WHAT IS PINNED:
//!   1. a red Battle Ram frozen on its walk, its heading off the axis, and killed in the ice: both Barbarians face exactly as the
//!      Ram did and stand in line with that heading; target_unless_walking lays them along the side's forward;
//!   2. a blue Night Witch killed on her way up to her right, a blue Mega Minion striking ahead of her Bat, to its right: the Bat
//!      turns to its left, as one that looks straight ahead does; parent_heading turns it to its right;
//!   3. a blue Goblin Giant killed 900 from a red Knight: its Spear Goblins stand where they do with no Knight by, without an
//!      offset; creation_tick pushes them off him;
//!   4. the ledger's values and the tables they act on.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test death_child_facing`):
//! `held_ram_along_side`: (1) goes red; `bat_keeps_witch_heading`: (2); `freed_rider_pushed`: (3).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DeathChildFacing, DismountFirstUpdate, RamHeading};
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

fn battle(cfg: BattleConfig) -> BattleState {
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// The units of `team` that `s` gained on its next tick: their points, facings and avoidance offsets.
fn born(s: &mut BattleState, team: Team) -> Vec<((i32, i32), Vec2, i32)> {
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.tick();
    s.entities().filter(|e| e.team == team && !before.contains(&e.id)).map(|e| ((e.pos.x / K, e.pos.y / K), e.facing, e.avoid_offset)).collect()
}

/// (1) Plant: held_ram_along_side.
#[test]
fn a_ram_that_dies_in_the_ice_lays_its_barbarians_along_its_own_heading() {
    let ram = |arm: RamHeading| {
        let mut cfg = config_16635();
        cfg.calib.ram_heading = arm;
        let mut s = battle(cfg);
        let ram = s.scenario_spawn_now(Team::Red, "BattleRam", n(11500, 24500), None).expect("the Ram");
        for _ in 0..20 {
            s.tick();
        }
        let p = s.entity(ram).expect("the Ram").pos;
        s.spawn_unit(Team::Blue, "Freeze", p, None).expect("the Freeze");
        let mut held = 0;
        while held < 4 {
            s.tick();
            held += i32::from(s.entity(ram).expect("the Ram").stun_ms > 0);
            assert!(s.tick_count() < 400, "the scene drifted: the Ram is never frozen");
        }
        let e = s.entity(ram).expect("the Ram");
        let (at, faced) = ((e.pos.x / K, e.pos.y / K), e.facing);
        assert!(e.target.is_none() && faced.x.abs() > 20 && faced.y.abs() > 20, "the scene drifted: a Ram without a target, off the axis: {faced:?}");
        assert!(s.debug_set_hp(ram, 0));
        (at, faced, born(&mut s, Team::Red))
    };
    let (at, faced, kids) = ram(RamHeading::Client16635OwnHeading);
    assert_eq!(kids.len(), 2, "{kids:?}");
    for (p, f, _) in &kids {
        assert_eq!(*f, faced, "a Barbarian faces exactly as the Ram did");
        let (dx, dy) = (p.0 - at.0, p.1 - at.1);
        assert!((dx * faced.y - dy * faced.x).abs() / 256 <= 12, "({dx}, {dy}) does not lie along {faced:?}");
        assert!((595 * 595..=605 * 605).contains(&(dx * dx + dy * dy)), "({dx}, {dy}): 600 from the Ram");
    }
    let (_, _, old) = ram(RamHeading::TargetUnlessWalking);
    assert!(old.iter().all(|k| k.1 != faced), "target_unless_walking: {old:?} faces as the Ram did, {faced:?}");
}

/// A blue Night Witch killed on her way to a red Giant up to her right, out of her Bat's reach too; a blue Mega Minion striking at
/// him (if any) at `fly`: her Bat's point and avoidance offset on its first frame.
fn bat(arm: DeathChildFacing, fly: Option<(i32, i32)>) -> ((i32, i32), i32) {
    let mut cfg = config_16635();
    cfg.calib.death_child_facing = arm;
    let mut s = battle(cfg);
    let (at, to) = (n(9000, 10000), n(11330, 12330));
    let witch = s.scenario_spawn_now(Team::Blue, "DarkWitch", at, None).expect("the Night Witch");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", to, None).expect("the Giant");
    let minion = fly.map(|p| (s.scenario_spawn_now(Team::Blue, "MegaMinion", n(p.0, p.1), None).expect("the Mega Minion"), n(p.0, p.1)));
    for k in 0..13 {
        for (id, p) in [(witch, at), (giant, to)].into_iter().chain(minion) {
            let top = s.entity(id).expect("it lives").max_hp;
            assert!(s.debug_set_pos(id, p) && s.debug_set_hp(id, top));
        }
        if k == 12 {
            let f = s.entity(witch).expect("the Night Witch").facing;
            assert!(f.x > 100 && f.y > 100, "the scene drifted: she walks up to her right: {f:?}");
            assert!(s.debug_set_hp(witch, 0));
            let b = born(&mut s, Team::Blue);
            assert_eq!(b.len(), 1, "the scene drifted: one Bat");
            return (b[0].0, b[0].2);
        }
        s.tick();
    }
    unreachable!()
}

/// (2) Plant: bat_keeps_witch_heading.
#[test]
fn a_night_witchs_bat_looks_straight_ahead_as_it_is_made() {
    let (new, old) = (DeathChildFacing::Client16635ForwardWithoutDeploy, DeathChildFacing::ParentHeading);
    // the Mega Minion 500 ahead of where the Bat stands and 300 to its right: to the left of the way the Witch walked
    let offset = |arm| {
        let (p, alone) = bat(arm, None);
        assert_eq!(alone, 0, "the scene drifted: alone it turns from nobody");
        bat(arm, Some((p.0 + 300, p.1 + 500))).1
    };
    assert_eq!((offset(new), offset(old)), (-190, 190), "the Bat turns to its left, away from a neighbour on its right; parent_heading: to the right");
}

/// (3) Plant: freed_rider_pushed.
#[test]
fn the_spear_goblins_a_dead_goblin_giant_frees_stand_on_their_riders_points() {
    let freed = |arm: DismountFirstUpdate, knight: bool| {
        let mut cfg = config_16635();
        cfg.calib.dismount_first_update = arm;
        let mut s = battle(cfg);
        let at = n(9000, 11000);
        let giant = s.scenario_spawn_now(Team::Blue, "GoblinGiant", at, None).expect("the Goblin Giant");
        let by = n(9000, 10100);
        let kn = knight.then(|| s.scenario_spawn_now(Team::Red, "Knight", by, None).expect("the Knight"));
        for _ in 0..12 {
            assert!(s.debug_set_pos(giant, at));
            if let Some(k) = kn {
                assert!(s.debug_set_pos(k, by));
            }
            s.tick();
        }
        assert!(s.debug_set_pos(giant, at) && s.debug_set_hp(giant, 0));
        if let Some(k) = kn {
            assert!(s.debug_set_pos(k, by));
        }
        let mut b = born(&mut s, Team::Blue);
        b.sort_by_key(|g| g.0);
        assert_eq!(b.len(), 2, "the scene drifted: two Spear Goblins: {b:?}");
        b
    };
    let (new, alone) = (freed(DismountFirstUpdate::Client16635None, true), freed(DismountFirstUpdate::Client16635None, false));
    assert!(new.iter().all(|g| g.2 == 0), "no turn: {new:?}");
    let at = |v: &[((i32, i32), Vec2, i32)]| v.iter().map(|g| g.0).collect::<Vec<_>>();
    assert_eq!(at(&new), at(&alone), "each on its rider's point, the Knight beside them or not");
    let old = freed(DismountFirstUpdate::CreationTick, true);
    assert!(old.iter().zip(&new).all(|(a, b)| a.0 != b.0 && a.2 != 0), "creation_tick: he pushes and turns them: {old:?} {new:?}");
}

/// (4)
#[test]
fn the_three_arms_ship_and_act_on_the_tables_of_client_16635_and_newer() {
    assert_eq!(RamHeading::from_calibration_name("client16635_own_heading"), Some(RamHeading::Client16635OwnHeading));
    assert_eq!(DeathChildFacing::from_calibration_name("client16635_forward_without_deploy"), Some(DeathChildFacing::Client16635ForwardWithoutDeploy));
    assert_eq!(DismountFirstUpdate::from_calibration_name("client16635_none"), Some(DismountFirstUpdate::Client16635None));
    let mut c = Calib::shipped();
    assert!(c.rings_lie_on_own_heading() && c.undeployed_children_face_forward() && c.freed_riders_stand());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.rings_lie_on_own_heading() && !c.undeployed_children_face_forward() && !c.freed_riders_stand(), "{older:?}");
    }
}
