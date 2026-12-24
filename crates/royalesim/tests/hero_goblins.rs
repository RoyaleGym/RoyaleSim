//! THE HERO GOBLINS' FLAG (tools/extract_cards.py `flag_button`; card.rs `FlagSpawnsDef`, `CardDb::flag_of`; state.rs
//! the flag's release in `phase_reap`, `note_flag_play`, `flag_tagged`, `FlagRun`, `flag_pass`, the button on the flag,
//! EARLY_TRIGGER_TICKS), at level 11.
//!
//! THE MEASUREMENTS (client 15.535.29, sp-form-Goblins-hero-s0; the press issued t366): the last goblin's last frame
//! t285, the flag's first t286 on its point; the dummies' first frames t376 and t380 at the flag's point + (1000, -500)
//! and (-1000, -500) (x toward the centre); the flag's last frame t384. Read off the table: the button's 5000 ms window
//! and the flag's end 1500 ms after it, and a play of the Goblins card tagging the goblins then standing.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hero_goblins`): flag_never, flag_spawns_never, flag_play_ignored, flag_never_dies, flag_birth_full_hp,
//! no_damage_blocks_drain, flag_spawn_acquired_at_once (targeting.SPAWNED_UNIT_ACQUIRE_DELAY: the dummies are targets
//! from their 8th frame; client 15.535.29, sp-form-Goblins-hero-s0's first dummy taken by an idle tower on F + 7),
//! ability_available_ignores_windows (`the_last_goblins_death_leaves_the_flag_and_its_button_through_its_fade`: the row
//! reads the button available after the flag's window closes), flag_left_on_water
//! (`under_client172612006_first_dry_tile_row_a_flag_left_on_the_river_stands_on_the_nearer_banks_first_dry_row` red),
//! client17456_measured_arms_dropped (client_arms.rs `client_overrides`: the 17.456 setups run the ledger's kept_on_water;
//! the same test red).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, DeployError, FlagPressWindow, FlagWaterPoint};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Goblins", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
/// On blue's side, left of the centre line (its dummies step right, toward the centre), out of every red tower's reach.
const AT: (i32, i32) = (5000, 9000);
const FLAG: &str = "GoblinHero_Flag_Building";

fn battle() -> BattleState {
    battle_with(|_| {})
}

/// `battle`, with `edit` applied to its config after the flag window is set.
fn battle_with(edit: impl FnOnce(&mut BattleConfig)) -> BattleState {
    let mut cfg = config();
    // The shipped flag window, client 16.402's (`flag_press_window`; client 15.535.29's window_only, this file's
    // measurements, was removed in RoyaleSim 0.1.62).
    cfg.calib.flag_press_window = FlagPressWindow::Client16402ThroughFadeWithTomb;
    edit(&mut cfg);
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s
}

/// The hero Goblins played at AT and, once down, held on 1 hitpoint around a red Valkyrie until her spin kills them:
/// the battle and the death tick.
fn goblins_killed(s: &mut BattleState) -> u32 {
    s.deploy(Team::Blue, "Goblins", n(AT.0, AT.1)).expect("the play");
    for _ in 0..30 {
        s.tick();
    }
    let gobs: Vec<EntityId> = find_live(s, Team::Blue, "Goblins_hero").iter().map(|e| e.id).collect();
    assert_eq!(gobs.len(), 4, "four hero goblins");
    let valk = s.scenario_spawn_now(Team::Red, "Valkyrie", n(AT.0, AT.1 + 600), None).expect("the Valkyrie");
    for _ in 0..200 {
        for g in &gobs {
            if s.entity(*g).is_some() {
                assert!(s.debug_set_hp(*g, 1));
                assert!(s.debug_set_pos(*g, n(AT.0, AT.1)));
            }
        }
        assert!(s.debug_set_pos(valk, n(AT.0, AT.1 + 600)));
        s.tick();
        if gobs.iter().all(|g| s.entity(*g).is_none()) {
            return s.tick_count() - 1;
        }
    }
    panic!("the goblins outlived the Valkyrie");
}

fn flag(s: &BattleState) -> Option<(EntityId, Vec2)> {
    find_live(s, Team::Blue, FLAG).first().map(|e| (e.id, e.pos))
}

