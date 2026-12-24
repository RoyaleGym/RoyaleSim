//! THE SPAWN CLOCKS UNDER A HIT'S SLOW AND A HIT'S STUN (state.rs `spawner_pass`, `buffed_spawn_step`, `spawner_hold_lag`):
//! spawner.SPAWN_SPEED_READ = client16635_interval_start_of_tick and spawner.HIT_HOLD_START = client16635_one_more_step, on the
//! tables of client 16.635 and newer. (The clock after a Hero Ice Wizard's cube: tests/hero_ice_wizard.rs.)
//!
//! THE LAW, measured on recorded battles of clients 16.635 and 17.456: an interval action's clock (a Furnace's) is slowed from
//! the tick after the hit h to h + 49 for a slow of 50 ticks, 35 of 39 slowed intervals, where a Spawn* row's (a Witch's, a
//! Tombstone's) is slowed from the hit's own tick to h + 49; and every spawner's clock takes one more step on the tick after a hit that stuns it, 7 of 7 waves.
//! On client 17.456 (RoyaleSim 0.1.74, spawner.HIT_HOLD_START = client172612006_hold_from_next_tick, run by both 17.456
//! setups) that step comes on the hold's last tick instead: a Witch's wave due on the tick after the hit came on the hold's
//! last tick, 9 late, and every later wave is the same tick under both readings.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! spawner_clocks`):
//!   - furnace_slowed_at_once -> `a_slow_reaches_a_furnaces_clock_on_the_tick_after_its_hit` red (35 on the hit's tick);
//!   - wave_held_from_h1 -> `a_hits_stun_lets_a_spawners_clock_take_one_more_step` red (it stands at once), and
//!     `on_the_17456_tables_a_hits_stun_steps_the_clock_on_its_last_tick` red;
//!   - wave_step_on_h1_on_17456 -> `on_the_17456_tables_a_hits_stun_steps_the_clock_on_its_last_tick` red (client 17.456,
//!     RoyaleSim 0.1.74: spawner.HIT_HOLD_START = client172612006_hold_from_next_tick still steps on the tick after the hit).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, SpawnSpeedRead, SpawnerHitHoldStart};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A blue `spawner` held on (9000, 9000) and a red `hitter` held 4500 ahead of it, both topped up and every other unit killed
/// as it comes: the steps of the spawner's clock from the tick of its first hit, over 14 ticks (a tick that reloads it gives a
/// negative one).
fn steps_from_first_hit(cfg: BattleConfig, spawner: &str, hitter: &str) -> Vec<i32> {
    steps_from_hit(cfg, spawner, hitter, 14, false)
}

/// `steps_from_first_hit` over `n` ticks, the hitter killed on the tick after its first hit when `once`.
fn steps_from_hit(cfg: BattleConfig, spawner: &str, hitter: &str, n_ticks: usize, once: bool) -> Vec<i32> {
    let mut s = BattleState::new(0, cfg);
    let (at, from) = (n(9000, 9000), n(9000, 13500));
    let sp = s.scenario_spawn_now(Team::Blue, spawner, at, None).expect("the spawner");
    for _ in 0..30 {
        assert!(s.debug_set_pos(sp, at));
        s.tick();
    }
    let h = s.scenario_spawn_now(Team::Red, hitter, from, None).expect("the hitter");
    let top = |s: &BattleState, id: EntityId| s.entity(id).expect("it stands").max_hp;
    let (mut out, mut first) = (Vec::new(), false);
    for _ in 0..300 {
        let a = top(&s, sp);
        assert!(s.debug_set_pos(sp, at) && s.debug_set_hp(sp, a));
        if s.entity(h).is_some() {
            let b = if once && first { 0 } else { top(&s, h) };
            assert!(s.debug_set_pos(h, from) && s.debug_set_hp(h, b));
        }
        let others: Vec<EntityId> = s.entities().filter(|e| e.id != sp && e.id != h && e.kind == royalesim::entity::EntityKind::Troop).map(|e| e.id).collect();
        for o in others {
            assert!(s.debug_set_hp(o, 0));
        }
        let before = s.entity(sp).expect("the spawner").spawn_ms;
        s.tick();
        let e = s.entity(sp).expect("the spawner");
        first |= e.hp < a;
        if first {
            out.push(before - e.spawn_ms);
            if out.len() == n_ticks {
                return out;
            }
        }
    }
    panic!("the scene drifted: {hitter} hit the {spawner} on {} ticks", out.len());
}

