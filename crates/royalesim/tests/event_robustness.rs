//! THE EVENT CARDS' SAVES, READER ROWS AND RELEASES (card.rs `CardDb::stage_pending_on`, `ShotSpawnDef` /
//! `CardDef::shot_spawn`, `SecondDeathSpawn`; state.rs `load_with`, `EntityView::uid`, `phase_reap`, `ring_member_deg`;
//! py.rs `catalogue_violation`, `state_json_text`), on the 16.635 and the 17.456 table under each client's arms.
//!
//! THE CLIENT'S ROWS (the same in both packs):
//!   * GoblinRocketSilo becomes GoblinRocketSilo1 and then GoblinRocketSilo2 on a clock, one entity throughout (the
//!     engine's measured chain, tests/goblin_rocket_silo.rs). A battle is in a valid state on every tick of it.
//!   * [BUFF.SuperEliteArcherCharm] SwitchTeam=true, BuffTime 4000, no NoEffectToCrownTowers: a charmed crown tower is the
//!     same object, its side's tower, fighting for the other side for 80 ticks.
//!   * [PROJECTILE.BarbarianLauncherProjectile] SpawnCharacter='Barbarian', SpawnCharacterDeployTime=200: every shot of
//!     the Barbarian Launcher puts a Barbarian down where it lands, beside its 1-damage splash.
//!   * [BUILDING.GoblinPartyHut] DeathSpawnCharacter='SpearGoblin' x 3, DeathSpawnCharacter2='GoblinBrawler',
//!     DeathSpawnCount2=1, DeathSpawnRadius=1500, DeathSpawnProjectile='GoblinProjectile'.
//!
//! WHAT IS PINNED, on each table:
//!   1. a Goblin Rocket Silo saved after ANY tick from its creation to its last row's exit loads, hashes as the unsaved
//!      battle, and hashes with it for the next W ticks; the saves before its first change hold both changes and the
//!      saves between them the second (Battle.load refused all 240 of them);
//!   2. a blue Super Elite Archer at (14500, 17500) charms red's right princess tower for exactly 80 ticks; on each of
//!      them the tower keeps its uid, its home side, its `tower_slot` and card_id -1 in `state_json`, only its `team`
//!      column reading 0, no two live entities share a uid, the catalogue check passes and the save loads and runs on
//!      as the unsaved battle (the charm made the tower red's uid-2 namesake and the load refused it); and on every
//!      tick each crown tower's shot in `progress_json` names its firer by the uid the tower had before any charm, the
//!      9 named while their tower was charmed included (the right tower's 7 at its own king, red's king's 1 on the tick
//!      an arrow charms it, the left tower's 1 once the next arrow charms it), which named blue's namesake, the
//!      current side's uid;
//!   3. a blue Barbarian Launcher at (9500, 10500) shooting a red Elixir Collector at (9500, 20500) puts one blue
//!      Barbarian down where each shot lands, on the landing tick, deploying 200 ms, at level 11 (it put none down,
//!      and its shots went on landing on the Collector);
//!   4. a blue Goblin Party Hut killed by a red Mini P.E.K.K.A. leaves its 3 SpearGoblin and then 1 GoblinBrawler, all
//!      at level 11 and 1500 from its death point, the Brawler half a step past the opposite side of the first row's
//!      start on a ring of four (spawner.DEATH_SPAWN_SECOND_ROW), and still 3 Goblin_Stab (no Brawler was ever made).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! event_robustness`):
//!   * `load_refuses_stage_transform` -- `load_with` refuses a silo's pending stage again: (1) red;
//!   * `tower_check_by_current_team` -- `catalogue_violation` looks a charmed tower up on the side it fights for: (2) red;
//!   * `uid_from_current_team` -- the readers' uid is read off the current side again: (2) red;
//!   * `tower_slot_by_current_team` -- `state_json` looks a charmed tower's slot up on the side it fights for: (2) red;
//!   * `firer_uid_from_current_team` -- `tag_for_readers` names a charmed firer's shot off its current side: (2) red;
//!   * `shot_spawn_unread` -- the loader drops the shot's SpawnCharacter again: (3) red;
//!   * `death_spawn_second_unread` -- the loader drops the second death spawn row again: (4) red;
//!   * `second_row_continues_ring` -- the second row takes the next place of the first row's ring: (4) red.
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};
use serde_json::Value;
use std::collections::BTreeMap;

