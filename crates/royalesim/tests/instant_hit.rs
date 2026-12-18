//! A HERO'S INSTANT HIT (combat.INSTANT_HIT = client16635_rounds_up; state.rs `set_instant_hit`, combat.rs
//! `attack_step_progress`), on the 16.635 table, level 11.
//!
//! THE LAW, read on recorded 16.635 battles: the action leaves the hero's progress alone, and the next step of his attack takes it
//! to the next multiple of HitSpeed, whatever his hit-speed buffs, so the hit leaves on his first free tick. A Hero Wizard under
//! a 30 % slow pressed at progress 1325 reads 1400 on the first tick after his cast, his shot leaving on it, where the engine
//! stepped 1350 to 1385 and shot a tick late.
//!
//! THE SCENE: a Hero Wizard held 4,000 from a red Knight, a red Ice Wizard 5,000 off slowing him or not, pressed in mid-swing.
//! WHAT IS PINNED:
//!   1. slowed, his progress stands through the cast as the press found it, and on the first free tick it reads HitSpeed and the
//!      shot is out; under one_tick_short the shot is out a tick later;
//!   2. unslowed, both arms shoot on the first free tick;
//!   3. the ledger ships the arm, and the two older tables play one_tick_short.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test instant_hit`):
//! instant_hit_scaled -> (1) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, InstantHit};
use royalesim::Team;

const NEW: InstantHit = InstantHit::Client16635RoundsUp;
const OLD: InstantHit = InstantHit::OneTickShort;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// What a press showed: the hero's progress as he was pressed, his progress on each held frame after it, and on the frames from
/// the cast's last one on (progress, shots of his in flight): frame 1 is the first free tick's.
#[derive(Debug)]
struct Press {
    at: i32,
    held: Vec<i32>,
    free: Vec<(i32, usize)>,
}

fn press(arm: InstantHit, slowed: bool) -> Press {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.instant_hit = arm;
    let deck: Vec<String> = ["Wizard", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"));
    past_deploy_lockout(&mut s);
    for team in [Team::Blue, Team::Red] {
        for k in [1, 2] {
            s.scenario_set_tower_hp(team, k, 0).expect("a princess tower down");
        }
    }
    s.tick();
    let (h_at, k_at, w_at) = ((9000, 9000), (9000, 13000), (12000, 13000));
    let hero = s.scenario_spawn_now(Team::Blue, "Wizard_hero", n(h_at), None).expect("the Hero Wizard");
    let mut held = vec![(hero, h_at), (s.scenario_spawn_now(Team::Red, "Knight", n(k_at), None).expect("the Knight"), k_at)];
    if slowed {
        held.push((s.scenario_spawn_now(Team::Red, "IceWizard", n(w_at), None).expect("the Ice Wizard"), w_at));
    }
    let step = |s: &mut BattleState| {
        for &(id, p) in &held {
            let top = s.entity(id).expect("held alive").max_hp;
            assert!(s.debug_set_pos(id, n(p)) && s.debug_set_hp(id, top));
        }
        s.tick();
    };
    let shots = |s: &BattleState| s.projectiles().iter().filter(|p| p.firer == Some(hero)).count();
    let hs = card_stat(&s, "Wizard_hero").hit_speed_ms;
    for _ in 0..60 {
        step(&mut s);
    }
    for _ in 0..200 {
        let was = s.entity(hero).expect("him").attack_ms;
        step(&mut s);
        let now = s.entity(hero).expect("him").attack_ms;
        // In mid-swing, the step a slowed one or a whole one as the scene wants it.
        if (600..1000).contains(&(now % hs)) && now - was == if slowed { 35 } else { 50 } {
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            s.press_ability_button(Team::Blue, 0).expect("the press");
            let mut out = Press { at: now % hs, held: Vec::new(), free: Vec::new() };
            let mut began = false;
            for _ in 0..40 {
                step(&mut s);
                let e = s.entity(hero).expect("him");
                began |= e.stun_ms > 0;
                if began && e.stun_ms > 0 {
                    out.held.push(e.attack_ms % hs);
                } else if began {
                    out.free.push((e.attack_ms % hs, shots(&s)));
                }
                if out.free.len() == 4 {
                    return out;
                }
            }
            panic!("the scene drifted: no cast, or no end to it: {out:?}");
        }
    }
    panic!("the scene drifted: the moment for the press never came");
}

/// The frame of `free` a shot of his is out on first; the one he had in flight at the press has landed by then.
fn shot_on(p: &Press) -> usize {
    p.free.iter().position(|f| f.1 > 0).unwrap_or_else(|| panic!("no shot: {p:?}"))
}

/// (1) Plant: instant_hit_scaled.
#[test]
fn a_slowed_hero_wizard_shoots_on_his_first_free_tick() {
    let new = press(NEW, true);
    assert!(new.held.len() > 5 && new.held[new.held.len() / 2..].iter().all(|ms| *ms == *new.held.last().expect("held")), "the progress stands: {new:?}");
    let p = *new.held.last().expect("held");
    assert!((new.at..=new.at + 100).contains(&p), "client16635_rounds_up: the cast leaves the progress as the press found it: {new:?}");
    assert_eq!((shot_on(&new), new.free[1].0), (1, 0), "client16635_rounds_up: the first free tick reads a whole HitSpeed and shoots: {new:?}");
    let old = press(OLD, true);
    assert_eq!(shot_on(&old), 2, "one_tick_short: a slowed step falls short: {old:?}");
}

/// (2)
#[test]
fn an_unslowed_hero_wizard_shoots_on_it_under_both_arms() {
    for arm in [NEW, OLD] {
        let p = press(arm, false);
        assert_eq!((shot_on(&p), p.free[1].0), (1, 0), "{arm:?}: {p:?}");
    }
}

/// (3)
#[test]
fn the_ledger_ships_the_arm_and_the_older_tables_play_one_tick_short() {
    assert_eq!(InstantHit::from_calibration_name("client16635_rounds_up"), Some(NEW));
    assert_eq!(InstantHit::from_calibration_name("one_tick_short"), Some(OLD));
    let mut c = Calib::shipped();
    assert_eq!(c.instant_hit, NEW);
    for (table, on) in [(CardTable::Client160635007Nov03, true), (CardTable::Client172612006, true), (CardTable::Client172612006Dec07, true), (CardTable::Client15535, false), (CardTable::Client160402017Install, false)] {
        c.card_table = table;
        assert_eq!(c.instant_hit_rounds_up(), on, "{table:?}");
    }
}
