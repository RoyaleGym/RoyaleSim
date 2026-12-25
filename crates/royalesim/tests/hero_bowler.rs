//! THE HERO BOWLER'S SIEGE (tools/extract_cards.py `siege_effect`; card.rs `SiegeDef`, `CardDb::siege_of`; state.rs
//! `SiegeRun`, `siege_pass`, the swing's entry pick; combat.rs `fire`, the near entry's start), at level 11.
//!
//! THE MEASUREMENTS (client 15.535.29, sp-form-Bowler-hero-s0; the press issued t214): the cast t215..t263; its first
//! swing t267 at progress 2065; its shots at the Knight 2,581 away first seen 2000 out, stepping 400, 384 each (150 at
//! level 11), landing on t276 and t315, 39 ticks apart. On sp-bowler-siege-s0 (the press issued t120): the far shells
//! first seen 150 out, 38 and 39 ticks apart; the siege's end on t270, the trigger (t124: the cast's start t121 and its
//! TriggerDelay 200 less a tick, EARLY_TRIGGER_TICKS) + 146. Read off the table: the reach (11500).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hero_bowler`): siege_never, siege_never_ends, siege_always_far, early_trigger_late, siege_reset_unheld
//! (`its_first_shell_comes_on_the_press_plus_60_under_client15535_two_tick_hold` red), siege_end_on_buff_end
//! (`under_client16635_after_attack_the_hero_walks_a_tick_after_its_siege_buff` red), siege_crown_from_hero_row
//! (`its_siege_shells_take_half_their_damage_off_a_crown_tower` red), siege_entry_kept
//! (`a_swing_begun_on_a_near_knight_shoots_the_tower_from_the_far_entry` red), siege_near_shell_clamped
//! (`a_near_shell_starts_past_a_nearer_target_and_lands_a_tick_later` red).
//!
//! combat.SIEGE_NEAR_START = client172612006_past_target (client 17.456, 16 of 16 recorded near shells): the near shell starts
//! its whole 2000 out, past a nearer target, and flies back 400 a tick: at a target 1,278 off it lands 2 ticks after its
//! launch, 1 under clamped_to_target.
//!
//! combat.SIEGE_ENTRY_PICK = client172612006_again_on_new_target (client 17.456, one recorded siege): a swing begun on a
//! Knight in the near range whose Knight dies passes to the princess tower 11,704 off and shoots from the far entry, 29 ticks
//! of flight; at_swing_start keeps the near entry, 25 ticks.
//!
//! combat.SIEGE_RESET_HOLD = client15535_two_tick_hold (client 15.535.29, 2 of 2 sieges): held two ticks after the
//! siege's target reset, the hero swings on P + 53 and makes its first shell on P + 60; the engine's on P + 58.
//!
//! combat.SIEGE_END_TICK = client16635_after_attack (client 16.635, parity r100, the oracle's il-mg-16635 set: 28 of 28
//! sieges ending on their buff's time walked a tick after the engine's): on the trigger + 146 the hero still swings at
//! the siege's rate and stands; its own row is back and it walks on the trigger + 147. buff_end: both on + 146.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::FORM_HERO;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, SiegeEndTick, SiegeEntryPick, SiegeNearStart, SiegeResetHold};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const DECK: [&str; 8] = ["Bowler", "Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];
/// On blue's side, out of every red tower's reach.
const AT: (i32, i32) = (9000, 9000);

/// A point's distance from another, native.
fn dist(a: Vec2, b: Vec2) -> i64 {
    let (dx, dy) = (((a.x - b.x) / K) as i64, ((a.y - b.y) / K) as i64);
    isqrt(dx * dx + dy * dy)
}

/// Blue's princess towers down, red `units` put and held on their points, and the hero form put at AT and held there for
/// 40 ticks: the battle, the hero and the reds.
fn start(units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    start_with(SiegeResetHold::NextTick, units)
}

/// `start` under combat.SIEGE_RESET_HOLD = `arm`.
fn start_with(arm: SiegeResetHold, units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    start_cfg(|c| c.calib.siege_reset_hold = arm, units)
}

/// `start` with `f` laid over the shipped config (combat.SIEGE_END_TICK's arms, `siege_end`).
fn start_cfg(f: impl FnOnce(&mut BattleConfig), units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    start_cfg_at(f, AT, units)
}

