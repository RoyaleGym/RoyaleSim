//! charge.RAM_RECOIL_RUN_UP = client172612006_recoil_steps_count: an Evo Battle Ram's own recoil builds its run-up (state.rs
//! `charge_pass`, `ram_recoil_walks`, `ram_pass`; `RamState::recoil_hit`).
//!
//! THE LAW, measured on client 17.456 (3 of 3 recorded rams that hit uncharged): a recoil step made while the ram is out of
//! its attack adds step x 1000 / 300 to the run-up, 10,000 the charge; the hit's own tick, and after a hit that killed its
//! target the five ticks after it, are in the attack and add nothing; the recoil's standing tick and its step back neither
//! add nor clear. One recorded ram broke a Tesla with 11 walking steps of run-up (2,200), left its recoil at 60 a tick,
//! walked 31 ticks and stepped 120 on the 32nd: 2,200 + 1,748 + 31 x 200 = 10,148, where 30 steps give 9,948.
//!
//! THE SCENE (tests/recoil_route.rs's, on the 17.456 table): the ram walks up the left lane at a red Elixir Collector, its
//! run-up written back to a chosen value before every tick, so it hits uncharged with exactly that run-up; from the hit on
//! nothing is written. The Collector lives, or stands at 50 hitpoints and dies of the hit.
//!
//! WHAT IS PINNED:
//!   1. the target lives: the run-up tick by tick through the recoil (5,413 in all from the hit + 1), unmoved by the standing
//!      tick and the step back, the walk's 200 a tick after it;
//!   2. the target dies: nothing to the hit + 5, 1,748 from the hit + 6; then 31 steps at 60 from a run-up of 2,200, and 30
//!      from 2,400, so 30 is not enough for the first;
//!   3. a run-up of 4,800 at the hit comes out of the recoil charged; under held the ram leaves it at 60;
//!   4. held adds nothing in the recoil, and its save carries no mark; the mark of the new arm is hashed, and a battle saved
//!      in the recoil plays on as the unsaved one;
//!   5. both 17.456 setups name the arm.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test ram_recoil_run_up`):
//!   * `ram_recoil_run_up_held` -- the new arm still holds the run-up through the recoil: (1), (2) and (3) go red.
//!   * `client17456_measured_arms_dropped` (client_arms.rs `client_overrides`) -- (5) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{isqrt, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, RamRecoilRunUp};
use royalesim::{EntityId, Team};

const NEW: RamRecoilRunUp = RamRecoilRunUp::Client172612006RecoilStepsCount;
const OLD: RamRecoilRunUp = RamRecoilRunUp::Held;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// One tick from the hit's on: the length of the ram's step (native), its run-up and whether it is charged after the tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    step: i64,
    run_up: i32,
    charged: bool,
}

/// The scene on its first frame with the ram: the battle, the ram and the Collector.
fn scene(arm: RamRecoilRunUp) -> (BattleState, EntityId, EntityId) {
    let mut calib = calib_17456();
    calib.ram_recoil_run_up = arm;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.set_calib(calib);
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.scenario_set_tower_hp(Team::Blue, 1, 0).expect("no blue left princess");
    s.scenario_set_tower_hp(Team::Blue, 2, 0).expect("no blue right princess");
    s.scenario_spawn_now(Team::Red, "Elixir Collector", n(3500, 20500), None).expect("the Collector");
    s.spawn_unit(Team::Blue, "BattleRam_EV1", n(3500, 12500), None).expect("the form");
    s.tick();
    let ram = find_live(&s, Team::Blue, "BattleRam_EV1")[0].id;
    let col = find_live(&s, Team::Red, "Elixir Collector")[0].id;
    (s, ram, col)
}

/// The battle on the frame before the ram's hit, the ram and the Collector: the hit lands on the next tick with a run-up of
/// `run_up`. `kill`: the Collector stands at 50 hitpoints. The scene is played twice, first to find the hit's tick.
fn before_the_hit(arm: RamRecoilRunUp, run_up: i32, kill: bool) -> (BattleState, EntityId, EntityId) {
    let write = |s: &mut BattleState, ram: EntityId, col: EntityId| {
        let top = s.entity(ram).expect("the ram lives").max_hp;
        assert!(s.debug_set_charge(ram, run_up, false) && s.debug_set_hp(ram, top));
        if kill {
            assert!(s.debug_set_hp(col, 50));
        }
    };
    let (mut s, ram, col) = scene(arm);
    let mut before = 0;
    loop {
        write(&mut s, ram, col);
        s.tick();
        if s.entity(ram).expect("the ram lives").push_active {
            break;
        }
        before += 1;
        assert!(before < 260, "the scene drifted: the ram never hit the Collector");
    }
    let (mut s, ram, col) = scene(arm);
    for _ in 0..before {
        write(&mut s, ram, col);
        s.tick();
    }
    write(&mut s, ram, col);
    (s, ram, col)
}

/// `ticks` ticks from the hit's own, the ram's hitpoints topped up.
fn rows(s: &mut BattleState, ram: EntityId, ticks: usize) -> Vec<Row> {
    let top = s.entity(ram).expect("the ram").max_hp;
    (0..ticks)
        .map(|_| {
            assert!(s.debug_set_hp(ram, top));
            let from = s.entity(ram).expect("the ram").pos;
            s.tick();
            let e = s.entity(ram).expect("the ram lives");
            let (dx, dy) = (i64::from((e.pos.x - from.x) / K), i64::from((e.pos.y - from.y) / K));
            Row { step: isqrt(dx * dx + dy * dy), run_up: e.charge_progress, charged: e.charged }
        })
        .collect()
}

/// The recoil after the hit's tick: 11 steps, the standing tick and the step back.
const RECOIL: usize = 13;