const TABLES: [(CardTable, &str); 2] = [(CardTable::Client160635007Nov03, "16.635"), (CardTable::Client172612006, "17.456")];
const FILL: [&str; 7] = ["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie"];
/// Ticks a loaded battle is held against the unsaved one.
const W: usize = 8;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A battle on `table` under its client's arms, both decks `card` and FILL, every level 11, at tick 100 (past the
/// opening lockout) with full elixir.
fn battle(table: CardTable, card: &str) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    let mut deck = vec![card.to_string()];
    deck.extend(FILL.iter().map(|s| s.to_string()));
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(3, cfg).unwrap_or_else(|e| panic!("the decks load: {e}"));
    s.scenario_set_tick(100);
    s
}

/// The Transform entries the snapshot's scheduled list holds.
fn scheduled_transforms(blob: &[u8]) -> usize {
    let snap: Value = serde_json::from_slice(blob).expect("a snapshot is JSON");
    snap["scheduled"].as_array().map_or(0, |a| a.iter().filter(|s| s["action"].get("Transform").is_some()).count())
}

/// Each save in `blobs` (taken after the tick whose hash is `hashes[k]`) loads to that hash and runs W ticks hash for
/// hash with the unsaved battle.
fn assert_saves_run_on(blobs: &[(usize, Vec<u8>)], hashes: &[u64], what: &str) {
    for (k, blob) in blobs {
        let mut l = BattleState::load(blob).unwrap_or_else(|e| panic!("{what}: the save after record {k} does not load: {e}"));
        assert_eq!(l.state_hash(), hashes[*k], "{what}: the save after record {k} loads to another hash");
        for j in 1..=W.min(hashes.len() - 1 - k) {
            l.tick();
            assert_eq!(l.state_hash(), hashes[k + j], "{what}: the battle loaded after record {k} parts from the unsaved one {j} ticks on");
        }
    }
}

/// Plants: load_refuses_stage_transform.
#[test]
fn a_goblin_rocket_silo_saved_on_any_tick_of_its_chain_loads_and_runs_on() {
    for (table, what) in TABLES {
        let mut s = battle(table, "GoblinRocketSilo");
        s.spawn_unit_tapped(Team::Blue, "GoblinRocketSilo", n((14500, 11500)), None).expect("the silo is played");
        let (mut hashes, mut blobs, mut rows, mut pending) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for k in 0..300usize {
            s.tick();
            let blob = s.save();
            pending.push(scheduled_transforms(&blob));
            hashes.push(s.state_hash());
            rows.push(s.entities().find(|e| e.team == Team::Blue && e.card.trim_start_matches("units.").starts_with("GoblinRocketSilo")).map(|e| e.card.trim_start_matches("units.").to_string()));
            blobs.push((k, blob));
        }
        // The scene: the silo is on the board from record F on, changes on F + 124 and F + 240, and is gone on F + 259.
        let f = rows.iter().position(Option::is_some).unwrap_or_else(|| panic!("{what}: the scene: no silo"));
        let row = |k: usize| rows[k].as_deref().unwrap_or("gone");
        assert_eq!((row(f), row(f + 123), row(f + 124), row(f + 239), row(f + 240), row(f + 258), row(f + 259)),
            ("GoblinRocketSilo", "GoblinRocketSilo", "GoblinRocketSilo1", "GoblinRocketSilo1", "GoblinRocketSilo2", "GoblinRocketSilo2", "gone"), "{what}: the scene: the chain");
        // What the saves carry: both changes before the first, the second between them, none after.
        assert_eq!((pending[f], pending[f + 123], pending[f + 124], pending[f + 239], pending[f + 240]), (2, 2, 1, 1, 0), "{what}: the saved stages");
        assert_saves_run_on(&blobs[f..f + 262], &hashes, what);
    }
}

