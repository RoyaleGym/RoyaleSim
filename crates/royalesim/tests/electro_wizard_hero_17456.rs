//! THE HERO ELECTRO WIZARD'S SURGE ON CLIENT 17.456 (tools/extract_cards.py `surge_effect`; card.rs `SurgeDef`, the surge
//! loader; state.rs `surge_pass`), at level 11: the recovery after the surge is gone.
//!
//! THE LAW, read off the client 17.456 rows, and its end measured on recordings of that client (3 surges). Through 16.635 the
//! surge buff's end runs a group at 0: entry 0 again, a 500 ms NO_ATTACK buff (the recovery) and, while his target stands
//! within 5000, a 500 ms root with its animation. On 17.456 the buff's end is the entry-0 setter alone; the recovery buff,
//! the root buff and the group are gone from the table and nothing takes their place. The surge itself (its buff, its rate,
//! its entries, its stun, its crown share) is the same rows. So on 17.456:
//!   - the table's surge carries none of the three recovery keys, which the loader reads as no hold (`no_attack_ms` 0) and
//!     a root of 0 ms; every other figure of the surge is 16.635's;
//!   - on the end tick his entry is 0 again and the swing in flight runs on at the ordinary rate, to land with entry 0's
//!     damage; the surge's rate holds through the tick before, as its entry does (combat.SURGE_END_WITHOUT_RECOVERY =
//!     client172612006_swing_kept, 3 of 3). Under swing_dropped, the ledger's, the swing in flight is dropped, as 16.635's end
//!     drops it, and a fresh normal swing starts in that tick's attacks;
//!   - nothing roots him.
//!
//! The fresh swing's first pair comes no later than 16.635's after its hold: his load timer runs through that hold, so
//! under the engine's attack cycle (combat.ATTACK_CYCLE) the hold costs nothing while the timer still runs.
//!
//! THE 17.456 TABLE: the engine's 17.456 table (CardTable::Client172612006, data/derived/cards-172612006.json) under
//! client_arms("17.456"): cards.CARD_TABLE = client172612006 and status.BUFF_PULSE_AMOUNT = per_pulse (tests/common
//! `calib_17456`). Its hero form's record differs from the 16.635 one only by the three recovery keys it leaves out; the
//! Electro Wizard's card and unit rows and the Knight's are 16.635's. A 16.635 run is on the 16.635 table under the
//! shipped ledger (tests/common `calib_for_table`).
//!
//! THE SCENE (tests/hero_electro_wizard.rs's): blue's princess towers down; the blue hero on (9000, 9000), a red Knight on
//! (9000, 12000) in his reach, both held on their points and topped up every tick; the press once both stand, and the
//! frames after it, frame k being P + k (P the press's first frame). Each run plays the same scene on the 16.635 table
//! and on the 17.456 one, and `end` is the first frame from P + 40 (inside the surge, past the press's reset of his swing)
//! on which 16.635's hold has his attack clock at 0: P + 65 (tests/hero_electro_wizard.rs).
//!
//! WHAT IS PINNED:
//!   1. the 17.456 form loads as a surge with no hold and a root of 0 ms, every other figure 16.635's; the 16.635 form
//!      keeps its 500 ms hold and its 500 ms root within 5000;
//!   2. both tables run the surge alike up to its end, and on `end` 16.635 holds his attack clock at 0 for 10 frames while
//!      17.456 under swing_dropped drops the swing in flight and starts a fresh one on that frame (his clock back below where
//!      it stood, and running); under the client's arm his clock gains 180 a tick through the tick before `end`, 50 from it,
//!      and the first pair after it is the row's own, on the frame the clock crosses a HitSpeed;
//!   3. on 17.456 his first normal pair after the end is the row's own and comes no later than 16.635's;
//!   4. on 16.635 the root holds him on `end`; on 17.456 nothing roots him;
//!   5. combat.SURGE_END_WITHOUT_RECOVERY: a name that is none of its arms is refused at load, never run as swing_dropped.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! electro_wizard_hero_17456`):
//!   * `surge_no_recovery_refused` -- a surge with no recovery is refused: every test red (the 17.456 form does not load).
//!   * `surge_no_recovery_held` -- a surge with no recovery holds his attack for its buff's time: (1), (2) and (3) go
//!     red.
//!   * `surge_no_recovery_rooted` -- a surge with no recovery roots him for its buff's time within his attack range: (1)
//!     and (4) go red.
//!   * `surge_swing_kept` (tests/hero_electro_wizard.rs's) -- the swing in flight runs on at the end: (2) goes red.
//!   * `surge_swing_cut` -- the client's arm still drops the swing and its rate: (2) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb, CardSource, SurgeDef, EMBEDDED_CARDS_160635007_20261103_JSON, FORM_HERO};
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, SurgeEndWithoutRecovery};
use royalesim::status::BuffApply;
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["ElectroWizard", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"];
const HERO: &str = "ElectroWizard_hero";
const LEVEL: i32 = 11;
/// On blue's side, out of every red tower's reach.
const AT: (i32, i32) = (9000, 9000);
/// The red Knight's point, 3000 ahead of him: in his reach and within 16.635's root range.
const KNIGHT_AT: (i32, i32) = (9000, 12000);
const FRAMES: usize = 140;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The 16.635 table, as the engine compiles it in.
fn table_16635() -> CardDb {
    CardDb::from_json_str(EMBEDDED_CARDS_160635007_20261103_JSON, CardSource::DerivedJson).expect("the 16.635 table")
}

/// The 17.456 table this file runs on (the module note): the engine's.
fn table_17456() -> CardDb {
    let db = CardDb::load_table(CardTable::Client172612006).unwrap_or_else(|e| panic!("the 17.456 table does not load: {e}"));
    assert!(
        db.rejected_forms.iter().all(|(name, _)| name != HERO),
        "the 17.456 form is refused: {:?}",
        db.rejected_forms
    );
    db
}

fn surge(db: &CardDb) -> SurgeDef {
    let idx = db.index(HERO).expect("the hero form loads");
    match db.get(idx).ability.as_ref().map(|a| &a.effect) {
        Some(AbilityEffect::Surge(sg)) => *sg,
        other => panic!("the hero's button is not a surge: {other:?}"),
    }
}

/// A battle on `db` under its own client's arms (tests/common `calib_for_table`), blue's deck holding the hero form, both
/// sides at LEVEL, blue's princess towers down so no crown tower of blue's reaches the Knight (as
/// tests/hero_electro_wizard.rs).
fn battle(db: CardDb, end: Option<SurgeEndWithoutRecovery>) -> BattleState {
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    if let Some(arm) = end {
        cfg.calib.surge_end_without_recovery = arm;
    }
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    s
}

/// One frame after a tick: the damage the Knight took that tick (its hp topped up before each tick), and the hero's attack
/// clock and buff slots.
struct Frame {
    dmg: i32,
    hero_attack_ms: i32,
    hero_buffs: Vec<u16>,
}

/// The scene (the module note) on `db` under its client's arms: the frames P + 0 .. P + FRAMES - 1.
fn scene(db: CardDb) -> Vec<Frame> {
    scene_under(db, None)
}

/// `scene` under combat.SURGE_END_WITHOUT_RECOVERY = `end`, or its client's own arm.
fn scene_under(db: CardDb, end: Option<SurgeEndWithoutRecovery>) -> Vec<Frame> {
    let mut s = battle(db, end);
    s.spawn_unit_resolved(Team::Red, "Knight", n(KNIGHT_AT.0, KNIGHT_AT.1), None).expect("the Knight");
    s.spawn_unit(Team::Blue, HERO, n(AT.0, AT.1), None).expect("the hero");
    s.tick();
    let knight = s.entities().find(|e| e.team == Team::Red && e.card == "Knight").expect("the Knight").id;
    let hero: EntityId = find_live(&s, Team::Blue, HERO)[0].id;
    let kpos = s.entity(knight).expect("the Knight").pos;
    let (ktop, htop) = (s.entity(knight).unwrap().max_hp, s.entity(hero).unwrap().max_hp);
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(hero, n(AT.0, AT.1)) && s.debug_set_hp(hero, htop));
        assert!(s.debug_set_pos(knight, kpos) && s.debug_set_hp(knight, ktop));
    };
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    assert!(s.entities().all(|e| !e.deploying), "the scene is still deploying");
    hold(&mut s);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let mut out = Vec::new();
    for _ in 0..FRAMES {
        hold(&mut s);
        s.tick();
        let k = s.entity(knight).expect("the Knight lives through the scene");
        let h = s.entity(hero).expect("the hero lives through the scene");
        out.push(Frame { dmg: ktop - k.hp, hero_attack_ms: h.attack_ms, hero_buffs: h.buffs.iter().map(|b| b.id).filter(|id| *id > 0).collect() });
    }
    out
}

