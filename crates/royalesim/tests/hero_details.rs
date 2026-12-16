//! THE HERO BUTTONS' ROWS THE ENGINE NOW READS (tools/extract_cards.py `slap_effect`, `warp_effect`, `reroll_button`,
//! `ability_is_champion`; card.rs the slap's and the warp's loaders, `WarpDef::mark_wait_ms`; state.rs `warp_marks`,
//! `WarpMark::wait_until`, `button_verdict`), on the 16.635 and the 17.456 table under each client's arms, at level 11.
//!
//! THE CLIENT'S ROWS (the same in both packs):
//!   * [AEO.GiantHero_LandingAEO], the Hero Giant's landing blow: a 1000 circle, BaseDamage 53, no TowerDamage, Filter
//!     CommonAreaDamageGround (MatchTeamEnemy, MatchTypeCharacters, Filters Hidden, Underground, DashImmune, Dragging,
//!     Jumping, Flying, NoHitpointComponent). A filter that matches characters takes buildings and crown towers unless it
//!     lists them (Enemy_Characters_No_Buildings_Or_Towers lists Buildings and Towers), so the blow strikes an enemy
//!     building or crown tower in its circle, the full figure (calibration combat.SLAP_LANDING_REACH, a hypothesis).
//!   * [ACTION.MegaMinion_hero_mark_target]: OnTargetDiedAction an ActionReadyChampionAbility that only forces the
//!     button's Cooldown (1000), PauseIfInCooldown, DelayBeforeSearchForNextTarget 1000, ABILITY_DISABLED while it has no
//!     target. A mark whose enemy dies before the press waits a second before it is re-chosen, and the button is held off
//!     meanwhile (calibration combat.WARP_MARK_DEATH_WAIT, a hypothesis).
//!   * [ABILITY.BarbLogHeroAbility]: RefundWindow 400, no IsChampion (a champion's button, as the client reads a row that
//!     leaves the column out).
//!
//! WHAT IS PINNED:
//!   1. the loaded blocks: the slap's blow reaches buildings and crown towers and the mark waits 1000 ms on both tables;
//!      the frozen 15.535 and 16.402 tables carry neither and keep the engine's old readings; the Hero Barbarian Barrel's
//!      refund window is listed as an unmodelled key, as every other hero button's is;
//!   2. a Hero Giant's slap throws a red Knight beside a red Cannon and red's left princess tower: on the landing tick the
//!      Knight, the Cannon and the tower each lose exactly 135 (53 on the level ladder at 11), the Cannon beside its twin
//!      far away (their decay alike), and nothing else on any tick of the throw; on the 15.535 table the Cannon and the
//!      tower take nothing (troops only, the frozen table's reading);
//!   3. a Hero Mega Minion's mark, a red Skeleton, dies before the press on tick W - 1: a press on W is still taken, one
//!      on W + 1 .. W + 20 is refused (AbilityNotReady, the button row agreeing), one on W + 21 is taken; the mark
//!      re-chosen on W + 20 is a red Skeleton put down during the wait, not the red Knight that was the only enemy on W,
//!      and the warp goes to it. On the 15.535 table the press on W + 1 is taken (re-chosen at once);
//!   4. a battle saved while the mark waits loads to its hash and runs on hash for hash; the wait is hashed.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hero_details`):
//!   * `slap_landing_troops_only` -- card.rs, the slap's loader reads no reach: (1) and (2) red;
//!   * `mark_death_wait_unread` -- state.rs `warp_marks`, the mark re-chosen on the tick its enemy is found gone: (3)
//!     and (4) red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb, SpellShape, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, DeployError};
use royalesim::{EntityId, Team};

const TABLES: [(CardTable, &str); 2] = [(CardTable::Client160635007Nov03, "16.635"), (CardTable::Client172612006, "17.456")];
const FILL: [&str; 7] = ["Knight", "Archer", "Musketeer", "Minions", "Fireball", "Valkyrie", "Zap"];

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The distance between two points, native.
fn dist(a: Vec2, b: Vec2) -> i64 {
    let (dx, dy) = (i64::from((a.x - b.x) / K), i64::from((a.y - b.y) / K));
    isqrt(dx * dx + dy * dy)
}

/// `cfg` with both decks `card` (blue's as its hero form) and FILL, every level 11, at the opening lockout's end with full
/// elixir.
fn battle_on(mut cfg: BattleConfig, card: &str) -> BattleState {
    let mut deck = vec![card.to_string()];
    deck.extend(FILL.iter().map(|s| s.to_string()));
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

/// A battle on `table` under its client's arms (`battle_on`).
fn battle(table: CardTable, card: &str) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    battle_on(cfg, card)
}

