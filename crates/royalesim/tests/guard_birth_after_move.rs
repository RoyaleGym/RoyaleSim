//! THE LITTLE PRINCE'S GUARD'S BIRTH POINT (state.rs `fire_ability`'s `GuardRun::from`, read again in `guard_moves`;
//! `guard_release`, `guard_bind`): the point his guard is born 2000 behind.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles): it is his point after the moves of the tick his
//! press fires on, a knockback's step that tick included, not his point as the press fired. The 6 guards whose Little
//! Prince moved on his cast frame were all born 2000 behind his point after that frame's move (then a birth step of 59 or
//! 0), none behind his point before it. In 20261103-210129-A a knockback stepped him (+32, +94) on his cast frame t2993,
//! and his guard was born on t3010 one step from 2000 behind (14969, 16046), his point after that step.
//!
//! THE SCENE (on 16.635's table): a blue Little Prince (level 16) held at (9000, 12500) until his press on the scene's tick
//! 40, then left free; a red Fireball (level 11) cast 600 north of him on the first cast tick whose knockback steps him 150
//! or more on the tick his press fires (the guard's first frame less the guard's spawn delay). WHAT IS PINNED:
//!   1. the guard is born within 70 of the point 2000 behind his point after that tick's moves (its birth step), and
//!      farther than 70 from the point 2000 behind his point before them (the old reading, the vacuity check).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test guard_birth_after_move`):
//!   * `guard_birth_before_move` -- the guard is still born behind his point as the press fired: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::Team;

const AT: (i32, i32) = (9000, 12500);
const PRESS: u32 = 40;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// 16.635's table: blue's Little Prince at level 16, red's Fireball at level 11.
fn config16635() -> BattleConfig {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.decks = [vec!["LittlePrince".into(), "Knight".into()], vec!["Fireball".into(), "Knight".into()]];
    cfg.card_level = [16, 11];
    cfg.tower_level = [16, 16];
    cfg
}

/// The scene with the red Fireball cast on the scene's tick `cast`: his point after each scene tick, and the guard's first
/// frame (its index in that track) and its point there.
fn run(cast: u32) -> (Vec<Vec2>, Option<(usize, Vec2)>) {
    let mut s = BattleState::try_new(0, config16635()).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let lp = s.scenario_spawn_now(Team::Blue, "LittlePrince", n(AT), None).expect("the Little Prince");
    for _ in 0..30 {
        assert!(s.debug_set_pos(lp, n(AT)));
        s.tick();
    }
    let mut track = Vec::new();
    for k in 0..100u32 {
        if k < PRESS && s.entity(lp).is_some() {
            assert!(s.debug_set_pos(lp, n(AT)));
        }
        if k == cast {
            s.spawn_unit(Team::Red, "Fireball", n((AT.0, AT.1 + 600)), None).expect("the Fireball");
        }
        if k == PRESS {
            s.press_ability_button(Team::Blue, 0).expect("the press");
        }
        s.tick();
        let Some(p) = s.entity(lp).map(|e| e.pos) else { break };
        track.push(p);
        let guard = find_live(&s, Team::Blue, "ChampionGuard").first().map(|e| e.pos);
        if let Some(g) = guard {
            let at = track.len() - 1;
            return (track, Some((at, g)));
        }
    }
    (track, None)
}

fn d2(a: Vec2, b: Vec2) -> i64 {
    let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
    dx * dx + dy * dy
}

/// The point 2000 behind a blue Little Prince's.
fn behind(p: Vec2) -> Vec2 {
    Vec2::new(p.x, p.y - 2000 * K)
}

#[test]
fn his_guard_is_born_behind_his_point_after_the_moves_of_the_tick_his_press_fires_on() {
    let probe = BattleState::try_new(0, config16635()).expect("the decks load");
    let delay_ms = match card_stat(&probe, "LittlePrince").ability.as_ref().map(|a| &a.effect) {
        Some(AbilityEffect::Guard(def)) => def.spawn_delay_ms,
        _ => panic!("the Little Prince's ability is no guard"),
    };
    let delay = (delay_ms / config16635().calib.tick_ms.max(1)) as usize;
    let big = i64::from(150 * K) * i64::from(150 * K);
    let found = (0..90u32).find_map(|c| {
        let (track, born) = run(c);
        let (b, gp) = born?;
        let f = b.checked_sub(delay).filter(|&t| t >= 1)?;
        (d2(track[f], track[f - 1]) >= big).then_some((c, track[f - 1], track[f], gp))
    });
    let (cast, before, after, g) =
        found.expect("the scene drifted: no cast tick has the Fireball's knockback step him 150 or more as his press fires");
    let near = i64::from(70 * K) * i64::from(70 * K);
    assert!(
        d2(g, behind(after)) <= near,
        "the guard (born {g:?}, cast {cast}) is not one birth step from 2000 behind his point after the press's tick, {after:?}"
    );
    assert!(
        d2(g, behind(before)) > near,
        "the guard (born {g:?}, cast {cast}) is one birth step from 2000 behind his point before the press's tick's moves, \
         {before:?} (the old reading)"
    );
}
