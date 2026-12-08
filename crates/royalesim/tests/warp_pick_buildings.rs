//! THE HERO MEGA MINION'S MARK TAKES WHAT ITS FILTER TAKES (calibration combat.WARP_PICK_FILTER; tools/extract_cards.py
//! `warp_effect`; card.rs `WarpDef::pick_buildings`, `WarpDef::pick_counts_shield`; state.rs `warp_pick`,
//! `warp_pick_rows`, `warp_max_shield`, `warp_target`), on the 16.635 and the 17.456 table under each client's arms, at
//! level 11.
//!
//! THE CLIENT'S ROWS (the same in both packs):
//!   * [TARGET_RESOLVER.MegaMinion_hero_target_resolver], the mark's and the warp's: a Global shape, Filter
//!     default_targets_no_towers, StrategyList RESOLVER_STRATEGY_LOWEST_MAX_HP then RESOLVER_STRATEGY_FURTHEST_TARGET;
//!   * game_object_filters.toml [default_targets_no_towers]: MatchTeamEnemy, MatchTypeCharacters, Filters Hidden,
//!     Underground, Cloning, Invisible, NoHitpointComponent, Towers; FilterTags NO_CHECKAVOIDANCE, NO_CHECKCOLLISIONS,
//!     UNTARGETABLE. A filter that matches characters takes buildings and crown towers unless it lists them, and this one
//!     lists Towers, not Buildings: an enemy building may be the mark, never a crown tower. The reference engine's
//!     lowest-maximum strategy compares the maximum hitpoints plus the maximum shield, and its filter's Hidden is a hiding
//!     building's count at its HideTimeMs (fully under, not going under) or a unit waiting out its deploy stagger, as the
//!     engine's targeting reads them (target.rs `seen_going_under`, `can_target`'s formation.STAGGER_WAIT).
//!
//! MEASURED on client 16.635: of 29 Hero Mega Minion presses taken in its recorded battles, 2 warped to an enemy building
//! (a Cannon, an Evo Cannon), which troops alone cannot pick; the engine's mark on the recording's positions names the
//! warp's target in 23 of the 29 with troops alone and in 26 with buildings let in (and with the shield added).
//!
//! WHAT IS PINNED (level 11: a Cannon 824, a Knight 1766, a Dark Prince 1200 with a 240 shield, a Mini P.E.K.K.A. 1390):
//!   1. the loaded blocks: the 16.635, 17.456 and Season 90 tables' warps read the filter (pick_buildings,
//!      pick_counts_shield); the frozen 15.535 and 16.402 tables carry neither; the ledger ships
//!      client16635_buildings_and_shield and both 17.456 setups keep it;
//!   2. a red Cannon the only enemy but the crown towers: it is the mark from the button's time, the button reads
//!      available and takes the press (the row agreeing every tick), and the warp stands on the Cannon's centre with it
//!      the hero's target, its strike shot taking the form's figure off it; under troops_max_hp and on the frozen 15.535
//!      table there is no mark and the button is refused;
//!   3. a red Cannon and a red Knight: the mark is the Cannon (824 below 1766); troops_max_hp's is the Knight;
//!   4. a red Dark Prince and a red Mini P.E.K.K.A.: the mark is the Mini P.E.K.K.A. (1390 below 1200 + 240);
//!      troops_max_hp's and the 15.535 table's is the Dark Prince (1200 below 1390);
//!   5. a red Tesla fully under ground is no mark (the button refused); risen to a blue Knight beside it, it is the mark
//!      (the button available); the Knight killed, the Tesla goes under on H and is still the held mark with the button
//!      available on H .. H + 15, its count short of 800 (a press on H warps to it), and fully under from H + 16 the held
//!      mark is passed over at the press and the button is refused;
//!   6. a spawner's bottle's body (the Super Mini P.E.K.K.A.'s pancake: a building whose row has 1 hitpoint, 2 at level 11,
//!      an object without hitpoints in the client) is no mark;
//!   7. a battle saved while the mark is the Cannon loads to its hash, runs on hash for hash, and its press warps to the
//!      Cannon;
//!   8. a red Tesla (1182) and a red Knight (1766) put down while the mark searches: the Tesla, going under from its first
//!      tick, is the mark (before this, the Knight), held to post-tick 20 with the button available; a press on post-tick
//!      1 warps to the Tesla, and one on post-tick 16, the Tesla fully under, passes it over and warps to the Knight;
//!   9. red Archers put down while the mark searches, the second waiting out its deploy stagger and the further from the
//!      hero: the standing one is the mark; troops_max_hp marks the waiting one.
//!
//! PLANTS (the batched plant run: `--cfg clash_plant="NAME"` on this crate alone):
//!   * `warp_pick_buildings_dropped` -- state.rs `warp_pick`, the mark keeps to troops and reads no filter: (2), (3), (5),
//!     (7), (8) and (9) red;
//!   * `warp_pick_shield_unread` -- state.rs `warp_pick`, the rank is the maximum hitpoints alone: (4) red;
//!   * `warp_pick_takes_hidden` -- state.rs `warp_pick` and `warp_target`, a Tesla fully under may be the mark: (5) and
//!     (8) red;
//!   * `warp_pick_hidden_while_going_under` -- state.rs `warp_mark_hidden`, the hide state alone, so a Tesla going under
//!     is passed over: (5) and (8) red;
//!   * `warp_pick_takes_waiting` -- state.rs `warp_pick`, a formation member waiting out its stagger may be the mark: (9)
//!     red;
//!   * `warp_pick_takes_untargetable` -- state.rs `warp_pick`, the bottle's body may be the mark: (6) red;
//!   * `warp_pick_filter_unread` -- state.rs `warp_pick_rows`, the key not read: troops_max_hp runs the new mark, so the
//!     old-arm halves of (2), (3), (4) and (9) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DeployError, WarpPickFilter};
use royalesim::{EntityId, Team};

