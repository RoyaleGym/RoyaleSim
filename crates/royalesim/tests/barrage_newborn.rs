//! spells.BARRAGE_LANDING_PHASE = client172612006_newborn_unseen: an Evo Cannon's barrage bomb does not reach a unit created
//! on its landing tick (spell.rs `impact`, `skip_barrage_newborn`; entity.rs spawn_tick).
//!
//! THE LAW, measured on client 17.456 (parity r112, the six truth battles): an Evo Cannon whose first frame is t2827
//! lands its 1100 ms bombs on t2852 (the play + 26 measured on client 15.535.29, state.rs `BARRAGE_LAND_EXTRA_TICKS`)
//! and its 1200 ms bombs on t2854. On t2852 the 1100 ms bombs took the bomb's 417 off a Giant and killed a Bat; on
//! t2854 a 1200 ms bomb took 417 off a Dark Witch; none of them had lost anything on t2851, in both engines (the two
//! other Bats then in the battle stood outside every bomb's reach). A Firecracker played to appear on t2852 (its tap + 21,
//! as every troop deploy of the set with an exact tick) stood 2,121 from the bomb on (9000, 13000), inside its reach
//! (2,000 + its radius 500), and on t2858 it had all its 442 hitpoints and stood on its point; the engine hit it for 417
//! and pushed it. The reference engine reads the same way: the bomb is a projectile dropped onto its area, its impact
//! applies the barrage's one-hit damage buff, and that buff deals its hit on its first visit after the impact, so the
//! victims are the units the impact found, before the landing tick's new units are there.
//!
//! THE SCENE: the 17.456 table under its own arms, the cannon at level 16 and the troops at 15 (the set's levels), points
//! as placed. A Blue Evo Cannon is played on I on (9000, 9500): its fast bomb of the far row stands on (9000, 18000).
//! On the table's 17.456.261210 content that bomb drops through its flight area (750 ms in, then 1100 ms; RoyaleSim
//! 0.1.70, tests/evo_cannon_drop.rs) and, under the client's arms (spells.BARRAGE_DROP_LAG = one_update, RoyaleSim
//! 0.1.71), one update later for that area's own start, so it lands on the tick call I + 41 (the frame I + 42); on the
//! recorded battles' earlier content it landed on I + 25 (the frame I + 26). A Red Firecracker played on I + 26 on
//! (7500, 19500), 2,121 from the bomb, stands in deploy state through the landing (the control). A second Red
//! Firecracker, the newborn, is played on I + 41 on (10500, 19500), 2,121 on the other side, so that it appears in that
//! very tick call's Spawn phase, the bomb's landing tick: the set's own geometry, (1500, 1500) off the bomb.
//!
//! WHAT IS PINNED (the bomb's 102 at the level-16 ladder is 417; a level-15 Firecracker has 442):
//!   1. under client172612006_newborn_unseen the newborn keeps its 442 and its point through I + 47, and the control
//!      loses 417 on the landing call: the set's Firecracker;
//!   2. under client16635_before_attack (the shipped arm) both lose 417 on the landing call and the newborn is pushed off
//!      its point;
//!   3. the landing is the newborn's own Spawn call under both arms (the scene's timing), the candidate reads by its
//!      ledger name and the shipped value is unchanged (a flip of the shipped value moves that pin with it; (2) names
//!      its arm by value and stays valid).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! barrage_newborn`):
//!   * `barrage_newborn_seen` -- the new arm's bomb still reaches the newborn: (1) goes red, (2) and (3) stay green.
//!   * `barrage_drop_lag_ignored` (state.rs `barrage_spells`) -- the bomb lands a call early, on I + 40, before the
//!     newborn is played: (1) and (2) go red (the control has lost its 417 before the landing call), (3) stays green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BarrageLandingPhase, BattleConfig, BattleState, CardTable, TapSnap};
use royalesim::{EntityId, Team};

/// The cannon's point, and the two Firecrackers': 2,121 either side of the 1100 ms far-row bomb on (9000, 18000).
const CANNON: (i32, i32) = (9000, 9500);
const CONTROL: (i32, i32) = (7500, 19500);
const NEWBORN: (i32, i32) = (10500, 19500);
/// A level-15 Firecracker's hitpoints, and the barrage bomb's damage at level 16 (102 x 409 %).
const FULL: i32 = 442;
const BOMB: i32 = 417;
/// The tick call (counted from the cannon's play) the far row's fast bomb lands in on the 17.456.261210 table under the
/// client's arms: the frame I + 42 (its 750 ms drop, its 1100 ms flight and one update for the flight area's start,
/// spells.BARRAGE_DROP_LAG = one_update; tests/evo_cannon_drop.rs).
const LANDING: u32 = 41;
/// The tick call the control is played in: 15 calls before the landing, so it is still deploying when the bomb lands.
const CONTROL_PLAY: u32 = LANDING - 15;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

struct Seen {
    /// The control's and the newborn's hitpoints before and after the landing call.
    control: (i32, i32),
    newborn: (i32, i32),
    /// The newborn's hitpoints and point after the call I + 47, or None if it died.
    after: Option<(i32, Vec2)>,
    /// The newborn appeared in the landing call (its Spawn phase ran in it).
    born_on_landing: bool,
}

