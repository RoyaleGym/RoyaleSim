//! THE LITTLE PRINCE'S RAMP ACROSS A SAVE (state.rs `RampRun::walked`, `note_ramp_walks`, `ramp_pass`; card.rs
//! `RampDef`), on the 16.635 and the 17.456 table, each table its own test.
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
//! carried LittlePrinceLvlMax (x3 hit speed) where the other had dropped it; the same after his press, on his walk once
//! his cast's hold is over. A first update later in the same tick rebuilt that column for its fresh units alone, so the
//! walk he took on that tick ran no grace down either, save or no save, and his reset came a tick late: a Tombstone's
//! Skeleton emitted at the end of the Move phase, or another Little Prince's guard taking its birth step in the Reap.
//! His run now saves the walk as the move pass ends (`note_ramp_walks`), and `ramp_pass` reads it from there.
//!
//! WHAT IS PINNED, on each table under its own client's arms (the behaviour first, the saved `walked` bit after it, so
//! a run on the old code stops at the behaviour):
//!   1. the scene: blue's Little Prince, played at (9000, 9000), ramps on red Minions to his third speed and walks off
//!      when they are gone; over the walk his grace reads 250, 200, 150, 100, 50, 0 and -50, his count going to 0 on the
//!      seventh walking tick (combat.RAMP_GRACE_RESET = client16402_below_zero) and his level buff coming off on the
//!      next (combat.RAMP_LEVEL_DROP = client16402_after_the_attack);
//!   2. a battle saved after ANY tick from his play to 20 ticks past that reset loads to the same hash and hashes as the
//!      unsaved battle on each of the next 12 ticks; the battle loaded from the save just before his first walking
//!      Status reads grace 250 one tick on, as the unsaved one does, and that save carries the walk (`walked`);
//!   3. the same from his press (the guard scene: a red Knight, Archer and Minions): every save from the press to 20
//!      ticks past the reset of his first walk after it, the save before that walk's first Status included;
//!   4. a blue Tombstone whose first Skeleton is emitted on his second walking move pass moves nothing of (1): his
//!      grace reads the same seven values and his count goes on the same tick;
//!   5. likewise a red Little Prince's guard born (its birth step, `guard_birth_step`) on that move pass's tick.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! little_prince_save_load`):
//!   * `ramp_walk_from_scratch` -- `ramp_pass` reads the unsaved scratch column again: (2), (3), (4) and (5) go red on
//!     both tables ((2) and (3) at the loaded battle's first walking Status, (4) and (5) at the grace over the walk), (1)
//!     stays green.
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
/// Ticks recorded after his play (or his press): his walk off the Minions starts some 140 in, his first walk after the
/// press some 110 in.
const LIMIT: u32 = 260;
/// Ticks a loaded battle is held against the unsaved one.
const W: u32 = 12;
/// The walk scene's reds: Minions for him to ramp on, a Knight on the far side.
const WALK_REDS: [(&str, (i32, i32)); 2] = [("Minions", (9000, 12500)), ("Knight", (14500, 14000))];
/// The press scene's reds (the audit probe's "safe" scene).
const PRESS_REDS: [(&str, (i32, i32)); 3] = [("Knight", (9000, 14200)), ("Archer", (11000, 14000)), ("Minions", (8000, 13500))];
/// The Tombstone's point, in blue's back corner, out of every other unit's way.
const TOMB: (i32, i32) = (1500, 2500);
/// Red's Little Prince in (5): red's far corner, out of blue's Little Prince's way.
const RED_LP: (i32, i32) = (17000, 31000);
/// What his grace reads after each of his seven walking ticks, 300 a shot (LP_SetGrace), 50 off each.
const WALK_GRACE: [i32; 7] = [250, 200, 150, 100, 50, 0, -50];
const T16635: (CardTable, &str) = (CardTable::Client160635007Nov03, "16.635");
const T17456: (CardTable, &str) = (CardTable::Client172612006, "17.456");

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// One recorded tick: the tick that ran, the hash after it, his run (count, grace, walked) from the snapshot, whether he
/// carries a level buff (LittlePrinceLvl*) and LittlePrinceLvlMax, how many blue Skeletons and red guards stand.
#[derive(Clone, Debug)]
struct Tick {
    tick: u32,
    hash: u64,
    count: u64,
    grace: i64,
    walked: bool,
    lvl: bool,
    max: bool,
    skeletons: usize,
    guards: usize,
}

