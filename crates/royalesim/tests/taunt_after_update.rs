//! A TAUNT TAKES AN ENEMY MADE BEFORE ITS AREA AFTER THAT ENEMY'S OWN UPDATE (state.rs `taunt_override`,
//! `taken_after_update`, `taunt_pass`; card.rs `TauntDef`), on client 16.635's card table at level 16.
//!
//! THE LAW, measured on client 16.635 (parity r103, the oracle's il-mg-16635 set and Live's 16.635 battles): an enemy made
//! before the Hero Knight's taunt area runs the tick the area takes it untaunted, its own target and its own step, swing
//! or post-kill wait; it targets the hero from the next tick, a post-kill wait ended there (targeting.TAUNT_ENDS_WAIT =
//! client16402_taunt_ends_wait, shipped with it). On 883c1ff8 t2324 a Knight and a Barbarian walked on along their line on
//! the take tick and turned from the next, where the engine had turned both on it.
//!
//! THE SCENE: the hero form held at (9000, 10000); a blue Giant held at (4000, 9500); a red Knight put at (4000, 13500),
//! not held (its hitpoints topped up), walking at the Giant. The hero's button is pressed with the red Knight 6 ticks into
//! its walk; X is the tick the press's shield appears, the tick its area is made and takes the red Knight. WHAT IS PINNED:
//!   1. on X the red Knight still targets the Giant, and its step is its step of X - 1 (south along x 4000);
//!   2. on X + 1 it targets the hero and steps toward him (east);
//!   3. the shipped targeting.TAUNT_ENDS_WAIT is client16402_taunt_ends_wait.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test taunt_after_update`):
//!   * `taunt_takes_older_at_once` -- an enemy made before the area is held from the take tick: (1) goes red.
//!   * `taunted_step_at_once` -- targeting.TAUNTER_DEATH_STEP = client16635_stands_a_tick still decides at once: (4) goes red.
//!
//!   4. targeting.TAUNTER_DEATH_STEP = client16635_stands_a_tick (recorded battles of clients 16.635 and 17.456): the hero killed with
//!      his taunt on the red Knight, the Knight stands a tick with no target and walks at the Giant from the next; under at_once, and
//!      once the taunt is over, he walks at once.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, TauntEndsWait, TaunterDeathStep};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Knight", "Archer", "Giant", "Musketeer", "MiniPekka", "HogRider", "Fireball", "Zap"];
const HERO_AT: (i32, i32) = (9000, 10000);
const GIANT_AT: (i32, i32) = (4000, 9500);
const RED_AT: (i32, i32) = (4000, 13500);

/// One tick's reading: the red Knight's point (native) and target, and the hero's shield.
type Row = ((i32, i32), Option<EntityId>, i32);

/// The scene: the hero, the Giant, and a row a tick from the red Knight's first tick on.
fn scene() -> (EntityId, EntityId, Vec<Row>) {
    scene_under(TaunterDeathStep::Client16635StandsATick, None)
}

/// `scene` under targeting.TAUNTER_DEATH_STEP = `arm`, the hero put to 0 hitpoints `dies` ticks after his press.
fn scene_under(arm: TaunterDeathStep, dies: Option<usize>) -> (EntityId, EntityId, Vec<Row>) {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.calib.taunter_death_step = arm;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [16, 16];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.spawn_unit(Team::Blue, "Knight_hero", n(HERO_AT.0, HERO_AT.1), None).expect("the hero");
    let giant = s.scenario_spawn_now(Team::Blue, "Giant", n(GIANT_AT.0, GIANT_AT.1), None).expect("the Giant");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Knight_hero")[0].id;
    let hold = |s: &mut BattleState| {
        s.debug_set_pos(hero, n(HERO_AT.0, HERO_AT.1));
        assert!(s.debug_set_pos(giant, n(GIANT_AT.0, GIANT_AT.1)));
        let max = s.entity(giant).expect("the Giant").max_hp;
        assert!(s.debug_set_hp(giant, max));
    };
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    let red = s.scenario_spawn_now(Team::Red, "Knight", n(RED_AT.0, RED_AT.1), None).expect("the red Knight");
    let mut rows: Vec<Row> = Vec::new();
    let run = |s: &mut BattleState, out: &mut Vec<Row>| {
        hold(s);
        let max = s.entity(red).expect("the red Knight").max_hp;
        assert!(s.debug_set_hp(red, max));
        s.tick();
        let r = s.entity(red).expect("the red Knight");
        out.push(((r.pos.x / K, r.pos.y / K), r.target, s.entity(hero).map_or(0, |h| h.shield)));
    };
    for _ in 0..6 {
        run(&mut s, &mut rows);
    }
    assert_eq!(rows.last().and_then(|r| r.1), Some(giant), "the scene drifted: the red Knight is not on the Giant: {rows:?}");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for k in 0..dies.map_or(20, |d| d + 8) {
        if dies == Some(k) {
            assert!(s.debug_set_hp(hero, 0) && s.debug_set_shield(hero, 0));
        }
        run(&mut s, &mut rows);
    }
    (hero, giant, rows)
}