/// The `state_json` entity row (py.rs `state_json_text`) of the entity whose uid is `uid`, as (team, card_id,
/// tower_slot); every row's uid is checked unique on the way.
fn row_of(s: &BattleState, ids: &[i32], uid: i64, what: &str) -> (i64, i64, i64) {
    let text = royalesim::py::state_json_text(s, s.cards(), ids, &[[0, 1, 2], [0, 2, 1]], &BTreeMap::new()).expect("state_json");
    let v: Value = serde_json::from_str(&text).expect("state_json is JSON");
    let col = |c: &str| royalesim::py::ENTITY_FIELDS.iter().position(|f| *f == c).expect("an ENTITY_FIELDS column");
    let rows = v["entities"].as_array().expect("entity rows");
    let mut uids: Vec<i64> = rows.iter().map(|r| r[col("uid")].as_i64().expect("a uid")).collect();
    uids.sort_unstable();
    let before = uids.len();
    uids.dedup();
    assert_eq!(uids.len(), before, "{what}: two state_json rows share a uid");
    let r = rows.iter().find(|r| r[col("uid")].as_i64() == Some(uid)).unwrap_or_else(|| panic!("{what}: no row of uid {uid}"));
    (r[col("team")].as_i64().unwrap(), r[col("card_id")].as_i64().unwrap(), r[col("tower_slot")].as_i64().unwrap())
}

