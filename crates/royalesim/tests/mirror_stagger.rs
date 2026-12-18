//! A MIRROR'S UNITS DEPLOY UNSTAGGERED -- calibration formation.MIRROR_STAGGER, state.rs `formation_members_with`
//! (Scratch::mirror_play, set by `deploy_slot` and `deploy_touched`).
//!
//! THE READING (recorded battles of client 16.635): the units of a Mirror's play all end their deploy on one tick, the
//! play's + 20, with none of the card's 2-tick stagger: six Goblins of a Goblin Gang on one tick, twice, and two Wall
//! Breakers together. Played by hand, 57 of 57 Goblin Gangs are staggered.
//!
//! WHAT IS PINNED: on the 16.635 table a Mirror of the Wall Breakers frees both on one tick and a Mirror of the Goblin Gang
//! frees its Goblins on one tick, while the hand plays before them stay staggered; on the 15.535.29 table, where the arm of
//! before plays, the Mirror's copies are staggered as the hand play.
//!
//! PLANT (regression): mirror_staggers -> `under_client16635_a_mirrors_units_end_their_deploy_together` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, MirrorStagger};
use royalesim::{EntityId, Team};

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// For the hand play of `card` and then its Mirror: the ticks after its play on which each unit of `unit` first stands
/// deployed, sorted.
fn freed(cfg: BattleConfig, card: &str, unit: &str) -> (Vec<u32>, Vec<u32>) {
    let mut cfg = cfg;
    cfg.card_level = [11, 11];
    let rest = ["Archer", "Giant", "Musketeer", "Mirror", "Valkyrie", "HogRider", "Minions"];
    let deck: Vec<String> = std::iter::once(card).chain(rest).map(String::from).collect();
    cfg.decks = [deck.clone(), deck];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    let mut play = |s: &mut BattleState, tap: (i32, i32)| -> Vec<u32> {
        let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.scenario_set_elixir_milli(Team::Blue, 10000);
        s.deploy_slot(Team::Blue, 0, at(tap)).unwrap_or_else(|e| panic!("the play at {tap:?}: {e:?}"));
        let mut when: Vec<(EntityId, Option<u32>)> = Vec::new();
        for k in 1..=60u32 {
            s.tick();
            for e in s.entities().filter(|e| e.card == unit && !before.contains(&e.id)) {
                match when.iter_mut().find(|w| w.0 == e.id) {
                    Some(w) => {
                        if w.1.is_none() && !e.deploying {
                            w.1 = Some(k);
                        }
                    }
                    None => when.push((e.id, (!e.deploying).then_some(k))),
                }
            }
        }
        let mut out: Vec<u32> = when.iter().map(|w| w.1.expect("deployed within 60 ticks")).collect();
        out.sort_unstable();
        out
    };
    let hand = play(&mut s, (9500, 9500));
    assert_eq!(s.hand(Team::Blue)[0], "Mirror", "the Mirror came up from the queue");
    let mirror = play(&mut s, (5500, 10500));
    (hand, mirror)
}

/// Plant: mirror_staggers.
#[test]
fn under_client16635_a_mirrors_units_end_their_deploy_together() {
    let mut cfg = config();
    under_16635(&mut cfg);
    assert_eq!(cfg.calib.mirror_stagger, MirrorStagger::Client16635None, "shipped");
    for (card, unit, n) in [("Wallbreakers", "Wallbreakers", 2), ("GoblinGang", "GoblinGang", 3)] {
        let (hand, mirror) = freed(cfg.clone(), card, unit);
        assert_eq!((hand.len(), mirror.len()), (n, n), "{card}: the units of each play");
        assert!(hand.first() < hand.last(), "{card}: the hand play stays staggered: {hand:?}");
        assert!(mirror.iter().all(|&k| k == mirror[0]), "{card}: the Mirror's units deploy on one tick: {mirror:?}");
        assert_eq!(mirror[0], hand[0], "{card}: on the first hand unit's tick");
    }
}

#[test]
fn on_an_older_table_a_mirrors_units_stay_staggered() {
    let (hand, mirror) = freed(config(), "Wallbreakers", "Wallbreakers");
    assert!(hand.first() < hand.last(), "the hand play is staggered: {hand:?}");
    assert_eq!(mirror, hand, "the Mirror's copies as the hand play");
}