/// His run (`lp`'s) as the snapshot holds it: (count, grace_ms, walked), `walked` false where the field is absent (it is
/// written only when set); (0, i64::MIN, false) once he has no run (gone).
fn run_of(blob: &[u8], lp: EntityId) -> (u64, i64, bool) {
    let snap: Value = serde_json::from_slice(blob).expect("a snapshot is JSON");
    let mine = |r: &&Value| r["id"]["index"].as_u64() == Some(u64::from(lp.index)) && r["id"]["generation"].as_u64() == Some(u64::from(lp.generation));
    let r = snap["warps"]["ramps"].as_array().and_then(|a| a.iter().find(mine));
    match r.map(|r| (r["count"].as_u64(), r["grace_ms"].as_i64(), r["walked"].as_bool().unwrap_or(false))) {
        Some((Some(count), Some(grace), walked)) => (count, grace, walked),
        _ => (0, i64::MIN, false),
    }
}

/// What a scene puts down beside blue's Little Prince.
#[derive(Clone, Copy)]
enum Extra {
    None,
    /// A blue Tombstone whose deploy runs out so that its first Skeleton is emitted on this tick (a spawner's first
    /// emission comes at the end of the Move phase of the tick its deploy timer reaches 0).
    Tomb(u32),
    /// Red's Little Prince standing at RED_LP (`record` presses his button).
    RedLp,
}

/// The audit probe's scene on `table`: `reds` standing, blue's Little Prince played at (9000, 9000) on START, and the
/// `extra`. Returns the battle after his play's tick and his id.
fn scene(table: CardTable, reds: &[(&str, (i32, i32))], extra: Extra) -> (BattleState, EntityId) {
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
    let mut spawns: Vec<(Team, &str, Vec2, Option<i32>)> = reds.iter().map(|&(c, p)| (Team::Red, c, n(p), None)).collect();
    if matches!(extra, Extra::RedLp) {
        spawns.push((Team::Red, "LittlePrince", n(RED_LP), None));
    }
    s.scenario_spawn_batch(&spawns).expect("the reds");
    if let Extra::Tomb(e) = extra {
        let ms = (e + 1 - START) as i32 * s.config().calib.tick_ms;
        s.scenario_spawn_copy_deploying(&[(Team::Blue, "Tombstone", n(TOMB), None, None)], &[ms]).expect("the Tombstone");
    }
    s.deploy(Team::Blue, "LittlePrince", n((9000, 9000))).expect("his play");
    s.tick();
    let lp = find_live(&s, Team::Blue, "LittlePrince").first().map(|e| e.id).expect("the Little Prince is on the board");
    (s, lp)
}

/// LIMIT ticks of the scene, each recorded with the snapshot saved after it; red's button pressed on `red_press`.
fn record(s: &mut BattleState, lp: EntityId, red_press: Option<u32>) -> (Vec<Tick>, Vec<Vec<u8>>) {
    let names = &s.cards().buff_names;
    let id_of = |k: usize| k as u16 + 1;
    let max_buff = id_of(names.iter().position(|b| b == "LittlePrinceLvlMax").expect("the LittlePrinceLvlMax row"));
    let lvl_buffs: Vec<u16> = names.iter().enumerate().filter(|(_, b)| b.starts_with("LittlePrinceLvl")).map(|(k, _)| id_of(k)).collect();
    assert!(lvl_buffs.len() >= 2, "the level buff rows: {lvl_buffs:?}");
    let mut ticks = Vec::new();
    let mut blobs = Vec::new();
    for _ in 0..LIMIT {
        let tick = s.tick_count();
        if red_press == Some(tick) {
            s.press_ability_button(Team::Red, 0).expect("red's press");
        }
        s.tick();
        let blob = s.save();
        let (count, grace, walked) = run_of(&blob, lp);
        let me = s.entity(lp);
        let lvl = me.as_ref().is_some_and(|e| e.buffs.iter().any(|b| lvl_buffs.contains(&b.id)));
        let max = me.as_ref().is_some_and(|e| e.buffs.iter().any(|b| b.id == max_buff));
        let skeletons = find_live(s, Team::Blue, "Skeleton").len();
        let guards = find_live(s, Team::Red, "ChampionGuard").len();
        ticks.push(Tick { tick, hash: s.state_hash(), count, grace, walked, lvl, max, skeletons, guards });
        blobs.push(blob);
    }
    (ticks, blobs)
}

