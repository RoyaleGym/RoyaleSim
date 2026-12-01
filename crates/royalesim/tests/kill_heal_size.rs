//! combat.KILL_HEAL_SIZE_LEVEL: how the Evo P.E.K.K.A.'s kill heal (state.rs `kill_heals`, card.rs `KillHealDef`) sizes a
//! victim whose card has no level at the block's level 10: a champion, whose ladder starts at 11.
//!
//! THE LAW, measured on client 16.635 (parity r102, Live's 16.635 battles; the ledger has the rows): such a victim is sized
//! by its row's hitpoints at level 10 of the Common ladder. A level-16 Little Prince (1116; 636 at Common level 10) healed
//! a level-16 Evo P.E.K.K.A. the first heal, 269, where the engine, sizing it by its maximum, healed 511.
//!
//! THE SCENE (tests/evo_pekka.rs's, on 16.635's table, both sides at level 16, combat.EVO_KILL_HEAL shipped): the Evo
//! P.E.K.K.A. held at (9000, 12500) on 2000 hitpoints, a red victim held 1200 ahead on 1 hitpoint until her first blow
//! kills it; what the kill heals her over the 30 ticks after it. A level-16 Golden Knight is 2875 at its own level (over
//! 1990: the third heal) and 1637 at Common level 10 (the second, a Knight's: 690 at Common level 10 is 1607). WHAT IS
//! PINNED:
//!   1. client16635_common_ladder: the Golden Knight heals her what a Knight does;
//!   2. own_ladder_or_maximum (the old arm, the vacuity check): it heals her more;
//!   3. a Knight heals her the same under both arms;
//!   4. the shipped arm is own_ladder_or_maximum.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test kill_heal_size`):
//!   * `kill_size_champion_maximum` -- the new arm still sizes a champion by its own maximum: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, KillHealSizeLevel};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Under combat.KILL_HEAL_SIZE_LEVEL = `arm`: what killing a red `victim` heals the Evo P.E.K.K.A. over the 30 ticks after
/// the kill.
fn kill_heal(arm: KillHealSizeLevel, victim: &str) -> i32 {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.calib.kill_heal_size_level = arm;
    cfg.decks = [vec!["Pekka".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [16, 16];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    // Blue's princess towers down: no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let (at, v_at) = (n(9000, 12500), n(9000, 13700));
    s.spawn_unit(Team::Blue, "Pekka_EV1", at, None).expect("the P.E.K.K.A.");
    let v = s.scenario_spawn_now(Team::Red, victim, v_at, None).expect("the victim");
    s.tick();
    let pk = find_live(&s, Team::Blue, "Pekka_EV1").first().expect("the P.E.K.K.A.").id;
    let mut killed = false;
    for _ in 0..200 {
        assert!(s.debug_set_pos(pk, at));
        assert!(s.debug_set_pos(v, v_at));
        assert!(s.debug_set_hp(v, 1));
        assert!(s.debug_set_hp(pk, 2000));
        s.tick();
        if s.entity(v).is_none() {
            killed = true;
            break;
        }
    }
    assert!(killed, "{victim}: no kill in 200 ticks");
    let before = s.entity(pk).expect("the P.E.K.K.A.").hp;
    for _ in 0..30 {
        assert!(s.debug_set_pos(pk, at));
        s.tick();
    }
    s.entity(pk).expect("the P.E.K.K.A.").hp - before
}

/// Plant: kill_size_champion_maximum.
#[test]
fn under_client16635_common_ladder_a_champion_is_sized_at_common_level_10() {
    let knight = kill_heal(KillHealSizeLevel::Client16635CommonLadder, "Knight");
    assert!(knight > 0, "the scene drifted: a Knight's kill healed nothing");
    let gk = kill_heal(KillHealSizeLevel::Client16635CommonLadder, "GoldenKnight");
    assert_eq!(gk, knight, "client16635_common_ladder: the Golden Knight (1637 at Common level 10) heals what a Knight does");
}

#[test]
fn under_own_ladder_or_maximum_a_champion_is_sized_by_its_maximum() {
    let knight = kill_heal(KillHealSizeLevel::OwnLadderOrMaximum, "Knight");
    let gk = kill_heal(KillHealSizeLevel::OwnLadderOrMaximum, "GoldenKnight");
    assert!(gk > knight, "own_ladder_or_maximum (the vacuity check): the Golden Knight (2875) heals more than a Knight: {gk} {knight}");
}

#[test]
fn a_card_with_a_level_10_heals_the_same_under_both_arms() {
    assert_eq!(kill_heal(KillHealSizeLevel::OwnLadderOrMaximum, "Knight"), kill_heal(KillHealSizeLevel::Client16635CommonLadder, "Knight"));
}

/// Since parity r102 for clients 16.402 and 16.635 (own_ladder_or_maximum before it; client 15.535.29 keeps
/// own_ladder_or_maximum).
#[test]
fn the_shipped_arm_is_client16635_common_ladder() {
    assert_eq!(
        royalesim::state::Calib::shipped().kill_heal_size_level,
        royalesim::state::KillHealSizeLevel::Client16635CommonLadder
    );
    assert_eq!(config().calib.kill_heal_size_level, royalesim::state::KillHealSizeLevel::Client16635CommonLadder);
}
