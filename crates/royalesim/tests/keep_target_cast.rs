//! A CAST THAT KEEPS ITS TARGET DECIDES NOTHING (calibration targeting.KEEP_TARGET_CAST_SEARCH =
//! client172612006_no_search; state.rs `keep_cast_holds`, `phase_target_with`), at level 11.
//!
//! THE LAW, measured on recordings of client 17.456: in 94 casts of a button that sets KeepCurrentTarget (51 of an Evo
//! Archer Queen's Ranger, 43 of a Barbarian King, a Hero Mini P.E.K.K.A. and others) none took a target inside the cast. What
//! the unit holds stays its target, out of its reach or in the air (13 of 13 Barbarian Kings kept the unit their own pull
//! lifted); one that dies is gone on that tick, and the first decision, the post-kill wait with it, comes on the cast's first
//! free tick. The Archer Queen's own button does not set the column, and she searches through her cast. The reference engine
//! switches a casting unit's targeting off the same way. Through RoyaleSim 0.1.71 every casting hero searched, which is the
//! shipped arm, `searches`.
//!
//! THE SCENES. (1) A recorded pull laid again: side 0's King on (9668, 11668), five Barbarians across the river, the one he
//! holds the closest. The pull sets it down 2,154 from him and another 1,264 from him. (2) An Evo Archer Queen's squad with
//! two red Giants in its reach, held on their points; the closer one, every member's target, dies on P + 6, P the cast's
//! first frame of hers: her Rangers cast P + 1 .. P + 18.
//!
//! WHAT IS PINNED:
//!   1. the King keeps the Barbarian he held through his cast and past it under the client's arm; under `searches` he is off
//!      it inside the cast;
//!   2. under the client's arm a Ranger holds nobody from P + 6 through P + 23 (her cast, then the five ticks of the post-kill
//!      wait her frozen swing serves) and takes the other Giant on P + 24; the Queen takes it inside her own cast. Under
//!      `searches` each Ranger takes it inside hers;
//!   3. the arm reads by its ledger name; the shipped value is `searches`.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test keep_target_cast`):
//!   * `keep_cast_searches` -- the client's arm still decides: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, KeepTargetCastSearch};
use royalesim::{EntityId, Team};

const NEW: KeepTargetCastSearch = KeepTargetCastSearch::Client172612006NoSearch;
const OLD: KeepTargetCastSearch = KeepTargetCastSearch::Searches;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A battle on the 17.456 client's Season 90 table under its arms, this key at `arm`, the princess towers down.
fn battle(arm: KeepTargetCastSearch, blue: &[&str], forms: &[u8], red: &[&str]) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006Dec07).expect("the Season 90 table"));
    cfg.calib = calib_17456_20261207();
    cfg.calib.keep_target_cast_search = arm;
    cfg.decks = [blue.iter().map(|c| c.to_string()).collect(), red.iter().map(|c| c.to_string()).collect()];
    cfg.forms = [forms.to_vec(), Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"));
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s
}

/// A unit's target, none once that target is gone.
fn target(s: &BattleState, id: EntityId) -> Option<EntityId> {
    s.entity(id).expect("alive").target.filter(|t| s.entity(*t).is_some())
}

/// Scene (1) under `arm`: the Barbarian the King held at the press, and his target after each tick P + 1 .. P + 26, P the tick
/// the press is issued on.
fn king(arm: KeepTargetCastSearch) -> (EntityId, Vec<Option<EntityId>>) {
    let mut s = battle(arm, &["BarbarianKing", "Knight", "Archer", "Giant"], &[], &["Barbarians", "Knight", "Archer", "Giant"]);
    let king = s.scenario_spawn_now(Team::Blue, "BarbarianKing", n((9668, 11668)), None).expect("the King");
    let spots = [(10965, 17416), (9599, 17421), (9919, 18418), (11365, 18489), (11961, 17515)];
    let barbs: Vec<EntityId> = spots.iter().map(|p| s.scenario_spawn_now(Team::Red, "Barbarians", n(*p), None).expect("a Barbarian")).collect();
    let keep = |s: &mut BattleState, hold: bool| {
        assert!(s.debug_set_pos(king, n((9668, 11668))));
        for (id, p) in barbs.iter().zip(spots) {
            let top = s.entity(*id).expect("topped up").max_hp;
            assert!(s.debug_set_hp(*id, top));
            if hold {
                assert!(s.debug_set_pos(*id, n(p)));
            }
        }
    };
    for _ in 0..40 {
        keep(&mut s, true);
        s.tick();
    }
    let held = target(&s, king).expect("the King holds a Barbarian");
    assert_eq!(held, barbs[1], "the scene drifted: the closest Barbarian is not his target");
    keep(&mut s, true);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut out = Vec::new();
    for k in 1..=26 {
        keep(&mut s, k <= 6);
        s.tick();
        out.push(target(&s, king));
    }
    (held, out)
}

