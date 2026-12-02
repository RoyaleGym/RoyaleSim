//! THE HERO KNIGHT'S TAUNT AREA TAKES ON ITS FIRST UPDATE ALONE (state.rs `taunt_pass`; card.rs `TauntDef`), on client
//! 16.635's card table at level 16.
//!
//! THE LAW, measured on client 16.635 (parity r105, the oracle's il-mg-16635 set, 0f933aff t1664): the area's row has
//! HitSpeed 0, one hit. It takes the enemies within its reach on its first update, the tick it is made, and no enemy that
//! comes within it later in its life (1,100 ms). There a Bat that flew into the reach from t1678, swinging on a Barrel
//! Goblin, kept the Goblin to its death, where the engine had turned it on the hero.
//!
//! THE SCENE (taunt_after_update.rs's, with a second red Knight): the hero form held at (9000, 10000); a blue Giant held at
//! (4000, 9500); red Knight A put at (4000, 13500) and red Knight B at (4000, 15800), both walking south toward the Giant
//! (their hitpoints topped up). The button is pressed 6 ticks into their walk; X is the tick the press's shield appears,
//! the tick the area is made. On X, A is within the area's reach and B is not; B comes within it on a later tick of the
//! area's life (the scene checks both). WHAT IS PINNED:
//!   1. A targets the hero from X + 1 and steps east toward him (the area took it on X);
//!   2. B never targets the hero from X to X + 24, past the area's life and the tick a take within it would turn B.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test taunt_first_update`):
//!   * `taunt_takes_late_entrants` -- the area takes on every update of its life: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Knight", "Archer", "Giant", "Musketeer", "MiniPekka", "HogRider", "Fireball", "Zap"];
const HERO_AT: (i32, i32) = (9000, 10000);
const GIANT_AT: (i32, i32) = (4000, 9500);
const A_AT: (i32, i32) = (4000, 13500);
const B_AT: (i32, i32) = (4000, 15800);
/// The Hero Knight's taunt area's Radius on client 16.635's table (milli-tiles = native).
const TAUNT_RADIUS: i32 = 6500;
/// The area's LifeDuration in ticks (1,100 ms).
const LIFE_TICKS: usize = 22;

/// One red Knight on one tick: its point (native), its target, and whether it is within the area's reach of the hero.
#[derive(Clone, Copy, Debug)]
struct Red {
    at: (i32, i32),
    target: Option<EntityId>,
    within: bool,
}

/// One tick's reading: red Knights A and B, and the hero's shield.
type Row = (Red, Red, i32);

/// The scene: the hero and a row a tick from the red Knights' first tick on.
fn scene() -> (EntityId, Vec<Row>) {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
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
        assert!(s.debug_set_pos(hero, n(HERO_AT.0, HERO_AT.1)));
        assert!(s.debug_set_pos(giant, n(GIANT_AT.0, GIANT_AT.1)));
        let max = s.entity(giant).expect("the Giant").max_hp;
        assert!(s.debug_set_hp(giant, max));
    };
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(A_AT.0, A_AT.1), None).expect("red Knight A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(B_AT.0, B_AT.1), None).expect("red Knight B");
    // as taunt_pass reads the reach: the hero's and the unit's points in native units, the area's radius plus the unit's
    let red = |s: &BattleState, id: EntityId| {
        let (r, h) = (s.entity(id).expect("a red Knight"), s.entity(hero).expect("the hero"));
        let (dx, dy) = ((r.pos.x / K - h.pos.x / K) as i64, (r.pos.y / K - h.pos.y / K) as i64);
        let reach = ((TAUNT_RADIUS * K + r.radius) / K) as i64;
        Red { at: (r.pos.x / K, r.pos.y / K), target: r.target, within: dx * dx + dy * dy <= reach * reach }
    };
    let mut rows: Vec<Row> = Vec::new();
    let run = |s: &mut BattleState, out: &mut Vec<Row>| {
        hold(s);
        for id in [a, b] {
            let max = s.entity(id).expect("a red Knight").max_hp;
            assert!(s.debug_set_hp(id, max));
        }
        s.tick();
        out.push((red(s, a), red(s, b), s.entity(hero).expect("the hero").shield));
    };
    for _ in 0..6 {
        run(&mut s, &mut rows);
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..40 {
        run(&mut s, &mut rows);
    }
    (hero, rows)
}

/// The take tick: the row the press's shield first shows on.
fn take(rows: &[Row]) -> usize {
    let x = rows.iter().position(|r| r.2 > 0).expect("the scene drifted: the press set no shield");
    assert!(x >= 6, "the scene drifted: a shield before the press: {rows:?}");
    x
}

#[test]
fn an_enemy_within_reach_on_the_first_update_is_taken() {
    let (hero, rows) = scene();
    let x = take(&rows);
    assert!(rows[x].0.within, "the scene drifted: A is not within the area's reach on X: {rows:?}");
    assert_ne!(rows[x - 1].0.target, Some(hero), "the scene drifted: A was on the hero before the area: {rows:?}");
    assert_eq!(rows[x + 1].0.target, Some(hero), "A targets the hero from X + 1: {rows:?}");
    assert!(rows[x + 1].0.at.0 - rows[x].0.at.0 >= 20, "A steps east toward the hero on X + 1: {rows:?}");
}

/// Plant: taunt_takes_late_entrants.
#[test]
fn an_enemy_that_comes_within_reach_later_in_the_life_is_not_taken() {
    let (hero, rows) = scene();
    let x = take(&rows);
    assert!(!rows[x].1.within, "the scene drifted: B is within the area's reach on X: {rows:?}");
    let e = (x + 1..x + LIFE_TICKS).find(|&k| rows[k].1.within);
    assert!(e.is_some(), "the scene drifted: B does not come within the area's reach in its life: {rows:?}");
    let on_hero: Vec<usize> = (x..=x + 24).filter(|&k| rows[k].1.target == Some(hero)).collect();
    assert!(on_hero.is_empty(), "B targets the hero on rows {on_hero:?} (X = {x}, within from {e:?}): {rows:?}");
}
