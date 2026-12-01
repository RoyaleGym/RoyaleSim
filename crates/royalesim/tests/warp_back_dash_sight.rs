//! combat.WARP_BACK_DASH_SIGHT: what the Boss Bandit's warp back (card.rs `WarpBackDef`, state.rs `magic_warps`) does to
//! her dash's first sight (state.rs `dash_target` and its DashMinRange test in the move pass).
//!
//! THE LAW, measured on client 16.635 (parity r102, the oracle's il-mg-16635 set; the ledger has the rows): a Boss Bandit
//! that walked into a target first seen inside DashMinRange and takes it again after her warp, now inside the dash's
//! reach, stands and dashes at it, 2 of 2 before their battles' first divergences; the engine walked in. 0 against.
//!
//! THE SCENE: Blue's Boss Bandit at (6000, 9000) and a red Knight held 2800 ahead of her, inside DashMinRange + both radii
//! (4600), both topped up every tick; she walks in to it and attacks it. She is pressed; on the tick she warps the Knight
//! is put 5900 ahead of where she landed (inside her sight and the dash's reach, outside DashMinRange) and held there.
//! WHAT IS PINNED:
//!   1. client16635_fresh_sight: she dashes at it (a step of 300 or more) within 40 ticks of the warp, after a stand;
//!   2. kept (the old arm, the vacuity check): she walks it in, no step over 150 in those ticks;
//!   3. the shipped value is kept.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test warp_back_dash_sight`):
//!   * `warp_keeps_dash_sight` -- the new arm still keeps the first sight: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, WarpBackDashSight};
use royalesim::Team;

const DECK: [&str; 8] = ["BossBandit", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const AT: (i32, i32) = (6000, 9000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// Under `arm`: her largest step (native) in the 40 ticks after her warp, and the tick (from the warp) it came on.
fn after_warp(arm: WarpBackDashSight) -> (i64, u32) {
    let mut cfg = config();
    cfg.calib.warp_back_dash_sight = arm;
    cfg.decks = [DECK.iter().map(|s| s.to_string()).collect(), DECK.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let bb = s.scenario_spawn_now(Team::Blue, "BossBandit", n(AT), None).expect("the Boss Bandit");
    let mut kn_at = (AT.0, AT.1 + 2800);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(kn_at), None).expect("the Knight");
    let top = |s: &mut BattleState| {
        let (hb, hk) = (s.entity(bb).expect("her").max_hp, s.entity(knight).expect("the Knight").max_hp);
        assert!(s.debug_set_hp(knight, hk) && s.debug_set_hp(bb, hb));
    };
    for _ in 0..80 {
        top(&mut s);
        assert!(s.debug_set_pos(knight, n(kn_at)));
        s.tick();
    }
    let e = s.entity(bb).expect("her");
    assert_eq!(e.target, Some(knight), "the scene: she holds the Knight at the press");
    assert!(kn_at.1 - e.pos.y / K < 2200, "the scene: she walked in to the Knight ({:?})", e.pos);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut warp: Option<u32> = None;
    let (mut big, mut on) = (0i64, 0u32);
    for k in 0..90u32 {
        top(&mut s);
        assert!(s.debug_set_pos(knight, n(kn_at)));
        let before = s.entity(bb).expect("her").pos;
        s.tick();
        let p = s.entity(bb).expect("her").pos;
        match warp {
            None => {
                if (before.y - p.y) / K > 3000 {
                    warp = Some(k);
                    kn_at = (p.x / K, p.y / K + 5900);
                }
            }
            Some(w) if k <= w + 40 => {
                let (dx, dy) = (((p.x - before.x) / K) as i64, ((p.y - before.y) / K) as i64);
                let step = royalesim::fixed::isqrt(dx * dx + dy * dy);
                if step > big {
                    (big, on) = (step, k - w);
                }
            }
            Some(_) => break,
        }
    }
    assert!(warp.is_some(), "{arm:?}: she never warped");
    (big, on)
}

/// Plant: warp_keeps_dash_sight.
#[test]
fn under_client16635_fresh_sight_she_dashes_at_a_target_she_had_walked_into() {
    let (big, on) = after_warp(WarpBackDashSight::Client16635FreshSight);
    assert!(big >= 300, "client16635_fresh_sight: no dash in the 40 ticks after the warp (largest step {big} on +{on})");
    assert!(on >= 10, "client16635_fresh_sight: the dash came on the warp + {on}, before a stand");
}

#[test]
fn under_kept_she_walks_it_in() {
    let (big, on) = after_warp(WarpBackDashSight::Kept);
    assert!(big <= 150, "kept (the vacuity check): a step of {big} on the warp + {on}");
}

/// Since parity r102 for clients 16.402 and 16.635 (kept before it; client 15.535.29 keeps kept).
#[test]
fn the_shipped_arm_is_client16635_fresh_sight() {
    assert_eq!(
        royalesim::state::Calib::shipped().warp_back_dash_sight,
        royalesim::state::WarpBackDashSight::Client16635FreshSight
    );
    assert_eq!(config().calib.warp_back_dash_sight, royalesim::state::WarpBackDashSight::Client16635FreshSight);
}