/// The surge's end on 16.635: the first frame from P + 40 on which the hold has his attack clock at 0.
fn end_of(f16: &[Frame]) -> usize {
    (40..f16.len()).find(|k| f16[*k].hero_attack_ms == 0).expect("no frame of 16.635's hold: the scene drifted")
}

/// The first frame from `from` on which the Knight took damage, with the damage.
fn first_hit(f: &[Frame], from: usize) -> (usize, i32) {
    (from..f.len()).find(|k| f[*k].dmg > 0).map(|k| (k, f[k].dmg)).expect("no hit after the end")
}

/// (1) Plant: surge_no_recovery_refused.
#[test]
fn the_17456_form_loads_with_no_recovery_and_the_16635_form_keeps_its_own() {
    let (db16, db17) = (table_16635(), table_17456());
    let (sg16, sg17) = (surge(&db16), surge(&db17));
    assert_eq!((sg16.no_attack_ms, sg16.root.time_ms, sg16.root_range), (500, 500, 5000 * K), "16.635's recovery");
    assert_eq!((sg17.no_attack_ms, sg17.root.time_ms, sg17.root_range), (0, 0, 0), "17.456's: none");
    // Every other figure carries over: the buff, the rate, the damage, the stun, the remembered targets. A buff by its row
    // and its name, not its index: the 17.456 table interns a row the 16.635 one lacks (BarbarianKing_Rage_Buff) ahead of
    // the form's, so the indices sit one apart.
    let row = |db: &CardDb, b: BuffApply| (db.buffs[b.buff as usize], db.buff_names[b.buff as usize].clone(), b.time_ms);
    for (what, a, b) in [("buff", sg16.buff, sg17.buff), ("rate", sg16.rate, sg17.rate), ("root", BuffApply { time_ms: 0, ..sg16.root }, sg17.root)] {
        assert_eq!(row(&db17, b), row(&db16, a), "the surge's {what} row");
    }
    let unrecovered = SurgeDef { no_attack_ms: 0, root: BuffApply { time_ms: 0, ..sg16.root }, root_range: 0, ..sg16 };
    let by_16635_index = SurgeDef { buff: sg16.buff, rate: sg16.rate, root: BuffApply { buff: sg16.root.buff, ..sg17.root }, ..sg17 };
    assert_eq!(by_16635_index, unrecovered, "the 17.456 surge differs from 16.635's beyond its recovery");
    assert_eq!((sg17.damage, sg17.stun_ms, sg17.buff.time_ms), (50, 600, 3000));
}

