//! THE RONIN'S COUNTER ON CLIENT 17.456 (tools/extract_cards.py `parry`, its `stun_gate`; card.rs `ParryDef`,
//! `ParryStunGate`, `parry_of`; state.rs `parry_pass`, `parry_stun_gate_holds`, `fire_scheduled`), at level 11.
//!
//! THE LAW, read off the client 17.456 rows. No 17.456 capture exists yet, so nothing here is measured.
//!   - The counter is 16.635's (tests/parry.rs): Cooldown 3500, DefenseScalar 0, the reflect twice the countered hit,
//!     its instigator group's delays [50, 300, 150] for the stun, the reflect and an effect.
//!   - Its stun row stops the attack clock too: hit speed -100 where 16.635 had -95, beside speed and spawn speed -100.
//!     So under status.FULL_STOP_BUFF_IS_STUN = stun_timer_speed_and_hit_speed_zero the countered attacker is HELD (the
//!     stun timer), where 16.635's slowed it.
//!   - The stun's spawn runs behind a filter at its place in the group: it lands only when the attacker is not the
//!     Golden Knight's unit row while DASHING (calibration parry.STUN_GATE_DASHING = dash_flight: an ordinary dash's
//!     flight, or a dash chain's Dash phase). The gate is read when the stun lands: on the counter tick for a stun of one
//!     tick or less (the Ronin's 50 ms), when its scheduled entry fires for a later one.
//!
//! THE 17.456 TABLE: the engine ships no 17.456 card table yet, so the table here is the 16.635 one with the Ronin's card
//! and unit records swapped for the 17.456 ones the extractor writes (tests/data/ronin_17456.json: the two records of
//! `tools/extract_cards.py --vintage 172612006 --census --out`; they differ from 16.635's in the counter block and the
//! graph's filter alone).
//!
//! THE SCENES. The duel: a blue Ronin on (9000, 13500), a red Knight on (9000, 14700), from tick 200 (tests/parry.rs's).
//! The chain: Blue's princess towers down, a red Golden Knight on (7500, 14000) and a blue Knight held on (12700, 14000),
//! 5200 ahead of him, his button pressed after the opening. The late stun: the chain scene with a blue Ronin on
//! (7500, 12600) in his reach and no Knight; the Ronin's stun moved `D` ms into its group (a scheduled stun); on the
//! counter the Ronin is put on (7500, 8700), 5300 from him and held there, and his button pressed, so his chain dashes
//! at it while the stun waits.
//!
//! WHAT IS PINNED:
//!   1. the 17.456 table reads the gate (the Golden Knight's record) and the -100 stun; the 16.635 table carries no gate,
//!      its stun keeps -95, and its counter's Debug (inside the card fingerprint) is what it was;
//!   2. the duel: under the 17.456 table the countered Knight is held on the counter tick H, under 16.635 slowed;
//!   3. the gate across a Golden Knight's chain: it holds before his press and fails on every tick of his dash's flight;
//!      a gate naming another row (the Knight's) holds throughout;
//!   4. the late stun, for every D from 100 to 800 ms: the scheduled stun lands exactly when the gate holds at its
//!      landing, and some D lands it in his flight (dropped) and some outside it (landed); the 16.635 Ronin, ungated,
//!      stuns him in his flight.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test ronin_parry_17456`):
//!   * `parry_stun_gate_unread` -- the loader drops the gate: (1), (3) and (4) go red.
//!   * `parry_stun_gate_any_attacker` -- the gate reads no unit row: (3) goes red (the Knight-row gate fails in flight).
//!   * `parry_stun_gate_never_dashing` -- the gate reads no dash: (3) and (4) go red.
//!   * `scheduled_stun_gate_unread` -- a scheduled stun's gate is not read when it fires: (4) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource, ParryStunGate, EMBEDDED_CARDS_160635007_20261103_JSON};
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, ScheduledAction};
use royalesim::{EntityId, Team};
use serde_json::Value;