/// `start_cfg` with the hero put and held at `at`.
fn start_cfg_at(f: impl FnOnce(&mut BattleConfig), at: (i32, i32), units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    start_cfg_at_level(f, at, 11, units)
}

/// `start_cfg_at` with both sides' cards at `level` (the towers stay at 11).
fn start_cfg_at_level(f: impl FnOnce(&mut BattleConfig), at: (i32, i32), level: i32, units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    let mut cfg = config();
    f(&mut cfg);
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [level, level];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let reds: Vec<(EntityId, Vec2)> = units
        .iter()
        .map(|(card, p)| (s.scenario_spawn_now(Team::Red, card, n(p.0, p.1), None).expect("a red unit"), n(p.0, p.1)))
        .collect();
    s.spawn_unit(Team::Blue, "Bowler_hero", n(at.0, at.1), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "Bowler_hero")[0].id;
    for _ in 0..40 {
        assert!(s.debug_set_pos(hero, n(at.0, at.1)));
        hold(&mut s, &reds);
        s.tick();
    }
    (s, hero, reds)
}

/// The reds back on their points, their hitpoints topped up (the siege's shots would kill a Knight).
fn hold(s: &mut BattleState, reds: &[(EntityId, Vec2)]) {
    for (id, p) in reds {
        if let Some(e) = s.entity(*id) {
            let full = e.max_hp;
            assert!(s.debug_set_pos(*id, *p));
            assert!(s.debug_set_hp(*id, full));
        }
    }
}

/// Press, run `ticks`, and collect each new shot of the hero's: its tick, speed, damage and first point's distance from
/// the hero. Shots end long before the next is made (a swing is 39 ticks), so the list's new tail is the tick's new shots.
fn siege_shots(s: &mut BattleState, hero: EntityId, reds: &[(EntityId, Vec2)], ticks: u32) -> Vec<(u32, i32, i32, i64)> {
    let mine = |s: &BattleState| s.projectiles().iter().filter(|q| q.firer == Some(hero)).map(|q| (q.speed, q.damage, q.pos)).collect::<Vec<_>>();
    let mut known = mine(s).len();
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut out = Vec::new();
    for _ in 0..ticks {
        hold(s, reds);
        s.tick();
        let now = s.tick_count() - 1;
        let at = s.entity(hero).expect("the hero").pos;
        let m = mine(s);
        for (sp, d, p) in m.iter().skip(known.min(m.len())) {
            out.push((now, *sp, *d, dist(*p, at)));
        }
        known = m.len();
    }
    out
}

#[test]
fn its_siege_shoots_mortar_shells_from_its_near_entry_39_ticks_apart() {
    // A red Knight held 2561 off (the scene's 2,581): the near entry, the shell from 2000 out.
    let (mut s, hero, reds) = start(&[("Knight", (AT.0 + 1600, AT.1 + 2000))]);
    let db = s.cards().clone();
    let siege = db.index("BowlerHero_Siege").expect("the siege form");
    let conv = s.config().calib.projectile_speed_to_subtiles_per_tick;
    let shell = db.scaled(siege, 11, 150).unwrap();
    assert_eq!(shell, 384, "the shell at level 11");
    let shots = siege_shots(&mut s, hero, &reds, 140);
    let shells: Vec<_> = shots.iter().filter(|q| q.1 == 400 * conv).collect();
    assert!(shells.len() >= 2, "two shells: {shots:?}");
    for q in &shells {
        assert_eq!(q.2, shell, "a shell's damage: {shots:?}");
        assert!((q.3 - 2000).abs() <= 2, "a near shell from 2000 out: {shots:?}");
    }
    assert_eq!(shells[1].0 - shells[0].0, 39, "the shells 39 ticks apart (2500 at 65 a tick): {shots:?}");
    // It stands through the siege (140 ticks from the press, inside its 146 from the trigger).
    assert_eq!(dist(s.entity(hero).expect("the hero").pos, n(AT.0, AT.1)), 0, "the hero rooted");
}

#[test]
fn its_far_entry_reaches_a_knight_9000_off_from_150_out() {
    // A red Knight held 9000 ahead: past the boulder's 4000, within the siege's 11500.
    let (mut s, hero, reds) = start(&[("Knight", (AT.0, AT.1 + 9000))]);
    let conv = s.config().calib.projectile_speed_to_subtiles_per_tick;
    let shots = siege_shots(&mut s, hero, &reds, 120);
    let first = shots.iter().find(|q| q.1 == 400 * conv).unwrap_or_else(|| panic!("a shell at the far Knight: {shots:?}"));
    assert!((first.3 - 150).abs() <= 2, "a far shell from 150 out: {shots:?}");
}