const TABLES: [(CardTable, &str); 2] = [(CardTable::Client160635007Nov03, "16.635"), (CardTable::Client172612006, "17.456")];
const DECK: [&str; 8] = ["MegaMinion", "Knight", "Archer", "Musketeer", "Minions", "Fireball", "Valkyrie", "Zap"];
/// The hero's point, on blue's side; blue's princess towers are down and its king's reach stops short of y 12000.
const AT: (i32, i32) = (9000, 9000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// `cfg` with both decks DECK (blue's MegaMinion as its hero form), every level 11, at the opening lockout's end with full
/// elixir.
fn battle_on(mut cfg: BattleConfig) -> BattleState {
    let deck: Vec<String> = DECK.iter().map(|s| s.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s
}

/// The config of `table` under its client's arms, combat.WARP_PICK_FILTER = `arm` (None: the shipped arm).
fn cfg_of(table: CardTable, arm: Option<WarpPickFilter>) -> BattleConfig {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    if let Some(a) = arm {
        cfg.calib.warp_pick_filter = a;
    }
    cfg
}

/// THE SCENE: blue's princess towers down, the red `units` (card, point) put down and held on their points, then blue's
/// Hero Mega Minion at AT, held there 40 ticks (its button's time is its creation + 30), the button row checked against
/// the press check every tick. Returns the battle, the hero and the reds.
fn scene(cfg: BattleConfig, units: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>) {
    let (s, hero, reds, _) = scene_with(cfg, units, &[]);
    (s, hero, reds)
}

/// `scene` with the blue `twins` (card, point) put down on the reds' tick and left alone; also returns them.
fn scene_with(cfg: BattleConfig, units: &[(&str, (i32, i32))], twins: &[(&str, (i32, i32))]) -> (BattleState, EntityId, Vec<(EntityId, Vec2)>, Vec<EntityId>) {
    let mut s = battle_on(cfg);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let reds: Vec<(EntityId, Vec2)> = units.iter().map(|(card, p)| (s.scenario_spawn_now(Team::Red, card, n(*p), None).expect("a red unit"), n(*p))).collect();
    let blues: Vec<EntityId> = twins.iter().map(|(card, p)| s.scenario_spawn_now(Team::Blue, card, n(*p), None).expect("a blue twin")).collect();
    s.spawn_unit(Team::Blue, "MegaMinion_hero", n(AT), None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MegaMinion_hero")[0].id;
    for _ in 0..40 {
        hold(&mut s, hero, &reds);
        s.tick();
        assert_buttons_agree(&s, Team::Blue);
    }
    (s, hero, reds, blues)
}

/// The hero at AT and every red still standing on its point.
fn hold(s: &mut BattleState, hero: EntityId, reds: &[(EntityId, Vec2)]) {
    assert!(s.debug_set_pos(hero, n(AT)));
    for (id, p) in reds {
        if s.entity(*id).is_some() {
            assert!(s.debug_set_pos(*id, *p));
        }
    }
}

/// The held marks as the save carries them: (hero, mark).
fn marks(s: &BattleState) -> Vec<(EntityId, EntityId)> {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    let id = |x: &serde_json::Value| serde_json::from_value::<EntityId>(x.clone()).expect("an id");
    v["warps"]["marks"].as_array().map(|a| a.iter().map(|m| (id(&m["hero"]), id(&m["mark"]))).collect()).unwrap_or_default()
}

/// The button: (its row's `available`, the press check taken).
fn button(s: &BattleState) -> (bool, bool) {
    (s.ability_buttons(Team::Blue)[0].available, s.check_ability_button(Team::Blue, 0).is_ok())
}

/// Unit `id`'s saved column `col` (0 where the column is absent: the hide count before any hiding building ran).
fn column(s: &BattleState, col: &str, id: EntityId) -> i64 {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    v["ents"][col][id.index as usize].as_i64().unwrap_or(0)
}

/// A hiding building's hide count (Entities::hide_ctr_ms): its HideTimeMs, 800 for a Tesla, once it is fully under.
fn count(s: &BattleState, id: EntityId) -> i64 {
    column(s, "hide_ctr_ms", id)
}

/// Presses blue's button and returns the target of the warp it makes (the run the save carries), the reds held on their
/// points and the hero left alone; None when no warp is made within 40 ticks.
fn warp_goes_to(s: &mut BattleState, reds: &[(EntityId, Vec2)]) -> Option<EntityId> {
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let id = |x: &serde_json::Value| serde_json::from_value::<EntityId>(x.clone()).expect("an id");
    for _ in 0..40 {
        for (r, p) in reds {
            if s.entity(*r).is_some() {
                assert!(s.debug_set_pos(*r, *p));
            }
        }
        s.tick();
        let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
        if let Some(run) = v["warps"]["runs"].as_array().and_then(|a| a.iter().find(|r| !r["back"].as_bool().unwrap_or(false))) {
            return Some(id(&run["target"]));
        }
    }
    None
}

/// (1) Plants: none reach a loaded block.
#[test]
fn the_tables_that_follow_the_data_load_the_marks_filter_and_the_ledger_ships_it() {
    let warp = |db: &CardDb| {
        let a = db.get(db.index("MegaMinion_hero").expect("the form loads")).ability.clone().expect("its button");
        let AbilityEffect::Warp(w) = a.effect else { panic!("the Hero Mega Minion's button is no warp") };
        (w.pick_buildings, w.pick_counts_shield)
    };
    for (table, what) in [(CardTable::Client160635007Nov03, "16.635"), (CardTable::Client172612006, "17.456"), (CardTable::Client172612006Dec07, "17.456-20261207")] {
        let db = CardDb::load_table(table).expect("the table loads");
        assert_eq!(warp(&db), (true, true), "{what}: the mark takes enemy buildings and adds the shield to its rank");
        assert_eq!(calib_for_table(&db).warp_pick_filter, WarpPickFilter::Client16635BuildingsAndShield, "{what}: the client's arms keep the shipped arm");
    }
    for (db, what) in [(cards(), "15.535"), (CardDb::load_table(CardTable::Client160402017Install).expect("the 16.402 table loads"), "16.402")] {
        assert_eq!(warp(&db), (false, false), "{what}: the frozen table carries no filter (troops by maximum hitpoints)");
    }
    assert_eq!(Calib::shipped().warp_pick_filter, WarpPickFilter::Client16635BuildingsAndShield, "the ledger's shipped arm");
}

/// (2) Plants: warp_pick_buildings_dropped, warp_pick_filter_unread (the troops_max_hp half).
#[test]
fn a_cannon_the_only_enemy_but_the_crown_towers_is_the_mark_and_the_warps_target() {
    for (table, what) in TABLES {
        let cannon_at = (9000, 13000);
        let mut cfg = cfg_of(table, None);
        // A blue Cannon twin far from everyone, made on the red one's tick, drains as it does.
        let (mut s, hero, reds, twins) = scene_with(cfg.clone(), &[("Cannon", cannon_at)], &[("Cannon", (15500, 2000))]);
        let (cannon, twin) = (reds[0].0, twins[0]);
        assert_eq!(marks(&s), vec![(hero, cannon)], "{what}: the Cannon is the mark");
        assert_eq!(button(&s), (true, true), "{what}: the button with a Cannon to warp to");
        let db = s.cards().clone();
        let form = db.index("MegaMinion_hero").expect("the form");
        let AbilityEffect::Warp(w) = db.get(form).ability.clone().expect("its button").effect else { panic!("no warp") };
        let strike = db.scaled(form, 11, w.strike_damage).expect("the strike at 11");
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let hp = |s: &BattleState, id: EntityId| s.entity(id).map_or(0, |e| e.hp);
        // From the press to the arrival + 10 (the hero's next shot is a HitSpeed after the strike).
        let (mut arrived, mut losses) = (None::<(usize, Option<EntityId>)>, Vec::new());
        for f in 0..60 {
            if arrived.is_some_and(|(a, _)| f > a + 10) {
                break;
            }
            let (c0, t0) = (hp(&s, cannon), hp(&s, twin));
            s.tick();
            let h = s.entity(hero).expect("the hero");
            if arrived.is_none() && h.pos == n(cannon_at) {
                arrived = Some((f, h.target));
            }
            let d = (c0 - hp(&s, cannon)) - (t0 - hp(&s, twin));
            if d != 0 {
                losses.push((f, d));
            }
        }
        let (a, target) = arrived.unwrap_or_else(|| panic!("{what}: the hero never stood on the Cannon's centre"));
        assert_eq!(target, Some(cannon), "{what}: the hero's target on its arrival");
        assert_eq!(losses.iter().map(|l| l.1).collect::<Vec<_>>(), vec![strike], "{what}: the Cannon's losses past its twin's drain (the strike, {strike}): {losses:?}");
        assert!(losses[0].0 > a, "{what}: the strike after the arrival {a}: {losses:?}");
        // troops_max_hp, the engine through 0.1.68: no mark, the button refused.
        cfg.calib.warp_pick_filter = WarpPickFilter::TroopsMaxHp;
        let (s, _, _) = scene(cfg, &[("Cannon", cannon_at)]);
        assert_eq!(marks(&s), vec![], "{what}: troops_max_hp marks no building");
        assert_eq!(button(&s), (false, false), "{what}: troops_max_hp: the button");
        assert!(matches!(s.check_ability_button(Team::Blue, 0), Err(DeployError::AbilityNotReady)), "{what}: troops_max_hp: the refusal");
    }
    // The frozen 15.535 table carries no filter: no mark under the shipped arm.
    let (s, _, _) = scene(config(), &[("Cannon", (9000, 13000))]);
    assert_eq!((marks(&s), button(&s)), (vec![], (false, false)), "15.535: troops only");
}

/// (3) Plants: warp_pick_buildings_dropped, warp_pick_filter_unread (the troops_max_hp half).
#[test]
fn a_cannon_is_marked_before_a_knight_of_higher_maximum_hitpoints() {
    for (table, what) in TABLES {
        let units = [("Cannon", (9000, 13000)), ("Knight", (11000, 13500))];
        let (s, hero, reds) = scene(cfg_of(table, None), &units);
        let (cannon, knight) = (reds[0].0, reds[1].0);
        assert_eq!((s.entity(cannon).expect("the Cannon").max_hp, s.entity(knight).expect("the Knight").max_hp), (824, 1766), "{what}: the level-11 figures");
        assert_eq!(marks(&s), vec![(hero, cannon)], "{what}: the Cannon (824) before the Knight (1766)");
        let (s, hero, reds) = scene(cfg_of(table, Some(WarpPickFilter::TroopsMaxHp)), &units);
        assert_eq!(marks(&s), vec![(hero, reds[1].0)], "{what}: troops_max_hp marks the Knight");
    }
}

/// (4) Plants: warp_pick_shield_unread, warp_pick_filter_unread (the troops_max_hp half).
#[test]
fn the_rank_adds_the_shield_so_a_mini_pekka_is_marked_before_a_dark_prince() {
    let units = [("DarkPrince", (7000, 13000)), ("MiniPekka", (11000, 13000))];
    for (table, what) in TABLES {
        let (s, hero, reds) = scene(cfg_of(table, None), &units);
        let (prince, pekka) = (reds[0].0, reds[1].0);
        let (p, k) = (s.entity(prince).expect("the Dark Prince"), s.entity(pekka).expect("the Mini P.E.K.K.A."));
        let db = s.cards();
        let shield = db.scaled(p.card_idx, 11, db.get(p.card_idx).shield_hitpoints).expect("the shield at 11");
        assert_eq!((p.max_hp, shield, p.shield, k.max_hp), (1200, 240, 240, 1390), "{what}: the level-11 figures");
        assert_eq!(marks(&s), vec![(hero, pekka)], "{what}: the Mini P.E.K.K.A. (1390) before the Dark Prince (1200 + 240)");
        let (s, hero, reds) = scene(cfg_of(table, Some(WarpPickFilter::TroopsMaxHp)), &units);
        assert_eq!(marks(&s), vec![(hero, reds[0].0)], "{what}: troops_max_hp marks the Dark Prince (1200 below 1390)");
    }
    let (s, hero, reds) = scene(config(), &units);
    assert_eq!(marks(&s), vec![(hero, reds[0].0)], "15.535: the frozen table ranks by maximum hitpoints alone");
}

/// (5) Plants: warp_pick_takes_hidden (the fully-under halves), warp_pick_hidden_while_going_under (the going-under
/// window), warp_pick_buildings_dropped (the risen half).
#[test]
fn a_tesla_is_the_mark_until_it_is_fully_under() {
    for (table, what) in TABLES {
        // The Tesla 7,200 from the hero, out of its reach (and of blue's king's): nothing for it to shoot, so it stays under
        // ground.
        let tesla_at = (3000, 13000);
        let (mut s, hero, reds) = scene(cfg_of(table, None), &[("Tesla", tesla_at)]);
        let tesla = reds[0].0;
        assert_eq!((s.entity(tesla).expect("the Tesla").hidden, count(&s, tesla)), (true, 800), "{what}: the scene: the Tesla is fully under");
        assert_eq!((marks(&s), button(&s)), (vec![], (false, false)), "{what}: a Tesla fully under is no mark");
        // A blue Knight beside it, held there 40 ticks: the Tesla rises to it, is the mark, and is up past its UpTimeMs.
        let knight_at = n((3000, 11500));
        let knight = s.scenario_spawn_now(Team::Blue, "Knight", knight_at, None).expect("the blue Knight");
        let mut risen = None;
        for f in 0..40 {
            hold(&mut s, hero, &reds);
            assert!(s.debug_set_pos(knight, knight_at));
            s.tick();
            assert_buttons_agree(&s, Team::Blue);
            if !s.entity(tesla).expect("the Tesla").hidden {
                risen.get_or_insert(f);
            }
        }
        assert!(risen.is_some_and(|r| r < 10) && !s.entity(tesla).expect("the Tesla").hidden, "{what}: the scene drifted: the Tesla is not up on the Knight ({risen:?})");
        assert_eq!((marks(&s), button(&s)), (vec![(hero, tesla)], (true, true)), "{what}: the risen Tesla is the mark");
        // The Knight gone, the Tesla goes under on H. Going under (its count short of its HideTimeMs, 800) it is still the
        // mark and the press takes it, H .. H + 15; fully under from H + 16, the held mark is passed over at the press and
        // there is nothing else to take.
        assert!(s.debug_set_hp(knight, 0));
        let mut rows = Vec::new();
        let (mut h, mut on_h) = (None, None);
        for k in 0..60 {
            hold(&mut s, hero, &reds);
            s.tick();
            assert_buttons_agree(&s, Team::Blue);
            let hidden = s.entity(tesla).expect("the Tesla").hidden;
            if hidden && h.is_none() {
                h = Some(k);
                on_h = Some(BattleState::load(&s.save()).expect("the copy loads"));
            }
            rows.push((hidden, count(&s, tesla), button(&s), marks(&s)));
        }
        let h = h.unwrap_or_else(|| panic!("{what}: the scene drifted: the Tesla never went under again: {rows:?}"));
        assert!(rows.len() > h + 16, "{what}: the scene drifted: the Tesla went under too late: {rows:?}");
        for (k, r) in rows.iter().enumerate().skip(h).take(16) {
            assert!(r.0 && r.1 < 800, "{what}: the scene drifted: H + {}: the Tesla not going under: {r:?}", k - h);
            assert_eq!((&r.2, &r.3), (&(true, true), &vec![(hero, tesla)]), "{what}: H + {}: a Tesla going under is the mark and the button takes it", k - h);
        }
        assert_eq!((rows[h + 16].0, rows[h + 16].1), (true, 800), "{what}: the scene drifted: H + 16, the Tesla not fully under: {rows:?}");
        assert_eq!(rows[h + 16].3, vec![(hero, tesla)], "{what}: H + 16: the mark is held while its Tesla lives");
        assert_eq!(rows[h + 16].2, (false, false), "{what}: H + 16: a held Tesla fully under is passed over at the press");
        // The warp takes its target at its trigger (the button's TriggerDelay, 200 ms, after the hero's start), so a press
        // on H warps to the Tesla while it still goes under.
        let mut c = on_h.expect("the copy on H");
        assert_eq!(warp_goes_to(&mut c, &reds), Some(tesla), "{what}: a press on H warps to the Tesla going under");
    }
}

/// (6) Plants: warp_pick_takes_untargetable.
#[test]
fn a_spawners_bottle_body_is_no_mark() {
    for (table, what) in TABLES {
        let (mut s, hero, _) = scene(cfg_of(table, None), &[]);
        assert_eq!((marks(&s), button(&s)), (vec![], (false, false)), "{what}: no enemy to mark");
        let at = n((9000, 13000));
        let body = s.scenario_spawn_now(Team::Red, "SuperMiniPekkaPancakes", at, None).expect("the pancake's body");
        let e = s.entity(body).expect("the body");
        let row = s.cards().get(e.card_idx);
        assert_eq!((e.kind, row.hitpoints, row.untargetable, e.max_hp), (EntityKind::Building, 1, true, 2), "{what}: the scene: an untargetable building whose row has 1 hitpoint");
        let mut lived = 0;
        for _ in 0..30 {
            assert!(s.debug_set_pos(hero, n(AT)));
            s.tick();
            assert_buttons_agree(&s, Team::Blue);
            if s.entity(body).is_none() {
                break;
            }
            lived += 1;
            assert_eq!((marks(&s), button(&s)), (vec![], (false, false)), "{what}: the bottle's body is no mark");
        }
        assert!(lived >= 10, "{what}: the scene drifted: the body lived {lived} ticks");
    }
}

/// (7) Plants: warp_pick_buildings_dropped.
#[test]
fn a_battle_saved_while_a_cannon_is_the_mark_resumes_hash_for_hash() {
    for (table, what) in TABLES {
        let (mut s, hero, reds) = scene(cfg_of(table, None), &[("Cannon", (9000, 13000))]);
        let cannon = reds[0].0;
        assert_eq!(marks(&s), vec![(hero, cannon)], "{what}: the scene: the Cannon is the mark");
        let mut l = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("{what}: the save does not load: {e}"));
        assert_eq!(l.state_hash(), s.state_hash(), "{what}: the loaded battle's hash");
        assert_eq!(marks(&l), vec![(hero, cannon)], "{what}: the loaded mark");
        s.press_ability_button(Team::Blue, 0).expect("the press");
        l.press_ability_button(Team::Blue, 0).expect("the loaded battle's press");
        for j in 1..=30 {
            s.tick();
            l.tick();
            assert_eq!(l.state_hash(), s.state_hash(), "{what}: the loaded battle parts from the unsaved one {j} ticks on");
        }
        let (a, b) = (s.entity(hero).expect("the hero"), l.entity(hero).expect("the loaded hero"));
        assert_eq!((a.target, a.pos), (Some(cannon), n((9000, 13000))), "{what}: the warp stood on the Cannon");
        assert_eq!((b.target, b.pos), (a.target, a.pos), "{what}: the loaded battle's warp");
    }
}

/// (8) Plants: warp_pick_hidden_while_going_under (the going-under mark), warp_pick_takes_hidden (the press on post-tick
/// 16), warp_pick_buildings_dropped.
#[test]
fn a_tesla_put_down_while_the_mark_searches_is_marked_before_a_knight_while_it_goes_under() {
    for (table, what) in TABLES {
        let (mut s, hero, _) = scene(cfg_of(table, None), &[]);
        assert_eq!((marks(&s), button(&s)), (vec![], (false, false)), "{what}: no enemy to mark");
        // A red Tesla put down under ground, its count running from 0 (nothing for it to shoot), and a red Knight, both
        // 7,200 from the hero and out of everyone's reach, put down while the mark searches.
        let reds = [("Tesla", n((3000, 13000))), ("Knight", n((15000, 13000)))].map(|(card, p)| (s.scenario_spawn_now(Team::Red, card, p, None).expect("a red unit"), p));
        let (tesla, knight) = (reds[0].0, reds[1].0);
        let (t, k) = (s.entity(tesla).expect("the Tesla"), s.entity(knight).expect("the Knight"));
        assert_eq!((t.hidden, count(&s, tesla), t.max_hp, k.max_hp), (true, 0, 1182, 1766), "{what}: the scene: a Tesla put down under ground, below the Knight's maximum");
        let mut rows = Vec::new();
        let (mut on_1, mut on_16) = (None, None);
        for f in 1..=20 {
            hold(&mut s, hero, &reds);
            s.tick();
            assert_buttons_agree(&s, Team::Blue);
            if f == 1 {
                on_1 = Some(BattleState::load(&s.save()).expect("the copy loads"));
            }
            if f == 16 {
                on_16 = Some(BattleState::load(&s.save()).expect("the copy loads"));
            }
            rows.push((f, s.entity(tesla).expect("the Tesla").hidden, count(&s, tesla), button(&s), marks(&s)));
        }
        assert!(rows.iter().all(|r| r.1), "{what}: the scene drifted: the Tesla rose: {rows:?}");
        assert_eq!((rows[0].2, rows[14].2, rows[15].2), (50, 750, 800), "{what}: the scene drifted: the Tesla's count (fully under from post-tick 16): {rows:?}");
        for r in &rows {
            assert_eq!(r.4, vec![(hero, tesla)], "{what}: post-tick {}: the Tesla going under (1182) is the mark before the Knight (1766), and held", r.0);
            assert_eq!(r.3, (true, true), "{what}: post-tick {}: the button", r.0);
        }
        assert_eq!(warp_goes_to(&mut on_1.expect("the copy on post-tick 1"), &reds), Some(tesla), "{what}: a press on post-tick 1 warps to the Tesla going under");
        assert_eq!(
            warp_goes_to(&mut on_16.expect("the copy on post-tick 16"), &reds),
            Some(knight),
            "{what}: a press on post-tick 16 passes over the held Tesla, fully under, and warps to the Knight"
        );
    }
}

/// (9) Plants: warp_pick_takes_waiting, warp_pick_buildings_dropped, warp_pick_filter_unread (the troops_max_hp half).
#[test]
fn a_formation_member_waiting_out_its_deploy_stagger_is_no_mark() {
    for (table, what) in TABLES {
        for (arm, waiting_marked) in [(None, false), (Some(WarpPickFilter::TroopsMaxHp), true)] {
            let (mut s, hero, _) = scene(cfg_of(table, arm), &[]);
            assert_eq!(marks(&s), vec![], "{what}: no enemy to mark");
            // Red's Archers: two of equal maximum hitpoints, the second waiting out its SummonDeployDelay (100 ms) before
            // its DeployTime starts; put down on the side that stands the waiting one further from the hero, where the
            // rank's FURTHEST_TARGET would take it.
            let tap = [(12000, 13000), (6000, 13000)]
                .into_iter()
                .map(n)
                .find(|t| {
                    let m = s.formation_preview(Team::Red, "Archer", *t).expect("the preview");
                    m.len() == 2 && m[1].2 > m[0].2 && m[1].1.dist2(n(AT)) > m[0].1.dist2(n(AT))
                })
                .unwrap_or_else(|| panic!("{what}: the scene: neither side stands the waiting Archer further from the hero"));
            s.spawn_unit(Team::Red, "Archer", tap, None).expect("the red Archers");
            let mut seen = None;
            for _ in 0..6 {
                assert!(s.debug_set_pos(hero, n(AT)));
                s.tick();
                assert_buttons_agree(&s, Team::Blue);
                if !marks(&s).is_empty() {
                    seen = Some(marks(&s));
                    break;
                }
            }
            let seen = seen.unwrap_or_else(|| panic!("{what}: the scene drifted: no mark after the Archers"));
            let archers: Vec<(EntityId, Vec2, i64)> = find_live(&s, Team::Red, "Archer").iter().map(|e| (e.id, e.pos, column(&s, "stagger_ms", e.id))).collect();
            let standing: Vec<_> = archers.iter().filter(|a| a.2 == 0).collect();
            let waiting: Vec<_> = archers.iter().filter(|a| a.2 > 0).collect();
            assert_eq!((standing.len(), waiting.len()), (1, 1), "{what}: the scene: one Archer standing, one waiting out its stagger as the mark is taken: {archers:?}");
            let (standing, waiting) = (standing[0], waiting[0]);
            assert!(waiting.1.dist2(n(AT)) > standing.1.dist2(n(AT)), "{what}: the scene drifted: the waiting Archer is not the further: {archers:?}");
            if waiting_marked {
                assert_eq!(seen, vec![(hero, waiting.0)], "{what}: troops_max_hp marks the further Archer, waiting or not");
            } else {
                assert_eq!(seen, vec![(hero, standing.0)], "{what}: the Archer waiting out its stagger is no mark; the standing one is");
            }
        }
    }
}