/// The index of the first tick his grace ran down from a shot's 300 with a count on: the Status that read his first
/// walking step. Asserts the scene: he carries a level buff as he walks off, and the walk leaves room for the checks.
fn walk_start(ticks: &[Tick], what: &str) -> usize {
    let j = (1..ticks.len()).find(|&k| ticks[k].count > 0 && ticks[k - 1].grace == 300 && ticks[k].grace == 250).unwrap_or_else(|| panic!("{what}: the scene: his grace never ran down from a shot"));
    assert!(ticks[j - 1].lvl, "{what}: the scene: he walks off with a level buff {:?}", ticks[j - 1]);
    assert!(j + 8 + 20 + W as usize <= ticks.len(), "{what}: the scene: his walk starts too late to check ({j})");
    j
}

/// (1), (2), (4) and (5): the walk scene's Little Prince walks off at his third speed (count 6 and more,
/// LittlePrinceLvlMax).
fn third_speed(ticks: &[Tick], j: usize, what: &str) {
    assert!(ticks[j - 1].count >= 6 && ticks[j - 1].max, "{what}: the scene: he walks off at his third speed {:?}", ticks[j - 1]);
}

/// (1), (4) or (5): over his walk his grace reads WALK_GRACE, his count holds and goes to 0 on the seventh walking tick,
/// and his level buff comes off on the tick after.
fn assert_walk(ticks: &[Tick], j: usize, what: &str) {
    let grace: Vec<i64> = ticks[j..j + 7].iter().map(|t| t.grace).collect();
    assert_eq!(grace, WALK_GRACE.map(i64::from).to_vec(), "{what}: his grace over the walk (ticks {}..)", ticks[j].tick);
    let count = ticks[j - 1].count;
    let counts: Vec<u64> = ticks[j..j + 7].iter().map(|t| t.count).collect();
    assert_eq!(counts, [count, count, count, count, count, count, 0].to_vec(), "{what}: his count goes on the seventh walking tick");
    assert!(ticks[j + 6].lvl && !ticks[j + 7].lvl, "{what}: his level buff comes off the tick after the reset: {:?} {:?}", ticks[j + 6], ticks[j + 7]);
}

/// (2) or (3): the battle loaded from the save before his first walking Status runs his grace down there; every save
/// from the first recorded tick to 20 ticks past his reset loads to its hash and hashes as the unsaved battle for W
/// ticks; then the saved walk itself.
fn assert_resumes(ticks: &[Tick], blobs: &[Vec<u8>], lp: EntityId, j: usize, what: &str) {
    let mut first = BattleState::load(&blobs[j - 1]).unwrap_or_else(|e| panic!("{what}: the save does not load: {e}"));
    first.tick();
    let (count, grace, walked) = run_of(&first.save(), lp);
    assert_eq!((count, grace), (ticks[j].count, 250), "{what}: the loaded battle's first walking Status (the unsaved one reads 250)");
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
                run_of(&l.save(), lp),
                (ticks[k + d].count, ticks[k + d].grace, ticks[k + d].walked)
            );
        }
        checked += 1;
    }
    assert_eq!(checked, j + 28, "{what}: every save point was checked");
    // The walk his Status read is in the save before it, and in the loaded battle's after it.
    assert_eq!(run_of(&blobs[j - 1], lp), (ticks[j - 1].count, 300, true), "{what}: the save before his first walking Status carries the walk");
    assert!(walked, "{what}: the loaded battle's run carries the walk of its first tick");
}

/// (1) The scene: the seven walking ticks run his grace down 50 each and the seventh resets him.
fn walk_off((table, what): (CardTable, &str)) {
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::None);
    let (ticks, _) = record(&mut s, lp, None);
    let j = walk_start(&ticks, what);
    third_speed(&ticks, j, what);
    assert_walk(&ticks, j, what);
}

/// (2) A save after any tick of the scene resumes as the unsaved battle runs on. Plant: ramp_walk_from_scratch.
fn resumes_on_the_walk((table, what): (CardTable, &str)) {
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::None);
    let (ticks, blobs) = record(&mut s, lp, None);
    let j = walk_start(&ticks, what);
    third_speed(&ticks, j, what);
    assert_resumes(&ticks, &blobs, lp, j, what);
}

/// (3) His press, once he has deployed; a save after any tick from it resumes as the unsaved battle runs on, through his
/// first walk after the cast's hold. Plant: ramp_walk_from_scratch.
fn resumes_after_the_press((table, what): (CardTable, &str)) {
    let (mut s, lp) = scene(table, &PRESS_REDS, Extra::None);
    for _ in 0..80 {
        if s.entity(lp).is_some_and(|e| !e.deploying) {
            break;
        }
        s.tick();
    }
    assert!(s.entity(lp).is_some_and(|e| !e.deploying), "{what}: the scene: he never finished deploying");
    s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{what}: his press: {e:?}"));
    let (ticks, blobs) = record(&mut s, lp, None);
    let j = walk_start(&ticks, what);
    assert_resumes(&ticks, &blobs, lp, j, what);
}

