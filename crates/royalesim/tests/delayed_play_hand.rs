//! A DELAYED PLAY'S HAND CARD -- calibration match.DELAYED_PLAY_HAND, state.rs `deploy_slot`, `touch_cycle`,
//! `run_due_commands`, `deploy_touched`.
//!
//! THE READING (client 16.635, parity r102, Live's 16.635 battles and 400 recorded 16.635 Ladder battles, every play
//! under the client's 20-tick command delay): the hand card of a play cycles at its touch, as a play at once cycles it,
//! so the card it brings in can be played before it runs. 33,490 of 33,490 plays fit that; the 31 plays of a card that
//! came into the hand 5 to 19 ticks before their touch all ran on the client. The old arm, cycles_at_run, holds the card
//! in its slot until its play runs and refuses all 31.
//!
//! THE SCENE: both decks Knight, Cannon, Tombstone, Arrows (the hand), then Musketeer, Fireball, Monk, Zap (the queue),
//! unshuffled; a command delay of 20 ticks for both sides; 10 elixir. Blue plays the Knight; 5 ticks later it plays the
//! Musketeer, the queue's front, which the Knight's play brings in. WHAT IS PINNED:
//!   1. client16635_cycles_at_touch: the Knight's slot takes the Musketeer at the touch, nothing is spent yet, and the
//!      Musketeer played 5 ticks later is accepted; both plays run and both units stand;
//!   2. cycles_at_run (the old arm, the vacuity check): the Knight holds its slot for the 20 ticks it waits, and the
//!      Musketeer comes in only when the Knight's play runs;
//!   3. the shipped value is cycles_at_run.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test delayed_play_hand`):
//!   * `delayed_play_cycles_at_run` -- the new arm keeps the card in its slot until its play runs: (1) goes red.
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CommandOutcome, DelayedPlayHand};
use royalesim::Team;

const DECK: [&str; 8] = ["Knight", "Cannon", "Tombstone", "Arrows", "Musketeer", "Fireball", "Monk", "Zap"];
const DELAY: u32 = 20;
const FOLLOW: u32 = 5;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn battle(arm: DelayedPlayHand) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.decks = [DECK.iter().map(|s| s.to_string()).collect(), DECK.iter().map(|s| s.to_string()).collect()];
    cfg.command_delay_ticks = [DELAY, DELAY];
    cfg.calib.delayed_play_hand = arm;
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s
}

fn slot_of(s: &BattleState, team: Team, card: &str) -> usize {
    s.hand(team).iter().position(|c| *c == card).unwrap_or_else(|| panic!("{card} in hand: {:?}", s.hand(team)))
}

fn holds(s: &BattleState, card: &str) -> bool {
    s.hand(Team::Blue).contains(&card)
}

/// Plant: delayed_play_cycles_at_run.
#[test]
fn under_client16635_cycles_at_touch_the_card_a_waiting_play_brings_in_is_played_before_it_runs() {
    let mut s = battle(DelayedPlayHand::Client16635CyclesAtTouch);
    assert_eq!(s.next_card(Team::Blue), Some("Musketeer"), "the scene: the Musketeer is the queue's front");
    let mana = s.elixir_raw(Team::Blue).0;
    let knight = slot_of(&s, Team::Blue, "Knight");
    s.deploy_slot(Team::Blue, knight, n((9500, 8500))).expect("the Knight's play is accepted");
    assert_eq!(s.pending_commands(Team::Blue).len(), 1, "the Knight's play waits");
    assert!(
        !holds(&s, "Knight") && holds(&s, "Musketeer"),
        "client16635_cycles_at_touch: the Knight's slot takes the Musketeer at the touch: {:?}",
        s.hand(Team::Blue)
    );
    assert!(s.elixir_raw(Team::Blue).0 >= mana, "the elixir waits for the run");
    for _ in 0..FOLLOW {
        s.tick();
    }
    let musk = slot_of(&s, Team::Blue, "Musketeer");
    let follow = s.deploy_slot(Team::Blue, musk, n((5500, 9500)));
    follow.expect("client16635_cycles_at_touch: the Musketeer the waiting Knight brought in is played");
    let mut ran = Vec::new();
    for _ in 0..60 {
        s.tick();
        ran.extend(s.commands_run().iter().cloned());
    }
    assert_eq!(ran.len(), 2, "both plays ran: {ran:?}");
    assert!(ran.iter().all(|r| matches!(r.result, Ok(CommandOutcome::Deployed(_)))), "both went down: {ran:?}");
    assert!(s.entities().any(|e| e.team == Team::Blue && e.card == "Knight"), "the Knight stands");
    assert!(s.entities().any(|e| e.team == Team::Blue && e.card == "Musketeer"), "the Musketeer stands");
}

#[test]
fn under_cycles_at_run_the_card_holds_its_slot_until_its_play_runs() {
    let mut s = battle(DelayedPlayHand::CyclesAtRun);
    let knight = slot_of(&s, Team::Blue, "Knight");
    s.deploy_slot(Team::Blue, knight, n((9500, 8500))).expect("the Knight's play is accepted");
    for k in 0..DELAY {
        assert!(
            holds(&s, "Knight") && !holds(&s, "Musketeer"),
            "cycles_at_run (the vacuity check): the Knight holds its slot while it waits (tick {k}): {:?}",
            s.hand(Team::Blue)
        );
        s.tick();
    }
    s.tick();
    s.tick();
    assert!(
        !holds(&s, "Knight") && holds(&s, "Musketeer"),
        "cycles_at_run: the Musketeer comes in when the Knight's play runs: {:?}",
        s.hand(Team::Blue)
    );
}

/// Held at cycles_at_run (parity r102, 2026-12-01): client16635_cycles_at_touch waits for RoyaleGym, which reads a play's
/// card and elixir from the card leaving the hand; it ships once Gym reads them from the engine's run reports.
#[test]
fn the_shipped_arm_is_cycles_at_run() {
    assert_eq!(
        royalesim::state::Calib::shipped().delayed_play_hand,
        royalesim::state::DelayedPlayHand::CyclesAtRun
    );
    assert_eq!(config().calib.delayed_play_hand, royalesim::state::DelayedPlayHand::CyclesAtRun);
}
