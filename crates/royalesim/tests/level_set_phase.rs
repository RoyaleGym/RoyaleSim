//! THE LEVEL SET'S PHASE -- calibration status.LEVEL_SET_PHASE, state.rs `fire_ability`, `late_level_sets`, `level_up`.
//!
//! THE READING (client 16.635, parity r102, the oracle's il-mg-16635 set): of 22 Hero Mini PEKKA level sets, the 2 with a
//! hit landing on the level set's tick read the hitpoints after that hit: 343 hitpoints and a Skeleton's 130 blow became
//! 986 of 2687 (213 healed and rescaled), and 661 with a princess tower's 173 shot became 1108 of 2443. The old arm,
//! status_phase, sets the level in the Status phase and takes the hit off the result (966; 1068).
//!
//! THE SCENE: the hero at level 11 with a red Knight in its reach striking it (both held on their points, the Knight's
//! hitpoints topped up), the hero's hitpoints set to 900 on every tick before the press; the press after 80 to 109 ticks,
//! so that for some wait the Knight's blow lands on the level set's tick.
//!
//! PLANTS:
//!   * `level_set_before_hits` -- the new arm's level set still runs in the Status phase, before the tick's hits:
//!     `under_client16635_after_hits_a_blow_on_the_level_tick_lands_before_the_level_set` goes red.
//!     RUSTFLAGS='--cfg clash_plant="level_set_before_hits"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test level_set_phase
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, LevelSetPhase};
use royalesim::Team;

const DECK: [&str; 8] = ["MiniPekka", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const AT: (i32, i32) = (9500, 11500);
const KNIGHT: (i32, i32) = (9500, 13100);
const HP: i32 = 900;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn battle(arm: LevelSetPhase) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.calib.level_set_phase = arm;
    under_16635(&mut cfg);
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    // Blue's princess towers down (its king wakes; its reach stops short of the Knight): no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s
}

/// The level set's arithmetic (`level_up`): 30 % of what it misses healed, then the hitpoints kept in proportion to the max.
fn level_set(h: i32, m0: i32, m1: i32) -> i32 {
    let healed = h + (m0 - h).max(0) * 30 / 100;
    ((healed as i64) * (m1 as i64) / (m0 as i64)) as i32
}

/// What a level set saw: the Knight's blow (what a tick before the press took off the hero), the hero's hitpoints and max
/// on the tick before the level set's, and on the level set's tick.
struct Seen {
    blow: i32,
    before: (i32, i32),
    after: (i32, i32),
}

/// The press `wait` ticks after the hero's creation, the red Knight striking it.
fn level_tick(arm: LevelSetPhase, wait: u32) -> Seen {
    let mut s = battle(arm);
    s.spawn_unit(Team::Blue, "MiniPekka_hero", n(AT.0, AT.1), None).expect("the hero");
    s.spawn_unit_resolved(Team::Red, "Knight", n(KNIGHT.0, KNIGHT.1), None).expect("the Knight");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
    let knight = find_live(&s, Team::Red, "Knight")[0].id;
    let top = s.entity(knight).expect("the Knight").max_hp;
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        assert!(s.debug_set_pos(knight, n(KNIGHT.0, KNIGHT.1)));
        assert!(s.debug_set_hp(knight, top));
    };
    let mut blow = 0;
    for _ in 0..wait {
        hold(&mut s);
        assert!(s.debug_set_hp(hero, HP));
        s.tick();
        let hp = s.entity(hero).expect("the hero").hp;
        if hp < HP {
            blow = HP - hp;
        }
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let e = s.entity(hero).expect("the hero");
    let mut f = vec![(e.level, e.max_hp, e.hp)];
    for _ in 0..8 {
        hold(&mut s);
        s.tick();
        let e = s.entity(hero).expect("the hero alive");
        f.push((e.level, e.max_hp, e.hp));
    }
    let l = (1..f.len()).find(|&k| f[k].0 != f[k - 1].0).expect("a level set within 8 ticks of the press");
    Seen { blow, before: (f[l - 1].2, f[l - 1].1), after: (f[l].2, f[l].1) }
}

/// Plant: level_set_before_hits.
#[test]
fn under_client16635_after_hits_a_blow_on_the_level_tick_lands_before_the_level_set() {
    let mut on_tick = 0;
    for wait in 80..110 {
        let new = level_tick(LevelSetPhase::Client16635AfterHits, wait);
        let old = level_tick(LevelSetPhase::StatusPhase, wait);
        assert!(new.blow > 0, "the Knight struck the hero before the press ({wait})");
        let ((h, m0), (v, m1)) = (new.before, new.after);
        assert_eq!((old.blow, old.before, old.after.1), (new.blow, new.before, m1), "the arms part only on the level set's tick's hitpoints ({wait})");
        if old.after.0 == level_set(h, m0, m1) {
            assert_eq!(v, old.after.0, "no blow on the level set's tick: both arms alike ({wait})");
            continue;
        }
        on_tick += 1;
        assert_eq!(old.after.0, level_set(h, m0, m1) - new.blow, "status_phase: the level set first, then the blow ({wait})");
        assert_eq!(v, level_set(h - new.blow, m0, m1), "client16635_after_hits: the blow first, then the heal and the rescale ({wait})");
        // Vacuity: the two orders part on a blow on the level set's tick.
        assert_ne!(v, old.after.0, "the arms agree on a blow on the level set's tick ({wait})");
    }
    assert!(on_tick > 0, "no wait put the Knight's blow on the level set's tick");
}

#[test]
fn the_shipped_arm_is_client16635_after_hits() {
    assert_eq!(Calib::shipped().level_set_phase, LevelSetPhase::Client16635AfterHits);
}