#[test]
fn the_last_goblins_death_leaves_the_flag_and_its_button_through_its_fade() {
    let mut s = battle();
    let d = goblins_killed(&mut s);
    let (fid, at) = flag(&s).expect("the flag on the death tick");
    let off = ((at.x - n(AT.0, AT.1).x) / K, (at.y - n(AT.0, AT.1).y) / K);
    assert!(off.0.abs() <= 200 && off.1.abs() <= 200, "the flag on the goblin's point (tick {d}): {off:?}");
    // Its LifeTime drains from its first frame, one step taken on its creation: 1.28 a tick of 2560 at level 11, the
    // hundredths carried (measured: 2559, 2558, 2557, 2555 on its first four frames).
    let lost = |s: &BattleState| s.entity(fid).map(|e| e.max_hp - e.hp);
    let mut losses = vec![lost(&s)];
    let mut probe = s.clone();
    for _ in 0..3 {
        probe.tick();
        losses.push(lost(&probe));
    }
    assert_eq!(losses, [Some(1), Some(2), Some(3), Some(5)], "the flag's losses on its first four frames");
    assert_eq!(s.check_ability_button(Team::Blue, 0), Ok(()), "its button, ready at once");
    let mut ready_until = None;
    let mut gone = None;
    for _ in 0..160 {
        s.tick();
        // The row reads the flag's window as the check does, through its close (RoyaleGym, 2026-10-05).
        assert_buttons_agree(&s, Team::Blue);
        let now = s.tick_count() - 1;
        if ready_until.is_none() && s.check_ability_button(Team::Blue, 0) == Err(DeployError::NoHero) {
            ready_until = Some(now - d);
        }
        if gone.is_none() && flag(&s).is_none() {
            gone = Some(now - d);
        }
    }
    // A check after tick X runs as a press on X + 1: the last press taken is on the flag's tick + 129.
    assert_eq!(ready_until, Some(129), "the button ready through the flag's fade (combat.FLAG_PRESS_WINDOW = client16402_through_fade_with_tomb)");
    assert_eq!(gone, Some(130), "the flag gone 6500 ms after its first frame");
}