fn under(read: SpawnSpeedRead, hold: SpawnerHitHoldStart) -> BattleConfig {
    let mut c = config();
    c.calib.spawn_speed_read = read;
    c.calib.spawner_hit_hold_start = hold;
    under_16635(&mut c);
    c
}

/// An Ice Wizard's first shot lands on a Furnace: its clock steps 50 on the hit's tick and 35 from the next; a Witch's is
/// slowed on the hit's own tick. Plant: furnace_slowed_at_once.
#[test]
fn a_slow_reaches_a_furnaces_clock_on_the_tick_after_its_hit() {
    let (new, old) = (SpawnSpeedRead::Client16635IntervalStartOfTick, SpawnSpeedRead::Client16635EndOfTick);
    let hold = config().calib.spawner_hit_hold_start;
    assert_eq!(steps_from_first_hit(under(new, hold), "FirespiritHut", "IceWizard")[..4], [50, 35, 35, 35], "the Furnace");
    assert_eq!(steps_from_first_hit(under(old, hold), "FirespiritHut", "IceWizard")[..4], [35, 35, 35, 35], "the Furnace under the old arm");
    for arm in [new, old] {
        assert_eq!(steps_from_first_hit(under(arm, hold), "Witch", "IceWizard")[..4], [35, 35, 35, 35], "{arm:?}: the Witch");
    }
    let mut older = under(new, hold);
    older.calib.card_table = CardTable::Client160402017Install;
    assert_eq!(steps_from_first_hit(older, "FirespiritHut", "IceWizard")[..2], [35, 35], "a table before 16.635 plays the old arm");
    assert_eq!(config().calib.spawn_speed_read, new, "shipped");
}

/// One Ice Wizard's shot, its slow 50 ticks: 49 steps of 35 for the Furnace's clock (h + 1 to h + 49), 50 for a Witch's (h to
/// h + 49).
#[test]
fn a_slow_of_50_ticks_slows_49_steps_of_a_furnaces_clock() {
    let cfg = || under(SpawnSpeedRead::Client16635IntervalStartOfTick, config().calib.spawner_hit_hold_start);
    for (spawner, first, slowed) in [("FirespiritHut", 1, 49), ("Witch", 0, 50)] {
        let st = steps_from_hit(cfg(), spawner, "IceWizard", 55, true);
        let on: Vec<usize> = (0..st.len()).filter(|k| st[*k] == 35).collect();
        assert_eq!(on, (first..first + slowed).collect::<Vec<_>>(), "{spawner}: the slowed steps from its hit: {st:?}");
    }
}

/// An Electro Wizard's first zap stuns a Witch and a Furnace: the clock steps 50 on the hit's tick and on the next, then stands
/// for the rest of the hold; under the old arm it stands from the tick after the hit. The holds end together, so the new arm
/// puts the wave back one tick less. Plant: wave_held_from_h1.
#[test]
fn a_hits_stun_lets_a_spawners_clock_take_one_more_step() {
    let read = config().calib.spawn_speed_read;
    for spawner in ["Witch", "FirespiritHut"] {
        let new = steps_from_first_hit(under(read, SpawnerHitHoldStart::Client16635OneMoreStep), spawner, "ElectroWizard");
        let old = steps_from_first_hit(under(read, SpawnerHitHoldStart::HoldsAtOnce), spawner, "ElectroWizard");
        assert_eq!(new[..4], [50, 50, 0, 0], "{spawner}: {new:?}");
        assert_eq!(old[..4], [50, 0, 0, 0], "{spawner} under the old arm: {old:?}");
        assert_eq!(new[2..], old[2..], "{spawner}: the holds end together");
        assert!(new.contains(&0) && *new.last().expect("14 steps") == 50, "{spawner}: the clock runs again within the 14 ticks: {new:?}");
        assert_eq!(new.iter().sum::<i32>(), old.iter().sum::<i32>() + 50, "{spawner}: one step more");
    }
    assert_eq!(config().calib.spawner_hit_hold_start, SpawnerHitHoldStart::Client16635OneMoreStep, "shipped");
}