#[test]
fn its_siege_form_lasts_its_buffs_7300_ms() {
    // No enemy near: the hero is its siege form from the trigger, P + 4 (the cast's start P + 1, its TriggerDelay 200 less
    // a tick), through its buffs' 146 ticks and, under combat.SIEGE_END_TICK = client16635_after_attack (shipped since
    // parity r100), the tick after them, then its own row again on the trigger + 147 (+ 146 under buff_end).
    let (mut s, hero, _) = start(&[]);
    // P: the tick the press is issued on, the last one run (its first frame, the cast's start, is P + 1).
    let p = s.tick_count() - 1;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut rows = Vec::new();
    for _ in 0..200 {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)));
        s.tick();
        let e = s.entity(hero).expect("the hero");
        rows.push((s.tick_count() - 1, e.card.to_string()));
        // Status bit 4 (card.rs `is_hero_body`): the hero on its own row and on its siege row alike.
        assert_eq!(e.status_flags & 16, 16, "the hero bit on {}", e.card);
    }
    let on = rows.iter().find(|r| r.1 == "BowlerHero_Siege").expect("the siege form").0;
    assert_eq!(on, p + 4, "the siege's trigger, from the press");
    let off = rows.iter().find(|r| r.0 > on && r.1 == "Bowler_hero").map(|r| r.0);
    assert_eq!(off, Some(on + 147), "its own row again 7300 ms and a tick on");
}

/// The far Knight's first shell, in ticks from the press (P, the tick the press is issued on), under `arm`.
fn first_shell(arm: SiegeResetHold) -> u32 {
    let (mut s, hero, reds) = start_with(arm, &[("Knight", (AT.0, AT.1 + 9000))]);
    let p = s.tick_count() - 1;
    let conv = s.config().calib.projectile_speed_to_subtiles_per_tick;
    let shots = siege_shots(&mut s, hero, &reds, 80);
    shots.iter().find(|q| q.1 == 400 * conv).map(|q| q.0 - p).unwrap_or_else(|| panic!("a shell: {shots:?}"))
}

/// Plant: siege_reset_unheld.
#[test]
fn its_first_shell_comes_on_the_press_plus_60_under_client15535_two_tick_hold() {
    // NOT VACUOUS: the next-tick swing makes it two ticks early (the engine's P + 58).
    assert_eq!(first_shell(SiegeResetHold::NextTick), 58, "next_tick");
    assert_eq!(first_shell(SiegeResetHold::Client15535TwoTickHold), 60, "client15535_two_tick_hold");
}

/// The recorded siege laid again under combat.SIEGE_ENTRY_PICK = `arm`: the hero on (10500, 14500), a red Knight held 2,420
/// off, the red princess tower on (14500, 25500). Its first shell made, the next swing under way, the Knight dies four ticks
/// in. Returns the next shell's first distance from the hero and the ticks it flies before the tower loses hitpoints.
fn shell_after_the_knight(arm: SiegeEntryPick) -> (i64, u32) {
    let cfg = |c: &mut BattleConfig| {
        under_16635(c);
        c.calib.siege_entry_pick = arm;
    };
    let (mut s, hero, reds) = start_cfg_at(cfg, (10500, 14500), &[("Knight", (12000, 12600))]);
    let tower = s
        .entities()
        .find(|e| e.team == Team::Red && e.kind == royalesim::entity::EntityKind::PrincessTower && e.pos == n(14500, 25500))
        .map(|e| e.id)
        .expect("the red right princess tower");
    // His siege shells, 400 a tick (a boulder thrown before the press rolls on slower).
    let conv = s.config().calib.projectile_speed_to_subtiles_per_tick;
    let mine = |s: &BattleState| s.projectiles().iter().filter(|q| q.firer == Some(hero) && q.speed == 400 * conv).map(|q| q.pos).collect::<Vec<_>>();
    s.press_ability_button(Team::Blue, 0).expect("the press");
    // The first siege shell: the swing on the Knight, shot from the near entry.
    let mut first = None;
    for _ in 0..90 {
        hold(&mut s, &reds);
        s.tick();
        if let Some(p) = mine(&s).last() {
            first = Some(dist(*p, n(10500, 14500)));
            break;
        }
    }
    assert!((first.expect("the scene drifted: no shell at the Knight") - 2000).abs() <= 2, "the Knight is shot from the near entry: {first:?}");
    for _ in 0..4 {
        hold(&mut s, &reds);
        s.tick();
    }
    assert!(s.debug_set_hp(reds[0].0, 0));
    s.tick();
    assert!(s.entity(reds[0].0).is_none(), "the Knight dies");
    s.tick();
    assert_eq!(s.entity(hero).and_then(|e| e.target), Some(tower), "the tower taken on the next tick");
    let mut made = None;
    for _ in 0..80 {
        let (known, hp) = (mine(&s).len(), s.entity(tower).expect("the tower").hp);
        s.tick();
        let now = s.tick_count();
        match made {
            None if mine(&s).len() > known => made = Some((now, dist(*mine(&s).last().expect("a shell"), n(10500, 14500)))),
            Some((t, from)) if s.entity(tower).expect("the tower").hp < hp => return (from, now - t),
            _ => {}
        }
    }
    panic!("{arm:?}: the scene drifted: no shell reached the tower ({made:?})");
}

