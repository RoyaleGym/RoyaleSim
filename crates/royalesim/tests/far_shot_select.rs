//! combat.FAR_SHOT_SELECT_MOMENT: when the Evo Archer's power shot (card.rs `FarShotDef`) picks her arrow (state.rs
//! `phase_attack_for`, `select_attack`).
//!
//! THE EVIDENCE (the ledger has the rows): client 15.535.29, sp-form-Archer-evo-s0: 14 of 14 arrows took the far arrow
//! (140 at level 11) or the near one (112) as their target stood on the tick the archer's swing's load started.
//!
//! THE SCENE: an evolved Archer pair on Blue's bank, a red Knight put down 10,000 above them walking at them, Blue's
//! princess towers down. The Knight crosses her reach (4,500 + both radii) while she shoots, between a hit and the next
//! load start (from 18,200 to 19,900 the arms part on the fifth arrow; from 18,000 the crossing fell elsewhere and they
//! did not). Each arm's arrows are read off the Knight's hitpoint drops (140 far, 112 near). WHAT IS PINNED:
//!   1. client15535_at_load_start: the arms part on at least one arrow, and on every one that parts the new arm's is the
//!      near arrow (the Knight walking in: her load start sees it nearer than the hit before did);
//!   2. as_attack_select (the old arm, the vacuity check): its first arrow that parts is the far one;
//!   3. client16635_start_hit_and_new_target, on the 16.635 table: an arrow takes the far entry when her target stood beyond her
//!      near reach on the tick of the hit before, wherever it stands at the load start, and the entry of a target she takes in the
//!      middle of a swing (205 of 205 arrows of nine recorded battles);
//!   4. what ships, and the older table on client15535_at_load_start.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test far_shot_select`):
//!   * `far_shot_at_swing_start` -- the new arm still picks as ATTACK_SELECT_MOMENT does: the arms never part, (1) red;
//!   * `far_shot_at_load_start` -- client16635_start_hit_and_new_target still picks at the load start: (3) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::card::CardDb;
use royalesim::entity::AttackPhase;
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, FarShotSelectMoment};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The Knight's hitpoint drops (one per tick it is hit) over 200 ticks under `arm`.
fn knight_drops(arm: FarShotSelectMoment) -> Vec<i32> {
    let mut cfg: BattleConfig = config();
    cfg.calib.far_shot_select_moment = arm;
    cfg.decks = [vec!["Archers".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(5, cfg);
    past_deploy_lockout(&mut s);
    s.scenario_set_tower_hp(Team::Blue, 1, 0).unwrap();
    s.scenario_set_tower_hp(Team::Blue, 2, 0).unwrap();
    s.spawn_unit(Team::Blue, "Archer_EV1", n(9000, 9000), None).expect("the form");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 19000), None).expect("the Knight");
    let mut hp = s.entity(knight).expect("the Knight").hp;
    let mut drops = Vec::new();
    for _ in 0..200 {
        s.tick();
        let Some(k) = s.entity(knight) else { break };
        if k.hp < hp {
            drops.push(hp - k.hp);
        }
        hp = k.hp;
    }
    drops
}

/// Plant: far_shot_at_swing_start.
#[test]
fn the_evo_archers_arrow_is_picked_at_her_load_start_under_client15535_at_load_start() {
    let (old, new) = (knight_drops(FarShotSelectMoment::AsAttackSelect), knight_drops(FarShotSelectMoment::Client15535AtLoadStart));
    assert!(new.len() >= 4, "the scene drifted: the Knight took {} hits", new.len());
    let parted: Vec<(i32, i32)> = old.iter().zip(&new).filter(|(o, w)| o != w).map(|(o, w)| (*o, *w)).collect();
    assert!(!parted.is_empty(), "new: no arrow parted from the old arm's: {old:?} / {new:?}");
    // The Knight walks in: the load start sees it nearer than the hit before, so a parted arrow is the near one.
    assert!(parted[0].1 < parted[0].0, "new: the first parted arrow is not the near one: {parted:?}");
}