/// (4) A Tombstone's first Skeleton emitted on one of his walking ticks takes nothing off his walk. Plant:
/// ramp_walk_from_scratch.
fn skeleton_on_the_walk((table, what): (CardTable, &str)) {
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::None);
    let (base, _) = record(&mut s, lp, None);
    let j = walk_start(&base, what);
    third_speed(&base, j, what);
    // His second walking move pass is the tick of record j: aim the Tombstone's first emission at it.
    let on = base[j].tick;
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::Tomb(on));
    let (ticks, _) = record(&mut s, lp, None);
    let jt = walk_start(&ticks, what);
    assert_eq!(ticks[jt].tick, base[j].tick, "{what}: the scene: the Tombstone moves his walk");
    let e = ticks.iter().position(|t| t.skeletons > 0).unwrap_or_else(|| panic!("{what}: the scene: the Tombstone never emitted"));
    assert_eq!(ticks[e].tick, on, "{what}: the scene: its first Skeleton came on tick {}, not on his second walking move pass", ticks[e].tick);
    assert_walk(&ticks, jt, what);
    assert!(ticks[e].walked, "{what}: his run carries the walk of the emission's tick {}", ticks[e].tick);
}

/// (5) A red Little Prince's guard born on one of his walking ticks takes nothing off his walk. Plant:
/// ramp_walk_from_scratch.
fn guard_born_on_the_walk((table, what): (CardTable, &str)) {
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::RedLp);
    let (base, _) = record(&mut s, lp, None);
    let j = walk_start(&base, what);
    third_speed(&base, j, what);
    assert!(base.iter().all(|t| t.guards == 0), "{what}: the scene: a red guard with no press");
    let on = base[j].tick;
    // The press-to-birth delay, read off a press well before the walk: a guard is born `delay` ticks after the press's tick.
    let probe = START + 40;
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::RedLp);
    let (ticks, _) = record(&mut s, lp, Some(probe));
    let born = ticks.iter().find(|t| t.guards > 0).map(|t| t.tick).unwrap_or_else(|| panic!("{what}: the scene: red's press made no guard"));
    let press = on - (born - probe);
    let (mut s, lp) = scene(table, &WALK_REDS, Extra::RedLp);
    let (ticks, _) = record(&mut s, lp, Some(press));
    let jt = walk_start(&ticks, what);
    assert_eq!(ticks[jt].tick, base[j].tick, "{what}: the scene: red's Little Prince moves his walk");
    let e = ticks.iter().position(|t| t.guards > 0).unwrap_or_else(|| panic!("{what}: the scene: red's press made no guard"));
    assert_eq!(ticks[e].tick, on, "{what}: the scene: red's guard was born on tick {}, not on his second walking move pass", ticks[e].tick);
    assert_walk(&ticks, jt, what);
    assert!(ticks[e].walked, "{what}: his run carries the walk of the guard's birth tick {}", ticks[e].tick);
}

#[test]
fn a_ramped_little_prince_walking_off_runs_his_grace_down_50_a_tick_16635() {
    walk_off(T16635);
}

#[test]
fn a_ramped_little_prince_walking_off_runs_his_grace_down_50_a_tick_17456() {
    walk_off(T17456);
}

#[test]
fn a_battle_saved_on_any_tick_of_his_walk_resumes_identically_16635() {
    resumes_on_the_walk(T16635);
}

#[test]
fn a_battle_saved_on_any_tick_of_his_walk_resumes_identically_17456() {
    resumes_on_the_walk(T17456);
}

#[test]
fn a_battle_saved_on_any_tick_after_his_press_resumes_identically_16635() {
    resumes_after_the_press(T16635);
}

#[test]
fn a_battle_saved_on_any_tick_after_his_press_resumes_identically_17456() {
    resumes_after_the_press(T17456);
}

#[test]
fn a_skeleton_emitted_on_his_walking_tick_leaves_his_grace_running_down_16635() {
    skeleton_on_the_walk(T16635);
}

#[test]
fn a_skeleton_emitted_on_his_walking_tick_leaves_his_grace_running_down_17456() {
    skeleton_on_the_walk(T17456);
}

#[test]
fn a_guard_born_on_his_walking_tick_leaves_his_grace_running_down_16635() {
    guard_born_on_the_walk(T16635);
}

#[test]
fn a_guard_born_on_his_walking_tick_leaves_his_grace_running_down_17456() {
    guard_born_on_the_walk(T17456);
}
