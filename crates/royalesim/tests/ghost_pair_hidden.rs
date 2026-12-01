//! targeting.GHOST_PAIR_HIDDEN: which of an Evo Royal Ghost's hits put its pair down (state.rs `evo_after_fire`, card.rs
//! `GhostDef`), under targeting.INVISIBILITY = client16402_hit_reveal_idle_after_attack.
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): a hit makes a
//! pair when the swing it ends began while the Ghost was hidden, its first hit included, 112 of 112 hits; a swing begun
//! while it was still visible makes none, however long after its last hit it lands, where hit_window (a pair on any hit
//! 46 or more ticks after the last) made 10 the client never did.
//!
//! THE SCENE (tests/evo_royal_ghost.rs's): the form held on (3261, 22739) against the red left princess tower, topped up;
//! after its second hit it is held `away` ticks out of reach on (3261, 17000), then put back, and swings again. WHAT IS
//! PINNED:
//!   1. client16635_swing_start: for some `away` the third hit lands 46 or more ticks after the second, from a swing begun
//!      while the form was visible, and makes no pair, where hit_window (the old arm, the vacuity check) makes one;
//!   2. client16635_swing_start: over every `away` from 20 to 60, the third hit makes a pair exactly when the form read
//!      hidden on the frame before a swing between the second hit and the third began;
//!   3. after a 60-tick hold both arms make the pair;
//!   4. the shipped arm is hit_window.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test ghost_pair_hidden`):
//!   * `ghost_pair_hit_window` -- the new arm keeps the hit's own window: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, GhostPairHidden, Invisibility};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const GHOST: (i32, i32) = (3261, 22739);
const TOWER: (i32, i32) = (3500, 25500);

/// One frame: whether the form fired, whether it read hidden (the export's bit 1: may an enemy target it next tick),
/// its attack phase, and the small ghosts on the board.
struct Frame {
    fired: bool,
    hidden: bool,
    phase: AttackPhase,
    pair: Vec<EntityId>,
}

/// The third hit under `arm`, the form held `away` ticks out of reach after its second: (its gap from the second hit,
/// whether a pair came on its hit + 1, whether the form read hidden on the frame before a swing between the two began).
fn third_hit(arm: GhostPairHidden, away: u32) -> (usize, bool, bool) {
    let mut cfg = config();
    cfg.calib.ghost_pair_hidden = arm;
    cfg.calib.invisibility = Invisibility::Client16402HitRevealIdleAfterAttack;
    cfg.decks = [vec!["Ghost".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit_resolved(Team::Blue, "Ghost_EV1", n(GHOST.0, GHOST.1), None).expect("the form");
    s.tick();
    let ghost = find_live(&s, Team::Blue, "Ghost_EV1")[0].id;
    assert!(s.entities().any(|e| e.team == Team::Red && e.pos == n(TOWER.0, TOWER.1)), "the red left princess tower");
    let hs = s.cards().get(s.entity(ghost).expect("the form").card_idx).hit_speed_ms;
    let (mut f, mut prog, mut hits, mut gone) = (Vec::new(), 0, 0, 0u32);
    for _ in 0..260 {
        let at = if gone > 0 { n(GHOST.0, 17000) } else { n(GHOST.0, GHOST.1) };
        gone = gone.saturating_sub(1);
        assert!(s.debug_set_pos(ghost, at));
        assert!(s.debug_set_hp(ghost, 1210));
        s.tick();
        let g = s.entity(ghost).expect("the form lives");
        let fired = g.attack_ms / hs > prog / hs;
        prog = g.attack_ms;
        let (hidden, phase) = (g.status_flags & 2 != 0, g.attack_phase);
        if fired {
            hits += 1;
            if hits == 2 {
                gone = away;
            }
        }
        let pair = s.entities().filter(|e| e.card.starts_with("Ghost_EV1_Summon")).map(|e| e.id).collect();
        f.push(Frame { fired, hidden, phase, pair });
    }
    let h: Vec<usize> = f.iter().enumerate().filter(|(_, x)| x.fired).map(|(k, _)| k).collect();
    assert!(h.len() >= 3 && h[2] + 1 < f.len(), "{arm:?}, away {away}: the scene drifted: hits {h:?}");
    let (h1, h2) = (h[1], h[2]);
    let made = f[h2 + 1].pair.iter().any(|x| !f[h2].pair.contains(x));
    let starts: Vec<usize> = (h1 + 1..=h2).filter(|&k| f[k].phase != AttackPhase::Idle && f[k - 1].phase == AttackPhase::Idle).collect();
    assert!(!starts.is_empty(), "{arm:?}, away {away}: the scene drifted: no swing began between hits {h1} and {h2}");
    let hidden_at_start = starts.iter().any(|&k| f[k - 1].hidden);
    (h2 - h1, made, hidden_at_start)
}

/// (1) Plant: ghost_pair_hit_window.
#[test]
fn under_client16635_swing_start_a_swing_begun_while_visible_makes_no_pair() {
    let split = (20..=60).any(|away| {
        let (gap, old, _) = third_hit(GhostPairHidden::HitWindow, away);
        let (_, new, hidden) = third_hit(GhostPairHidden::Client16635SwingStart, away);
        old && !new && !hidden && gap >= 46
    });
    assert!(split, "no hold gave a third hit 46 or more ticks after the second, from a swing begun while visible, that hit_window paired and client16635_swing_start did not");
}

/// (2) Plant: ghost_pair_hit_window.
#[test]
fn under_client16635_swing_start_the_pair_follows_the_swings_start() {
    for away in 20..=60 {
        let (gap, made, hidden) = third_hit(GhostPairHidden::Client16635SwingStart, away);
        assert_eq!(made, hidden, "client16635_swing_start, away {away} (gap {gap}): a pair {made}, hidden at its swing's start {hidden}");
    }
}

/// (3)
#[test]
fn after_a_long_hold_both_arms_make_the_pair() {
    for arm in [GhostPairHidden::HitWindow, GhostPairHidden::Client16635SwingStart] {
        let (gap, made, _) = third_hit(arm, 60);
        assert!(gap > 45 && made, "{arm:?}: the third hit {gap} ticks after the second made no pair");
    }
}

/// Since parity r102 for clients 16.402 and 16.635 (hit_window before it; client 15.535.29 keeps hit_window).
#[test]
fn the_shipped_arm_is_client16635_swing_start() {
    assert_eq!(
        royalesim::state::Calib::shipped().ghost_pair_hidden,
        royalesim::state::GhostPairHidden::Client16635SwingStart
    );
    assert_eq!(config().calib.ghost_pair_hidden, royalesim::state::GhostPairHidden::Client16635SwingStart);
}
