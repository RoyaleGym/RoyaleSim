//! The hide counter of a hiding building (the Tesla; target.rs `hide_counter_visit`, `fully_under`; state.rs `hide_pass`,
//! Entities::hide_ctr_ms), and how long a unit holding it keeps it once it has gone under.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles and the oracle's il-mg-16635 set): a hiding
//! building counts its hide time a tick at a time from the tick after it goes under, and is fully under once the count
//! reaches its HideTimeMs (800 ms: the 16th tick). Every unit holding it lets it go on that tick: 10 of 10 holders, 4 Rune
//! Giants on Live's battles and 6 Minion Giants on the il-mg-16635 set; none kept one fully under. A building that goes
//! back under within its UpTimeMs of rising first runs its count round (HideTimeMs + UpTimeMs from the rise), so it is
//! fully under 32 ticks after the rise (Live's 213423: back under on t1049, let go on t1068, 19 ticks on).
//!
//! THE SCENES (client 16.635's table): a blue Tesla at (9000, 12000), a red Giant held 7000 below it (the Tesla is its
//! nearest building, and it stands out of the Tesla's wake reach). WHAT IS PINNED:
//!   1. a red Knight beside the Tesla keeps it up for 40 ticks, then is killed: the Giant keeps the Tesla on its first 16
//!      post-ticks under (H .. H + 15) and has let it go on H + 16; the engine before this law kept it to its rise;
//!   2. the Tesla left alone until it is fully under, a red Knight put down beside it (its rise on post-tick R) and killed
//!      once it is up, the Giant put down then: the Giant keeps it to R + 31, past 16 ticks after it went back under, and
//!      has let it go on R + 32; the engine before kept it to its next rise;
//!   3. scene (1) run to H + 15, a red Knight then put down beside the Tesla: the Tesla rises on H + 16, the tick its
//!      count first stands at its HideTimeMs, and the Giant has let it go on H + 16 (the oracle's il-mg-16635 set,
//!      95de05e8 t5162: let go on the rise's tick, taken again on the next); a test of the hide state alone keeps it.
//!
//! PLANTS:
//!   * `hide_counter_unread` -- the count is not read, so the Giant keeps the Tesla fully under: (1), (2) and (3) go red.
//!     RUSTFLAGS='--cfg clash_plant="hide_counter_unread"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test hide_counter
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::HideState;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["Wizard", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const TESLA_AT: (i32, i32) = (9000, 12000);
const KNIGHT_AT: (i32, i32) = (9000, 14000);
/// 7000 below the Tesla: the Tesla is the Giant's nearest building, and the Giant is out of its wake reach (5500 and both
/// radii, 6750).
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

fn holds(s: &BattleState, giant: EntityId, tesla: EntityId) -> bool {
    s.entity(giant).expect("the Giant lives").target == Some(tesla)
}

/// Scene (1): per post-tick from the Knight's kill, (the Tesla under, the Giant holds it).
fn going_under() -> Vec<(bool, bool)> {
    let mut s = battle();
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(TESLA_AT), None).expect("the Tesla");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT), None).expect("the Knight");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(GIANT_AT), None).expect("the Giant");
    for _ in 0..40 {
        assert!(s.debug_set_pos(giant, n(GIANT_AT)));
        s.tick();
    }
    assert_eq!(hide(&s, tesla), HideState::Up, "the scene drifted: the Tesla is not up on the Knight");
    assert!(holds(&s, giant, tesla), "the scene drifted: the Giant does not hold the Tesla");
    assert!(s.debug_set_hp(knight, 0));
    (0..40)
        .map(|_| {
            assert!(s.debug_set_pos(giant, n(GIANT_AT)));
            s.tick();
            (hide(&s, tesla) == HideState::Hidden, holds(&s, giant, tesla))
        })
        .collect()
}

#[test]
fn a_holder_keeps_a_tesla_going_under_and_lets_it_go_on_the_tick_it_is_fully_under() {
    let rows = going_under();
    let h = rows.iter().position(|r| r.0).unwrap_or_else(|| panic!("the scene drifted: the Tesla never went under: {rows:?}"));
    assert!(rows.len() > h + 16, "the scene drifted: the Tesla went under too late: {rows:?}");
    for (k, r) in rows.iter().enumerate().skip(h).take(16) {
        assert!(r.0 && r.1, "post-tick H + {}: the Giant let the Tesla go while it went under: {rows:?}", k - h);
    }
    assert!(rows[h + 16].0, "the scene drifted: the Tesla rose on H + 16: {rows:?}");
    assert!(!rows[h + 16].1, "H + 16: the Giant still holds the Tesla fully under: {rows:?}");
}