/// Plants: tower_check_by_current_team, uid_from_current_team, tower_slot_by_current_team, firer_uid_from_current_team.
#[test]
fn a_charmed_crown_tower_keeps_its_uid_and_slot_and_its_battle_saves_and_loads() {
    for (table, what) in TABLES {
        let mut s = battle(table, "SuperEliteArcher");
        let (text, _) = CardDb::table_text(table).expect("the table's text");
        let reads = royalesim::py::read_names(s.cards(), &text, table).expect("the table's names");
        s.scenario_spawn_batch(&[(Team::Blue, "SuperEliteArcher", n((14500, 17500)), None)]).expect("the Super Elite Archer");
        let catalogue: Vec<u16> = ["SuperEliteArcher"].iter().chain(FILL.iter()).map(|c| s.cards().index(c).expect("a deck card")).collect();
        let ids = royalesim::py::ids_of_indices(s.cards(), &catalogue);
        let tower: EntityId = s.tower_ids(Team::Red).into_iter().flatten().find(|t| s.entity(*t).is_some_and(|e| e.pos == n((14500, 25500)))).expect("red's right princess tower");
        let e0 = s.entity(tower).expect("the tower");
        assert_eq!((e0.kind, e0.team, e0.home_team), (EntityKind::PrincessTower, Team::Red, Team::Red), "{what}: the scene");
        let uid = e0.uid();
        let (team0, card0, slot0) = row_of(&s, &ids, uid, what);
        assert_eq!((team0, card0), (1, -1), "{what}: the tower's row before the charm");
        // Every crown tower with its uid and side before any charm, and the shots seen from each (shot uid -> its
        // tower's uid, and whether the tower fought for the other side on the tick that made it, which is the tick the
        // shot was named on).
        let crowns: Vec<(EntityId, i64, Team)> = [Team::Blue, Team::Red]
            .into_iter()
            .flat_map(|t| s.tower_ids(t).into_iter().flatten().map(move |id| (id, t)))
            .map(|(id, t)| (id, s.entity(id).expect("a crown tower").uid(), t))
            .collect();
        let mut shots: BTreeMap<u64, (i64, bool)> = BTreeMap::new();
        let (mut hashes, mut blobs, mut charmed) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..260usize {
            s.tick();
            hashes.push(s.state_hash());
            // A shot's firer_uid (state.rs `tag_for_readers`, noted at the end of the tick that made it) is its crown
            // tower's own uid, a charmed tower's included.
            let p: Value = serde_json::from_str(&royalesim::py::progress_json_text(&s, &reads)).expect("progress_json is JSON");
            let listed = p["projectiles"].as_array().expect("progress_json shots");
            assert_eq!(listed.len(), s.projectiles().len(), "{what}: progress_json's shots after record {k}");
            for (shot, row) in s.projectiles().iter().zip(listed) {
                let Some(&(by, by_uid, home)) = crowns.iter().find(|c| shot.firer == Some(c.0)) else { continue };
                let su = row["uid"].as_u64().expect("a shot uid");
                assert_eq!(row["firer_uid"].as_i64(), Some(by_uid), "{what}: crown tower {by_uid}'s shot {su} after record {k}: its firer_uid");
                shots.entry(su).or_insert_with(|| {
                    let side = s.entity(by).unwrap_or_else(|| panic!("{what}: crown tower {by_uid} fell")).team;
                    (by_uid, side != home)
                });
            }
            let e = s.entity(tower).unwrap_or_else(|| panic!("{what}: the tower fell"));
            assert_eq!((e.uid(), e.home_team), (uid, Team::Red), "{what}: the tower's uid and home side after record {k}");
            let row = row_of(&s, &ids, uid, what);
            if e.team == Team::Blue {
                charmed.push(k);
                assert_eq!(row, (0, card0, slot0), "{what}: the charmed tower's row after record {k}: its side, card and slot");
                assert_eq!(royalesim::py::catalogue_violation(&s, &ids), Ok(()), "{what}: the catalogue check after record {k}");
                blobs.push((k, s.save()));
            } else {
                assert_eq!(row, (1, card0, slot0), "{what}: the tower's row after record {k}");
            }
        }
        // The charm: BuffTime 4000, 80 ticks, from the first arrow's hit on.
        let first = *charmed.first().unwrap_or_else(|| panic!("{what}: the scene: the tower was never charmed"));
        assert_eq!(&charmed[..80], &(first..first + 80).collect::<Vec<_>>()[..], "{what}: the first charm holds 80 ticks");
        assert!(charmed.get(80).is_none_or(|k| *k > first + 80), "{what}: the first charm ends after 80 ticks");
        assert_saves_run_on(&blobs, &hashes, what);
        // The scene: the shots named while their tower was charmed, by tower uid: the right tower's 7 at red's king in
        // its two charms, red's king's 1 at the Archer on the tick her arrow charms the king (its Attack ran first, on
        // red's side), and the left tower's 1 once the next arrow charms it.
        let mut while_charmed: BTreeMap<i64, usize> = BTreeMap::new();
        for (by_uid, _) in shots.values().filter(|v| v.1) {
            *while_charmed.entry(*by_uid).or_default() += 1;
        }
        let red_at = |p: (i32, i32)| crowns.iter().find(|c| c.2 == Team::Red && s.entity(c.0).is_some_and(|e| e.pos == n(p))).expect("a red crown tower").1;
        let (king, left) = (red_at((9000, 29000)), red_at((3500, 25500)));
        assert_eq!(while_charmed, BTreeMap::from([(king, 1), (uid, 7), (left, 1)]), "{what}: the scene: the crown towers' shots named while charmed");
    }
}