/// (2) Plants: surge_no_recovery_held, surge_swing_kept.
#[test]
fn with_no_recovery_the_end_drops_the_swing_in_flight_and_starts_a_fresh_one() {
    let (f16, f17) = (scene(table_16635()), scene_under(table_17456(), Some(SurgeEndWithoutRecovery::SwingDropped)));
    let end = end_of(&f16);
    for (k, (a, b)) in f16.iter().zip(&f17).enumerate().take(end) {
        assert_eq!((b.dmg, b.hero_attack_ms), (a.dmg, a.hero_attack_ms), "P + {k}: the surge runs otherwise on 17.456");
    }
    for (k, fr) in f16.iter().enumerate().skip(end).take(10) {
        assert_eq!(fr.hero_attack_ms, 0, "16.635: his attack clock ran on P + {k}, inside the recovery");
    }
    let (before, at) = (f17[end - 1].hero_attack_ms, f17[end].hero_attack_ms);
    assert!(at > 0, "17.456: no swing on the end frame P + {end} (held: {at})");
    assert!(at < before, "17.456: the swing in flight runs on at the end (P + {end}: {before} -> {at})");
}

/// (2) Plants: surge_swing_cut, surge_no_recovery_held. The recorded end (F the cast's first frame): the clock 10450, 10630 and
/// 10680 on F + 63, F + 64 and F + 65, the ordinary pair on F + 68, where it crossed 10800.
#[test]
fn on_client_17456_the_swing_in_flight_runs_on_past_the_surges_end_and_lands_the_ordinary_pair() {
    let db = table_17456();
    let pair = 2 * db.scaled(db.index(HERO).expect("the hero form"), LEVEL, 46).expect("a level the hero has");
    let f = scene(db);
    let end = 65;
    let step = |k: usize| f[k].hero_attack_ms - f[k - 1].hero_attack_ms;
    assert!((end - 6..end).all(|k| step(k) == 180), "the surge's rate through P + 64: {:?}", (end - 6..end).map(step).collect::<Vec<_>>());
    assert!((end..end + 6).all(|k| step(k) == 50), "the ordinary rate from P + 65: {:?}", (end..end + 6).map(step).collect::<Vec<_>>());
    let (hit, dmg) = first_hit(&f, end);
    let crosses = (end..f.len()).find(|&k| f[k].hero_attack_ms / 1800 > f[k - 1].hero_attack_ms / 1800).expect("a hit after the end");
    assert_eq!((hit, dmg), (crosses, pair), "the kept swing's hit, entry 0's pair, as its clock crosses a HitSpeed");
    assert!(hit < end + 36, "the swing in flight, not a fresh one: P + {hit}");
}