/// combat.SIEGE_ENTRY_PICK. Plant: siege_entry_kept.
#[test]
fn a_swing_begun_on_a_near_knight_shoots_the_tower_from_the_far_entry() {
    let (from, flight) = shell_after_the_knight(SiegeEntryPick::Client172612006AgainOnNewTarget);
    assert!((from - 150).abs() <= 2, "the far entry's start: {from}");
    assert_eq!(flight, 29, "(11704 - 150) / 400, rounded up");
    let (from, flight) = shell_after_the_knight(SiegeEntryPick::AtSwingStart);
    assert!((from - 2000).abs() <= 2, "at_swing_start keeps the near entry: {from}");
    assert_eq!(flight, 25, "(11704 - 2000) / 400, rounded up");
    assert_eq!(royalesim::state::Calib::shipped().siege_entry_pick, SiegeEntryPick::Client172612006AgainOnNewTarget, "the shipped arm");
}

/// What `siege_end` read: the siege's first tick `on` (its trigger, the press + 4), the first later tick the hero's own row
/// is back, its first step after on + 100, its attack progress per tick (entity.rs `attack_ms`), and its new shots before
/// on + 146, as `siege_shots` lists them.
struct SiegeEnd {
    on: u32,
    row_back: u32,
    first_step: u32,
    progress: Vec<(u32, i32)>,
    shots: Vec<(u32, i32, i32, i64)>,
}

impl SiegeEnd {
    /// The hero's attack progress on tick `t`.
    fn progress_on(&self, t: u32) -> i32 {
        self.progress.iter().find(|r| r.0 == t).map(|r| r.1).unwrap_or_else(|| panic!("no frame {t}"))
    }
}

/// A SIEGE RUN TO ITS BUFF'S END under combat.SIEGE_END_TICK = `arm` (combat.SIEGE_RESET_HOLD = next_tick, as `start`): a
/// red Knight held 9000 ahead, past the boulder's 4000 and inside the siege's 11500, so the far entry keeps shooting it;
/// once the siege is over the Knight is out of the hero's own sight, and the hero walks. The hero is not held after the
/// press.
fn siege_end(arm: SiegeEndTick) -> SiegeEnd {
    let (mut s, hero, reds) = start_cfg(
        |c| {
            c.calib.siege_reset_hold = SiegeResetHold::NextTick;
            c.calib.siege_end_tick = arm;
        },
        &[("Knight", (AT.0, AT.1 + 9000))],
    );
    let p = s.tick_count() - 1;
    let mine = |s: &BattleState| s.projectiles().iter().filter(|q| q.firer == Some(hero)).map(|q| (q.speed, q.damage, q.pos)).collect::<Vec<_>>();
    let mut known = mine(&s).len();
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut rows, mut shots) = (Vec::new(), Vec::new());
    for _ in 0..220 {
        hold(&mut s, &reds);
        s.tick();
        let now = s.tick_count() - 1;
        let e = s.entity(hero).expect("the hero");
        let at = e.pos;
        rows.push((now, e.card.to_string(), e.pos, e.attack_ms));
        let m = mine(&s);
        for (sp, d, q) in m.iter().skip(known.min(m.len())) {
            shots.push((now, *sp, *d, dist(*q, at)));
        }
        known = m.len();
    }
    let on = rows.iter().find(|r| r.1 == "BowlerHero_Siege").map(|r| r.0).expect("the scene drifted: no siege form");
    assert_eq!(on, p + 4, "the scene drifted: the siege's trigger is not the press + 4");
    let row_back = rows.iter().find(|r| r.0 > on && r.1 == "Bowler_hero").map(|r| r.0).expect("the scene drifted: its own row never came back");
    let first_step = rows.windows(2).find(|w| w[1].0 > on + 100 && w[1].2 != w[0].2).map(|w| w[1].0).expect("the scene drifted: the hero never walked after its siege");
    let progress = rows.iter().map(|r| (r.0, r.3)).collect();
    shots.retain(|q| q.0 < on + 146);
    SiegeEnd { on, row_back, first_step, progress, shots }
}

