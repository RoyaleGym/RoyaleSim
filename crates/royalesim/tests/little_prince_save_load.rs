//! THE LITTLE PRINCE'S RAMP ACROSS A SAVE (state.rs `RampRun::walked`, `note_ramp_walks`, `ramp_pass`; card.rs
//! `RampDef`), on the 16.635 and the 17.456 table.
//!
//! THE CLIENT'S ROWS (characters/little_prince.toml, the same in both packs): his ticker LP_ConstantTicker runs every
//! 50 ms, and its LP_DecrGrace sets LP_GraceTimer to max(0, LP_GraceTimer - 50 * is_moving), his own state on that
//! tick; LP_SetGrace puts it back to 300 on each shot and LP_CheckReset takes his count to 0 when it is spent. A
//! restored battle carries his state, so it runs on exactly as the one that was not saved, and nothing another unit
//! does on the tick touches his `is_moving`.
//!
//! THE DEFECT: `ramp_pass` runs in the Status phase, before the tick's move pass, and read his walk off the previous
//! tick's unsaved scratch column (`Scratch::walk_step`). A load starts that column empty, so the first tick after a
//! load ran no grace down: on both tables a save on any of the seven walking ticks of a ramped Little Prince walking off
//! dead Minions loaded with an equal hash and diverged on the next tick, and seven ticks later the loaded one still
//! carried LittlePrinceLvlMax (x3 hit speed) where the other had dropped it. A first update later in the same tick (a
//! Tombstone's Skeleton emitted at the end of the Move phase, a death spawn in the Reap) rebuilt that column for its
//! fresh units alone, so the walk he took on that tick ran no grace down either, save or no save. His run now saves the
//! walk as the move pass ends (`note_ramp_walks`), and `ramp_pass` reads it from there.
//!
//! WHAT IS PINNED, on each table under its own client's arms:
//!   1. the scene: blue's Little Prince, played at (9000, 9000), ramps on red Minions to his third speed and walks off
//!      when they are gone; over the walk his grace reads 250, 200, 150, 100, 50, 0 and -50, his count going to 0 on the
//!      seventh walking tick (combat.RAMP_GRACE_RESET = client16402_below_zero) and LittlePrinceLvlMax coming off on the
//!      next (combat.RAMP_LEVEL_DROP = client16402_after_the_attack);
//!   2. a battle saved after ANY tick from his play to 20 ticks past that reset loads to the same hash and hashes as the
//!      unsaved battle on each of the next 12 ticks; the save just before his first walking Status carries the walk
//!      (`walked`), and the battle loaded from it reads grace 250 one tick on, as the unsaved one does;
//!   3. a blue Tombstone whose first Skeleton is emitted on one of his walking ticks moves nothing of it: his grace
//!      reads the same seven values and his count goes on the same tick.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! little_prince_save_load`):
//!   * `ramp_walk_from_scratch` -- `ramp_pass` reads the unsaved scratch column again: (2) and (3) go red, (1) stays
//!     green.
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};
use serde_json::Value;

