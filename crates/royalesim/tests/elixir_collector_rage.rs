//! THE ELIXIR COLLECTOR'S PAYOUT CLOCK UNDER A SPEED BUFF (economy.PRODUCTION_SPAWN_SPEED; state.rs `mana_pass`,
//! `production_step`), on the 16.635 and the 17.456 table at level 11.
//!
//! THE MEASUREMENT (client 15.535.29, the Elixir Collector runs): a Rage cast on a Collector of its own side sped its
//! payout timer, putting the next two payouts 10 and 27 ticks early against the control run's cadence. The Rage row
//! carries SpeedMultiplier, HitSpeedMultiplier and SpawnSpeedMultiplier 130, and its area stands on the Collector 95
//! ticks, so a clock at 130 % of TICK_MS advances 2,850 ms there where 2,500 are due. The engine's timer stepped a fixed
//! TICK_MS and paid on the same tick raged or not, which that run refutes.
//!
//! THE CLOCK, from the rows: ManaGenerateTimeMs 15000 on both tables here, loaded at the deploy end D = 19 and stepped
//! from that tick, so 300 steps of TICK_MS 50 and the first payout on 318. The overshoot carries (spawner.TIMER_LEFTOVER
//! as `mana_pass` does), and 15000 is a whole number of 50 ms steps, so every later payout is 300 ticks after the one
//! before it.
//!
//! HOW A PAYOUT IS READ: two battles on the same config, one with the Collector and one without, Blue's elixir held at
//! 2 elixir before every tick, so a payout is the tick the two part and the regen cancels.
//!
//! WHAT IS PINNED, each an exact tick count:
//!   1. unraged, the payouts fall on 318 and 618, each exactly one elixir (the engine's unit is lcm(28000, 14000) ms of
//!      regen, so 28000 raw), on both tables;
//!   2. a Rage on the Collector lands on it on 110 (the bottle flies) and hangs its 130 % row for 95 ticks, to 204: 95
//!      ticks at 65 ms instead of 50 saves 1,425 ms, 28.5 steps of 50, so the first payout comes on 290 and the next a
//!      full 300 ticks later on 590 (the clock stood 25 ms under its period);
//!   3. an Ice Wizard's slow (-30 %, 35 ms steps) costs 15 ms a tick, so the first payout is 35 ticks late, on 353, and
//!      the next on 653;
//!   4. a Freeze's -100 SpawnSpeed row composes the clock's speed to 0, so it stands for the 70 ticks the row is on the
//!      Collector and the payouts come on 388 and 688 -- and that hold is the ROW's, not the stun rule's: with
//!      economy.STUN_PAUSES_PRODUCTION off, where only the row can hold the clock, the same two ticks come;
//!   5. the key's other arm, tick_ms, is the engine as it ran: the Rage, the slow and the -100 row move nothing.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! elixir_collector_rage`):
//!   * `mana_step_ignores_spawn_speed` -- state.rs `production_step` reads the key and keeps the unbuffed step: (2), (3)
//!     and (4) go red, (1) and (5) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, ProductionSpawnSpeed};
use royalesim::status::{compose, Sel};
use royalesim::{EntityId, Team};

