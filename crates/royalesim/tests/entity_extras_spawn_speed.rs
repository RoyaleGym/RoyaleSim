//! THE spawn_speed_pct EXTRA COLUMN (py.rs ENTITY_EXTRA_FIELDS, appended after `jumping`; state.rs `entity_extras`):
//! the percent a unit's buffs make the step of its spawn and payout clocks, as hit_speed_pct is for its attack clock,
//! on the 16.635 table and on the 17.456 one under its client's arms, at level 11.
//!
//! THE CHECKS:
//!   1. `a_raged_collector_reads_130_and_its_clock_steps_by_it`: an Elixir Collector with its side's Rage on it (tests/
//!      elixir_collector_rage.rs: the row stands on it from tick 110 to 204) reads spawn_speed_pct 130 on exactly those
//!      95 ticks and 100 on every other; on every tick whose column is the one the tick before read, its payout clock
//!      falls by exactly TICK_MS x spawn_speed_pct / 100 (65 and 50), but where it pays: the column is the step
//!      `production_step` takes. The columns before it keep their places: hit_speed_pct (column 5) 130 with it,
//!      jumping (column 6) 0;
//!   2. `a_slowed_collector_reads_70_and_its_clock_steps_by_it`: under an Ice Wizard's slow (the IceWizardSlowDown row,
//!      -30 on all three columns) the Collector reads 70 and its clock steps 35 a tick, on the 16.635 table;
//!   3. `a_raged_tombstone_reads_130_and_its_clock_steps_by_it`: a Tombstone (a Spawn* spawner) under its side's Rage
//!      reads 130 while the row stands on it and 100 otherwise, and its spawn clock steps by the column on every tick
//!      that neither releases nor reloads it (spawner.SPAWN_SPEED_READ = client16635_end_of_tick sets the clock to the
//!      buffs the tick ends with, which the column reads);
//!   4. `the_column_is_100_where_the_ledgers_arm_reads_no_buffs`: under economy.PRODUCTION_SPAWN_SPEED = tick_ms the
//!      raged Collector reads 100, and under spawner.SPAWN_SPAWNER_SPAWN_SPEED = tick_ms the raged Tombstone does,
//!      while a raged Knight, which has no such clock, reads 130 under either arm.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! entity_extras_spawn_speed`):
//!   * `spawn_speed_pct_unbuffed` -- the column reads 100 whatever the buffs: (1), (2), (3) and (4) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, ProductionSpawnSpeed, SpawnSpawnerSpawnSpeed};
use royalesim::{EntityId, Team};

const LEVEL: i32 = 11;
const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];
const DECK: [&str; 8] = ["Elixir Collector", "Knight", "Archer", "Giant", "Musketeer", "Fireball", "Zap", "Valkyrie"];
/// The columns of `entity_extras`, by place: they must not move.
const SPAWN_MS: usize = 0;
const HIT_SPEED_PCT: usize = 5;
const JUMPING: usize = 6;
const SPAWN_SPEED_PCT: usize = 7;
/// A blue building mid-way down its own half, native units, out of every red tower's reach.
const AT: (i32, i32) = (9000, 8000);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn battle(table: CardTable, edit: impl FnOnce(&mut BattleConfig)) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    edit(&mut cfg);
    BattleState::try_new(3, cfg).unwrap_or_else(|e| panic!("{table:?}: the decks do not load: {e}"))
}

fn extras(s: &BattleState, id: EntityId) -> [i64; 8] {
    s.entity_extras(id).expect("the unit stands")
}

/// One tick of a clock read: (tick, the unit's extras after it, the column the tick before read, the clock before and
/// after it).
type Read = (u32, [i64; 8], i64, i64, i64);

/// The Collector at AT, Blue's bar held at 2 elixir, `cast` (the team and the card) put on it before tick 100: per tick
/// after its deploy, the read of its payout clock.
fn collector_run(s: &mut BattleState, cast: Option<(Team, &str)>) -> Vec<Read> {
    s.spawn_unit(Team::Blue, "Elixir Collector", at(AT), None).expect("the Collector");
    let mut out = Vec::new();
    let mut cid: Option<EntityId> = None;
    let mut last = 100;
    for k in 0..400u32 {
        s.scenario_set_elixir_milli(Team::Blue, 2000);
        if let (Some((team, card)), 100) = (cast, k) {
            s.spawn_unit(team, card, at(AT), None).unwrap_or_else(|e| panic!("the {card}: {e:?}"));
        }
        let before = cid.and_then(|id| s.mana_timer(id));
        s.tick();
        if cid.is_none() {
            cid = s.entities().find(|v| v.card == "Elixir Collector").map(|v| v.id);
        }
        let id = cid.expect("the Collector stands");
        if let (Some(b), Some(a)) = (before, s.mana_timer(id)) {
            if s.entity(id).is_some_and(|e| e.deploy_ms == 0) {
                let x = extras(s, id);
                out.push((k, x, last, i64::from(b), i64::from(a)));
                last = x[SPAWN_SPEED_PCT];
            }
        }
    }
    out
}