/// combat.SIEGE_END_TICK = client16635_after_attack (client 16.635, parity r100, the oracle's il-mg-16635 set: 28 of 28
/// sieges ending on their buff's time walked a tick after the engine's, the progress still advancing at the siege's rate
/// on the end tick): the hero's own row is back and it takes its first step on the trigger + 147, and on + 146 it still
/// swings at the siege's rate. Plant: siege_end_on_buff_end (both on + 146).
#[test]
fn under_client16635_after_attack_the_hero_walks_a_tick_after_its_siege_buff() {
    let new = siege_end(SiegeEndTick::Client16635AfterAttack);
    assert_eq!(new.row_back, new.on + 147, "client16635_after_attack: its own row on the trigger + 147");
    assert_eq!(new.first_step, new.on + 147, "client16635_after_attack: its first step on the trigger + 147");
    let (a, b, c) = (new.progress_on(new.on + 144), new.progress_on(new.on + 145), new.progress_on(new.on + 146));
    assert!(c > b, "client16635_after_attack: it still swings on the end tick ({a}, {b}, {c})");
    assert_eq!(c - b, b - a, "client16635_after_attack: its swing at the siege's rate on the end tick ({a}, {b}, {c})");
    assert!(!new.shots.is_empty(), "vacuous: no shell before the siege's end");
}

/// Since parity r100 for clients 16.402 and 16.635 (buff_end before it; client 15.535.29 keeps buff_end).
#[test]
fn the_shipped_arm_is_client16635_after_attack() {
    assert_eq!(
        royalesim::state::Calib::shipped().siege_end_tick,
        royalesim::state::SiegeEndTick::Client16635AfterAttack
    );
    assert_eq!(config().calib.siege_end_tick, royalesim::state::SiegeEndTick::Client16635AfterAttack);
}

/// A BATTLE SAVED MID-SIEGE LOADS AND RUNS ON AS THE ORIGINAL (card.rs `is_ability_stand_in`; state.rs `load_with`'s
/// hero check). Through the siege the hero stands as its siege row, which carries no button, and the load took a live
/// hero on a row without one for a corrupt snapshot: every save of a battle with a siege up was refused. Plant:
/// load_refuses_hero_stand_in (the load is refused).
#[test]
fn a_battle_saved_mid_siege_loads_and_runs_on_as_the_original() {
    let (mut s, hero, reds) = start(&[("Knight", (AT.0 + 1600, AT.1 + 2000))]);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..30 {
        hold(&mut s, &reds);
        s.tick();
    }
    let siege = s.cards().index("BowlerHero_Siege").expect("the siege row");
    assert_eq!(s.entity(hero).expect("the hero").card_idx, siege, "the scene drifted: the hero is not in its siege");
    let mut copy = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("a battle saved mid-siege: {e}"));
    assert_eq!(copy.state_hash(), s.state_hash());
    for _ in 0..200 {
        hold(&mut s, &reds);
        hold(&mut copy, &reds);
        s.tick();
        copy.tick();
        assert_eq!(copy.state_hash(), s.state_hash(), "the copy parted on tick {}", s.tick_count());
    }
    assert_ne!(s.entity(hero).expect("the hero").card_idx, siege, "vacuous: the siege never ended in the run");
}

