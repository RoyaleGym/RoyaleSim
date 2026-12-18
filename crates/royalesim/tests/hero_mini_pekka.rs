//! THE HERO MINI PEKKA (card.rs `AbilityEffect::LevelUp`, `QuestDef`; state.rs `level_up`, `QuestRun`, `quest_pass`,
//! LEVEL_SET_EARLY_TICKS), against client 15.535.29 at level 11.
//!
//! THE MEASUREMENTS (sp-form-MiniPekka-hero-s0; a press issued on t187, P here, the cast from P + 1):
//!   - on P + 4 the hero reads level 12, max hitpoints 1525 (1390 before) and 1358 hitpoints (1173 the tick before);
//!   - its next blow took 828 off a Knight (295 at level 1 on the Rare ladder's 281 %; 755 at level 11).
//!
//! THE MEASUREMENTS (Oracle's sp-mph-hp-* and sp-mph-hits-*): six level sets on P + 4, the hitpoints before and after
//! (11 to 12: 1188 -> 1369, 986 -> 1214, 784 -> 1058, 1107 -> 1306, 1172 -> 1357; 11 to 13: 1063 -> 1400 of 1677): 30 %
//! of what it misses healed first, then the hitpoints kept in proportion to the max. Presses on the tick of its 1st to
//! 4th blow on a Golem (114, 146, 178 and 210 ticks after its creation) took it to 12, 12, 13 and 13; its blows took
//! 755, 828 and 911 at 11, 12 and 13.
//! Read off the table, not measured: the quest's clock (a bar of 22 s filling from 1 s after the hero's creation, 8 s
//! more for each hit, the stack up by one each time it fills; the Golem presses bound it and do not pin it) and the
//! gains past +2 (+3 and +5 levels for a stack of 2 and 3).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hero_mini_pekka`):
//!   - level_up_never -> every test here red;
//!   - level_set_on_trigger -> `the_press_sets_it_one_level_up_and_heals_30_percent_of_what_it_misses_on_p_plus_4` red;
//!   - level_set_heals_after -> `the_heal_comes_before_the_level_as_six_scenes_measure` red;
//!   - quest_hits_unread -> `each_hit_fills_8_seconds_of_its_bar` red;
//!   - bar_reset_at_fill -> `under_client16635_a_fill_keeps_what_passed_the_bar` red;
//!   - keep_target_cast_resets -> `its_cast_keeps_its_target_and_freezes_its_swing` red;
//!   - levels_past_count_refused -> `a_level_up_climbs_the_ladder_past_the_last_level` red.
//!
//! ITS CAST KEEPS ITS SWING (its row sets KeepCurrentTarget; state.rs `start_ability`): measured on Oracle's
//! sp-mph-hp-784-Knight-s0, pressed on t260 mid-swing, progress 3750 and load 550 through t261..t279, 3800 and 500 on
//! t280, its blow on t300 at 4800.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState};
use royalesim::{EntityId, Team};

