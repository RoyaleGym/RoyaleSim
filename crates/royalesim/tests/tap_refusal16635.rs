//! placement.TAP_REFUSAL = client16635_own_cell: WHICH TROOP AND BUILDING TAPS ARE REFUSED, AND WHERE THE REST GO
//! (arena.rs `own_cell_refusal`; state.rs `own_cell_taps`, `own_cell_troop_tap`, `check_position`, `building_placement`).
//!
//! THE MEASUREMENT (Kazox61, RoyaleSim PR #5: client 16.635.1's own battle engine run headless): a Cannon, a Knight and
//! the Archers tapped on every tile centre of the arena, 576 points per grid, 14 grids over no princess tower down, the
//! left, the right or both, Blue and Red. The client refused the same 72 points in every grid, each on its own WATER or
//! NO_DEPLOY half-cell, and placed every other point, moving an illegal one to the nearest legal point: out of a standing
//! princess tower's rect, the enemy king's, the enemy half, a bridge edge, a cell beside a king block. `REFUSED` and
//! `LANDINGS` are the PR's values; the raw grids are not in the repo. `REFUSED` is also exactly the own-cell set this
//! repo's arena tilemap gives, so (1) pins the rule's reading of the client, not independent evidence of it.
//!
//! THE 72 POINTS ARE IN ARENA COORDINATES FOR BOTH SEATS: 16 of them do not map onto the set under the 180-degree seat
//! rotation (for example (12500, 500) and (4500, 15500)), so in each player's own frame the rule is not symmetric. The
//! Red sweep in (1) is the check that tells an arena-frame own cell from one taken in the placer's frame.
//!
//! WHAT IS PINNED, on the 16.635 card table under client 16.635's placement (`placement16635`): (1) the engine refuses
//! exactly the 72 points for a Cannon, a Knight and the Archers, Blue and Red, with no princess tower down, the left, the
//! right or both; (2) the Cannon and the Knight land where the client put them; (3) the touched-cell rule refuses 16 of
//! those taps, and the troop move lays the other 4 (king-edge taps) as the client did under both values; (4) a tunneller
//! keeps its own rule (no grid tapped one): the Miner's and the Goblin Drill's verdicts and points over the whole arena
//! are the default's, the Drill's own King-box tap, one of the 72, moved off the box; (5) with the troop move at its
//! shipped refuse, no troop tap is moved and a refusal keeps its reason; (6) the shipped value is unchanged, and the
//! client's values load.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! tap_refusal16635`):
//!   * `tap_refusal_touched_cells` -- the new arm still refuses by the touched cells: (1), (2) and (5) go red.
//!   * `tap_refusal_tunnellers_too` -- the own-cell rule takes the tunnellers as well: (4) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DeployError, IllegalTroopTap, TapRefusal};
use royalesim::Team;
use std::collections::BTreeMap;

/// The client's refused tile centres, every grid alike: (y, the x's refused on that row).
const REFUSED: [(i32, &[i32]); 12] = [
    (500, &[500, 1500, 2500, 3500, 4500, 12500, 13500, 14500, 15500, 16500, 17500]),
    (1500, &[7500, 8500, 9500]),
    (2500, &[7500, 8500, 9500]),
    (3500, &[7500, 8500, 9500]),
    (14500, &[500, 17500]),
    (15500, &[500, 1500, 4500, 5500, 6500, 7500, 8500, 9500, 10500, 11500, 12500, 15500, 16500, 17500]),
    (16500, &[500, 1500, 4500, 5500, 6500, 7500, 8500, 9500, 10500, 11500, 12500, 15500, 16500, 17500]),
    (17500, &[500, 17500]),
    (27500, &[7500, 8500, 9500]),
    (28500, &[7500, 8500, 9500]),
    (29500, &[7500, 8500, 9500]),
    (31500, &[500, 1500, 2500, 3500, 4500, 12500, 13500, 14500, 15500, 16500, 17500]),
];

const LEFT: (i32, i32) = (3500, 25500);
const RIGHT: (i32, i32) = (14500, 25500);
const BLUE_LEFT: (i32, i32) = (3500, 6500);
const BLUE_RIGHT: (i32, i32) = (14500, 6500);