/// ITS SHELLS SPLASH THEIR OWN RADIUS (tools/extract_cards.py `siege_effect`): the shell rows' Radius 2000, where the
/// siege row once kept the hero's 1800, its boulder's (the hero's row sets no AreaDamageRadius, so its splash is its
/// shot's). Read off the tables of clients 16.635 and 17.456 (BowlerHero_SiegeProjectile and _CloseRange, Radius
/// 2000), each battle under its own client's calibration; the 15.535.29 table this file's measurements ran is not
/// regenerated.
#[test]
fn its_siege_shells_splash_their_own_2000() {
    use royalesim::card::CardDb;
    use royalesim::state::CardTable;
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let db = CardDb::load_table(table).expect("the table");
        let calib = calib_for_table(&db);
        let (mut s, hero, reds) = start_cfg(
            |c| {
                *c = BattleConfig::with_cards(db);
                c.calib = calib;
            },
            &[("Knight", (AT.0 + 1600, AT.1 + 2000))],
        );
        let siege = s.cards().index("BowlerHero_Siege").expect("the siege form");
        assert_eq!(s.cards().get(siege).area_damage_radius, 2000 * K, "{table:?}: the siege row's splash");
        let conv = s.config().calib.projectile_speed_to_subtiles_per_tick;
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let mut seen = 0;
        for _ in 0..140 {
            hold(&mut s, &reds);
            s.tick();
            // the shells (400 a tick, as `its_siege_shoots_mortar_shells_from_its_near_entry_39_ticks_apart` tells them)
            for q in s.projectiles().iter().filter(|q| q.firer == Some(hero) && q.speed == 400 * conv) {
                assert_eq!(q.splash, 2000 * K, "{table:?}: a shell's splash");
                seen += 1;
            }
        }
        assert!(seen > 0, "{table:?}: vacuous, no shell in flight");
    }
}

/// ITS SHELLS TAKE HALF THEIR DAMAGE OFF A CROWN TOWER (tools/extract_cards.py `siege_effect`): the shell rows'
/// CrownTowerDamagePercent -50 (BowlerHero_SiegeProjectile sets it, its _CloseRange inherits it), where the siege row
/// once kept the hero's 100 (its boulder, BowlerProjectile, sets none). The hero's row sets no Damage, so its siege
/// row's damage is its shell's, and so is its crown percent. Read off the tables of clients 16.635 and 17.456, each
/// battle under its own client's calibration: the hero held 11000 short of red's left princess tower (out of the
/// tower's 7500, inside the far entry's 11500), every shell takes half its damage off the tower: 192 of 384 at level
/// 11, and 307 of 613 at level 16, the half rounded up. Client 16.635 battles show the same at level 16: 16 of the 18
/// crown tower drops on a siege shell's landing are 307 (the other two, 192 and 143, are neither a shell's half nor its
/// whole), and the same shells took 613 off a troop. On the 17.456 table the shell row's Damage is 143 from its
/// 2026-12-10 content (17.456.261210; 150 before), so its shells take 183 of 366 at level 11 and 292 of 584 at level
/// 16. The hero's own row keeps its boulder's 100. The 15.535.29 and 16.402 tables are not
/// regenerated: their siege rows still carry the boulder's 100.
/// Plant: siege_crown_from_hero_row (the siege row takes the hero's 100: 384 a shell, 613 at level 16).
#[test]
fn its_siege_shells_take_half_their_damage_off_a_crown_tower() {
    use royalesim::card::CardDb;
    use royalesim::entity::EntityKind;
    use royalesim::state::CardTable;
    // (the table, the shell row's level-1 Damage, (level, the shell there, the half a crown tower takes)).
    for (table, base, levels) in [
        (CardTable::Client160635007Nov03, 150, [(11, 384, 192), (16, 613, 307)]),
        (CardTable::Client172612006, 143, [(11, 366, 183), (16, 584, 292)]),
    ] {
        for (level, full, half) in levels {
            let db = CardDb::load_table(table).expect("the table");
            let calib = calib_for_table(&db);
            let (mut s, hero, _) = start_cfg_at_level(
                |c| {
                    *c = BattleConfig::with_cards(db);
                    c.calib = calib;
                },
                (3500, 14500),
                level,
                &[],
            );
            let cards = s.cards().clone();
            let siege = cards.index("BowlerHero_Siege").expect("the siege form");
            let own = cards.index("Bowler_hero").expect("the hero's row");
            assert_eq!(cards.get(siege).crown_tower_damage_percent, 50, "{table:?}: the siege row's crown percent");
            assert_eq!(cards.get(own).crown_tower_damage_percent, 100, "{table:?}: the hero's own row's");
            assert_eq!(cards.get(siege).damage, base, "{table:?}: the shell row's damage");
            let shell = cards.scaled(siege, level, base).unwrap();
            assert_eq!(shell, full, "{table:?}: the shell at level {level}");
            let tower = s.entities().find(|e| e.team == Team::Red && e.kind == EntityKind::PrincessTower && e.pos.x < n(9000, 0).x).expect("red's left princess tower");
            assert_eq!(dist(tower.pos, n(3500, 14500)), 11000, "{table:?}: the scene drifted");
            let (tid, mut hp) = (tower.id, tower.hp);
            s.press_ability_button(Team::Blue, 0).expect("the press");
            let mut drops = Vec::new();
            let mut in_siege = false;
            for _ in 0..200 {
                s.tick();
                in_siege |= s.entity(hero).expect("the hero").card_idx == siege;
                let now = s.entity(tid).expect("the tower").hp;
                if now != hp {
                    drops.push(hp - now);
                    hp = now;
                }
            }
            assert!(in_siege, "{table:?} level {level}: vacuous, the hero never stood in its siege");
            assert!(drops.len() >= 2, "{table:?} level {level}: vacuous, {} shells landed on the tower", drops.len());
            assert!(drops.iter().all(|d| *d == half), "{table:?} level {level}: every shell takes {half} of its {full} off the tower: {drops:?}");
        }
    }
}