/// The steps of `run` whose column held over the tick, checked against the column: (steps read, payouts seen).
fn steps_by_column(run: &[Read], tick_ms: i64, what: &str) -> (usize, usize) {
    let (mut steps, mut reloads) = (0, 0);
    for &(k, x, last, before, after) in run {
        if after > before {
            reloads += 1; // a payout or a release reloads the clock
            continue;
        }
        if x[SPAWN_SPEED_PCT] == last {
            assert_eq!(before - after, tick_ms * x[SPAWN_SPEED_PCT] / 100, "{what}: tick {k}: the clock's step is not the column's");
            steps += 1;
        }
    }
    (steps, reloads)
}

/// 1. The raged Collector reads 130 on the Rage's 95 ticks, 100 on the rest, and its clock steps by the column.
#[test]
fn a_raged_collector_reads_130_and_its_clock_steps_by_it() {
    for table in TABLES {
        let mut s = battle(table, |_| {});
        let tick_ms = i64::from(s.config().calib.tick_ms);
        let run = collector_run(&mut s, Some((Team::Blue, "Rage")));
        let raged: Vec<u32> = run.iter().filter(|r| r.1[SPAWN_SPEED_PCT] != 100).map(|r| r.0).collect();
        assert_eq!(raged, (110..=204).collect::<Vec<u32>>(), "{table:?}: the Rage's ticks");
        for &(k, x, ..) in &run {
            let want = if (110..=204).contains(&k) { 130 } else { 100 };
            assert_eq!(x[SPAWN_SPEED_PCT], want, "{table:?}: tick {k}");
            assert_eq!(x[HIT_SPEED_PCT], want, "{table:?}: tick {k}: the Rage row's HitSpeed beside it");
            assert_eq!(x[JUMPING], 0, "{table:?}: tick {k}: jumping keeps its place");
        }
        let (steps, reloads) = steps_by_column(&run, tick_ms, &format!("{table:?}"));
        let at: Vec<u32> = run.iter().filter(|r| r.4 > r.3).map(|r| r.0).collect();
        assert_eq!((reloads, at), (2, vec![19, 290]), "{table:?}: the clock loaded at the deploy end (19) and the raged payout (290)");
        assert!(steps > 300 && run.iter().filter(|r| r.1[SPAWN_SPEED_PCT] == 130 && r.2 == 130).count() == 94, "{table:?}: {steps} steps read");
    }
}

/// 2. Under an Ice Wizard's slow the Collector reads 70 and its clock steps 35 a tick.
#[test]
fn a_slowed_collector_reads_70_and_its_clock_steps_by_it() {
    let mut s = battle(CardTable::Client160635007Nov03, |_| {});
    let tick_ms = i64::from(s.config().calib.tick_ms);
    let run = collector_run(&mut s, Some((Team::Red, "IceWizard")));
    let slowed = run.iter().filter(|r| r.1[SPAWN_SPEED_PCT] != 100).count();
    assert!(slowed >= 20, "the scene drifted: the slow stood on the Collector {slowed} ticks");
    assert!(run.iter().all(|r| [100, 70].contains(&r.1[SPAWN_SPEED_PCT])), "a column other than 100 or the slow's 70");
    let (steps, _) = steps_by_column(&run, tick_ms, "the slowed Collector");
    let slow_steps = run.iter().filter(|r| r.1[SPAWN_SPEED_PCT] == 70 && r.2 == 70 && r.4 <= r.3).count();
    assert!(steps > 200 && slow_steps >= 15, "{steps} steps read, {slow_steps} of them at 35 ms");
}