const DECK: [&str; 8] = ["LittlePrince", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"];
/// The tick the scene starts on, past the opening deploy lockout (the audit probe's `reset` start).
const START: u32 = 100;
/// Ticks recorded after his play: his walk off the Minions starts some 140 in.
const LIMIT: u32 = 260;
/// Ticks a loaded battle is held against the unsaved one.
const W: u32 = 12;
/// The Tombstone's point, in blue's back corner, out of every other unit's way.
const TOMB: (i32, i32) = (1500, 2500);
/// What his grace reads after each of his seven walking ticks, 300 a shot (LP_SetGrace), 50 off each.
const WALK_GRACE: [i32; 7] = [250, 200, 150, 100, 50, 0, -50];

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// One recorded tick: the tick that ran, the hash after it, his run (count, grace, walked) from the snapshot, whether he
/// carries LittlePrinceLvlMax, and how many blue Skeletons stand.
#[derive(Clone, Debug)]
struct Tick {
    tick: u32,
    hash: u64,
    count: u64,
    grace: i64,
    walked: bool,
    max: bool,
    skeletons: usize,
}

/// His run as the snapshot holds it: (count, grace_ms, walked), `walked` false where the field is absent (it is written
/// only when set); (0, i64::MIN, false) once he has no run (gone).
fn run_of(blob: &[u8]) -> (u64, i64, bool) {
    let snap: Value = serde_json::from_slice(blob).expect("a snapshot is JSON");
    let r = &snap["warps"]["ramps"][0];
    match (r["count"].as_u64(), r["grace_ms"].as_i64()) {
        (Some(count), Some(grace)) => (count, grace, r["walked"].as_bool().unwrap_or(false)),
        _ => (0, i64::MIN, false),
    }
}

/// The audit probe's scene on `table`: red Minions at (9000, 12500) and a red Knight at (14500, 14000) standing, blue's
/// Little Prince played at (9000, 9000) on START, and with `tomb_emits_on` a blue Tombstone put down with it whose
/// deploy runs out so that its first Skeleton is emitted on that tick (a spawner's first emission comes at the end of
/// the Move phase of the tick its deploy timer reaches 0). Returns the battle after his play's tick and his id.
fn scene(table: CardTable, tomb_emits_on: Option<u32>) -> (BattleState, EntityId) {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    let deck: Vec<String> = DECK.iter().map(|s| s.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(3, cfg).unwrap_or_else(|e| panic!("the decks load: {e}"));
    s.scenario_set_tick(START);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.scenario_spawn_batch(&[(Team::Red, "Minions", n((9000, 12500)), None), (Team::Red, "Knight", n((14500, 14000)), None)]).expect("the reds");
    if let Some(e) = tomb_emits_on {
        let ms = (e + 1 - START) as i32 * s.config().calib.tick_ms;
        s.scenario_spawn_copy_deploying(&[(Team::Blue, "Tombstone", n(TOMB), None, None)], &[ms]).expect("the Tombstone");
    }
    s.deploy(Team::Blue, "LittlePrince", n((9000, 9000))).expect("his play");
    s.tick();
    let lp = find_live(&s, Team::Blue, "LittlePrince").first().map(|e| e.id).expect("the Little Prince is on the board");
    (s, lp)
}

/// LIMIT ticks of the scene, each recorded with the snapshot saved after it.
fn record(s: &mut BattleState, lp: EntityId) -> (Vec<Tick>, Vec<Vec<u8>>) {
    let max_buff = s.cards().buff_names.iter().position(|b| b == "LittlePrinceLvlMax").expect("the LittlePrinceLvlMax row") as u16 + 1;
    let mut ticks = Vec::new();
    let mut blobs = Vec::new();
    for _ in 0..LIMIT {
        let tick = s.tick_count();
        s.tick();
        let blob = s.save();
        let (count, grace, walked) = run_of(&blob);
        let max = s.entity(lp).is_some_and(|e| e.buffs.iter().any(|b| b.id == max_buff));
        let skeletons = find_live(s, Team::Blue, "Skeleton").len();
        ticks.push(Tick { tick, hash: s.state_hash(), count, grace, walked, max, skeletons });
        blobs.push(blob);
    }
    (ticks, blobs)
}

/// The index of the first tick his grace ran down from a shot's 300 with a count on: the Status that read his first
/// walking step. Asserts the scene: he is at his third speed (count 6 and more, LittlePrinceLvlMax) as he walks off.
fn walk_start(ticks: &[Tick], what: &str) -> usize {
    let j = (1..ticks.len()).find(|&k| ticks[k].count > 0 && ticks[k - 1].grace == 300 && ticks[k].grace == 250).unwrap_or_else(|| panic!("{what}: the scene: his grace never ran down from a shot"));
    assert!(ticks[j - 1].count >= 6 && ticks[j - 1].max, "{what}: the scene: he walks off at his third speed {:?}", ticks[j - 1]);
    assert!(j + 8 + 20 + W as usize <= ticks.len(), "{what}: the scene: his walk starts too late to check ({j})");
    j
}

/// (1) or (3): over his walk his grace reads WALK_GRACE, his count holds and goes to 0 on the seventh walking tick, and
/// LittlePrinceLvlMax comes off on the tick after.
fn assert_walk(ticks: &[Tick], j: usize, what: &str) {
    let grace: Vec<i64> = ticks[j..j + 7].iter().map(|t| t.grace).collect();
    assert_eq!(grace, WALK_GRACE.map(i64::from).to_vec(), "{what}: his grace over the walk (ticks {}..)", ticks[j].tick);
    let count = ticks[j - 1].count;
    let counts: Vec<u64> = ticks[j..j + 7].iter().map(|t| t.count).collect();
    assert_eq!(counts, [count, count, count, count, count, count, 0].to_vec(), "{what}: his count goes on the seventh walking tick");
    assert!(ticks[j + 6].max && !ticks[j + 7].max, "{what}: LittlePrinceLvlMax comes off the tick after the reset: {:?} {:?}", ticks[j + 6], ticks[j + 7]);
}

fn tables() -> [(CardTable, &'static str); 2] {
    [(CardTable::Client160635007Nov03, "16.635"), (CardTable::Client172612006, "17.456")]
}

/// (1) The scene, on both tables: the seven walking ticks run his grace down 50 each and the seventh resets him.
#[test]
fn a_ramped_little_prince_walking_off_runs_his_grace_down_50_a_tick() {
    for (table, what) in tables() {
        let (mut s, lp) = scene(table, None);
        let (ticks, _) = record(&mut s, lp);
        let j = walk_start(&ticks, what);
        assert_walk(&ticks, j, what);
    }
}

/// (2) A save after any tick of the scene resumes as the unsaved battle runs on. Plant: ramp_walk_from_scratch.
#[test]
fn a_battle_saved_on_any_tick_of_his_walk_resumes_identically() {
    for (table, what) in tables() {
        let (mut s, lp) = scene(table, None);
        let (ticks, blobs) = record(&mut s, lp);
        let j = walk_start(&ticks, what);
        // The save just before his first walking Status carries the walk, and the loaded battle runs his grace down
        // on that Status as the unsaved one does (it read 300 there: no walk in its empty scratch).
        assert_eq!(run_of(&blobs[j - 1]), (ticks[j - 1].count, 300, true), "{what}: the save before his first walking Status");
        let mut first = BattleState::load(&blobs[j - 1]).unwrap_or_else(|e| panic!("{what}: the save does not load: {e}"));
        first.tick();
        assert_eq!(run_of(&first.save()), (ticks[j].count, 250, true), "{what}: the loaded battle's first walking Status");
        let mut checked = 0;
        for k in 0..j + 8 + 20 {
            let mut l = BattleState::load(&blobs[k]).unwrap_or_else(|e| panic!("{what}: the save after tick {} does not load: {e}", ticks[k].tick));
            assert_eq!(l.state_hash(), ticks[k].hash, "{what}: the battle loaded after tick {} hashes as saved", ticks[k].tick);
            for d in 1..=W as usize {
                l.tick();
                assert_eq!(
                    l.state_hash(),
                    ticks[k + d].hash,
                    "{what}: the battle saved after tick {} diverged on tick {} (his run {:?} loaded, {:?} unsaved)",
                    ticks[k].tick,
                    ticks[k + d].tick,
                    run_of(&l.save()),
                    (ticks[k + d].count, ticks[k + d].grace, ticks[k + d].walked)
                );
            }
            checked += 1;
        }
        assert_eq!(checked, j + 28, "{what}: every save point was checked");
    }
}

/// (3) A Tombstone's first Skeleton emitted on one of his walking ticks takes nothing off his walk. Plant:
/// ramp_walk_from_scratch.
#[test]
fn a_skeleton_emitted_on_his_walking_tick_leaves_his_grace_running_down() {
    for (table, what) in tables() {
        let (mut s, lp) = scene(table, None);
        let (base, _) = record(&mut s, lp);
        let j = walk_start(&base, what);
        // His second walking move pass is the tick of record j: aim the Tombstone's first emission at it.
        let on = base[j].tick;
        let (mut s, lp) = scene(table, Some(on));
        let (ticks, _) = record(&mut s, lp);
        let jt = walk_start(&ticks, what);
        assert_eq!(ticks[jt].tick, base[j].tick, "{what}: the scene: the Tombstone moves his walk");
        let e = ticks.iter().position(|t| t.skeletons > 0).unwrap_or_else(|| panic!("{what}: the scene: the Tombstone never emitted"));
        assert!(ticks[..e].iter().all(|t| t.skeletons == 0), "{what}: the scene");
        assert!(
            e + 1 >= jt && e + 1 < jt + 6,
            "{what}: the scene: its first Skeleton came on tick {}, not on one of his walking move passes ({}..{})",
            ticks[e].tick,
            ticks[jt - 1].tick,
            ticks[jt + 5].tick
        );
        assert!(ticks[e].walked, "{what}: his run carries the walk of the emission's tick {}", ticks[e].tick);
        assert_walk(&ticks, jt, what);
    }
}