/// Blue's princess towers down (its king wakes; its reach stops short of y 12000): no crown tower reaches the scene.
fn blue_towers_down(s: &mut BattleState) {
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
}

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["MiniPekka", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const AT: (i32, i32) = (9500, 11500);

fn battle() -> BattleState {
    let mut cfg: BattleConfig = config();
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
    s
}

/// A red unit held on its point: its id, point and hitpoints.
type Red = (EntityId, (i32, i32), i32);

/// The hero put at AT and red `units` at their points, one tick run (the hero created on it). Returns the battle, the
/// hero and the red units.
fn start(units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<Red>) {
    let mut s = battle();
    blue_towers_down(&mut s);
    s.spawn_unit(Team::Blue, "MiniPekka_hero", n(AT.0, AT.1), None).expect("the hero");
    for (card, p) in units {
        s.spawn_unit_resolved(Team::Red, card, n(p.0, p.1), None).expect("a red unit");
    }
    s.tick();
    let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
    let reds = units
        .iter()
        .map(|(card, p)| {
            let e = s.entities().find(|e| e.team == Team::Red && e.card == *card && e.pos == n(p.0, p.1)).expect("the unit where it was put");
            (e.id, *p, e.max_hp)
        })
        .collect();
    (s, hero, reds)
}

/// One tick with the hero held on AT and each red unit on its point, its hitpoints topped up; returns what each red
/// unit lost on the tick.
fn step(s: &mut BattleState, hero: EntityId, reds: &[Red]) -> Vec<i32> {
    assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
    for (id, p, top) in reds {
        assert!(s.debug_set_pos(*id, n(p.0, p.1)));
        assert!(s.debug_set_hp(*id, *top));
    }
    s.tick();
    reds.iter().map(|(id, _, top)| top - s.entity(*id).expect("a red unit held alive").hp).collect()
}

/// P + d is frame d - 1 (frame k: the k + 1-th tick after the press).
fn at(d: usize) -> usize {
    d - 1
}

/// The levels a press gains, pressed `ticks` ticks after the hero's creation with nothing in its reach.
fn gain_after(ticks: usize) -> i32 {
    let (mut s, hero, reds) = start(&[]);
    for _ in 0..ticks {
        step(&mut s, hero, &reds);
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..6 {
        step(&mut s, hero, &reds);
    }
    s.entity(hero).expect("the hero").level - 11
}

#[test]
fn the_press_sets_it_one_level_up_and_heals_30_percent_of_what_it_misses_on_p_plus_4() {
    // Nothing in its reach; deployed, its quest's stack still 0 (2 s), and 1173 of its 1390 hitpoints left.
    let (mut s, hero, reds) = start(&[]);
    for _ in 0..40 {
        step(&mut s, hero, &reds);
    }
    assert!(s.debug_set_hp(hero, 1173));
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut f = Vec::new();
    for _ in 0..8 {
        step(&mut s, hero, &reds);
        let e = s.entity(hero).expect("the hero");
        f.push((e.level, e.max_hp, e.hp));
    }
    for d in 1..4 {
        assert_eq!(f[at(d)], (11, 1390, 1173), "level 11 on P + {d}");
    }
    assert_eq!(f[at(4)], (12, 1525, 1358), "level 12 on P + 4: 1173 + 30 % of the 217 it misses = 1238, x 1525 / 1390");
    assert_eq!(f[at(8)], (12, 1525, 1358), "one level set");
}

#[test]
fn the_heal_comes_before_the_level_as_six_scenes_measure() {
    // Each measured hitpoint count set on the hero before a press with its quest's stack still 0 (2 s in): the level set
    // on P + 4 leaves what the client read.
    for (before, after) in [(1188, 1369), (986, 1214), (784, 1058), (1107, 1306), (1172, 1357)] {
        let (mut s, hero, reds) = start(&[]);
        for _ in 0..40 {
            step(&mut s, hero, &reds);
        }
        assert!(s.debug_set_hp(hero, before));
        s.press_ability_button(Team::Blue, 0).expect("the press");
        for _ in 0..4 {
            step(&mut s, hero, &reds);
        }
        let e = s.entity(hero).expect("the hero");
        assert_eq!((e.level, e.max_hp, e.hp), (12, 1525, after), "{before} before the level set");
    }
}

#[test]
fn its_blows_after_the_press_take_the_new_levels_damage() {
    // A red Knight in its reach, held there with its hitpoints topped up (the hero's too, so it outlives the scene); the
    // press on the tick of its first blow, as the client's one-blow Golem scene (a stack of 0: one level).
    let (mut s, hero, reds) = start(&[("Knight", (9500, 13100))]);
    let top = s.entity(hero).expect("the hero").max_hp;
    let mut before = Vec::new();
    for _ in 0..100 {
        assert!(s.debug_set_hp(hero, top));
        before.extend(step(&mut s, hero, &reds).into_iter().filter(|d| *d > 300));
        if !before.is_empty() {
            break;
        }
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut after = Vec::new();
    for _ in 0..100 {
        let top = s.entity(hero).expect("the hero").max_hp;
        assert!(s.debug_set_hp(hero, top));
        after.extend(step(&mut s, hero, &reds).into_iter().filter(|d| *d > 300));
    }
    assert!(!before.is_empty() && before.iter().all(|d| *d == 755), "755 a blow at level 11: {before:?}");
    assert!(!after.is_empty() && after.iter().all(|d| *d == 828), "828 a blow at level 12 (the client's): {after:?}");
}

#[test]
fn the_quest_fills_a_stack_in_22_seconds_from_its_first_second() {
    // The table's reading: 1 s, then 22 s of bar. 20 s in, the stack is 0 (one level); 25 s in, 1 (two).
    assert_eq!(gain_after(400), 1, "20 s in");
    assert_eq!(gain_after(500), 2, "25 s in");
}

#[test]
fn each_hit_fills_8_seconds_of_its_bar() {
    // The table's reading: a red Golem in its reach (it walks at buildings, held, so it never strikes back), its
    // hitpoints topped up. Three blows by about 5.5 s: 4.5 s of time and 24 s of hits fill the bar once, where the time
    // alone leaves the stack at 0 (`the_quest_fills_a_stack_in_22_seconds_from_its_first_second`).
    let (mut s, hero, reds) = start(&[("Golem", (9500, 13300))]);
    let mut hits = 0;
    let mut ticks = 0;
    while hits < 3 && ticks < 300 {
        hits += step(&mut s, hero, &reds).iter().filter(|d| **d == 755).count();
        ticks += 1;
    }
    assert_eq!(hits, 3, "three blows on the Golem");
    assert!(ticks < 150, "by 7.5 s: {ticks} ticks");
    for _ in 0..3 {
        step(&mut s, hero, &reds);
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..6 {
        step(&mut s, hero, &reds);
    }
    assert_eq!(s.entity(hero).expect("the hero").level, 13, "a stack of 1: two levels");
}

/// The Golem scene of `each_hit_fills_8_seconds_of_its_bar` on the calibration of `cfg`: the steps (from the hero's
/// creation) its blows landed on over `ticks` steps, and, pressed after step `press` when given, the levels the press
/// gained.
fn golem_run(cfg: BattleConfig, ticks: usize, press: Option<usize>) -> (Vec<usize>, i32) {
    let mut s = {
        let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
        let mut cfg = cfg;
        cfg.decks = [deck.clone(), deck];
        cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
        let lockout = s.config().calib.deploy_lockout_ticks as u32;
        s.scenario_set_tick(lockout);
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s
    };
    blue_towers_down(&mut s);
    s.spawn_unit(Team::Blue, "MiniPekka_hero", n(AT.0, AT.1), None).expect("the hero");
    s.spawn_unit_resolved(Team::Red, "Golem", n(9500, 13300), None).expect("the Golem");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
    let golem = s.entities().find(|e| e.team == Team::Red && e.card == "Golem").expect("the Golem");
    let reds = vec![(golem.id, (9500, 13300), golem.max_hp)];
    let mut hits = Vec::new();
    for k in 1..=ticks {
        let top = s.entity(hero).expect("the hero").max_hp;
        assert!(s.debug_set_hp(hero, top));
        if step(&mut s, hero, &reds)[0] > 300 {
            hits.push(k);
        }
        if press == Some(k) {
            s.press_ability_button(Team::Blue, 0).expect("the press");
            for _ in 0..6 {
                step(&mut s, hero, &reds);
            }
            return (hits, s.entity(hero).expect("the hero").level - 11);
        }
    }
    (hits, 0)
}

/// THE QUEST BAR'S LAW, written apart from the engine: the levels a press after step `press` gains, the blows on `hits`
/// (steps from the hero's creation). From step 21 each step adds 50 in its Status phase; a blow adds 8000 in its Attack
/// phase after it, under client16635_keeps_overflow in place of that step's 50; a full bar (22000, read in the Status
/// phase) raises the stack, emptied (reset_at_fill) or less 22000 (keeps_overflow); three fills at most. Gains 1, 2, 3, 5.
fn bar_gain(hits: &[usize], press: usize, keeps: bool) -> i32 {
    let (mut bar, mut stack) = (0, 0);
    for k in 1..=press {
        if stack < 3 {
            if k >= 21 {
                bar += 50;
            }
            if bar >= 22_000 {
                stack += 1;
                bar = if keeps { bar - 22_000 } else { 0 };
            }
            if hits.contains(&k) {
                bar += if keeps && k >= 21 { 7_950 } else { 8_000 };
            }
        }
    }
    [1, 2, 3, 5][stack]
}

/// status.QUEST_BAR = client16635_keeps_overflow (client 16.635, the reference engine's TimerQuest: a recorded hero's three
/// fills and five levels where the engine's emptied bar gave three): at a press where the two laws part, on ticks where
/// each stands for three steps either side, the 16.635 table gains what the bar that keeps its overflow gives, and the
/// 15.535.29 table, where the arm of before plays, what the emptied bar gives. Plant: bar_reset_at_fill.
#[test]
fn under_client16635_a_fill_keeps_what_passed_the_bar() {
    let mut cfg = config();
    under_16635(&mut cfg);
    assert_eq!(cfg.calib.quest_bar, royalesim::state::QuestBar::Client16635KeepsOverflow, "shipped");
    let (hits, _) = golem_run(cfg.clone(), 400, None);
    assert!(hits.len() >= 8, "the hero's blows on the Golem: {hits:?}");
    let stable = |k: usize, keeps: bool| (k - 3..=k + 3).all(|j| bar_gain(&hits, j, keeps) == bar_gain(&hits, k, keeps));
    let press = (30..390).find(|&k| bar_gain(&hits, k, true) != bar_gain(&hits, k, false) && stable(k, true) && stable(k, false)).expect("a press where the two laws part");
    let (new_hits, new) = golem_run(cfg, 400, Some(press));
    let (old_hits, old) = golem_run(config(), 400, Some(press));
    assert_eq!((&new_hits[..], &old_hits[..]), (&hits[..new_hits.len()], &hits[..old_hits.len()]), "the same blows in every run");
    assert_eq!(new, bar_gain(&hits, press, true), "client16635_keeps_overflow, pressed after step {press}, blows {hits:?}");
    assert_eq!(old, bar_gain(&hits, press, false), "reset_at_fill, pressed after step {press}");
}

/// A Golem in its reach, held and topped up; pressed mid-swing, it keeps its target, and its attack progress and load
/// timer stand where they were through the cast; the first change after is the swing running on by one tick (+50).
#[test]
fn its_cast_keeps_its_target_and_freezes_its_swing() {
    let (mut s, hero, reds) = start(&[("Golem", (AT.0, AT.1 + 1500))]);
    let golem = reds[0].0;
    for _ in 0..40 {
        step(&mut s, hero, &reds);
    }
    let h = s.entity(hero).expect("the hero");
    assert_eq!(h.target, Some(golem), "the scene drifted: it is not on the Golem before the press");
    let before = (h.attack_ms, h.attack_load_ms);
    assert!(before.0 > 0, "the scene drifted: no swing under way at the press");
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut rows = Vec::new();
    for _ in 0..30 {
        step(&mut s, hero, &reds);
        let h = s.entity(hero).expect("the hero");
        rows.push((h.attack_ms, h.attack_load_ms, h.target));
    }
    for (k, r) in rows.iter().enumerate().take(15) {
        assert_eq!((r.0, r.1, r.2), (before.0, before.1, Some(golem)), "P + {}: its swing frozen and its target kept: {rows:?}", k + 1);
    }
    let next = rows.iter().find(|r| (r.0, r.1) != before).expect("the swing never ran on after the cast");
    assert_eq!(next.0, before.0 + 50, "the swing runs on from where it stood: {rows:?}");
}

/// PAST THE LAST LEVEL (card.rs `level_multiplier`, the ladder's tail; client 160402017, il-8b9bda33): a level-16 hero
/// whose stack is 1 (25 s in: levels[1], +2) goes to 18, though no card is PLAYED past 17 (`check_play_level`). The
/// client's went 16 -> 18 in one level-up and hit a tower for 295 x 495 % = 1460, Common's second entry past 409; its
/// max hitpoints there are 543 x 495 % = 2687.
#[test]
fn a_level_up_climbs_the_ladder_past_the_last_level() {
    use royalesim::card::CardDb;
    use royalesim::state::CardTable;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.card_table = CardTable::Client160635007Nov03;
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [16, 16];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    blue_towers_down(&mut s);
    s.spawn_unit(Team::Blue, "MiniPekka_hero", n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MiniPekka_hero")[0].id;
    assert_eq!(s.entity(hero).expect("the hero").level, 16);
    for _ in 0..500 {
        step(&mut s, hero, &[]);
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..6 {
        step(&mut s, hero, &[]);
    }
    let h = s.entity(hero).expect("the hero");
    assert_eq!((h.level, h.max_hp), (18, 543 * 495 / 100), "16 + 2 on the ladder's tail");
}