/// Scene (2): (R, B, L): the post-tick the Tesla is rising, the post-tick it is back under, and the first post-tick after
/// that on which the Giant does not hold it (None: held to the end).
fn back_under_within_its_rise() -> (u32, u32, Option<u32>) {
    let mut s = battle();
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(TESLA_AT), None).expect("the Tesla");
    // Alone, it goes under from its spawn and is fully under 16 ticks on.
    for _ in 0..30 {
        s.tick();
    }
    assert_eq!(hide(&s, tesla), HideState::Hidden, "the scene drifted: the Tesla is not under");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT), None).expect("the Knight");
    let mut rose = None;
    for _ in 0..10 {
        s.tick();
        if hide(&s, tesla) == HideState::Rising {
            rose = Some(s.tick_count());
            break;
        }
    }
    let rise = rose.expect("the scene drifted: the Knight did not wake the Tesla");
    s.tick();
    assert_eq!(hide(&s, tesla), HideState::Up, "the scene drifted: the Tesla is not up after its rise");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(GIANT_AT), None).expect("the Giant");
    assert!(s.debug_set_hp(knight, 0));
    let mut back = None;
    let mut held = false;
    for _ in 0..60 {
        assert!(s.debug_set_pos(giant, n(GIANT_AT)));
        s.tick();
        if back.is_none() && hide(&s, tesla) == HideState::Hidden {
            assert!(held, "the scene drifted: the Giant did not hold the Tesla before it went back under");
            back = Some(s.tick_count());
        }
        held = holds(&s, giant, tesla);
        if let (Some(b), false) = (back, held) {
            return (rise, b, Some(s.tick_count()));
        }
    }
    (rise, back.expect("the scene drifted: the Tesla did not go back under"), None)
}

#[test]
fn a_tesla_back_under_within_its_rise_is_held_until_32_ticks_after_the_rise() {
    let (rise, back, let_go) = back_under_within_its_rise();
    assert!(back < rise + 16, "the scene drifted: the Tesla went back under on R + {}, not within its UpTimeMs", back - rise);
    assert_eq!(let_go, Some(rise + 32), "the Giant's let-go (the rise on {rise}, back under on {back})");
}

/// Scene (3): scene (1) run to post-tick H + 15, a second red Knight then put down beside the Tesla (in its wake reach) and
/// one more tick run: (the Tesla's state on H + 16, the Giant holds it on H + 16).
fn rising_on_the_tick_it_is_fully_under() -> (HideState, bool) {
    let mut s = battle();
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", n(TESLA_AT), None).expect("the Tesla");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT), None).expect("the Knight");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(GIANT_AT), None).expect("the Giant");
    for _ in 0..40 {
        assert!(s.debug_set_pos(giant, n(GIANT_AT)));
        s.tick();
    }
    assert!(holds(&s, giant, tesla), "the scene drifted: the Giant does not hold the Tesla");
    assert!(s.debug_set_hp(knight, 0));
    let mut under = 0;
    for _ in 0..40 {
        assert!(s.debug_set_pos(giant, n(GIANT_AT)));
        s.tick();
        if hide(&s, tesla) == HideState::Hidden {
            assert!(holds(&s, giant, tesla), "the scene drifted: the Giant let the Tesla go while it went under");
            under += 1;
            if under == 16 {
                break;
            }
        }
    }
    assert_eq!(under, 16, "the scene drifted: the Tesla was not under for 16 ticks");
    s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT), None).expect("the second Knight");
    assert!(s.debug_set_pos(giant, n(GIANT_AT)));
    s.tick();
    (hide(&s, tesla), holds(&s, giant, tesla))
}

#[test]
fn a_holder_lets_go_of_a_tesla_that_rises_on_the_tick_it_is_fully_under() {
    let (state, held) = rising_on_the_tick_it_is_fully_under();
    assert_eq!(state, HideState::Rising, "the scene drifted: the Tesla did not rise on H + 16");
    assert!(!held, "H + 16: the Giant still holds the Tesla rising from fully under");
}