#[test]
fn its_press_puts_two_dummies_down_toward_the_centre_and_takes_the_flag() {
    let mut s = battle();
    goblins_killed(&mut s);
    let (_, at) = flag(&s).expect("the flag");
    for _ in 0..5 {
        s.tick();
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    // P: the tick the press is issued on, the last one run (its first frame, the cast's start, is P + 1).
    let p = s.tick_count() - 1;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut dummies: Vec<(u32, Vec2)> = Vec::new();
    let mut ids: Vec<EntityId> = Vec::new();
    let mut gone = None;
    for _ in 0..20 {
        s.tick();
        let now = s.tick_count() - 1;
        for e in find_live(&s, Team::Blue, "Goblin_dummy") {
            if !ids.contains(&e.id) && e.deploying {
                ids.push(e.id);
                dummies.push((now - p, e.pos));
            }
        }
        if gone.is_none() && flag(&s).is_none() {
            gone = Some(now - p);
        }
    }
    let firsts: Vec<(u32, Vec2)> = dummies.iter().fold(Vec::new(), |mut v, d| {
        if !v.iter().any(|(t, _): &(u32, Vec2)| *t == d.0) {
            v.push(*d);
        }
        v
    });
    assert_eq!(firsts.len(), 2, "two dummies: {dummies:?}");
    assert_eq!(firsts[0], (10, Vec2::new(at.x + 1000 * K, at.y - 500 * K)), "the first at the trigger (P + 10): {dummies:?}");
    assert_eq!(firsts[1], (14, Vec2::new(at.x - 1000 * K, at.y - 500 * K)), "the second 200 ms on: {dummies:?}");
    assert_eq!(gone, Some(19), "the flag gone 450 ms after the trigger");
}

/// targeting.SPAWNED_UNIT_ACQUIRE_DELAY: a flag's dummies are an action's spawns, targets for enemies from their 8th frame
/// (client 15.535.29: sp-form-Goblins-hero-s0's first dummy, in an idle princess tower's range from its first frame, taken
/// on F + 7). Plant: flag_spawn_acquired_at_once.
#[test]
fn the_flags_dummies_are_targets_from_their_8th_frame() {
    let mut s = battle();
    goblins_killed(&mut s);
    for _ in 0..5 {
        s.tick();
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut seen: Vec<(EntityId, u32, u32)> = Vec::new();
    for _ in 0..20 {
        s.tick();
        let born = s.tick_count() - 1;
        for e in find_live(&s, Team::Blue, "Goblin_dummy") {
            if !seen.iter().any(|(id, _, _)| *id == e.id) {
                seen.push((e.id, born, e.acquirable_from));
            }
        }
    }
    assert_eq!(seen.len(), 2, "the scene drifted: two dummies ({seen:?})");
    assert!(seen.iter().all(|(_, born, from)| *from == born + 7), "a flag's dummies: an enemy may target them from their 8th frame: {seen:?}");
}

#[test]
fn a_second_goblins_play_tags_the_first_ones_and_leaves_no_flag() {
    let mut s = battle();
    s.deploy(Team::Blue, "Goblins", n(AT.0, AT.1)).expect("the first play");
    for _ in 0..30 {
        s.tick();
    }
    // The second play of the Goblins card (its base: the hand's next copy), far off.
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.spawn_unit(Team::Blue, "Goblins", n(15000, 5000), None).expect("the second play");
    for _ in 0..3 {
        s.tick();
    }
    goblins_killed_again(&mut s);
    assert!(flag(&s).is_none(), "no flag: the goblins were tagged by the second play");
}

/// The first play's goblins (the hero ones standing at AT) killed as in `goblins_killed`.
fn goblins_killed_again(s: &mut BattleState) {
    let gobs: Vec<EntityId> = find_live(s, Team::Blue, "Goblins_hero").iter().map(|e| e.id).collect();
    assert_eq!(gobs.len(), 4, "four hero goblins");
    let valk = s.scenario_spawn_now(Team::Red, "Valkyrie", n(AT.0, AT.1 + 600), None).expect("the Valkyrie");
    for _ in 0..200 {
        for g in &gobs {
            if s.entity(*g).is_some() {
                assert!(s.debug_set_hp(*g, 1));
                assert!(s.debug_set_pos(*g, n(AT.0, AT.1)));
            }
        }
        assert!(s.debug_set_pos(valk, n(AT.0, AT.1 + 600)));
        s.tick();
        if gobs.iter().all(|g| s.entity(*g).is_none()) {
            return;
        }
    }
    panic!("the goblins outlived the Valkyrie");
}

/// The flag scene under combat.FLAG_PRESS_WINDOW = `arm`: (the tick from the flag's, the first a check refuses its button;
/// the tick it is gone).
fn flag_press_window(arm: royalesim::state::FlagPressWindow) -> (Option<u32>, Option<u32>) {
    let mut s = battle();
    let mut c = s.config().clone();
    c.calib.flag_press_window = arm;
    let mut s2 = BattleState::try_new(7, c).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s2);
    s2.scenario_set_elixir_milli(Team::Blue, 10_000);
    s = s2;
    let d = goblins_killed(&mut s);
    assert!(flag(&s).is_some(), "the scene drifted: no flag on the death tick");
    let (mut ready_until, mut gone) = (None, None);
    for _ in 0..160 {
        s.tick();
        assert_buttons_agree(&s, Team::Blue);
        let now = s.tick_count() - 1;
        if ready_until.is_none() && s.check_ability_button(Team::Blue, 0) == Err(DeployError::NoHero) {
            ready_until = Some(now - d);
        }
        if gone.is_none() && flag(&s).is_none() {
            gone = Some(now - d);
        }
    }
    (ready_until, gone)
}

/// combat.FLAG_PRESS_WINDOW = client16402_through_fade (client 16.402, parity's r74 census: presses on the flag + 111 and + 121,
/// inside its fade, taken; the engine refused both): the button stays ready through the flag's fade, the last press taken on
/// its tick + 129, the flag gone on + 130. Plant: flag_press_window_only (the last on + 99).
#[test]
fn under_client16402_through_fade_the_flags_button_is_taken_while_it_stands() {
    use royalesim::state::FlagPressWindow as F;
    assert_eq!(flag_press_window(F::Client16402ThroughFade), (Some(129), Some(130)), "client16402_through_fade: the button's last press and the flag's end");
    assert_eq!(flag_press_window(F::Client16402ThroughFadeWithTomb), (Some(129), Some(130)), "client16402_through_fade_with_tomb: the flag's as through_fade");
}

/// spawner.FLAG_WATER_POINT's scene under `arm`: the hero Goblins played at AT; once down, three killed where they stand and,
/// on the next tick, the last one set on `at` (millitiles) and killed there. The flag's point on its first tick, millitiles.
fn flag_point(arm: FlagWaterPoint, at: (i32, i32)) -> (i32, i32) {
    let mut s = battle_with(|c| c.calib.flag_water_point = arm);
    s.deploy(Team::Blue, "Goblins", n(AT.0, AT.1)).expect("the play");
    for _ in 0..30 {
        s.tick();
    }
    let gobs: Vec<EntityId> = find_live(&s, Team::Blue, "Goblins_hero").iter().map(|e| e.id).collect();
    assert_eq!(gobs.len(), 4, "{arm:?}: four hero goblins");
    for g in &gobs[..3] {
        assert!(s.debug_set_hp(*g, 0));
    }
    s.tick();
    assert!(flag(&s).is_none(), "{arm:?}: the scene drifted: a flag while a goblin stands");
    assert!(s.debug_set_pos(gobs[3], n(at.0, at.1)) && s.debug_set_hp(gobs[3], 0), "{arm:?}: the last goblin");
    s.tick();
    assert!(s.entity(gobs[3]).is_none(), "{arm:?}: the last goblin is gone");
    let (_, p) = flag(&s).expect("the flag on the death tick");
    (p.x / K, p.y / K)
}

/// spawner.FLAG_WATER_POINT = client172612006_first_dry_tile_row, run by both 17.456 setups (RoyaleSim 0.1.75, recorded 17.456
/// battles: the one hero that died on the river's water, on (15778, 16558), left its flag on (15778, 17500), the centre of the
/// first dry full-tile row of the nearer bank; four flags on land or a bridge stood on their death points). A last goblin
/// killed on that point leaves the flag on (x, 17500) under the new arm, x kept, and one killed on (12000, 15400) on
/// (x, 14500); under kept_on_water, which the ledger keeps, both stand on the death point on the water; a death on land
/// leaves the flag on its point under both. Plants: flag_left_on_water, client17456_measured_arms_dropped.
#[test]
fn under_client172612006_first_dry_tile_row_a_flag_left_on_the_river_stands_on_the_nearer_banks_first_dry_row() {
    use royalesim::state::Calib;
    assert_eq!(Calib::shipped().flag_water_point, FlagWaterPoint::KeptOnWater, "the ledger keeps kept_on_water");
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.flag_water_point, FlagWaterPoint::Client172612006FirstDryTileRow, "{:?}", c.card_table);
    }
    // The river's water band, y 15000 .. 17000; the bridges' dry cells, x 2500 .. 4500 and 13500 .. 15500 (arena.rs).
    let on_water = |p: (i32, i32)| p.1 > 15000 && p.1 < 17000 && !(2500..=4500).contains(&p.0) && !(13500..=15500).contains(&p.0);
    for (at, bank) in [((15778, 16558), 17500), ((12000, 15400), 14500)] {
        let old = flag_point(FlagWaterPoint::KeptOnWater, at);
        assert!(on_water(old) && (old.0 - at.0).abs() <= 200 && (old.1 - at.1).abs() <= 200, "kept_on_water: the flag on its death point, on the water: {old:?} from {at:?}");
        let new = flag_point(FlagWaterPoint::Client172612006FirstDryTileRow, at);
        assert_eq!(new, (old.0, bank), "client172612006_first_dry_tile_row: the nearer bank's first dry row, x kept (died near {at:?})");
    }
    let land = (AT.0, AT.1 + 500);
    let old = flag_point(FlagWaterPoint::KeptOnWater, land);
    assert_eq!(flag_point(FlagWaterPoint::Client172612006FirstDryTileRow, land), old, "a death on land: the flag on its point under both");
}