#[test]
fn the_old_value_picks_at_the_hit_before() {
    let (old, new) = (knight_drops(FarShotSelectMoment::AsAttackSelect), knight_drops(FarShotSelectMoment::Client15535AtLoadStart));
    let first = old.iter().zip(&new).find(|(o, w)| o != w).map(|(o, _)| *o).expect("the scene drifted: the arms never parted");
    assert!(first > *new.iter().min().expect("hits"), "old: its first parted arrow is not the far one ({first}): {old:?}");
}

/// On the 16.635 table under `arm`: a blue Evo Archer held still and a red Giant held before her; after her second shot leaves,
/// `then` moves what it likes. The entry (1 the far arrow) of the swing that ends in her next shot, read on the tick before it.
fn next_entry(arm: FarShotSelectMoment, before: i32, then: impl Fn(&mut BattleState, EntityId, EntityId, usize)) -> u8 {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.far_shot_select_moment = arm;
    cfg.decks = [vec!["Archers".into(), "Knight".into()], vec!["Knight".into(), "Giant".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(5, cfg);
    past_deploy_lockout(&mut s);
    let archer = s.scenario_spawn_now(Team::Blue, "Archer_EV1", n(9000, 9000), None).expect("the Evo Archer");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(9000, 9000 + before), None).expect("the Giant");
    let second = s.scenario_spawn_now(Team::Red, "Giant", n(17000, 30000), None).expect("the other Giant");
    let hold = |s: &mut BattleState, id: EntityId, at: Vec2| {
        let top = s.entity(id).expect("alive").max_hp;
        assert!(s.debug_set_pos(id, at) && s.debug_set_hp(id, top));
    };
    let (mut shots, mut since, mut entry) = (0, 0usize, 0);
    for _ in 0..200 {
        hold(&mut s, archer, n(9000, 9000));
        hold(&mut s, giant, n(9000, 9000 + before));
        hold(&mut s, second, n(17000, 30000));
        if shots == 2 {
            then(&mut s, giant, second, since);
            since += 1;
        }
        s.tick();
        let e = s.entity(archer).expect("the archer");
        if e.attack_phase == AttackPhase::Cooldown {
            if shots == 2 {
                return entry;
            }
            shots += 1;
        }
        entry = s.attack_entry(archer).expect("her entry");
    }
    panic!("the scene drifted: she never shot three times");
}

/// Plant: far_shot_at_load_start. Her near reach is 4,500 + 500 + the Giant's 750 = 5,750; she shoots to 5,000 + both.
#[test]
fn an_arrow_is_picked_at_the_hit_before_and_again_for_a_target_taken_mid_swing() {
    let new = FarShotSelectMoment::Client16635StartHitAndNewTarget;
    let old = FarShotSelectMoment::Client15535AtLoadStart;
    let at = |s: &mut BattleState, id: EntityId, d: i32| assert!(s.debug_set_pos(id, n(9000, 9000 + d)));
    // Beyond the near reach at the second shot, inside it from the next tick on: the far arrow.
    let walks_in = |s: &mut BattleState, g: EntityId, _: EntityId, _: usize| at(s, g, 5600);
    assert_eq!(next_entry(new, 5900, walks_in), 1, "the hit before saw it beyond the near reach");
    assert_eq!(next_entry(old, 5900, walks_in), 0, "client15535_at_load_start reads the load start");
    // Near at the second shot; ten ticks into the swing it is out of reach and the other Giant stands beyond the near reach.
    let switched = |s: &mut BattleState, g: EntityId, b: EntityId, since: usize| {
        if since >= 16 {
            at(s, g, 14000);
            at(s, b, 5900);
        }
    };
    assert_eq!(next_entry(new, 3000, switched), 1, "a target taken in the middle of the swing picks the entry again");
}

#[test]
fn the_ledger_ships_client16635_start_hit_and_new_target_and_the_older_table_plays_the_load_start() {
    assert_eq!(Calib::shipped().far_shot_select_moment, FarShotSelectMoment::Client16635StartHitAndNewTarget);
    assert_eq!(BattleState::new(0, config()).config().calib.far_shot_select_moment, FarShotSelectMoment::Client15535AtLoadStart);
}
