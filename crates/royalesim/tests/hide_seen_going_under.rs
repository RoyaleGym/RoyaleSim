//! A hiding building seen going under (the Tesla; target.rs `seen_going_under`, `fully_under`, `can_target`, `decide`):
//! hidden from targeting only once its hide count stands at its HideTimeMs.
//!
//! THE LAW, measured on client 16.635 (parity r103, the oracle's il-mg-16635 set and Live's 16.635 battles): a Tesla under
//! ground by its hide with its count short of its HideTimeMs (the 16 ticks after it goes under, or while its count runs
//! round from a rise), or on its surfacing tick from part-way down, is a building that is up to every enemy. 16 of 16
//! enemies that had it in their sight so, nearer than anything else they could take, took it on the tick: 4 Minion
//! Giants and a Rune Giant out of its wake reach while it stayed under, 11 Knights, Skeletons and Bats on the tick it
//! surfaced. None took one fully under, and 34 of 34 took one rising from fully under on the tick after its surfacing
//! tick. The engine took none of the 16 on the tick.
//!
//! THE SCENES (client 16.635's table): a blue Tesla put down alone at (9000, 12000), under from its first tick (its count
//! 50 on post-tick 1, at its HideTimeMs, 800, from post-tick 16). WHAT IS PINNED:
//!   1. a red Giant put down with it and held 7000 below (the Tesla is its nearest building, and it stands out of the
//!      Tesla's wake reach): it takes the Tesla by post-tick 2, holds it to post-tick 15 and has let it go on post-tick 16,
//!      never to take it again to post-tick 40; the Tesla stays under throughout. Before this law it never took it;
//!   2. a red Knight put down beside the Tesla after post-tick 5: the Tesla surfaces on post-tick 6 and the Knight holds it
//!      on that tick. Before this law it took it on post-tick 7;
//!   3. the control: the Knight put down after post-tick 25, the Tesla fully under. It surfaces on post-tick 26, the Knight
//!      does not hold it on that tick and holds it, up, on post-tick 27 (client 15.535.29 and the 16.402 corpus;
//!      unchanged).
//!
//! PLANTS:
//!   * `going_under_unseen` -- a building going under is hidden from every scan: (1) and (2) go red.
//!     RUSTFLAGS='--cfg clash_plant="going_under_unseen"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test hide_seen_going_under
//!   * `hide_counter_unread` -- the count is not read, so the Tesla is seen fully under: (1) and (3) go red.
//!     RUSTFLAGS='--cfg clash_plant="hide_counter_unread"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test hide_seen_going_under
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::HideState;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["Wizard", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const TESLA_AT: (i32, i32) = (9000, 12000);
/// 2000 above the Tesla: in its wake reach, and the Tesla in the Knight's sight.
const KNIGHT_AT: (i32, i32) = (9000, 14000);
/// 7000 below the Tesla: the Tesla is the Giant's nearest building, in its sight (7500 and both radii, 8750), and the Giant
/// is out of its wake reach (5500 and both radii, 6750).
const GIANT_AT: (i32, i32) = (9000, 19000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// 16.635's table, levels 11, past the deploy lockout.
fn battle() -> BattleState {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s
}

fn hide(s: &BattleState, tesla: EntityId) -> HideState {
    s.entity(tesla).expect("the Tesla lives").hide_state
}

fn holds(s: &BattleState, unit: EntityId, tesla: EntityId) -> bool {
    s.entity(unit).expect("the holder lives").target == Some(tesla)
}

/// Scene (1): per post-tick 1 ..= 40, (the Tesla under, the Giant holds it).
fn giant_on_a_tesla_going_under() -> Vec<(bool, bool)> {
    let mut s = battle();
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(TESLA_AT), None).expect("the Tesla");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(GIANT_AT), None).expect("the Giant");
    assert_eq!(hide(&s, tesla), HideState::Hidden, "the scene drifted: the Tesla is not put down under");
    (0..40)
        .map(|_| {
            assert!(s.debug_set_pos(giant, n(GIANT_AT)));
            s.tick();
            (hide(&s, tesla) == HideState::Hidden, holds(&s, giant, tesla))
        })
        .collect()
}

/// (1) Plants: going_under_unseen, hide_counter_unread.
#[test]
fn a_giant_takes_a_tesla_going_under_and_lets_it_go_once_it_is_fully_under() {
    let rows = giant_on_a_tesla_going_under();
    assert!(rows.iter().all(|r| r.0), "the scene drifted: the Tesla rose: {rows:?}");
    let first = rows
        .iter()
        .position(|r| r.1)
        .unwrap_or_else(|| panic!("the Giant never took the Tesla going under (before this law, never): {rows:?}"));
    assert!(first <= 1, "the Giant took the Tesla going under on post-tick {}, not by post-tick 2: {rows:?}", first + 1);
    for (k, r) in rows.iter().enumerate().take(15).skip(first) {
        assert!(r.1, "post-tick {}: the Giant let the Tesla go while it went under: {rows:?}", k + 1);
    }
    for (k, r) in rows.iter().enumerate().skip(15) {
        assert!(!r.1, "post-tick {}: the Giant holds the Tesla fully under: {rows:?}", k + 1);
    }
}

/// Scenes (2) and (3): the Tesla put down alone, a red Knight put down beside it after post-tick `put`: (the Tesla's
/// state, the Knight holds it) on post-ticks put + 1 and put + 2.
fn knight_on_a_waking_tesla(put: u32) -> [(HideState, bool); 2] {
    let mut s = battle();
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(TESLA_AT), None).expect("the Tesla");
    for _ in 0..put {
        s.tick();
    }
    assert_eq!(hide(&s, tesla), HideState::Hidden, "the scene drifted: the Tesla is not under");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT), None).expect("the Knight");
    let mut out = [(HideState::Up, false); 2];
    for o in out.iter_mut() {
        s.tick();
        *o = (hide(&s, tesla), holds(&s, knight, tesla));
    }
    out
}

/// (2) Plant: going_under_unseen.
#[test]
fn a_knight_takes_a_tesla_on_its_surfacing_tick_from_part_way_down() {
    let r = knight_on_a_waking_tesla(5);
    assert_eq!(r[0].0, HideState::Rising, "the scene drifted: the Tesla did not surface on post-tick 6: {r:?}");
    assert!(r[0].1, "post-tick 6: the Knight did not take the Tesla surfacing from part-way down (before this law, on 7): {r:?}");
}

/// (3) Plant: hide_counter_unread.
#[test]
fn a_knight_takes_a_tesla_rising_from_fully_under_on_the_tick_after_its_surfacing_tick() {
    let r = knight_on_a_waking_tesla(25);
    assert_eq!(r[0].0, HideState::Rising, "the scene drifted: the Tesla did not surface on post-tick 26: {r:?}");
    assert!(!r[0].1, "post-tick 26: the Knight took the Tesla on its surfacing tick from fully under: {r:?}");
    assert_eq!(r[1], (HideState::Up, true), "post-tick 27: the Knight does not hold the Tesla, up: {r:?}");
}