/// The red Knight's step on row `k`, native.
fn step(rows: &[Row], k: usize) -> (i32, i32) {
    let (a, b) = (rows[k].0, rows[k - 1].0);
    (a.0 - b.0, a.1 - b.1)
}

/// The take tick: the row the press's shield first shows on.
fn take(rows: &[Row]) -> usize {
    let x = rows.iter().position(|r| r.2 > 0).expect("the scene drifted: the press set no shield");
    assert!(x >= 6, "the scene drifted: a shield before the press: {rows:?}");
    x
}

/// Plant: taunt_takes_older_at_once.
#[test]
fn on_the_take_tick_an_older_enemy_walks_on_untaunted() {
    let (_, giant, rows) = scene();
    let x = take(&rows);
    assert_eq!(rows[x].1, Some(giant), "on the take tick the red Knight still targets the Giant: {rows:?}");
    let (was, now) = (step(&rows, x - 1), step(&rows, x));
    assert!(was.1 < -30 && was.0.abs() <= 10, "the scene drifted: the red Knight was not walking south: {rows:?}");
    assert!((now.0 - was.0).abs() <= 2 && (now.1 - was.1).abs() <= 2, "its step on the take tick is its step before: {rows:?}");
}

#[test]
fn from_the_next_tick_it_targets_the_hero_and_turns_to_him() {
    let (hero, _, rows) = scene();
    let x = take(&rows);
    assert_eq!(rows[x + 1].1, Some(hero), "on the take tick + 1 the red Knight targets the hero: {rows:?}");
    assert!(step(&rows, x + 1).0 >= 20, "on the take tick + 1 it steps east toward the hero: {rows:?}");
}

/// Since parity r103 for client 16.635 (newest client only; waits before it).
#[test]
fn the_shipped_taunt_ends_wait_is_client16402_taunt_ends_wait() {
    assert_eq!(royalesim::state::Calib::shipped().taunt_ends_wait, TauntEndsWait::Client16402TauntEndsWait);
}

/// The red Knight's (target, whether it moved) on the tick the hero leaves the battle and the three after it.
fn after_the_hero(arm: TaunterDeathStep, dies: usize) -> Vec<(Option<EntityId>, bool)> {
    let (_, _, rows) = scene_under(arm, Some(dies));
    let gone = 6 + dies;
    (gone..gone + 4).map(|k| (rows[k].1, step(&rows, k) != (0, 0))).collect()
}

/// Plant: taunted_step_at_once.
#[test]
fn an_enemy_whose_taunter_dies_stands_a_tick() {
    let giant = scene().1;
    let new = after_the_hero(TaunterDeathStep::Client16635StandsATick, 20);
    assert_eq!(new[1], (None, false), "the tick after: no target, no step: {new:?}");
    assert_eq!(new[2], (Some(giant), true), "the one after it: on its way to the Giant: {new:?}");
    let old = after_the_hero(TaunterDeathStep::AtOnce, 20);
    assert_eq!(old[1], (Some(giant), true), "at_once: {old:?}");
    assert_eq!(royalesim::state::Calib::shipped().taunter_death_step, TaunterDeathStep::Client16635StandsATick);
}