/// The same on the frozen 15.535 table (the legacy config).
fn battle_15535(card: &str) -> BattleState {
    battle_on(config(), card)
}

/// The slap's landing hit and the warp's (died_cooldown_ms, remark_delay_ms) on `db`.
fn blocks(db: &CardDb) -> (royalesim::card::SpellHit, (i32, i32, i32)) {
    let ability = |name: &str| db.get(db.index(name).unwrap_or_else(|| panic!("{name} loads"))).ability.clone().expect("its button");
    let AbilityEffect::Slap(slap) = ability("Giant_hero").effect else { panic!("the Hero Giant's button is no slap") };
    let SpellShape::AreaEffect { hit } = slap.landing.shape else { panic!("the landing is no area") };
    let AbilityEffect::Warp(w) = ability("MegaMinion_hero").effect else { panic!("the Hero Mega Minion's button is no warp") };
    (hit, (w.died_cooldown_ms, w.remark_delay_ms, w.mark_wait_ms()))
}

/// (1) Plants: slap_landing_troops_only (its first half), mark_death_wait_unread does not reach a loaded block.
#[test]
fn the_tables_that_follow_the_data_load_the_blows_reach_and_the_marks_wait() {
    for (table, what) in TABLES {
        let db = CardDb::load_table(table).expect("the table loads");
        let (hit, wait) = blocks(&db);
        assert_eq!((hit.damage, hit.radius, hit.hits_ground, hit.hits_air, hit.only_enemies), (53, 1000 * K, true, false, true), "{what}: the blow's figures");
        assert_eq!((hit.ignore_buildings, hit.no_effect_to_crown_towers), (false, false), "{what}: the blow reaches buildings and crown towers");
        assert_eq!((hit.crown_pct, hit.tower_damage), (100, None), "{what}: no TowerDamage, so a crown tower takes the full blow");
        assert_eq!(wait, (1000, 1000, 1000), "{what}: the mark's forced cooldown, search delay and wait");
        let listed = db.unmodelled.iter().any(|(r, p)| r == "BarbLog_hero" && p == "hero_forms[].ability.refund_window_ms");
        assert!(listed, "{what}: the Hero Barbarian Barrel's RefundWindow is carried and listed: {:?}", db.unmodelled);
        assert!(!db.unmodelled.iter().any(|(_, p)| p == "hero_forms[].ability.effect.landing_filter"), "{what}: the blow's filter is read, not listed");
    }
    // The frozen tables carry neither: the blow keeps to troops and the mark is re-chosen at once, as the engine ran.
    for (db, what) in [(cards(), "15.535"), (CardDb::load_table(CardTable::Client160402017Install).expect("the 16.402 table loads"), "16.402")] {
        let (hit, wait) = blocks(&db);
        assert_eq!((hit.ignore_buildings, hit.no_effect_to_crown_towers, wait), (true, true, (0, 0, 0)), "{what}: the frozen table's readings");
    }
}

/// One tick of a slap scene: the Knight's point and hitpoints, the near Cannon's, the far Cannon's and red's left princess
/// tower's hitpoints.
type Frame = (Vec2, i32, i32, i32, i32);

