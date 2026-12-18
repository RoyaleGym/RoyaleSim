//! status.NO_PUSH_TAG_END = client16635_tick_longer: the last tick a buff's no-push tags hold (state.rs `phase_path16402_for`,
//! `WarpBoard::push_tags`).
//!
//! THE SCENE: an Evo Valkyrie held where a red Golem's circle overlaps hers, striking a red Knight on her other side; her buff after
//! a hit keeps the other side from pushing her. Pinned: after it ends the Golem's first push comes a tick later than under
//! with_buff, and its first tick is the same.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test no_push_tag_end`): `no_push_ends_with_buff`.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, Calib, CardTable, NoPushTagEnd};
use royalesim::Team;

const NEW: NoPushTagEnd = NoPushTagEnd::Client16635TickLonger;
const OLD: NoPushTagEnd = NoPushTagEnd::WithBuff;

/// Whether an enemy pushed her, on each of 60 ticks.
fn pushed(arm: NoPushTagEnd) -> Vec<bool> {
    let n = |x: i32, y: i32| Vec2::new(x * K, y * K);
    let mut cfg = config_16635();
    cfg.calib.no_push_tag_end = arm;
    cfg.decks = [vec!["Valkyrie".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let (at, golem_at, knight_at) = (n(9000, 13500), n(7900, 13500), n(9000, 14900));
    s.spawn_unit(Team::Blue, "Valkyrie_EV1", at, None).expect("the Evo Valkyrie");
    let golem = s.scenario_spawn_now(Team::Red, "Golem", golem_at, None).expect("a red Golem");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("a red Knight");
    s.tick();
    let valk = find_live(&s, Team::Blue, "Valkyrie_EV1")[0].id;
    let mut out = Vec::new();
    for k in 0..100 {
        assert!(s.debug_set_pos(valk, at) && s.debug_set_hp(valk, 1500));
        assert!(s.debug_set_pos(golem, golem_at) && s.debug_set_hp(golem, 5000) && s.debug_set_pos(knight, knight_at) && s.debug_set_hp(knight, 1500));
        s.tick();
        if k >= 40 {
            out.push(s.entity(valk).expect("the Evo Valkyrie").push_neighbours > 0);
        }
    }
    out
}

/// The ticks on which the push stops and on which it starts again.
fn edges(p: &[bool]) -> (Vec<usize>, Vec<usize>) {
    let at = |from: bool| (1..p.len()).filter(|&k| p[k - 1] == from && p[k] != from).collect();
    (at(true), at(false))
}

/// Plant: no_push_ends_with_buff.
#[test]
fn an_evo_valkyrie_is_pushed_again_two_ticks_after_her_buffs_last() {
    let ((stop, start), (old_stop, old_start)) = (edges(&pushed(NEW)), edges(&pushed(OLD)));
    assert!(!old_stop.is_empty() && !old_start.is_empty(), "the scene drifted: {old_stop:?} {old_start:?}");
    assert_eq!(stop, old_stop, "the buff's first tick");
    assert_eq!(start[0], old_start[0] + 1, "{start:?} against {old_start:?}");
}

#[test]
fn the_memory_is_hashed_and_the_arm_ships_for_client_16635_and_newer() {
    assert_eq!(NoPushTagEnd::from_calibration_name("client16635_tick_longer"), Some(NEW));
    let mut c = Calib::shipped();
    assert!(c.no_push_tag_end == NEW && c.push_tags_outlast());
    c.card_table = CardTable::Client15535;
    assert!(!c.push_tags_outlast());
}