/// (card, side, princess towers destroyed, tap, where the client's unit stood three ticks after the play).
type Landing = (&'static str, Team, &'static [(i32, i32)], (i32, i32), (i32, i32));
const LANDINGS: [Landing; 20] = [
    ("Cannon", Team::Blue, &[RIGHT], (6500, 22500), (10500, 19500)),
    ("Cannon", Team::Blue, &[RIGHT], (500, 30500), (10500, 19500)),
    ("Cannon", Team::Blue, &[RIGHT], (16500, 30500), (16500, 19500)),
    ("Cannon", Team::Blue, &[RIGHT], (14500, 21500), (14500, 19500)),
    ("Cannon", Team::Blue, &[RIGHT], (2500, 15500), (2500, 13500)),
    ("Cannon", Team::Blue, &[RIGHT], (5500, 500), (5500, 2500)),
    ("Cannon", Team::Blue, &[RIGHT], (10500, 2500), (12500, 2500)),
    ("Cannon", Team::Blue, &[RIGHT], (14500, 16500), (14500, 18500)),
    ("Cannon", Team::Blue, &[], (9500, 20500), (9500, 13500)),
    ("Cannon", Team::Blue, &[], (12500, 27500), (12500, 13500)),
    ("Cannon", Team::Red, &[BLUE_RIGHT], (9500, 4500), (10500, 12500)),
    ("Cannon", Team::Red, &[BLUE_RIGHT], (2500, 9500), (10500, 12500)),
    ("Knight", Team::Blue, &[RIGHT], (10500, 27500), (10500, 20500)),
    ("Knight", Team::Blue, &[RIGHT], (10500, 29500), (10500, 20500)),
    ("Knight", Team::Blue, &[RIGHT], (13500, 16500), (13500, 17500)),
    ("Knight", Team::Blue, &[], (5500, 500), (5499, 1500)),
    ("Knight", Team::Blue, &[RIGHT], (9500, 30500), (9500, 20500)),
    ("Knight", Team::Blue, &[], (2500, 16500), (2499, 14500)),
    ("Knight", Team::Red, &[BLUE_RIGHT], (10500, 4500), (10500, 11499)),
    ("Knight", Team::Red, &[BLUE_RIGHT], (13500, 15500), (13500, 14499)),
];

