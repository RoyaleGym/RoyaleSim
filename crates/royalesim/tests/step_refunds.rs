//! THE PRESSES GIVEN BACK, REPORTED (state.rs `fire_scheduled`, `BattleState::refunds_run`; py.rs
//! `Battle.step_refunds`), on the 16.635 table and on the 17.456 one under its client's arms (tests/common
//! `calib_for_table`), at level 11.
//!
//! A hero dead after its button's press and before the effect gets the press's elixir back at the top of the Status
//! phase of the tick after its death (measured on client 15.535.29, tests/hero_forms.rs S6). That is AFTER the tick's
//! regeneration (the Upkeep phase) and BEFORE its collector payouts (`mana_pass`, in the Move phase). The report names
//! each such refund on its tick: the team, the hero's record (the card whose button it was) and the press's cost.
//!
//! THE CHECKS, each on both tables:
//!   1. `a_press_whose_hero_dies_first_is_reported_on_its_refund_tick`: a Hero Musketeer pressed 2 ticks before a
//!      Rocket kills her: nothing is reported on the ticks before her death or on the death tick itself; on the next
//!      tick exactly [Refund { Blue, Musketeer_hero, 3 }], and Blue's raw elixir that tick rises by exactly one tick's
//!      regeneration plus 3 elixir; nothing on the ten ticks after, and no turret;
//!   2. `a_press_that_takes_effect_reports_nothing`: the same press on a hero who lives puts her turret down and
//!      reports nothing on any tick;
//!   3. `a_refund_fills_the_bar_before_the_collectors_payout`: Blue's Elixir Collector is due to pay on the refund
//!      tick, with Blue's bar 2 elixir short of the cap at the top of it. The refund comes first and fills the bar, so
//!      the payout is HELD (economy.PRODUCTION_AT_CAP: the timer stands at 0); a payout paid before the refund would
//!      have reloaded the timer;
//!   4. `the_card_rides_in_the_save_unhashed_and_a_save_without_it_still_names_the_hero`: a save taken between the
//!      press and the death carries the press's card, not hashed (an edit of it loads); with the field taken out, as
//!      RoyaleSim 0.1.70 saved the press, the refund names the hero's record from her slot; a card past the table is
//!      refused as inconsistent.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! step_refunds`):
//!   * `refunds_unreported` -- the elixir comes back and nothing reports it: (1), (3) and (4) go red, (2) stays green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::state::{BattleConfig, BattleState, CardTable, Refund};
use royalesim::{EntityId, Team};

const DECK: [&str; 8] = ["Musketeer", "Knight", "Archer", "Giant", "Valkyrie", "HogRider", "Fireball", "Zap"];
const LEVEL: i32 = 11;
const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];