/// (1) Plant: keep_cast_searches.
#[test]
fn the_barbarian_king_keeps_the_unit_he_holds_through_his_own_pull() {
    let (held, t) = king(NEW);
    assert!(t.iter().all(|x| *x == Some(held)), "client172612006_no_search: he lets it go: {t:?}, held {held:?}");
    // NOT VACUOUS: a search through the cast lets the lifted unit go.
    let (held, t) = king(OLD);
    assert!(t[..24].iter().any(|x| *x != Some(held)), "searches: he keeps it: {t:?}");
}

/// Scene (2) under `arm`: the Queen's and her Rangers' targets after each tick P + 0 .. P + 30, and the two Giants.
fn squad(arm: KeepTargetCastSearch) -> ([Vec<Option<EntityId>>; 3], [EntityId; 2]) {
    let mut s = battle(arm, &["ArcherQueen", "Knight", "Archer", "Musketeer"], &[1, 0, 0, 0], &["Giant", "Knight", "Archer", "Musketeer"]);
    s.spawn_unit(Team::Blue, "ArcherQueen_EV1", n((3500, 9500)), None).expect("the squad");
    let spots = [(3500, 12500), (3500, 13800)];
    let giants = spots.map(|p| s.scenario_spawn_now(Team::Red, "Giant", n(p), None).expect("a Giant"));
    let mut dead = false;
    let hold = |s: &mut BattleState, dead: bool| {
        for (k, (id, p)) in giants.iter().zip(spots).enumerate() {
            if k == 0 && dead {
                continue;
            }
            let top = s.entity(*id).expect("topped up").max_hp;
            assert!(s.debug_set_pos(*id, n(p)) && s.debug_set_hp(*id, top));
        }
    };
    for _ in 0..70 {
        hold(&mut s, dead);
        s.tick();
    }
    let members: Vec<EntityId> = ["ArcherQueen_EV1", "ArcherQueen_EV1_Ranger"]
        .iter()
        .flat_map(|c| s.entities().filter(|e| e.team == Team::Blue && e.card == *c).map(|e| e.id).collect::<Vec<_>>())
        .collect();
    assert_eq!(members.len(), 3, "her and two Rangers");
    for id in &members {
        assert_eq!(target(&s, *id), Some(giants[0]), "the scene drifted: the closer Giant is not every member's target");
        assert!(s.entity(*id).expect("alive").attack_ms > 0, "the scene drifted: a member is not swinging");
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut out = [Vec::new(), Vec::new(), Vec::new()];
    for k in 0..=30 {
        hold(&mut s, dead);
        if k == 6 {
            dead = true;
            assert!(s.debug_set_hp(giants[0], 0));
        }
        s.tick();
        for (row, id) in out.iter_mut().zip(&members) {
            row.push(target(&s, *id));
        }
    }
    (out, giants)
}

/// (2) Plant: keep_cast_searches.
#[test]
fn a_ranger_whose_target_dies_in_her_cast_takes_the_next_after_it_and_her_post_kill_wait() {
    let (rows, [near, far]) = squad(NEW);
    let first = |row: &[Option<EntityId>]| row.iter().position(|t| *t == Some(far));
    for row in &rows[1..] {
        assert!(row[..6].iter().all(|t| *t == Some(near)), "she holds the closer Giant to its death: {row:?}");
        assert!(row[6..24].iter().all(|t| t.is_none()), "nobody through her cast and her wait, P + 6 .. P + 23: {row:?}");
        assert_eq!(first(row), Some(24), "the other Giant on P + 24: {row:?}");
    }
    assert!(first(&rows[0]).is_some_and(|k| k < 18), "the Queen, whose button keeps no target, takes it inside her cast: {:?}", rows[0]);
    // NOT VACUOUS: a Ranger that searches takes it inside hers.
    let (rows, [_, far]) = squad(OLD);
    for row in &rows[1..] {
        assert!(row.iter().position(|t| *t == Some(far)).is_some_and(|k| k < 19), "searches: {row:?}");
    }
}

/// (3)
#[test]
fn the_arm_reads_by_its_ledger_name_and_the_ledger_ships_it() {
    assert_eq!(KeepTargetCastSearch::from_calibration_name("client172612006_no_search"), Some(NEW));
    assert_eq!(KeepTargetCastSearch::from_calibration_name("searches"), Some(OLD));
    assert_eq!(Calib::shipped().keep_target_cast_search, NEW);
}