fn red_firecracker_at(s: &BattleState, at: Vec2) -> Option<EntityId> {
    s.entities().find(|e| e.team == Team::Red && e.card == "Firecracker" && e.pos == at).map(|e| e.id)
}

fn scene(arm: BarrageLandingPhase) -> Seen {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    // Exact points: placement.TAP_SNAP's old arm, none.
    cfg.calib.placement_tap_snap = TapSnap::None;
    cfg.calib.barrage_landing_phase = arm;
    cfg.decks = [vec!["Cannon".into(), "Knight".into()], vec!["Firecracker".into(), "Knight".into()]];
    cfg.card_level = [16, 15];
    cfg.tower_level = [16, 15];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let play = s.tick_count();
    s.spawn_unit(Team::Blue, "Cannon_EV1", n(CANNON.0, CANNON.1), None).expect("the Evo Cannon");
    while s.tick_count() < play + CONTROL_PLAY {
        s.tick();
    }
    s.spawn_unit(Team::Red, "Firecracker", n(CONTROL.0, CONTROL.1), None).expect("the control");
    s.tick();
    let control = red_firecracker_at(&s, n(CONTROL.0, CONTROL.1)).expect("the control went down where placed");
    while s.tick_count() < play + LANDING {
        s.tick();
    }
    let c0 = s.entity(control).expect("the control before the landing").hp;
    assert!(s.entity(control).expect("the control").deploying, "the scene drifted: the control left its deploy before the landing");
    // The newborn: played now, it appears in this tick call's Spawn phase, the call the bomb lands in.
    s.spawn_unit(Team::Red, "Firecracker", n(NEWBORN.0, NEWBORN.1), None).expect("the newborn");
    assert!(red_firecracker_at(&s, n(NEWBORN.0, NEWBORN.1)).is_none(), "the newborn is queued, not yet in the battle");
    s.tick();
    let c1 = s.entity(control).map_or(0, |e| e.hp);
    let newborn = s.entities().find(|e| e.team == Team::Red && e.card == "Firecracker" && e.id != control).map(|e| e.id);
    let born_on_landing = newborn.is_some();
    let newborn = newborn.expect("the newborn appeared in the landing call");
    let n1 = s.entity(newborn).map_or(0, |e| e.hp);
    while s.tick_count() < play + LANDING + 7 {
        s.tick();
    }
    let after = s.entity(newborn).map(|e| (e.hp, e.pos));
    Seen { control: (c0, c1), newborn: (FULL, n1), after, born_on_landing }
}

/// (1): the candidate leaves the landing tick's newborn alone; the control is hit as before.
#[test]
fn a_barrage_bomb_does_not_reach_a_unit_born_on_its_landing_tick() {
    let seen = scene(BarrageLandingPhase::Client172612006NewbornUnseen);
    assert!(seen.born_on_landing, "the scene drifted: the newborn did not appear in the landing call");
    assert_eq!(seen.control, (FULL, FULL - BOMB), "client172612006_newborn_unseen: the control (older) loses the bomb's 417 on the landing call");
    assert_eq!(seen.newborn, (FULL, FULL), "client172612006_newborn_unseen: the newborn keeps its 442 on the landing call");
    assert_eq!(
        seen.after,
        Some((FULL, n(NEWBORN.0, NEWBORN.1))),
        "client172612006_newborn_unseen: the newborn keeps its hitpoints and its point (no push), as the set's Firecracker on t2858"
    );
}

/// (2): the shipped arm reaches the newborn as any unit.
#[test]
fn the_shipped_arm_reaches_the_newborn() {
    let seen = scene(BarrageLandingPhase::Client16635BeforeAttack);
    assert!(seen.born_on_landing, "the scene drifted: the newborn did not appear in the landing call");
    assert_eq!(seen.control, (FULL, FULL - BOMB), "client16635_before_attack: the control loses the bomb's 417 on the landing call");
    assert_eq!(seen.newborn, (FULL, FULL - BOMB), "client16635_before_attack: the newborn loses the bomb's 417 on the landing call");
    let (hp, at) = seen.after.expect("the newborn survives the bomb with 25");
    assert_eq!(hp, FULL - BOMB);
    assert_ne!(at, n(NEWBORN.0, NEWBORN.1), "client16635_before_attack: the bomb pushes the newborn off its point");
}

/// (3): the ledger's own names, and the shipped value untouched. A flip of spells.BARRAGE_LANDING_PHASE's shipped value
/// moves the shipped-value pin below with it.
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_default_is_unchanged() {
    assert_eq!(
        BarrageLandingPhase::from_calibration_name("client172612006_newborn_unseen"),
        Some(BarrageLandingPhase::Client172612006NewbornUnseen)
    );
    assert_eq!(
        royalesim::state::Calib::shipped().barrage_landing_phase,
        BarrageLandingPhase::Client16635BeforeAttack,
        "the shipped value is client16635_before_attack; the candidate is selectable by override alone"
    );
    let o: std::collections::BTreeMap<String, String> =
        [("spells.BARRAGE_LANDING_PHASE".to_string(), "\"client172612006_newborn_unseen\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.barrage_landing_phase, BarrageLandingPhase::Client172612006NewbornUnseen);
}