/// (1) Plant: ram_recoil_run_up_held.
#[test]
fn with_its_target_alive_every_step_after_the_hits_tick_counts() {
    let (mut s, ram, col) = before_the_hit(NEW, 0, false);
    let r = rows(&mut s, ram, RECOIL + 2);
    assert!(s.entity(col).is_some(), "precondition: the Collector outlives the hit");
    let got: Vec<i32> = r.iter().map(|q| q.run_up).collect();
    // 250, 250, 225, 200, 175, 150, 125, 100, 75, 50 and 25, each x 1000 / 300; then the standing tick and the step back.
    let want = [0, 833, 1666, 2416, 3082, 3665, 4165, 4581, 4914, 5164, 5330, 5413, 5413, 5413, 5613];
    assert_eq!(got, want, "the run-up from the hit's tick on: {r:?}");
    assert!(r.iter().all(|q| !q.charged), "{r:?}");
    assert!((55..=65).contains(&r[RECOIL + 1].step), "precondition: it walks after the step back: {r:?}");
}

/// The steps at walking speed between the recoil and the first charged one, after a hit that killed its target.
fn walk_after_a_kill(arm: RamRecoilRunUp, run_up: i32) -> (Vec<Row>, usize) {
    let (mut s, ram, col) = before_the_hit(arm, run_up, true);
    let r = rows(&mut s, ram, RECOIL + 60);
    assert!(s.entity(col).is_none(), "precondition: the Collector dies of the hit");
    let first = r.iter().enumerate().skip(RECOIL + 1).find(|(_, q)| q.step >= 110).map(|(k, _)| k).unwrap_or_else(|| panic!("it never charges: {r:?}"));
    let walked = first - (RECOIL + 1);
    assert!(r[RECOIL + 1..first].iter().all(|q| (55..=65).contains(&q.step)), "precondition: it walks without a stop: {r:?}");
    (r, walked)
}

/// (2) Plant: ram_recoil_run_up_held.
#[test]
fn after_a_kill_the_steps_count_from_the_sixth_tick_and_31_walking_steps_charge_it() {
    let (r, walked) = walk_after_a_kill(NEW, 2200);
    let got: Vec<i32> = r[..=RECOIL].iter().map(|q| q.run_up).collect();
    let want = [2200, 2200, 2200, 2200, 2200, 2200, 2700, 3116, 3449, 3699, 3865, 3948, 3948, 3948];
    assert_eq!(got, want, "the run-up from the hit's tick on: {r:?}");
    assert_eq!(r[RECOIL + 30].run_up, 9948, "30 steps are not enough: {r:?}");
    assert!(!r[RECOIL + 30].charged && r[RECOIL + 31].charged, "the 31st step completes it: {r:?}");
    assert_eq!(walked, 31, "{r:?}");
    assert_eq!(walk_after_a_kill(NEW, 2400).1, 30, "a walking step more before the hit, one less after it");
}

/// (3) Plant: ram_recoil_run_up_held.
#[test]
fn a_ram_that_hits_after_24_walking_steps_leaves_its_recoil_charged() {
    let leaves = |arm| {
        let (mut s, ram, _) = before_the_hit(arm, 4800, false);
        let r = rows(&mut s, ram, RECOIL + 2);
        (r[RECOIL].charged, r[RECOIL + 1].step)
    };
    let (charged, step) = leaves(NEW);
    assert!(charged && step >= 110, "4,800 + 5,413: charged out of the recoil, its first step {step}");
    let (charged, step) = leaves(OLD);
    assert!(!charged && (55..=65).contains(&step), "held: uncharged, its first step {step}");
}

/// (4)
#[test]
fn held_adds_nothing_and_the_mark_is_saved_and_hashed() {
    let mark = |s: &BattleState| -> serde_json::Value {
        let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
        v["evo"]["rams"][0]["recoil_hit"].clone()
    };
    let (mut s, ram, _) = before_the_hit(OLD, 2200, true);
    let r = rows(&mut s, ram, RECOIL);
    assert!(r.iter().all(|q| q.run_up == 2200), "held: {r:?}");
    let (mut s, ram, _) = before_the_hit(OLD, 2200, true);
    rows(&mut s, ram, 3);
    assert!(mark(&s).is_null(), "held leaves no mark: {}", mark(&s));

    let (mut s, ram, _) = before_the_hit(NEW, 2200, true);
    let hit = s.tick_count();
    rows(&mut s, ram, 3);
    assert_eq!(mark(&s)[0], hit, "the hit's tick: {}", mark(&s));
    assert!(edit_is_hashed(&s, |v| v["evo"]["rams"][0]["recoil_hit"][0] = (hit + 1).into()), "the mark is not hashed");
    let mut loaded = BattleState::load(&s.save()).expect("the save loads");
    let (a, b) = (rows(&mut s, ram, RECOIL + 40), rows(&mut loaded, ram, RECOIL + 40));
    assert_eq!(a, b, "the loaded battle plays on as the unsaved one");
    assert_eq!(s.state_hash(), loaded.state_hash());
    assert!(mark(&s).is_null(), "the mark goes with the attack: {}", mark(&s));
}

/// (5) Plant: client17456_measured_arms_dropped.
#[test]
fn both_17456_setups_name_the_arm_and_the_ledger_ships_held() {
    assert_eq!(RamRecoilRunUp::from_calibration_name("client172612006_recoil_steps_count"), Some(NEW));
    assert_eq!(RamRecoilRunUp::from_calibration_name("held"), Some(OLD));
    assert_eq!(Calib::shipped().ram_recoil_run_up, OLD);
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.ram_recoil_run_up, NEW);
    }
}
