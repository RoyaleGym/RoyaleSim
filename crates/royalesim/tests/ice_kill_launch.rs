//! A KAMIKAZE'S LAUNCH IS NOT THE HERO ICE WIZARD'S KILL -- calibration spawner.ICE_KILL_LAUNCH, combat.rs
//! `step_projectiles` (the splash's firers), `launched_kamikaze`; state.rs `ice_kills`.
//!
//! THE READING (client 16.635, parity r102, the oracle's il-mg-16635 set): a press waits; the hero's first shot lands on
//! the tick an Electro Spirit inside its splash launches. The client's cube does not come behind the spirit on the
//! landing + 2 (the kill branch): the spirit died by its own launch. The old arm, counted, fires behind it.
//!
//! THE SCENE: the hero put down at AT and its press made with no enemy on the board, then a red Electro Spirit put down
//! `d` ahead of it, walking at it. Over a sweep of `d` the hero's first landing and the spirit's launch fall on one tick
//! somewhere; the two arms part only there.
//!
//! PLANTS:
//!   * `ice_kill_launch_counted` -- the new arm still counts the launch as the hero's kill:
//!     `under_client16635_launch_not_a_kill_a_spirit_launching_on_the_landing_tick_fires_no_cube` goes red.
//!
//!     RUSTFLAGS='--cfg clash_plant="ice_kill_launch_counted"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test ice_kill_launch
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, IceKillCubeTick, IceKillLaunch};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["IceWizard", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
const HERO: &str = "IceWizard_hero";
const CUBE: &str = "IceWizardHero_IceCube";
/// On blue's side, out of every red tower's reach.
const AT: (i32, i32) = (9000, 9000);

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A point's native millitiles.
fn native(p: Vec2) -> (i32, i32) {
    (p.x.div_euclid(K), p.y.div_euclid(K))
}

/// A battle on the current client's table under spawner.ICE_KILL_LAUNCH = `arm` (and the shipped kill-fired cube tick):
/// blue's deck holds the hero form, both sides at level 11, blue's princess towers down so no crown tower reaches the
/// scene.
fn battle(arm: IceKillLaunch) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160402017).expect("the 160402017 table"));
    cfg.calib.card_table = CardTable::Client160402017;
    cfg.calib.ice_kill_cube_tick = IceKillCubeTick::Client16635KillPlus2;
    cfg.calib.ice_kill_launch = arm;
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s
}

/// The hero put down at AT, deployed, held on AT past the match's opening lockout (match.DEPLOY_LOCKOUT_TICKS: no
/// press before it).
fn hero_in(s: &mut BattleState) -> EntityId {
    s.spawn_unit(Team::Blue, HERO, n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let hero = find_live(s, Team::Blue, HERO)[0].id;
    while s.tick_count() < 95 {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        s.tick();
    }
    hero
}

fn cube(s: &BattleState) -> Option<Vec2> {
    find_live(s, Team::Blue, CUBE).first().map(|e| e.pos)
}

/// One run of the scene: (the spirit's death tick L, its last point and radius, the first cube's first frame and point
/// up to L + 8, if any).
fn launch_cube(arm: IceKillLaunch, d: i32) -> (u32, Vec2, i32, Option<(u32, Vec2)>) {
    let mut s = battle(arm);
    hero_in(&mut s);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..3 {
        s.tick();
    }
    assert!(cube(&s).is_none(), "no cube before an enemy comes");
    let spirit = s.scenario_spawn_now(Team::Red, "ElectroSpirit", n(AT.0, AT.1 + d), None).expect("the Electro Spirit");
    let (mut last, mut died, mut seen) = (None, None, None);
    for _ in 0..120 {
        s.tick();
        if seen.is_none() {
            seen = cube(&s).map(|p| (s.tick_count() - 1, p));
        }
        match s.entity(spirit) {
            Some(e) => last = Some((e.pos, e.radius)),
            None => {
                died = Some(s.tick_count() - 1);
                break;
            }
        }
    }
    let l = died.unwrap_or_else(|| panic!("the scene drifted: the spirit put down {d} ahead never launched"));
    let (sp, sr) = last.expect("the spirit seen");
    for _ in 0..8 {
        s.tick();
        if seen.is_none() {
            seen = cube(&s).map(|p| (s.tick_count() - 1, p));
        }
    }
    (l, sp, sr, seen)
}

/// spawner.ICE_KILL_LAUNCH = client16635_launch_not_a_kill (client 16.635, parity r102, the oracle's il-mg-16635 set):
/// where the hero's first shot lands on the spirit's launch tick L, no cube comes; under counted (the vacuity check) the
/// kill branch puts it behind the spirit on L + 2. Plant: ice_kill_launch_counted.
#[test]
fn under_client16635_launch_not_a_kill_a_spirit_launching_on_the_landing_tick_fires_no_cube() {
    let mut parted = 0;
    for d in (3400..=5600).step_by(50) {
        let old = launch_cube(IceKillLaunch::Counted, d);
        let new = launch_cube(IceKillLaunch::Client16635LaunchNotAKill, d);
        assert_eq!(old.0, new.0, "d {d}: the spirit's launch does not read the arm");
        if old.3 == new.3 {
            continue;
        }
        parted += 1;
        let (l, (x, y), r) = (old.0, native(old.1), old.2 / K);
        let (c, cp) = old.3.unwrap_or_else(|| panic!("d {d}: counted (the vacuity check) fires a cube where the arms part"));
        assert_eq!(c, l + 2, "d {d}: counted (the vacuity check): the kill-fired cube's first frame on the launch + 2");
        let (cx, cy) = native(cp);
        assert!((cx - x).abs() <= 150 && (cy - (y + r + 1000)).abs() <= 150, "d {d}: counted: the cube {:?} behind the spirit {:?}", (cx, cy), (x, y));
        assert!(new.3.is_none(), "d {d}: client16635_launch_not_a_kill: no cube behind the launched spirit, {:?}", new.3);
    }
    assert!(parted > 0, "the scene drifted: no distance put the hero's first landing on the spirit's launch tick");
}

/// Since parity r102 for clients 16.402 and 16.635 (counted before it; client 15.535.29 keeps counted).
#[test]
fn the_shipped_arm_is_client16635_launch_not_a_kill() {
    assert_eq!(
        royalesim::state::Calib::shipped().ice_kill_launch,
        royalesim::state::IceKillLaunch::Client16635LaunchNotAKill
    );
    assert_eq!(config().calib.ice_kill_launch, royalesim::state::IceKillLaunch::Client16635LaunchNotAKill);
}