/// Plants: shot_spawn_unread.
#[test]
fn every_barbarian_launcher_shot_puts_one_barbarian_down_where_it_lands() {
    for (table, what) in TABLES {
        let mut s = battle(table, "BarbarianLauncher");
        let made = s
            .scenario_spawn_batch(&[(Team::Blue, "BarbarianLauncher", n((9500, 10500)), None), (Team::Red, "Elixir Collector", n((9500, 20500)), None)])
            .expect("the Launcher and its target");
        let launcher = made[0];
        let mut seen: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        // (tick, aim) of every Launcher shot that landed, and (tick, the new unit's row) of every new blue unit.
        let (mut landed, mut barbarians) = (Vec::new(), Vec::new());
        for _ in 0..300 {
            let flying: Vec<Vec2> = s.projectiles().iter().filter(|p| p.firer == Some(launcher)).map(|p| p.aim).collect();
            s.tick();
            let t = s.tick_count() - 1;
            let still = s.projectiles().iter().filter(|p| p.firer == Some(launcher)).count();
            if still < flying.len() {
                landed.extend(flying.iter().map(|a| (t, *a)));
            }
            for e in s.entities() {
                if seen.contains(&e.id) {
                    continue;
                }
                seen.push(e.id);
                if e.team == Team::Blue {
                    barbarians.push((t, e.card.trim_start_matches("units.").to_string(), e.pos, e.hp, e.level, e.deploy_ms));
                }
            }
        }
        // One Barbarian each, on its landing tick, deploying SpawnCharacterDeployTime 200 ms, at the Launcher's level 11
        // (716 hitpoints), on the landing point less the Collector's body (the release's contact push: 150 short).
        let want: Vec<(u32, String, Vec2, i32, i32, i32)> =
            landed.iter().map(|(t, _)| (*t, "Barbarian".to_string(), n((9500, 20350)), 716, 11, 200)).collect();
        assert_eq!(barbarians, want, "{what}: the blue units the shots put down");
        // The scene: three shots land on the Collector, 60 ticks apart (HitSpeed 3000), before the Barbarians take it.
        assert_eq!(landed.len(), 3, "{what}: the scene: the Launcher's shots that landed {landed:?}");
        assert!(landed.iter().all(|(_, a)| *a == n((9500, 20500))), "{what}: the scene: each shot aims at the Collector {landed:?}");
        assert_eq!((landed[1].0 - landed[0].0, landed[2].0 - landed[1].0), (60, 60), "{what}: the scene: the shots' spacing");
    }
}

/// Plants: death_spawn_second_unread, second_row_continues_ring.
#[test]
fn a_goblin_party_hut_leaves_its_goblin_brawler_beside_its_spear_goblins() {
    for (table, what) in TABLES {
        let mut s = battle(table, "GoblinPartyHut");
        let made = s
            .scenario_spawn_batch(&[(Team::Blue, "GoblinPartyHut", n((9000, 10000)), Some(5)), (Team::Red, "MiniPekka", n((9000, 11800)), None)])
            .expect("the hut and its killer");
        let hut = made[0];
        let at = s.entity(hut).expect("the hut").pos;
        let mut seen: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        let mut died: Option<u32> = None;
        let mut new: Vec<(u32, String, Vec2, i32)> = Vec::new();
        for _ in 0..80 {
            s.tick();
            let t = s.tick_count() - 1;
            if died.is_none() && s.entity(hut).is_none() {
                died = Some(t);
            }
            for e in s.entities() {
                if !seen.contains(&e.id) {
                    seen.push(e.id);
                    new.push((t, e.card.trim_start_matches("units.").to_string(), e.pos.sub(at), e.level));
                }
            }
        }
        let d = died.unwrap_or_else(|| panic!("{what}: the scene: the hut never died"));
        // Its first row on a ring of four at DeathSpawnRadius 1500 (27000 subtiles) about the death point, turned by the
        // way to its killer (+y), one step on; the GoblinBrawler half a step past the opposite side of the first row's
        // start; then the death projectile's three Goblin_Stab (one per member of the FIRST row) on the next tick.
        let r = 1500 * K;
        let diag = 19080; // 27000 x sin1024(45) / 1024, truncated
        let want: Vec<(u32, String, Vec2, i32)> = vec![
            (d, "SpearGoblin".into(), Vec2::new(-r, 0), 11),
            (d, "SpearGoblin".into(), Vec2::new(0, -r), 11),
            (d, "SpearGoblin".into(), Vec2::new(r, 0), 11),
            (d, "GoblinBrawler".into(), Vec2::new(diag, diag), 11),
            (d + 1, "Goblin_Stab".into(), Vec2::new(0, 0), 11),
            (d + 1, "Goblin_Stab".into(), Vec2::new(0, 0), 11),
            (d + 1, "Goblin_Stab".into(), Vec2::new(0, 0), 11),
        ];
        assert_eq!(new.iter().filter(|u| u.0 <= d + 1).cloned().collect::<Vec<_>>(), want, "{what}: what the hut's death leaves (tick, row, offset from the death point, level)");
    }
}