/// Client 16.635's placement, the overrides these tests run: its tap rule, its illegal-tap move, and its card table's name.
fn placement16635() -> BTreeMap<String, String> {
    [
        ("placement.TAP_REFUSAL", "\"client16635_own_cell\""),
        ("placement.ILLEGAL_TROOP_TAP", "\"client16635_nearest_legal_tile\""),
        ("cards.CARD_TABLE", "\"client160635007_20261103\""),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

/// The deck whose first four cards are the hand (decks unshuffled): the Cannon, the Knight and the Archers.
const DECK: [&str; 8] = ["Cannon", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Arrows"];
/// The tunnellers' deck: the Miner and the Goblin Drill in hand.
const TUNNEL_DECK: [&str; 8] = ["Miner", "GoblinDrill", "Knight", "Cannon", "Musketeer", "Minions", "Fireball", "Arrows"];

/// A battle on the 16.635 card table (the one the grids were read on) under client 16.635's placement, `arm` for
/// placement.TAP_REFUSAL, with the princess towers at `down` destroyed and past the opening lockout.
fn battle(arm: TapRefusal, down: &[(i32, i32)]) -> BattleState {
    battle_with(arm, down, DECK)
}

fn battle_with(arm: TapRefusal, down: &[(i32, i32)], deck: [&str; 8]) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    let mut calib = Calib::shipped_with_overrides(&placement16635()).expect("the 16.635 placement loads").0;
    calib.tap_refusal = arm;
    cfg.set_calib(calib);
    let deck: Vec<String> = deck.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.shuffle_decks = false;
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    for &(x, y) in down {
        let t = s.entities().find(|v| v.card == "PrincessTower" && v.pos.x / K == x && v.pos.y / K == y).map(|v| v.id).expect("the princess tower");
        assert!(s.debug_set_hp(t, 0));
    }
    for _ in 0..100 {
        s.tick();
    }
    for &(x, y) in down {
        assert!(!s.entities().any(|v| v.card == "PrincessTower" && v.pos.x / K == x && v.pos.y / K == y), "the scene drifted: ({x}, {y}) stands");
    }
    s
}

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Whether `side`'s `card` tapped on `tap` is taken (the play's verdict).
fn taken(s: &BattleState, side: Team, card: &str, tap: (i32, i32)) -> bool {
    s.clone().deploy(side, card, at(tap)).is_ok()
}

/// Where `side`'s `card` tapped on `tap` stands from the third tick after the play on (native), or None if refused.
fn landing(s: &BattleState, side: Team, card: &str, tap: (i32, i32)) -> Option<(i32, i32)> {
    let mut c = s.clone();
    let before: Vec<_> = s.entities().map(|v| v.id).collect();
    c.deploy(side, card, at(tap)).ok()?;
    for t in 1..=60 {
        c.tick();
        if t >= 3 {
            let stood = c.entities().find(|v| v.team == side && v.card == card && !before.contains(&v.id));
            if let Some(v) = stood {
                return Some((v.pos.x / K, v.pos.y / K));
            }
        }
    }
    panic!("{card} {side:?} tapped on {tap:?}: taken, and nothing stood within 60 ticks")
}

/// (1) Plant: tap_refusal_touched_cells.
#[test]
fn only_the_clients_72_points_are_refused() {
    let mut wrong = Vec::new();
    for (side, downs) in [(Team::Blue, [LEFT, RIGHT]), (Team::Red, [BLUE_LEFT, BLUE_RIGHT])] {
        for down in [&[][..], &downs[..1], &downs[1..], &downs[..]] {
            let s = battle(TapRefusal::Client16635OwnCell, down);
            for card in ["Cannon", "Knight", "Archers"] {
                for y in (500..32000).step_by(1000) {
                    for x in (500..18000).step_by(1000) {
                        let refused = REFUSED.iter().any(|(ry, xs)| *ry == y && xs.contains(&x));
                        if taken(&s, side, card, (x, y)) == refused {
                            wrong.push((card, side, down.to_vec(), x, y, refused));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "(card, side, towers down, x, y, the client refused) where the engine differs: {wrong:?}");
}

/// (2) Plant: tap_refusal_touched_cells.
#[test]
fn a_moved_tap_lands_where_the_client_put_it() {
    for (card, side, down, tap, want) in LANDINGS {
        let s = battle(TapRefusal::Client16635OwnCell, down);
        assert_eq!(landing(&s, side, card, tap), Some(want), "{card} {side:?} tapped on {tap:?}, towers down {down:?}");
    }
}

/// (3) The vacuity check: under touched_cells (beside the same nearest-legal-tile move) 16 of the 20 landing taps are
/// refused, so (2) needs the new value for them. The other 4, the Knight's taps on the far edge of an enemy king's block,
/// are out of territory under either value, and placement.ILLEGAL_TROOP_TAP moves them to the client's point under both
/// (tests/illegal_troop_tap.rs `a_tap_on_the_enemy_king_blocks_far_edge_is_moved_like_its_column`): (2) does not tell the
/// two values apart on them.
#[test]
fn touched_cells_refuses_all_but_the_four_king_edge_taps() {
    const KING_EDGE: [(Team, (i32, i32)); 4] =
        [(Team::Blue, (10500, 27500)), (Team::Blue, (10500, 29500)), (Team::Blue, (9500, 30500)), (Team::Red, (10500, 4500))];
    let mut wrong = Vec::new();
    for (card, side, down, tap, want) in LANDINGS {
        let s = battle(TapRefusal::TouchedCells, down);
        let got = landing(&s, side, card, tap);
        let edge = card == "Knight" && KING_EDGE.contains(&(side, tap));
        if got != if edge { Some(want) } else { None } {
            wrong.push((card, side, tap, got));
        }
    }
    assert!(wrong.is_empty(), "(card, side, tap, where touched_cells laid it) against the pinned split: {wrong:?}");
}

/// (4) Plant: tap_refusal_tunnellers_too.
#[test]
fn a_tunneller_keeps_its_own_rule() {
    let own = battle_with(TapRefusal::Client16635OwnCell, &[], TUNNEL_DECK);
    let old = battle_with(TapRefusal::TouchedCells, &[], TUNNEL_DECK);
    let (mut differ, mut on_the_72) = (Vec::new(), 0);
    for side in [Team::Blue, Team::Red] {
        for card in ["Miner", "GoblinDrill"] {
            let idx = own.cards().index(card).expect("the tunneller loads");
            for y in (500..32000).step_by(1000) {
                for x in (500..18000).step_by(1000) {
                    let (new_takes, old_takes) = (taken(&own, side, card, (x, y)), taken(&old, side, card, (x, y)));
                    let laid = |s: &BattleState| s.resolve_point(side, idx, at((x, y)));
                    if new_takes != old_takes || (new_takes && laid(&own) != laid(&old)) {
                        differ.push((card, side, x, y));
                    }
                    if old_takes && REFUSED.iter().any(|(ry, xs)| *ry == y && xs.contains(&x)) {
                        on_the_72 += 1;
                    }
                }
            }
        }
    }
    assert!(on_the_72 > 0, "the scene drifted: the default takes no tunneller tap on the 72 points");
    assert!(differ.is_empty(), "(card, side, x, y) where the new value judges or lays a tunneller unlike the default: {differ:?}");
    // the Drill's own King-box tap, one of the 72, is taken and moved off the box, as client 16.402 moves it
    let drill = own.cards().index("GoblinDrill").expect("the Goblin Drill loads");
    assert!(own.check_deploy(Team::Blue, "GoblinDrill", at((8500, 1500))).is_ok(), "the Drill's King-box tap is taken");
    assert_eq!(own.resolve_point(Team::Blue, drill, at((8500, 1500))), at((6000, 2000)));
}

/// `battle(arm, &[])` with placement.ILLEGAL_TROOP_TAP back at its shipped refuse.
fn battle_refusing_troops(arm: TapRefusal) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    let mut calib = Calib::shipped_with_overrides(&placement16635()).expect("the 16.635 placement loads").0;
    calib.tap_refusal = arm;
    calib.illegal_troop_tap = IllegalTroopTap::Refuse;
    cfg.set_calib(calib);
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.shuffle_decks = false;
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    for _ in 0..100 {
        s.tick();
    }
    s
}

/// (5) With the troop move at its shipped refuse, the new value moves no troop tap: an enemy-half Knight is refused as
/// out of territory under both values, and a tap that only touches a back corner's no-deploy cell is refused with that
/// reason (NO_DEPLOY) under both. A building is still moved: the Cannon's enemy-half tap is taken under the new value.
#[test]
fn under_the_shipped_troop_refusal_a_troop_tap_is_not_moved() {
    for arm in [TapRefusal::TouchedCells, TapRefusal::Client16635OwnCell] {
        let s = battle_refusing_troops(arm);
        assert_eq!(s.check_deploy(Team::Blue, "Knight", at((8500, 20500))), Err(DeployError::OutOfTerritory), "{arm:?}: the enemy half");
        assert_eq!(s.check_deploy(Team::Blue, "Knight", at((5500, 500))), Err(DeployError::NoDeploy), "{arm:?}: beside the back corner");
    }
    assert!(battle_refusing_troops(TapRefusal::Client16635OwnCell).check_deploy(Team::Blue, "Cannon", at((9500, 20500))).is_ok(), "the Cannon is moved");
    assert!(battle_refusing_troops(TapRefusal::TouchedCells).check_deploy(Team::Blue, "Cannon", at((9500, 20500))).is_err(), "the scene drifted");
}

/// (6)
#[test]
fn the_shipped_value_is_unchanged_and_the_clients_values_load() {
    assert_eq!(Calib::shipped().tap_refusal, TapRefusal::TouchedCells);
    let c = Calib::shipped_with_overrides(&placement16635()).expect("the 16.635 placement loads").0;
    assert_eq!(c.tap_refusal, TapRefusal::Client16635OwnCell);
}
