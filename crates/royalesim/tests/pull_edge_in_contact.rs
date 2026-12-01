//! status.ATTRACT_WATER_EDGE = client15535_pull_stops with a contact: a ground unit whose step holds a pull stops at a
//! water cell's edge when the pull goes into its contact mean as well (state.rs `phase_path16402`'s walk, `pulled_step`;
//! move16402.rs `grid_move`'s flag; collision.ATTRACT_CONTACT_MEAN).
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles and the oracle's il-mg-16635 set): a pull marks
//! the step it is in, so the step stops at a water cell's edge however many neighbours share the mean with it. Live's
//! 20261103-204240-A t3074: a Skeleton a Tornado pulled across the right bridge, another pressed against it, stood on
//! x 15,499, the bridge's edge, where the engine took it into the river. The il-mg-16635 set: 4 of 4 pulled steps with a
//! neighbour stood on the edge where the engine crossed; 216 steps a pull carried at a water edge, none into the water. A
//! contact push with no pull in it still crosses (2 of 2).
//!
//! THE SCENE (client 16.635's table): two red Knights held side by side on the bank at (11000, 17010) and (11400, 17010),
//! 400 apart (their bodies overlap), a blue Tornado cast in the river at (11200, 16000). Each tick both are put back on
//! their points and topped up, so each tick is one pulled step with a contact. WHAT IS PINNED, on the cast's 4th through
//! 19th ticks (inside the pull): both Knights press apart (the premise: each step holds a contact; both walk right, toward
//! blue's right Princess Tower, and the pull draws the left one right as well, so the left one's step goes left only by
//! the contact), and both stand on y 17,000, the water's edge. The engine before this law took them into the river.
//!
//! PLANTS:
//!   * `pull_in_mean_crosses_water` -- a pull taken into the contact mean leaves the step unmarked, so the Knights go into
//!     the river: `a_pulled_unit_in_contact_stops_at_the_water` goes red.
//!     RUSTFLAGS='--cfg clash_plant="pull_in_mean_crosses_water"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test pull_edge_in_contact
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["Knight", "Archer", "Giant", "Musketeer", "Tornado", "Fireball", "Zap", "HogRider"];
const A_AT: (i32, i32) = (11000, 17010);
const B_AT: (i32, i32) = (11400, 17010);
const TORNADO_AT: (i32, i32) = (11200, 16000);
/// The first row of land above the river (half-cells of 500: the river is y 15,000..16,999).
const WATER_EDGE: i32 = 17000;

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

/// A Knight's point (native).
fn point(s: &BattleState, id: EntityId) -> (i32, i32) {
    let q = s.entity(id).expect("the scene drifted: a Knight died").pos;
    (q.x / K, q.y / K)
}

/// Per tick from the cast, both Knights' points after the tick.
fn scene() -> Vec<((i32, i32), (i32, i32))> {
    let mut s = battle();
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(A_AT), None).expect("the first Knight");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(B_AT), None).expect("the second Knight");
    s.tick();
    s.spawn_unit(Team::Blue, "Tornado", n(TORNADO_AT), None).expect("cast the Tornado");
    let mut rows = Vec::new();
    for _ in 0..24 {
        for (id, at) in [(a, A_AT), (b, B_AT)] {
            assert!(s.debug_set_pos(id, n(at)));
            let top = s.entity(id).expect("the scene drifted: a Knight died").max_hp;
            assert!(s.debug_set_hp(id, top));
        }
        s.tick();
        rows.push((point(&s, a), point(&s, b)));
    }
    rows
}

/// Plant: pull_in_mean_crosses_water.
#[test]
fn a_pulled_unit_in_contact_stops_at_the_water() {
    let rows = scene();
    for (k, (a, b)) in rows.iter().enumerate().take(19).skip(3) {
        assert!(a.0 < A_AT.0 && b.0 > B_AT.0, "the scene drifted: the Knights do not press apart on the cast's tick {}: {rows:?}", k + 1);
        assert_eq!((a.1, b.1), (WATER_EDGE, WATER_EDGE), "the cast's tick {}: the Knights' y (17,000 is the water's edge): {rows:?}", k + 1);
    }
}
