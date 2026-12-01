//! THE LENGTH OF THE LITTLE PRINCE'S GUARD'S PUSH (state.rs `guard_push_length`, read by `guard_moves` for the charge's and
//! the landing's pushes, then `rearm_ladder`): the guard's push less the distance between the guard and the unit it pushes.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles): the distance is the integer square root of the
//! native squared distance, so the length is the push less that whole number. The engine before this law took the root in
//! subtiles and divided the length back to native, a unit short wherever the distance is not whole; the two readings start
//! different ladders where the length is one past a ladder's bound (25 n (n + 1) / 2 + 1: 26, 76, 151, 251, 376, 526, 701
//! and on), the native one 25 faster. Over Live's 81 battles on client 16.635, the 8 units pushed on such a length all
//! stepped on the faster ladder the next tick, none on the slower; in 20261103-212652-A a deploying Recruit 1799 from the
//! guard on t1382 (a push of 701) stepped 175 on t1383, where the engine stepped 150.
//!
//! THE SCENES (on 16.635's table): as tests/guard_push_keeps_longer.rs, a blue Little Prince (level 16) held at (14500,
//! 10500) and pressed, a red Giant (level 11) held at one of a grid of points left of his guard's path until the guard
//! first stands within its push radius of it, then left free; the same model of the Giant's ladder (a push of length m,
//! the guard's push less their native distance, on each tick the guard moved). A scene is read to its first push that
//! replaces the running ladder where the two readings of the length start different ladders. WHAT IS PINNED:
//!   1. on every such push the Giant's next step is the native length's ladder's (its start less 25), 25 more than the
//!      subtile reading's (the engine's before this law: the vacuity check);
//!   2. at least one scene has such a push.
//!
//! PLANTS:
//!   * `guard_push_subtile_length` -- the length is read in subtiles again: (1) goes red.
//!     RUSTFLAGS='--cfg clash_plant="guard_push_subtile_length"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test guard_push_native_length
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::move16402::ladder_speed;
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::Team;

const AT: (i32, i32) = (14500, 10500);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// 16.635's table: blue's Little Prince at level 16, red's Giant at level 11.
fn config16635() -> BattleConfig {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.decks = [vec!["LittlePrince".into(), "Knight".into()], vec!["Giant".into(), "Fireball".into()]];
    cfg.card_level = [16, 11];
    cfg.tower_level = [16, 16];
    cfg
}

/// The guard's push and its push radius, native (the Little Prince's ability row).
fn guard_push() -> (i32, i32) {
    let probe = BattleState::try_new(0, config16635()).expect("the decks load");
    match card_stat(&probe, "LittlePrince").ability.as_ref().map(|a| &a.effect) {
        Some(AbilityEffect::Guard(def)) => (def.push / K, def.push_radius / K),
        _ => panic!("the Little Prince's ability is no guard"),
    }
}

/// The native distance as the engine reads it: each point taken to native, then the root of the squared distance.
fn dist(a: Vec2, b: Vec2) -> i32 {
    let (dx, dy) = (i64::from(a.x / K - b.x / K), i64::from(a.y / K - b.y / K));
    royalesim::fixed::isqrt(dx * dx + dy * dy) as i32
}

/// The scene with the red Giant held at `victim` (native) until the guard first stands within `radius` of it: (the
/// Giant, the guard) at the end of each tick from then, over the 70 ticks from the press.
fn rows(victim: (i32, i32), radius: i32) -> Vec<(Vec2, Vec2)> {
    let mut s = BattleState::try_new(0, config16635()).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let lp = s.scenario_spawn_now(Team::Blue, "LittlePrince", n(AT), None).expect("the Little Prince");
    let red = s.scenario_spawn_now(Team::Red, "Giant", n(victim), None).expect("the Giant");
    let full = s.entity(red).expect("the Giant").max_hp;
    for _ in 0..30 {
        assert!(s.debug_set_pos(lp, n(AT)));
        assert!(s.debug_set_pos(red, n(victim)) && s.debug_set_hp(red, full));
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut out, mut held) = (Vec::new(), true);
    for _ in 0..70 {
        if s.entity(lp).is_some() {
            assert!(s.debug_set_pos(lp, n(AT)));
        }
        if s.entity(red).is_none() {
            break;
        }
        if held {
            assert!(s.debug_set_pos(red, n(victim)));
        }
        assert!(s.debug_set_hp(red, full));
        s.tick();
        let Some(g) = find_live(&s, Team::Blue, "ChampionGuard").first().map(|e| e.pos) else { continue };
        let Some(k) = s.entity(red).map(|e| e.pos) else { break };
        if held && dist(g, k) < radius {
            held = false;
        }
        if !held {
            out.push((k, g));
        }
    }
    out
}

/// The engine's length before this law: the root of the squared distance in subtiles, the push less it divided to native.
fn subtile_length(g: Vec2, k: Vec2, push: i32) -> i32 {
    let d = royalesim::fixed::isqrt(g.dist2(k));
    ((i64::from(push) * i64::from(K) - d) / i64::from(K)) as i32
}

/// The first push of `rows` that replaces the running ladder where the native and the subtile readings of its length start
/// different ladders: (the native length, the subtile one, the Giant's next step). None when the rows end, the ladder runs
/// out, a step leaves the model or the landed guard pushes (another law's push) before one.
fn first_parted(rows: &[(Vec2, Vec2)], push: i32, radius: i32) -> Option<(i32, i32, i32)> {
    let mut cur = 0;
    for i in 1..rows.len() {
        let (k0, g0) = rows[i - 1];
        let step = dist(rows[i].0, k0);
        let d = dist(g0, k0);
        if d < radius {
            let charging = i == 1 || rows[i - 2].1 != g0;
            if !charging {
                return None;
            }
            let m = push - d;
            if cur <= 0 || m >= cur {
                let old = subtile_length(g0, k0, push);
                // (a ladder starting above 275 steps the 250 cap on its first tick, whatever the reading)
                if ladder_speed(m) != ladder_speed(old) && ladder_speed(m) <= 275 {
                    return Some((m, old, step));
                }
                cur = ladder_speed(m);
            }
        }
        cur -= 25;
        if cur < 0 || (step - cur).abs() > 3 {
            return None;
        }
    }
    None
}

#[test]
fn the_guards_push_is_its_push_less_the_whole_native_distance() {
    let (push, radius) = guard_push();
    let mut found = Vec::new();
    for dx in (1000..=2400).step_by(100) {
        for dy in (400..=2600).step_by(100) {
            let at = (AT.0 - dx, AT.1 + dy);
            let Some((m, old, step)) = first_parted(&rows(at, radius), push, radius) else { continue };
            let (new_step, old_step) = (ladder_speed(m) - 25, ladder_speed(old) - 25);
            assert!(
                (step - new_step).abs() <= 3,
                "Giant at {at:?}: a push of {m} (the subtile reading's {old}): it stepped {step}, not the native length's \
                 ladder's {new_step} (the subtile reading's: {old_step})"
            );
            found.push((at, m, step));
        }
    }
    assert!(!found.is_empty(), "the scenes drifted: no push's length falls one past a ladder's bound");
}