/// THE SLAP SCENE: red's Knight at (13000, 24500), a red Cannon at (5000, 23900) where its throw lands and its twin at
/// (16500, 31000) out of every reach, then blue's Hero Giant at (13000, 22000), everyone held 40 ticks; then the press
/// and `frames` ticks. Returns the frames, the near Cannon's point and the left princess tower's.
fn slap_scene(mut s: BattleState, frames: usize) -> (Vec<Frame>, Vec2, Vec2) {
    let (knight_at, near_at, far_at, giant_at) = (n((13000, 24500)), n((5000, 23900)), n((16500, 31000)), n((13000, 22000)));
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("the red Knight");
    let near = s.scenario_spawn_now(Team::Red, "Cannon", near_at, None).expect("the near Cannon");
    let far = s.scenario_spawn_now(Team::Red, "Cannon", far_at, None).expect("the far Cannon");
    let tower = s.entities().find(|e| e.team == Team::Red && e.kind == EntityKind::PrincessTower && e.pos.x < 9000 * K).map(|e| (e.id, e.pos)).expect("red's left princess tower");
    s.spawn_unit(Team::Blue, "Giant_hero", giant_at, None).expect("the Hero Giant");
    s.tick();
    let giant = find_live(&s, Team::Blue, "Giant_hero")[0].id;
    for _ in 0..40 {
        assert!(s.debug_set_pos(giant, giant_at) && s.debug_set_pos(knight, knight_at));
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let hp = |s: &BattleState, id: EntityId| s.entity(id).map_or(0, |e| e.hp);
    let f = (0..frames)
        .map(|_| {
            s.tick();
            let k = s.entity(knight).expect("the Knight lives through the throw");
            (k.pos, k.hp, hp(&s, near), hp(&s, far), hp(&s, tower.0))
        })
        .collect();
    (f, near_at, tower.1)
}

/// (2) Plants: slap_landing_troops_only.
#[test]
fn a_slaps_landing_blow_strikes_the_enemy_building_and_crown_tower_in_its_reach() {
    for (table, what) in TABLES {
        let (f, near_at, tower_at) = slap_scene(battle(table, "Giant"), 60);
        let loss = |k: usize, j: usize| -> i32 {
            let (a, b) = (f[k - 1], f[k]);
            [a.1 - b.1, a.2 - b.2, a.3 - b.3, a.4 - b.4][j]
        };
        // The landing: the one tick the Knight loses the blow's 135 (it takes nothing else in the throw).
        let knight_losses: Vec<(usize, i32)> = (1..f.len()).map(|k| (k, loss(k, 0))).filter(|(_, d)| *d != 0).collect();
        assert_eq!(knight_losses.len(), 1, "{what}: the Knight's losses: {knight_losses:?}");
        let (land, blow) = knight_losses[0];
        assert_eq!(blow, 135, "{what}: the blow on the Knight");
        // The scene: the landing point within the blow's reach of the Cannon (1000 + its 600) and the tower (1000 + 1000).
        let at = f[land].0;
        let (dc, dt) = (dist(at, near_at), dist(at, tower_at));
        assert!(dc < 1600 && dt < 2000, "{what}: the scene drifted: the landing {at:?} is {dc} from the Cannon and {dt} from the tower");
        for k in 1..f.len() {
            let (cannon, tower) = (loss(k, 1) - loss(k, 2), loss(k, 3));
            let want = if k == land { 135 } else { 0 };
            assert_eq!((cannon, tower), (want, want), "{what}: frame {k} (the landing {land}): the near Cannon past its twin's decay, and the tower");
        }
    }
    // The frozen 15.535 table: the blow keeps to troops, so the Cannon and the tower take nothing on the landing.
    let (f, _, _) = slap_scene(battle_15535("Giant"), 60);
    let land = (1..f.len()).find(|&k| f[k - 1].1 - f[k].1 == 135).expect("15.535: the landing");
    let (cannon, tower) = ((f[land - 1].2 - f[land].2) - (f[land - 1].3 - f[land].3), f[land - 1].4 - f[land].4);
    assert_eq!((cannon, tower), (0, 0), "15.535: troops only on the landing");
}

/// THE MARK SCENE: blue's princess towers down (no crown tower reaches it), red's Skeleton A at (9000, 13000) and Knight
/// B at (11000, 13500), then blue's Hero Mega Minion at (9000, 9000), everyone held 40 ticks (A, the lowest max
/// hitpoints, is the mark). A dies on the next tick (W - 1). Returns the battle, the hero, A, B and W.
fn mark_scene(mut s: BattleState) -> (BattleState, EntityId, EntityId, EntityId, u32) {
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let (a_at, b_at, hero_at) = (n((9000, 13000)), n((11000, 13500)), n((9000, 9000)));
    let a = s.scenario_spawn_now(Team::Red, "Skeleton", a_at, None).expect("Skeleton A");
    let b = s.scenario_spawn_now(Team::Red, "Knight", b_at, None).expect("Knight B");
    s.spawn_unit(Team::Blue, "MegaMinion_hero", hero_at, None).expect("the hero");
    s.tick();
    let hero = find_live(&s, Team::Blue, "MegaMinion_hero")[0].id;
    for _ in 0..40 {
        assert!(s.debug_set_pos(hero, hero_at) && s.debug_set_pos(a, a_at) && s.debug_set_pos(b, b_at));
        s.tick();
    }
    assert_eq!(marks(&s), vec![(hero, a, None)], "the scene: A is the mark");
    assert!(s.debug_set_hp(a, 0));
    s.tick();
    assert!(s.entity(a).is_none(), "A is gone");
    let w = s.tick_count();
    (s, hero, a, b, w)
}

/// The held marks as the save carries them: (hero, mark, wait_until).
fn marks(s: &BattleState) -> Vec<(EntityId, EntityId, Option<u32>)> {
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    let id = |x: &serde_json::Value| serde_json::from_value::<EntityId>(x.clone()).expect("an id");
    v["warps"]["marks"]
        .as_array()
        .map(|a| a.iter().map(|m| (id(&m["hero"]), id(&m["mark"]), m["wait_until"].as_u64().map(|t| t as u32))).collect())
        .unwrap_or_default()
}

/// (3) Plants: mark_death_wait_unread.
#[test]
fn a_mark_whose_enemy_dies_before_the_press_waits_a_second_and_holds_the_button() {
    for (table, what) in TABLES {
        let (mut s, hero, a, b, w) = mark_scene(battle(table, "MegaMinion"));
        let (b_at, hero_at) = (n((11000, 13500)), n((9000, 9000)));
        // A press on W, before the mark finds its enemy gone, is taken as it was (not made: it would spend the charge).
        assert!(s.check_ability_button(Team::Blue, 0).is_ok(), "{what}: a press on W");
        let mut c = None;
        let mut verdicts = Vec::new();
        for _ in 0..22 {
            assert!(s.debug_set_pos(hero, hero_at) && s.debug_set_pos(b, b_at));
            if let Some((id, at)) = c {
                assert!(s.debug_set_pos(id, at));
            }
            s.tick();
            let k = s.tick_count() - w;
            if k == 1 {
                assert_eq!(marks(&s), vec![(hero, a, Some(w + 20))], "{what}: the wait set on W, to W + 20");
            }
            if k == 5 {
                // During the wait, a Skeleton: lower max hitpoints than the Knight, so the re-chosen mark.
                let at = n((7000, 13000));
                c = Some((s.scenario_spawn_now(Team::Red, "Skeleton", at, None).expect("Skeleton C"), at));
            }
            assert_buttons_agree(&s, Team::Blue);
            let v = s.check_ability_button(Team::Blue, 0);
            verdicts.push((k, v.is_ok()));
            if k <= 20 {
                assert!(matches!(v, Err(DeployError::AbilityNotReady)), "{what}: a press on W + {k}: {v:?}");
            }
        }
        let taken: Vec<u32> = verdicts.iter().filter(|(_, ok)| *ok).map(|(k, _)| *k).collect();
        assert_eq!(taken, vec![21, 22], "{what}: the presses taken after W: {verdicts:?}");
        let (c, c_at) = c.expect("C was put down");
        assert_eq!(marks(&s), vec![(hero, c, None)], "{what}: the mark re-chosen on W + 20, from the enemies standing then");
        // The press on W + 22 warps to C.
        s.press_ability_button(Team::Blue, 0).expect("the press");
        // Where he lands: on C's centre, before or after its own step of the tick. (On client 17.456 his own target through
        // the warp is not the pick's: combat.WARP_WALK_STEP.)
        let mut warped = false;
        for _ in 0..30 {
            // (The blue towers would shoot the Skeleton dead before he is there.)
            assert!(s.debug_set_pos(b, b_at) && s.debug_set_pos(c, c_at) && s.debug_set_hp(c, 5000));
            s.tick();
            let (h, c) = (s.entity(hero).expect("the hero").pos, s.entity(c).map(|e| e.pos));
            if h == c_at || c == Some(h) {
                warped = true;
                break;
            }
        }
        assert!(warped, "{what}: the warp goes to C");
    }
    // The frozen 15.535 table carries no wait: the mark is re-chosen on W and the press on W + 1 is taken.
    let (mut s, hero, _, b, _) = mark_scene(battle_15535("MegaMinion"));
    s.tick();
    assert!(s.check_ability_button(Team::Blue, 0).is_ok(), "15.535: a press on W + 1");
    assert_eq!(marks(&s), vec![(hero, b, None)], "15.535: re-chosen on W");
}

/// (4) Plants: mark_death_wait_unread.
#[test]
fn a_battle_saved_while_the_mark_waits_resumes_hash_for_hash() {
    for (table, what) in TABLES {
        let (mut s, hero, a, _, w) = mark_scene(battle(table, "MegaMinion"));
        for _ in 0..10 {
            s.tick();
        }
        assert_eq!(marks(&s), vec![(hero, a, Some(w + 20))], "{what}: the scene: the mark waits");
        assert!(
            edit_is_hashed(&s, |v| v["warps"]["marks"][0]["wait_until"] = serde_json::json!(w + 21)),
            "{what}: the wait is not hashed"
        );
        let mut l = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("{what}: the save does not load: {e}"));
        assert_eq!(l.state_hash(), s.state_hash(), "{what}: the loaded battle's hash");
        for j in 1..=30 {
            s.tick();
            l.tick();
            assert_eq!(l.state_hash(), s.state_hash(), "{what}: the loaded battle parts from the unsaved one {j} ticks on");
            assert_eq!(l.check_ability_button(Team::Blue, 0).is_ok(), s.check_ability_button(Team::Blue, 0).is_ok(), "{what}: the button {j} ticks on");
        }
    }
}