/// (3) Plant: surge_no_recovery_held.
#[test]
fn with_no_recovery_his_first_normal_pair_is_the_rows_and_comes_no_later() {
    let db = table_17456();
    let pair = 2 * db.scaled(db.index(HERO).expect("the hero form"), LEVEL, 46).expect("a level the hero has");
    let (f16, f17) = (scene(table_16635()), scene(db));
    let end = end_of(&f16);
    let (k16, d16) = first_hit(&f16, end);
    let (k17, d17) = first_hit(&f17, end);
    assert_eq!((d16, d17), (pair, pair), "the row's own pair after the end (16.635 P + {k16}, 17.456 P + {k17})");
    assert!(k17 <= k16, "17.456's first normal pair P + {k17} comes after 16.635's P + {k16}");
}

/// (4) Plant: surge_no_recovery_rooted.
#[test]
fn with_no_recovery_nothing_roots_him() {
    let (root16, root17) = (surge(&table_16635()).root.buff + 1, surge(&table_17456()).root.buff + 1);
    let (f16, f17) = (scene(table_16635()), scene(table_17456()));
    let end = end_of(&f16);
    assert!(f16[end].hero_buffs.contains(&root16), "16.635: not rooted on P + {end} with his target in reach");
    for (k, fr) in f17.iter().enumerate().skip(end).take(20) {
        assert!(!fr.hero_buffs.contains(&root17), "17.456: rooted on P + {k}");
    }
}

/// (5) A name that is none of the key's arms is refused at load.
#[test]
fn an_unknown_arm_of_the_surges_end_is_refused_at_load() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/calibration.json")).expect("the ledger");
    let mut v: serde_json::Value = serde_json::from_str(&text).expect("the ledger is JSON");
    assert_eq!(v["combat"]["SURGE_END_WITHOUT_RECOVERY"]["value"], "swing_dropped");
    v["combat"]["SURGE_END_WITHOUT_RECOVERY"]["value"] = serde_json::Value::from("swing_kept");
    let err = Calib::from_json(&v.to_string()).expect_err("swing_kept loaded");
    assert!(err.contains("SURGE_END_WITHOUT_RECOVERY") && err.contains("no engine implementation"), "{err}");
}