/// 3. A Tombstone under its side's Rage reads 130 while the row stands, and its spawn clock steps by the column.
#[test]
fn a_raged_tombstone_reads_130_and_its_clock_steps_by_it() {
    for table in TABLES {
        let mut s = battle(table, |c| c.decks[0][1] = "Tombstone".into());
        let tick_ms = i64::from(s.config().calib.tick_ms);
        s.spawn_unit(Team::Blue, "Tombstone", at(AT), None).expect("the Tombstone");
        let mut run: Vec<Read> = Vec::new();
        let mut tomb: Option<EntityId> = None;
        let mut last = 100;
        for k in 0..200u32 {
            if k == 60 {
                s.spawn_unit(Team::Blue, "Rage", at(AT), None).expect("the Rage");
            }
            let before = tomb.and_then(|id| s.entity_extras(id));
            s.tick();
            if tomb.is_none() {
                tomb = s.entities().find(|v| v.card == "Tombstone").map(|v| v.id);
            }
            let Some(id) = tomb else { continue };
            let (Some(b), Some(a)) = (before, s.entity_extras(id)) else { continue };
            // a clock that runs (0 while it deploys or waits on a wave)
            if b[SPAWN_MS] > 0 && a[SPAWN_MS] > 0 {
                run.push((k, a, last, b[SPAWN_MS], a[SPAWN_MS]));
            }
            last = a[SPAWN_SPEED_PCT];
        }
        let raged = run.iter().filter(|r| r.1[SPAWN_SPEED_PCT] == 130).count();
        assert!(run.iter().all(|r| r.1[SPAWN_SPEED_PCT] == r.1[HIT_SPEED_PCT]), "{table:?}: the Rage's rows carry one figure on both columns");
        assert!(run.iter().all(|r| [100, 130].contains(&r.1[SPAWN_SPEED_PCT])), "{table:?}: a column other than 100 or 130");
        let (steps, released) = steps_by_column(&run, tick_ms, &format!("{table:?}: the Tombstone"));
        assert!(raged >= 60 && steps >= 100 && released >= 1, "{table:?}: {raged} raged ticks, {steps} steps, {released} releases");
    }
}

/// 4. Under a ledger arm that steps the clock by TICK_MS whatever the buffs, the column reads 100; a unit with no such
///    clock reads its buffs' composition under either arm.
#[test]
fn the_column_is_100_where_the_ledgers_arm_reads_no_buffs() {
    for table in TABLES {
        let mut s = battle(table, |c| c.calib.production_spawn_speed = ProductionSpawnSpeed::TickMs);
        let run = collector_run(&mut s, Some((Team::Blue, "Rage")));
        assert!(run.iter().all(|r| r.1[SPAWN_SPEED_PCT] == 100), "{table:?}: a raged Collector under tick_ms reads other than 100");
        assert_eq!(run.iter().filter(|r| r.1[HIT_SPEED_PCT] == 130).count(), 95, "{table:?}: the Rage still stood 95 ticks on it");
        for arm in [SpawnSpawnerSpawnSpeed::TickMs, SpawnSpawnerSpawnSpeed::Buffed] {
            let mut s = battle(table, |c| {
                c.calib.spawn_spawner_spawn_speed = arm;
                c.decks[0][1] = "Tombstone".into();
            });
            s.spawn_unit(Team::Blue, "Tombstone", at(AT), None).expect("the Tombstone");
            s.spawn_unit(Team::Blue, "Knight", at((7000, 8000)), None).expect("the Knight");
            s.tick();
            s.spawn_unit(Team::Blue, "Rage", at((8000, 8000)), None).expect("the Rage");
            let tomb = s.entities().find(|v| v.card == "Tombstone").map(|v| v.id).expect("the Tombstone");
            let knight = s.entities().find(|v| v.card == "Knight").map(|v| v.id).expect("the Knight");
            let (mut tomb_raged, mut knight_raged) = (0, 0);
            for _ in 0..30 {
                s.tick();
                if let Some(t) = s.entity_extras(tomb).filter(|t| t[HIT_SPEED_PCT] == 130) {
                    tomb_raged += 1;
                    let want = if arm == SpawnSpawnerSpawnSpeed::TickMs { 100 } else { 130 };
                    assert_eq!(t[SPAWN_SPEED_PCT], want, "{table:?} {arm:?}: the raged Tombstone");
                }
                if let Some(n) = s.entity_extras(knight).filter(|n| n[HIT_SPEED_PCT] == 130) {
                    knight_raged += 1;
                    assert_eq!(n[SPAWN_SPEED_PCT], 130, "{table:?} {arm:?}: the raged Knight, which has no spawn clock");
                }
            }
            assert!(tomb_raged >= 10 && knight_raged >= 10, "{table:?} {arm:?}: the Rage stood {tomb_raged} and {knight_raged} ticks");
        }
    }
}