const LEVEL: i32 = 11;
const BLUE: [&str; 8] = ["Ronin", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const RED: [&str; 8] = ["GoldenKnight", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];

/// The duel (tests/parry.rs's).
const T0: u32 = 200;
const DUEL_RONIN: (i32, i32) = (9000, 13500);
const DUEL_KNIGHT: (i32, i32) = (9000, 14700);
/// The chain and the late stun.
const GK_AT: (i32, i32) = (7500, 14000);
const BAIT_AT: (i32, i32) = (12700, 14000);
const RONIN_AT: (i32, i32) = (7500, 12600);
const RONIN_FAR: (i32, i32) = (7500, 8700);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The distance between two points, native.
fn dist(a: Vec2, b: Vec2) -> i64 {
    isqrt(a.dist2(b)) / K as i64
}

/// The 16.635 table as JSON, with the Ronin's 17.456 records in place of its own when `c17456`, and its stun moved
/// `delay` ms into its instigator group when given (the scheduled path).
fn table_doc(c17456: bool, delay: Option<i32>) -> Value {
    let mut doc: Value = serde_json::from_str(EMBEDDED_CARDS_160635007_20261103_JSON).expect("the 16.635 table is JSON");
    if c17456 {
        let rec: Value = serde_json::from_str(include_str!("data/ronin_17456.json")).expect("the Ronin's records are JSON");
        for c in rec["cards"].as_array().expect("the records' cards") {
            let cards = doc["cards"].as_array_mut().expect("the table's cards");
            let k = cards.iter().position(|x| x["name"] == c["name"]).expect("the card is in the 16.635 table");
            cards[k] = c.clone();
        }
        for (name, u) in rec["units"].as_object().expect("the records' units") {
            doc["units"][name.as_str()] = u.clone();
        }
    }
    if let Some(d) = delay {
        let k = doc["cards"].as_array().expect("the table's cards").iter().position(|c| c["name"] == "Ronin").expect("the Ronin");
        doc["cards"][k]["parry"]["instigator_delays_ms"][0] = Value::from(d);
        doc["units"]["Ronin"]["parry"]["instigator_delays_ms"][0] = Value::from(d);
    }
    doc
}

fn table(c17456: bool, delay: Option<i32>) -> CardDb {
    CardDb::from_json_str(&table_doc(c17456, delay).to_string(), CardSource::DerivedJson).unwrap_or_else(|e| panic!("the table does not load: {e}"))
}

fn battle(db: CardDb) -> BattleState {
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    cfg.decks = [BLUE.iter().map(|s| s.to_string()).collect(), RED.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"))
}

/// The Ronin's counter as the battle's table loads it.
fn parry(s: &BattleState) -> royalesim::card::ParryDef {
    card_stat(s, "Ronin").parry.expect("the Ronin loads with its counter")
}

/// Run until the counter fires (the Ronin's cooldown is set): the tick it fell on.
fn to_counter(s: &mut BattleState, ronin: EntityId, hold: &[(EntityId, Vec2)], max: u32) -> u32 {
    for _ in 0..max {
        for (id, at) in hold {
            assert!(s.debug_set_pos(*id, *at), "a held unit is gone");
        }
        s.tick();
        if s.entity(ronin).is_some_and(|r| r.parry_ms > 0) {
            return s.tick_count() - 1;
        }
    }
    panic!("the scene drifted: no counter in {max} ticks");
}

/// (1) Plant: parry_stun_gate_unread.
#[test]
fn the_17456_table_reads_the_gate_and_a_stun_that_stops_the_clock() {
    let s = battle(table(true, None));
    let p = parry(&s);
    let gk = s.cards().index("GoldenKnight").expect("the Golden Knight is a card");
    assert_eq!(p.stun_gate, Some(ParryStunGate { unless: gk }), "the gate names the Golden Knight's record");
    let stun = s.cards().buffs[p.stun.buff as usize];
    assert_eq!((stun.speed_pct, stun.hit_speed_pct, stun.spawn_speed_pct), (-100, -100, -100), "the 17.456 stun row");
    assert_eq!((p.delays_ms, p.group_len, p.stun_at, p.reflect_at, p.stun.time_ms), ([50, 300, 150, 0], 3, 0, 1, 500), "the group");
    assert!(format!("{p:?}").ends_with(&format!("stun_gate: ParryStunGate {{ unless: {gk} }} }}")), "{p:?}");

    // 16.635: no gate, the -95 row, and the Debug the card fingerprint read before the gate came.
    let s0 = battle(table(false, None));
    let p0 = parry(&s0);
    assert_eq!(p0.stun_gate, None, "the 16.635 counter carries no gate");
    assert_eq!(s0.cards().buffs[p0.stun.buff as usize].hit_speed_pct, -95, "the 16.635 stun row");
    let text = format!("{p0:?}");
    assert!(text.starts_with("ParryDef { cooldown_ms: 3500,") && text.ends_with("stun_at: 0, reflect_at: 1 }"), "{text}");
}

/// (2) A plain read of the rows through status.FULL_STOP_BUFF_IS_STUN: no plant of its own.
#[test]
fn under_the_17456_table_the_countered_knight_is_held_where_16635_slows_it() {
    for (c17456, held) in [(true, true), (false, false)] {
        let mut s = battle(table(c17456, None));
        s.scenario_set_tick(T0);
        let ids = s
            .scenario_spawn_batch(&[(Team::Blue, "Ronin", n(DUEL_RONIN), None), (Team::Red, "Knight", n(DUEL_KNIGHT), None)])
            .unwrap_or_else(|(k, e)| panic!("spawn {k}: {e:?}"));
        let h = to_counter(&mut s, ids[0], &[], 80);
        let stun = parry(&s).stun.buff;
        let k = s.entity(ids[1]).expect("the Knight lives");
        assert!(k.buffs.iter().any(|b| b.id == stun + 1), "17.456 {c17456}: the stun did not land on the counter tick {h}");
        assert_eq!(k.stun_ms > 0, held, "17.456 {c17456}: held {} on the counter tick {h}", k.stun_ms);
    }
}

/// The chain scene (module doc): per tick from the press on, (the Ronin's gate before the tick, a gate naming the
/// Knight's record before the tick, how far he moved in the tick, native), and the gate before the press.
fn chain_tape(s: &mut BattleState, gk: EntityId, gates: [Option<ParryStunGate>; 2], hold: &[(EntityId, Vec2)], ticks: u32) -> Vec<(bool, bool, i64)> {
    let mut rows = Vec::new();
    for _ in 0..ticks {
        for (id, at) in hold {
            assert!(s.debug_set_pos(*id, *at), "a held unit is gone");
        }
        let before = s.entity(gk).expect("he lives").pos;
        let (a, b) = (s.parry_stun_gate_holds(gates[0], gk), s.parry_stun_gate_holds(gates[1], gk));
        s.tick();
        rows.push((a, b, dist(before, s.entity(gk).expect("he lives").pos)));
    }
    rows
}

/// A step longer than any walk (his 60, run at twice it while his press waits): a dash's.
const DASH_STEP: i64 = 300;

/// (3) Plants: parry_stun_gate_unread, parry_stun_gate_any_attacker, parry_stun_gate_never_dashing.
#[test]
fn the_gate_fails_on_every_tick_of_the_golden_knights_flight_and_only_for_his_row() {
    let mut s = battle(table(true, None));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.scenario_set_tower_hp(Team::Blue, 1, 0).unwrap();
    s.scenario_set_tower_hp(Team::Blue, 2, 0).unwrap();
    let gk = s.scenario_spawn_now(Team::Red, "GoldenKnight", n(GK_AT), None).expect("the Golden Knight");
    let bait = s.scenario_spawn_now(Team::Blue, "Knight", n(BAIT_AT), None).expect("the Knight");
    let knight_row = ParryStunGate { unless: s.cards().index("Knight").expect("the Knight is a card") };
    let gates = [parry(&s).stun_gate, Some(knight_row)];
    assert!(gates[0].is_some(), "the 17.456 Ronin carries no gate");
    let opening = chain_tape(&mut s, gk, gates, &[(bait, n(BAIT_AT))], 3);
    assert!(opening.iter().all(|r| r.0 && r.1 && r.2 < DASH_STEP), "before the press: {opening:?}");
    s.press_ability_button(Team::Red, 0).expect("the press is taken");
    let rows = chain_tape(&mut s, gk, gates, &[(bait, n(BAIT_AT))], 40);
    // A tick T whose move and the next are both a dash's: his chain was in its Dash phase when T ended (a move of the
    // tick before the blow, or of the aim, is not one of them).
    let flight: Vec<usize> = (0..rows.len() - 1).filter(|&t| rows[t].2 >= DASH_STEP && rows[t + 1].2 >= DASH_STEP).map(|t| t + 1).collect();
    assert!(flight.len() >= 2, "the scene drifted: no dash of two ticks or more: {rows:?}");
    for &t in &flight {
        assert!(!rows[t].0, "the gate held before tick {t} of his flight: {rows:?}");
    }
    assert!(rows.iter().all(|r| r.1), "a gate naming the Knight's record failed on the Golden Knight: {rows:?}");
    // From the tick after his blow on (the blow's tick may move a short last sub-step, still in flight), he stands.
    let last_dash = rows.iter().rposition(|r| r.2 >= DASH_STEP).expect("a dash");
    assert!(rows.iter().skip(last_dash + 2).all(|r| r.0), "the gate failed after his flight ended: {rows:?}");
}

/// (4) The late stun (module doc) under the 17.456 Ronin (`c17456`) or the 16.635 one, its stun `delay` ms into its
/// group: (whether the Ronin's gate held just before the stun's entry fired, whether the stun landed on him then).
fn late_stun(c17456: bool, delay: i32) -> (bool, bool) {
    let mut s = battle(table(c17456, Some(delay)));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.scenario_set_tower_hp(Team::Blue, 1, 0).unwrap();
    s.scenario_set_tower_hp(Team::Blue, 2, 0).unwrap();
    let ronin = s.scenario_spawn_now(Team::Blue, "Ronin", n(RONIN_AT), None).expect("the Ronin");
    let gk = s.scenario_spawn_now(Team::Red, "GoldenKnight", n(GK_AT), None).expect("the Golden Knight");
    let h = to_counter(&mut s, ronin, &[], 80);
    let pending = |s: &BattleState| s.scheduled().iter().any(|e| matches!(e.action, ScheduledAction::Buff { target, .. } if target == gk));
    assert!(pending(&s), "the scene drifted: the counter on {h} scheduled no stun on the Golden Knight");
    let p = parry(&s);
    s.press_ability_button(Team::Red, 0).expect("the press is taken");
    for _ in 0..60 {
        assert!(s.debug_set_pos(ronin, n(RONIN_FAR)), "the Ronin is gone");
        let holds = s.parry_stun_gate_holds(p.stun_gate, gk);
        s.tick();
        if !pending(&s) {
            let landed = s.entity(gk).expect("he lives").buffs.iter().any(|b| b.id == p.stun.buff + 1);
            return (holds, landed);
        }
    }
    panic!("the scene drifted: the stun scheduled on {h} never fired");
}

/// (4) Plants: parry_stun_gate_unread, parry_stun_gate_never_dashing, scheduled_stun_gate_unread.
#[test]
fn a_scheduled_stun_lands_exactly_when_the_gate_holds_at_its_landing() {
    let runs: Vec<(i32, bool, bool)> = (2..=16).map(|k| k * 50).map(|d| {
        let (holds, landed) = late_stun(true, d);
        (d, holds, landed)
    }).collect();
    for &(d, holds, landed) in &runs {
        assert_eq!(landed, holds, "D {d}: the stun landed {landed} where the gate held {holds}: {runs:?}");
    }
    let in_flight: Vec<i32> = runs.iter().filter(|r| !r.1).map(|r| r.0).collect();
    assert!(!in_flight.is_empty(), "no D put the stun in his flight (vacuous): {runs:?}");
    assert!(runs.iter().any(|r| r.1), "no D put the stun outside his flight (vacuous): {runs:?}");
    // The 16.635 Ronin carries no gate: the same stun, in his flight, lands.
    for d in in_flight {
        assert_eq!(late_stun(false, d), (true, true), "D {d}: the 16.635 Ronin's ungated stun");
    }
}