/// DECK against DECK on `table`, Blue's Musketeer its hero form, at the end of the opening lockout, both sides at 10
/// elixir, Blue's princess towers down so no tower of Blue's reaches the scenes.
fn battle(table: CardTable) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    let deck: Vec<String> = DECK.iter().map(|n| n.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("{table:?}: the decks do not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.scenario_set_tower_hp(Team::Blue, 1, 0).unwrap();
    s.scenario_set_tower_hp(Team::Blue, 2, 0).unwrap();
    s
}

/// The Hero Musketeer played at (9, 8) and deployed, with her id.
fn deployed_hero(table: CardTable) -> (BattleState, EntityId) {
    let mut s = battle(table);
    s.deploy(Team::Blue, "Musketeer", t(900, 800)).expect("the play");
    s.tick();
    let hid = find_live(&s, Team::Blue, "Musketeer_hero")[0].id;
    run_until(&mut s, 40, |s| s.entity(hid).is_some_and(|e| e.deploy_ms == 0));
    assert_eq!(s.entity(hid).map(|e| e.deploy_ms), Some(0), "{table:?}: she never deployed");
    (s, hid)
}

/// The ticks until `id` is gone, read on a copy of `s`.
fn ticks_until_gone(s: &BattleState, id: EntityId) -> u32 {
    let mut probe = BattleState::load(&s.save()).unwrap();
    for k in 1..=300u32 {
        probe.tick();
        if probe.entity(id).is_none() {
            return k;
        }
    }
    panic!("the scene drifted: it never died");
}

/// A Red Rocket cast on the deployed hero, and the battle stepped to 2 ticks before it kills her, Blue at 5 elixir:
/// the battle, the hero, the ticks left to her death (3: gone after the third tick from here).
fn rocket_on_hero(table: CardTable) -> (BattleState, EntityId) {
    let (mut s, hid) = deployed_hero(table);
    let at = s.entity(hid).unwrap().pos;
    s.spawn_unit(Team::Red, "Rocket", at, None).expect("the Rocket");
    let dies = ticks_until_gone(&s, hid);
    assert!(dies > 3, "{table:?}: the Rocket is too quick for the scene ({dies})");
    for _ in 0..dies - 3 {
        s.tick();
    }
    s.scenario_set_elixir_milli(Team::Blue, 5000);
    (s, hid)
}

/// 1. The refund is reported on the tick after the death, alone, and is the elixir that tick brings over its regen.
#[test]
fn a_press_whose_hero_dies_first_is_reported_on_its_refund_tick() {
    for table in TABLES {
        let (mut s, hid) = rocket_on_hero(table);
        let form = s.cards().index("Musketeer_hero").expect("the hero form loads");
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let unit = s.elixir_raw(Team::Blue).1;
        let mut raw = vec![s.elixir_raw(Team::Blue).0];
        let mut reports: Vec<Vec<Refund>> = Vec::new();
        for _ in 0..3 {
            s.tick();
            raw.push(s.elixir_raw(Team::Blue).0);
            reports.push(s.refunds_run().to_vec());
        }
        assert!(s.entity(hid).is_none(), "{table:?}: she dies on the third tick after the press");
        assert!(reports.iter().all(Vec::is_empty), "{table:?}: a refund reported before the tick after her death: {reports:?}");
        s.tick();
        raw.push(s.elixir_raw(Team::Blue).0);
        assert_eq!(s.refunds_run(), &[Refund { team: Team::Blue, card: form, cost: 3 }], "{table:?}: the refund's report");
        let regen = raw[3] - raw[2];
        assert_eq!(raw[2] - raw[1], regen, "{table:?}: one tick's regen is another's: {raw:?}");
        assert_eq!(raw[4] - raw[3], regen + 3 * unit, "{table:?}: the refund tick brings its regen and 3 elixir: {raw:?}");
        for k in 0..10 {
            s.tick();
            assert!(s.refunds_run().is_empty(), "{table:?}: a refund reported again {k} ticks on: {:?}", s.refunds_run());
            assert!(find_live(&s, Team::Blue, "MusketeerTurret").is_empty(), "{table:?}: a turret after all");
        }
    }
}

/// 2. A press that takes effect is no refund.
#[test]
fn a_press_that_takes_effect_reports_nothing() {
    for table in TABLES {
        let (mut s, _) = deployed_hero(table);
        s.press_ability_button(Team::Blue, 0).expect("the press");
        let mut turret = false;
        for k in 0..40 {
            s.tick();
            assert!(s.refunds_run().is_empty(), "{table:?}: tick {k} after a press that took effect reported {:?}", s.refunds_run());
            turret |= !find_live(&s, Team::Blue, "MusketeerTurret").is_empty();
        }
        assert!(turret, "{table:?}: the scene drifted: her turret never came");
    }
}

/// 3. The refund comes before the tick's collector payout: with the bar 2 short of the cap at the top of the refund
///    tick, the 3 back fills it, and a Collector due that tick holds its payout (its timer at 0) instead of paying.
///    The hero is put down 1 hp short of dead and Zapped on her first frame, so her death tick is fixed (she does not
///    walk while she deploys), and the scene is timed to the Collector's payout.
#[test]
fn a_refund_fills_the_bar_before_the_collectors_payout() {
    for table in TABLES {
        let mut s = battle(table);
        s.spawn_unit(Team::Blue, "Elixir Collector", t(300, 500), None).expect("the Collector");
        s.tick();
        let cid = find_live(&s, Team::Blue, "Elixir Collector")[0].id;
        // From here, the ticks to the Collector's first payout (its running timer reloads; the timer is 0 until its
        // deploy end loads it), Blue's bar held low so nothing is held.
        let pays_on = {
            let mut probe = BattleState::load(&s.save()).unwrap();
            let mut k = 0u32;
            loop {
                k += 1;
                let before = probe.mana_timer(cid).expect("the Collector stands");
                probe.scenario_set_elixir_milli(Team::Blue, 2000);
                probe.tick();
                if before > 0 && probe.mana_timer(cid).expect("the Collector stands") > before {
                    break k;
                }
                assert!(k < 500, "{table:?}: the Collector never paid");
            }
        };
        // The hero's scene: played, on her first frame pressed, set to 1 hp and Zapped; she dies `d` ticks on.
        let scene = |s: &mut BattleState| -> EntityId {
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            s.deploy(Team::Blue, "Musketeer", t(900, 800)).expect("the play");
            s.tick();
            let hid = find_live(s, Team::Blue, "Musketeer_hero")[0].id;
            assert!(s.entity(hid).unwrap().deploy_ms > 0, "she is deploying");
            s.press_ability_button(Team::Blue, 0).expect("a press on her first frame is taken");
            assert!(s.debug_set_hp(hid, 1));
            let at = s.entity(hid).unwrap().pos;
            s.spawn_unit(Team::Red, "Zap", at, None).expect("the Zap");
            hid
        };
        let d = {
            let mut probe = BattleState::load(&s.save()).unwrap();
            let hid = scene(&mut probe);
            ticks_until_gone(&probe, hid)
        };
        // w ticks, the play's tick, then d to her death: the refund on w + 1 + d + 1 = pays_on.
        assert!(pays_on > d + 2, "{table:?}: the Collector pays ({pays_on}) before the scene can end ({d})");
        for _ in 0..pays_on - d - 2 {
            s.scenario_set_elixir_milli(Team::Blue, 2000);
            s.tick();
        }
        let hid = scene(&mut s);
        for _ in 0..d {
            s.tick();
            assert!(s.refunds_run().is_empty(), "{table:?}: a refund before her death");
        }
        assert!(s.entity(hid).is_none(), "{table:?}: she is not dead {d} ticks on");
        let timer = s.mana_timer(cid).expect("the Collector stands");
        assert!(timer > 0 && timer <= 50, "{table:?}: the Collector is not due on the refund tick (timer {timer})");
        // The top of the refund tick: 8 elixir, so its regen leaves the bar under the cap and the 3 back fills it.
        let (unit, cap) = (s.elixir_raw(Team::Blue).1, i64::from(s.config().calib.max_mana) * s.elixir_raw(Team::Blue).1);
        s.scenario_set_elixir_milli(Team::Blue, 8000);
        let low = s.elixir_raw(Team::Blue).0;
        s.tick();
        let form = s.cards().index("Musketeer_hero").expect("the hero form loads");
        assert_eq!(s.refunds_run(), &[Refund { team: Team::Blue, card: form, cost: 3 }], "{table:?}: the refund");
        assert!(low + 3 * unit > cap, "{table:?}: 8 elixir and the 3 back do not reach the cap");
        assert_eq!(s.elixir_raw(Team::Blue).0, cap, "{table:?}: 8 + regen + 3 fills the bar");
        assert_eq!(s.mana_timer(cid), Some(0), "{table:?}: the payout due on the refund tick met a full bar and is held");
    }
}

/// The pending press's entry in a save, as JSON.
fn ability_entry(v: &mut serde_json::Value) -> &mut serde_json::Value {
    v["scheduled"]
        .as_array_mut()
        .expect("the save's scheduled list")
        .iter_mut()
        .find_map(|e| e["action"].get_mut("Ability"))
        .expect("the pending press is saved")
}

/// 4. The card a press names rides in the save, not hashed; a save without it (0.1.70's) still names the hero.
#[test]
fn the_card_rides_in_the_save_unhashed_and_a_save_without_it_still_names_the_hero() {
    for table in TABLES {
        let (mut s, _) = rocket_on_hero(table);
        let form = s.cards().index("Musketeer_hero").expect("the hero form loads");
        s.press_ability_button(Team::Blue, 0).expect("the press");
        s.tick();
        let saved: serde_json::Value = serde_json::from_slice(&s.save()).unwrap();
        let mut probe = saved.clone();
        assert_eq!(ability_entry(&mut probe)["card"].as_u64(), Some(u64::from(form)), "{table:?}: the press saves the hero's record");
        assert!(!edit_is_hashed(&s, |v| ability_entry(v)["card"] = serde_json::Value::from(0)), "{table:?}: the card is hashed");
        // The save without the field, as 0.1.70 wrote it: the refund names the hero's record from her slot.
        let mut old = saved.clone();
        assert!(ability_entry(&mut old).as_object_mut().unwrap().remove("card").is_some());
        let mut back = BattleState::load(&serde_json::to_vec(&old).unwrap()).unwrap_or_else(|e| panic!("{table:?}: 0.1.70's shape does not load: {e}"));
        let mut fresh = BattleState::load(&serde_json::to_vec(&saved).unwrap()).unwrap();
        let mut got = (Vec::new(), Vec::new());
        for _ in 0..4 {
            back.tick();
            fresh.tick();
            got.0.extend(back.refunds_run().iter().copied());
            got.1.extend(fresh.refunds_run().iter().copied());
            assert_eq!(back.state_hash(), fresh.state_hash(), "{table:?}: the two saves play apart");
        }
        let want = vec![Refund { team: Team::Blue, card: form, cost: 3 }];
        assert_eq!(got, (want.clone(), want), "{table:?}: both saves report the one refund, naming the hero");
        // A card past the table is refused as inconsistent.
        let mut bad = saved.clone();
        ability_entry(&mut bad)["card"] = serde_json::Value::from(u64::from(u16::MAX) - 1);
        let Err(err) = BattleState::load(&serde_json::to_vec(&bad).unwrap()) else { panic!("{table:?}: a card past the table loads") };
        assert!(err.contains("inconsistent"), "{table:?}: refused for another reason: {err}");
    }
}