/// The hero's second siege shell at a red Knight held `off` ahead of him, under combat.SIEGE_NEAR_START = `arm`: how far out
/// it is first seen and the ticks from its launch to its hit.
fn near_shell(arm: SiegeNearStart, off: i32) -> (i64, u32) {
    let (mut s, hero, reds) = start_cfg(|c| c.calib.siege_near_start = arm, &[("Knight", (AT.0, AT.1 + off))]);
    let conv = s.config().calib.projectile_speed_to_subtiles_per_tick;
    let shells = |s: &BattleState| s.projectiles().iter().filter(|q| q.firer == Some(hero) && q.speed == 400 * conv).map(|q| q.pos).collect::<Vec<_>>();
    let top = s.entity(hero).expect("the hero").max_hp;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let (mut launches, mut hits): (Vec<(u32, i64)>, Vec<u32>) = (Vec::new(), Vec::new());
    let mut known = 0;
    for _ in 0..140 {
        hold(&mut s, &reds);
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)) && s.debug_set_hp(hero, top));
        s.tick();
        let now = s.tick_count() - 1;
        let at = s.entity(hero).expect("the hero").pos;
        let m = shells(&s);
        for p in m.iter().skip(known) {
            launches.push((now, dist(*p, at)));
        }
        known = m.len();
        let k = s.entity(reds[0].0).expect("the Knight, topped up");
        if k.max_hp - k.hp >= 384 {
            hits.push(now);
        }
    }
    assert!(launches.len() >= 2, "the scene drifted: two shells: {launches:?}");
    let (t, out) = launches[1];
    let hit = hits.iter().find(|h| **h > t).unwrap_or_else(|| panic!("no hit after the launch on {t}: {hits:?}"));
    (out, hit - t)
}

/// combat.SIEGE_NEAR_START. Plant: siege_near_shell_clamped.
#[test]
fn a_near_shell_starts_past_a_nearer_target_and_lands_a_tick_later() {
    let (new, old) = (SiegeNearStart::Client172612006PastTarget, SiegeNearStart::ClampedToTarget);
    let (out, flight) = near_shell(new, 1278);
    assert!((out - 2000).abs() <= 2, "the whole 2000 out, past the Knight: {out}");
    assert_eq!(flight, 2, "722 back at 400 a tick");
    let (out, flight) = near_shell(old, 1278);
    assert!((out - 1278).abs() <= 2, "clamped_to_target: on the Knight: {out}");
    assert_eq!(flight, 1, "clamped_to_target");
    // 1,700 off, 300 back: the same tick under both.
    assert_eq!((near_shell(new, 1700).1, near_shell(old, 1700).1), (1, 1), "1,600 off or more");
    assert_eq!(SiegeNearStart::from_calibration_name("client172612006_past_target"), Some(new));
    assert_eq!(Calib::shipped().siege_near_start, old);
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.siege_near_start, new);
    }
}