/// The steps of `spawner`'s clock from an Electro Wizard's first zap under `new` against the same scene under holds_at_once
/// (`old`): the clock stands from the tick after the hit, as under the old arm, and takes the one step more on the hold's
/// last tick (the last 0 of the old arm's steps).
fn steps_on_the_holds_last_tick(new: BattleConfig, spawner: &str, what: &str) {
    let mut held = new.clone();
    held.calib.spawner_hit_hold_start = SpawnerHitHoldStart::HoldsAtOnce;
    let st = steps_from_first_hit(new, spawner, "ElectroWizard");
    let old = steps_from_first_hit(held, spawner, "ElectroWizard");
    let last = (1..old.len()).filter(|&k| old[k] == 0).max().unwrap_or_else(|| panic!("{what} {spawner}: no hold: {old:?}"));
    assert!(last >= 2 && last + 1 < old.len() && old[last + 1] > 0, "{what} {spawner}: the hold ends within the 14 ticks: {old:?}");
    assert!(old[1..=last].iter().all(|&x| x == 0), "{what} {spawner}: one hold: {old:?}");
    assert_eq!(st[1], 0, "{what} {spawner}: no step on the tick after the hit: {st:?}");
    for k in 0..st.len() {
        let want = if k == last { old[last + 1] } else { old[k] };
        assert_eq!(st[k], want, "{what} {spawner}: step {k}: {st:?} against holds_at_once {old:?}");
    }
}

/// spawner.HIT_HOLD_START = client172612006_hold_from_next_tick (RoyaleSim 0.1.74), run by both 17.456 setups: an Electro
/// Wizard's first zap holds a Witch's and a Furnace's clock from the tick after the hit, and the clock takes its one step
/// more on the hold's last tick, so a wave due on the tick after the hit comes on the hold's last tick and every later one
/// on the tick client16635_one_more_step gives it. Plant: wave_step_on_h1_on_17456.
#[test]
fn on_the_17456_tables_a_hits_stun_steps_the_clock_on_its_last_tick() {
    use royalesim::state::SpawnerHitHoldStart as Arm;
    let read = config().calib.spawn_speed_read;
    for spawner in ["Witch", "FirespiritHut"] {
        steps_on_the_holds_last_tick(under(read, Arm::Client172612006HoldFromNextTick), spawner, "the 16.635 table");
        let new = steps_from_first_hit(under(read, Arm::Client172612006HoldFromNextTick), spawner, "ElectroWizard");
        let one = steps_from_first_hit(under(read, Arm::Client16635OneMoreStep), spawner, "ElectroWizard");
        assert_eq!(new.iter().sum::<i32>(), one.iter().sum::<i32>(), "{spawner}: as many steps as client16635_one_more_step");
    }
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let db = royalesim::card::CardDb::load_table(table).unwrap_or_else(|e| panic!("{table:?}: {e}"));
        let calib = calib_for_table(&db);
        assert_eq!(calib.card_table, table);
        assert_eq!(calib.spawner_hit_hold_start, Arm::Client172612006HoldFromNextTick, "{table:?}: the arm its setup runs");
        let mut cfg = BattleConfig::with_cards(db);
        cfg.calib = calib;
        for spawner in ["Witch", "FirespiritHut"] {
            steps_on_the_holds_last_tick(cfg.clone(), spawner, &format!("{table:?}"));
        }
    }
    let mut older = under(read, Arm::Client172612006HoldFromNextTick);
    older.calib.card_table = CardTable::Client160402017Install;
    let mut older_held = older.clone();
    older_held.calib.spawner_hit_hold_start = Arm::HoldsAtOnce;
    assert_eq!(steps_from_first_hit(older, "Witch", "ElectroWizard"), steps_from_first_hit(older_held, "Witch", "ElectroWizard"), "a table before 16.635 plays holds_at_once");
    assert_eq!(config().calib.spawner_hit_hold_start, Arm::Client16635OneMoreStep, "the ledger keeps client16635_one_more_step");
}