const COLLECTOR: &str = "Elixir Collector";
/// A blue building mid-way down its own half, native units, out of every red tower's reach.
const AT: (i32, i32) = (9000, 8000);
const LEVEL: i32 = 11;
const DECK: [&str; 8] = [COLLECTOR, "Knight", "Archer", "Giant", "Musketeer", "Fireball", "Zap", "Valkyrie"];
/// The first payout's tick with no row on the Collector: D = 19, then 300 steps of 50 ms.
const FIRST: u32 = 318;
/// One elixir in the engine's raw units: lcm(MANA_REGEN_MS_1X 28000, MANA_REGEN_MS_2X 14000).
const ELIXIR: i64 = 28000;

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn deck(names: [&str; 8]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

/// A battle on `table` under its own client's arms (tests/common `calib_for_table`), level 11.
fn battle(table: CardTable, arm: ProductionSpawnSpeed, stun_pauses: bool) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    cfg.calib.production_spawn_speed = arm;
    cfg.calib.stun_pauses_production = stun_pauses;
    cfg.decks = [deck(DECK), deck(DECK)];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    BattleState::try_new(3, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"))
}

/// The composed SpawnSpeed percent the Collector carries after this tick (`status::compose`, 100 with no row on it).
fn spawn_pct(s: &BattleState, id: EntityId) -> i32 {
    let Some(v) = s.entities().find(|v| v.id == id) else { return 100 };
    let defs = v.buffs.iter().filter(|b| b.id != 0 && b.ms > 0).map(|b| &s.cards().buffs[usize::from(b.id - 1)]);
    compose(defs, Sel::SpawnSpeed, 100)
}

/// One run: the ticks Blue's elixir parted from a battle without the Collector, each payout's gain, the Collector's id,
/// one elixir in the engine's raw units, and every tick the Collector's composed SpawnSpeed was not 100.
#[derive(Debug)]
struct Run {
    payouts: Vec<u32>,
    gains: Vec<i64>,
    sped: Vec<(u32, i32)>,
    id: EntityId,
    unit: i64,
}

impl Run {
    /// The ticks it carried a row, as a run-length-free list of (first, last, count, percent).
    fn window(&self) -> Option<(u32, u32, usize, i32)> {
        let first = *self.sped.first()?;
        let last = *self.sped.last()?;
        Some((first.0, last.0, self.sped.len(), first.1))
    }
}

/// `before(k, with)` acts on the battle with the Collector before tick k; Blue's elixir is held at 2 elixir before every
/// tick, so no payout meets the cap.
fn paired(table: CardTable, arm: ProductionSpawnSpeed, stun_pauses: bool, ticks: u32, mut before: impl FnMut(u32, &mut BattleState)) -> Run {
    let mut with = battle(table, arm, stun_pauses);
    let mut without = battle(table, arm, stun_pauses);
    with.spawn_unit(Team::Blue, COLLECTOR, at(AT), None).expect("play the Collector");
    let unit = with.elixir_raw(Team::Blue).1;
    let mut payouts = Vec::new();
    let mut gains = Vec::new();
    let mut sped = Vec::new();
    let mut cid: Option<EntityId> = None;
    for k in 0..ticks {
        for s in [&mut with, &mut without] {
            s.scenario_set_elixir_milli(Team::Blue, 2000);
        }
        before(k, &mut with);
        with.tick();
        without.tick();
        if cid.is_none() {
            cid = with.entities().find(|v| v.card == COLLECTOR).map(|v| v.id);
        }
        let id = cid.expect("the Collector is on the board");
        let pct = spawn_pct(&with, id);
        if pct != 100 {
            sped.push((k, pct));
        }
        let (w, _) = with.elixir_raw(Team::Blue);
        let (o, _) = without.elixir_raw(Team::Blue);
        if w != o {
            payouts.push(k);
            gains.push(w - o);
        }
    }
    Run { payouts, gains, sped, id: cid.expect("the Collector is on the board"), unit }
}

/// 1. The control on both tables: the 15000 ms Collector, D = 19, so 318 and 618, each one elixir.
#[test]
fn the_unraged_payouts_are_318_and_618() {
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let run = paired(table, ProductionSpawnSpeed::Buffed, true, 700, |_, _| {});
        assert_eq!(run.payouts, vec![318, 618], "{table:?}: 15000 ms from D = 19, 300 steps of 50");
        assert!(run.sped.is_empty(), "{table:?}: the Collector carried a speed row with no cast on it: {:?}", run.sped);
        assert_eq!(run.unit, ELIXIR, "{table:?}: one elixir in the engine's raw units");
        assert_eq!(run.gains, vec![ELIXIR, ELIXIR], "{table:?}: ManaCollectAmount 1, one elixir a payout");
        assert!(run.id.index < u32::MAX, "the Collector stands");
    }
}

/// 2. A Rage on the Collector: the bottle lands on 110 and its 130 % row hangs 95 ticks to 204, so the first payout
///    comes on 290 and the next on 590.
#[test]
fn a_rage_on_the_collector_saves_15_ms_a_tick_off_its_payout_clock() {
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let run = paired(table, ProductionSpawnSpeed::Buffed, true, 700, |k, s| {
            if k == 100 {
                s.spawn_unit(Team::Blue, "Rage", at(AT), None).expect("the Rage");
            }
        });
        assert_eq!(run.window(), Some((110, 204, 95, 130)), "{table:?}: the Rage's 95 ticks at 130 % on the Collector");
        // 19..=109 at 50 ms: 15000 - 91 x 50 = 10450; 110..=204 at 65: 10450 - 95 x 65 = 4275; then 50 ms a tick,
        // 4275 / 50 = 85.5, so the payout falls on 205 + 85 = 290, its clock at -25 and reloaded to 14975 (a full 300).
        assert_eq!(run.payouts, vec![290, 590], "{table:?}: 95 raged ticks x 15 ms = 1,425 ms = 28.5 steps of 50");
        assert_eq!(run.gains, vec![ELIXIR, ELIXIR], "{table:?}: the payout itself is unchanged, one elixir");
    }
}

