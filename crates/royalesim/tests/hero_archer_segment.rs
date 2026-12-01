//! A HERO MAGIC ARCHER'S SHOT TESTS ITS SEGMENT ON ITS FIRST STEP (combat.rs `SEGMENT_SHOT_FIRERS`, `segment_first_step`,
//! `first_step_segment_hits`, `circle_meets_segment`; `step_straight`), on client 16.635's card table at level 16.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles): on the step that takes a hero Magic Archer's
//! shot off its launch point (2,000 ahead of the archer), before that step, every enemy troop whose circle meets the
//! segment from the archer's centre to the shot's point takes the shot's hit, once. A Bat 262 behind the archer's centre
//! died on the arrow's first step (20261103-205701-A t1267), where the engine had passed it by, the launch point 2,180
//! away.
//!
//! THE SCENE: blue's princess towers down, the hero form held at (9000, 13000) on a red Knight held at (13000, 14500),
//! 4,272 ahead; once the hero holds the Knight, a red Mega Minion (a flier, so no body meets the hero's; radius 600) is
//! held 200 along the hero's line to the Knight and `across` it. Its hitpoints are read on the tick the hero's next arrow
//! is made (T) and on each of the 15 after. WHAT IS PINNED:
//!   1. 350 across (inside its radius of the segment; 1,834 from the launch point, outside the creation tick's reach of
//!      1,250): the Mega Minion loses nothing on T, the arrow's damage on T + 1, and nothing more through T + 15;
//!   2. 950 across (outside its radius of the segment): the arrow never touches it.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test hero_archer_segment`):
//!   * `first_step_segment_unread` -- the shot tests no segment: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["EliteArcher", "Knight", "Archer", "Giant", "Musketeer", "MegaMinion", "Fireball", "Zap"];
/// The hero's point, and its target's.
const AT: (i32, i32) = (9000, 13000);
const KNIGHT_AT: (i32, i32) = (13000, 14500);

/// The point `along` the hero's line to its Knight and `across` it (to the line's left), native.
fn off_line(along: i64, across: i64) -> (i32, i32) {
    let (vx, vy) = (i64::from(KNIGHT_AT.0 - AT.0), i64::from(KNIGHT_AT.1 - AT.1));
    let len = isqrt(vx * vx + vy * vy);
    ((i64::from(AT.0) + (along * vx - across * vy) / len) as i32, (i64::from(AT.1) + (along * vy + across * vx) / len) as i32)
}

/// The scene with the Mega Minion `across` the line: the hitpoints it loses on each tick from T (the tick the hero's next
/// arrow is made) to T + 15, and the arrow's damage at level 16.
fn losses(across: i64) -> (Vec<i32>, i32) {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [16, 16];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    // Blue's princess towers down: no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(KNIGHT_AT.0, KNIGHT_AT.1), None).expect("the red Knight");
    s.spawn_unit(Team::Blue, "EliteArcher_hero", n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "EliteArcher_hero")[0].id;
    let db = s.cards().clone();
    let form = db.index("EliteArcher_hero").expect("the form");
    let arrow = db.scaled(form, 16, 53).expect("the arrow at level 16");
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        assert!(s.debug_set_pos(knight, n(KNIGHT_AT.0, KNIGHT_AT.1)));
        for id in [hero, knight] {
            let max = s.entity(id).expect("a held unit").max_hp;
            assert!(s.debug_set_hp(id, max));
        }
    };
    let mut waited = 0;
    while s.entity(hero).and_then(|e| e.target) != Some(knight) {
        hold(&mut s);
        s.tick();
        waited += 1;
        assert!(waited < 80, "the scene drifted: the hero never took the Knight");
    }
    let mm_at = off_line(200, across);
    let mm = s.scenario_spawn_now(Team::Red, "MegaMinion", n(mm_at.0, mm_at.1), None).expect("the Mega Minion");
    // The launch point, 2,000 along the line: a shot of the hero's standing there after a tick is that tick's arrow.
    let launch = off_line(2000, 0);
    let made = |s: &BattleState| {
        s.projectiles().iter().any(|p| p.firer == Some(hero) && (p.pos.x / K - launch.0).abs() <= 50 && (p.pos.y / K - launch.1).abs() <= 50)
    };
    let mut lost = Vec::new();
    for _ in 0..80 {
        hold(&mut s);
        assert!(s.debug_set_pos(mm, n(mm_at.0, mm_at.1)));
        let before = s.entity(mm).expect("the Mega Minion").hp;
        s.tick();
        let after = s.entity(mm).expect("the Mega Minion").hp;
        if lost.is_empty() && made(&s) {
            assert_eq!(s.entity(hero).and_then(|e| e.target), Some(knight), "the scene drifted: the hero's arrow is not at the Knight");
        }
        if !lost.is_empty() || made(&s) {
            lost.push(before - after);
            if lost.len() == 16 {
                return (lost, arrow);
            }
        }
    }
    panic!("the scene drifted: no arrow in 80 ticks");
}

/// Plant: first_step_segment_unread.
#[test]
fn a_troop_on_the_segment_takes_the_arrow_on_its_first_step() {
    let (lost, arrow) = losses(350);
    assert!(arrow > 0, "the scene drifted: the arrow deals nothing at level 16");
    assert_eq!(lost[0], 0, "nothing on the tick the arrow is made (outside the launch point's reach): {lost:?}");
    assert_eq!(lost[1], arrow, "the arrow's damage on its first step: {lost:?}");
    assert_eq!(lost.iter().sum::<i32>(), arrow, "hit once: {lost:?}");
}

#[test]
fn a_troop_beside_the_segment_is_not_touched() {
    let (lost, _) = losses(950);
    assert!(lost.iter().all(|x| *x == 0), "outside its radius of the segment: {lost:?}");
}