/// 3. An Ice Wizard's slow on the Collector (-30 %: 35 ms steps) costs 15 ms a tick, so the payout lands late by the
///    same arithmetic: 35 ticks, on 353, and the next on 653.
#[test]
fn an_ice_wizards_slow_stretches_the_payout_clock() {
    let run = paired(CardTable::Client160635007Nov03, ProductionSpawnSpeed::Buffed, true, 700, |k, s| {
        if k == 100 {
            s.spawn_unit(Team::Red, "IceWizard", at(AT), None).expect("the Ice Wizard");
        }
    });
    let (first, last, ticks, pct) = run.window().expect("the slow never landed on the Collector");
    assert_eq!(pct, 70, "the slow's -30 % (the IceWizardSlowDown row)");
    assert!(first >= 100, "the slow landed before the Ice Wizard was played: {first}");
    assert_eq!(run.payouts, vec![353, 653], "a {ticks}-tick slow window ({first}..={last}) at 35 ms a tick");
    assert_eq!(run.gains, vec![ELIXIR, ELIXIR], "the payout itself is unchanged, one elixir");
}

/// 4. A Freeze's -100 SpawnSpeed row composes the clock's speed to 0, so the clock stands while the row is on the
///    Collector: the payouts come 70 ticks late, on 388 and 688. With economy.STUN_PAUSES_PRODUCTION off, where only
///    the row can hold the clock, the same two ticks come.
#[test]
fn a_full_stop_row_holds_the_clock_with_the_stun_rule_off() {
    let freeze = |k: u32, s: &mut BattleState| {
        if k == 250 {
            s.spawn_unit(Team::Red, "Freeze", at(AT), None).expect("the Freeze");
        }
    };
    let on = paired(CardTable::Client160635007Nov03, ProductionSpawnSpeed::Buffed, true, 800, freeze);
    assert_eq!(on.window(), Some((250, 319, 70, 0)), "the Freeze's -100 row, 70 ticks on the Collector");
    assert_eq!(on.payouts, vec![388, 688], "a 70-tick hold is 70 ticks late");
    let off = paired(CardTable::Client160635007Nov03, ProductionSpawnSpeed::Buffed, false, 800, freeze);
    assert_eq!(off.window(), Some((250, 319, 70, 0)), "the row is the same with the stun rule off");
    assert_eq!(off.payouts, vec![388, 688], "the -100 row holds the clock through the buff, not the stun rule");
    // The same scene under the other arm: only the stun rule is left, and it is off, so nothing holds the clock.
    let arm = paired(CardTable::Client160635007Nov03, ProductionSpawnSpeed::TickMs, false, 800, freeze);
    assert_eq!(arm.payouts, vec![318, 618], "under tick_ms the -100 row moved nothing, as the engine ran");
}

/// 5. The other arm is the engine as it ran: the Rage moves nothing.
#[test]
fn under_tick_ms_the_rage_leaves_the_cadence_alone() {
    let free = paired(CardTable::Client160635007Nov03, ProductionSpawnSpeed::TickMs, true, 700, |_, _| {});
    let raged = paired(CardTable::Client160635007Nov03, ProductionSpawnSpeed::TickMs, true, 700, |k, s| {
        if k == 100 {
            s.spawn_unit(Team::Blue, "Rage", at(AT), None).expect("the Rage");
        }
    });
    assert_eq!(raged.window(), Some((110, 204, 95, 130)), "the row is on the Collector under either arm");
    assert_eq!(raged.payouts, free.payouts, "under tick_ms the payout clock read the Rage's SpawnSpeed");
    assert_eq!(free.payouts, vec![FIRST, FIRST + 300], "the unraged cadence");
}
