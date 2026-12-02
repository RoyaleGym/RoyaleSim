//! THE ARMS THE ENGINE NO LONGER RUNS ARE REFUSED, BY NAME, ON BOTH WAYS IN (removed_arms.rs; state.rs `pick`,
//! `load_with`'s `snapshot_error`). The engine models client 16.635 alone: the older clients' arms are gone, and a battle
//! that names one is refused with an error that names the key, the arm, the release that removed it and the value that
//! remains, never run on another value in its place.
//!
//! WHAT IS PINNED, on charge.CHARGED_HIT_TIMING = first_attack_pass_no_windup (removed; client16402_after_a_charged_step
//! remains):
//!   1. a calibration override naming the arm is refused, the error naming all four;
//!   2. a saved battle whose calibration carries the arm's variant is refused at load, the error naming all four and
//!      ending with the remedy a save has (`SAVE_ADVICE`); and (2b) one saved before a removed arm's key was saved (its
//!      field missing, the old default) likewise;
//!   3. the tables: every row of every removal (`REMOVALS`) names a ledger key, its remaining value is the ledger's shipped
//!      value, its arm is not one of the key's candidates, and no (key, arm) is listed twice;
//!   4. a later release's row says its own release: spawner.ABILITY_BOMB_FUSE = client15535_tick_after_fuse (removed in
//!      RoyaleSim 0.1.65; client16402_two_ticks_after_fuse remains) is refused naming that release, from an override, from
//!      a save carrying its variant and from a save made before the key was saved (its field missing, the old default).
//!
//! PLANTS: none. (1), (2) and (4) fail as serde's or the loader's plain error without the tables.
mod common;

use common::*;
use royalesim::removed_arms::{refusal, ARMS_REMOVED_IN, ARMS_REMOVED_IN_0_1_65, REMOVALS, REMOVED_ARMS, SAVE_ADVICE};
use royalesim::state::{BattleState, Calib};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "charge.CHARGED_HIT_TIMING";
const ARM: &str = "first_attack_pass_no_windup";
const VARIANT: &str = "FirstAttackPassNoWindup";
const REMAINING: &str = "client16402_after_a_charged_step";

fn names_all_four(e: &str) {
    for want in [KEY, ARM, ARMS_REMOVED_IN, REMAINING] {
        assert!(e.contains(want), "the refusal does not name {want:?}: {e}");
    }
}

/// (1)
#[test]
fn an_override_naming_a_removed_arm_is_refused_by_name() {
    let o: BTreeMap<String, String> = [(KEY.to_string(), format!("\"{ARM}\""))].into_iter().collect();
    let e = Calib::shipped_with_overrides(&o).expect_err("an override naming a removed arm loaded");
    names_all_four(&e);
    assert_eq!(refusal(KEY, ARM).as_deref().map(|r| e.contains(r)), Some(true), "the override's error is not the table's: {e}");
    // the value that remains loads
    let o: BTreeMap<String, String> = [(KEY.to_string(), format!("\"{REMAINING}\""))].into_iter().collect();
    Calib::shipped_with_overrides(&o).unwrap_or_else(|e| panic!("the remaining value does not load: {e}"));
}

/// (2)
#[test]
fn a_saved_battle_carrying_a_removed_arm_is_refused_by_name() {
    let mut s = BattleState::try_new(7, config()).expect("the battle");
    for _ in 0..5 {
        s.tick();
    }
    let blob = s.save();
    BattleState::load(&blob).unwrap_or_else(|e| panic!("the battle's own save does not load: {e}"));
    let mut v: serde_json::Value = serde_json::from_slice(&blob).expect("a save is JSON");
    let field = v["calib"].get_mut("charged_hit_timing").expect("the save carries charge.CHARGED_HIT_TIMING's field");
    assert!(field.is_string(), "the field is not a variant name: {field}");
    *field = serde_json::Value::String(VARIANT.to_string());
    let e = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect_err("a save carrying a removed arm loaded");
    names_all_four(&e);
    assert!(e.ends_with(SAVE_ADVICE), "a save's refusal does not end with the save's remedy: {e}");
}

/// (2b) a save made before collision.GUARD_PRESS_CONTACT was saved (the field missing: such a battle ran `pushed`, the
/// field's old default, since removed) is refused naming the key, that arm and the release.
#[test]
fn a_save_made_before_a_removed_arms_key_was_saved_is_refused_by_name() {
    let mut s = BattleState::try_new(7, config()).expect("the battle");
    s.tick();
    let mut v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a save is JSON");
    assert!(v["calib"].as_object_mut().expect("the calib").remove("guard_press_contact").is_some(), "the save has no guard_press_contact");
    let e = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect_err("a save missing a removed arm's field loaded");
    for want in ["collision.GUARD_PRESS_CONTACT", "pushed", ARMS_REMOVED_IN, "client16402_unpushed_attacking"] {
        assert!(e.contains(want), "the refusal does not name {want:?}: {e}");
    }
    assert!(e.ends_with(SAVE_ADVICE), "a save's refusal does not end with the save's remedy: {e}");
}

/// (3)
#[test]
fn every_removed_arm_names_a_ledger_key_and_its_shipped_value() {
    let ledger: serde_json::Value = serde_json::from_str(royalesim::py::EMBEDDED_CALIBRATION_JSON).expect("the ledger");
    assert!(REMOVALS[0].arms.len() == REMOVED_ARMS.len() && REMOVALS[0].release == ARMS_REMOVED_IN, "the first removal is 0.1.62's");
    let rows: Vec<_> = REMOVALS.iter().flat_map(|g| g.arms.iter()).collect();
    assert!(rows.len() > REMOVED_ARMS.len(), "no later removal is listed");
    let mut seen = BTreeSet::new();
    for r in rows.iter().copied() {
        assert!(seen.insert((r.key, r.arm)), "{} = {} is listed twice", r.key, r.arm);
        let (sec, key) = r.key.split_once('.').expect("section.KEY");
        let entry = ledger.get(sec).and_then(|s| s.get(key)).unwrap_or_else(|| panic!("{} is not a ledger key", r.key));
        assert_eq!(entry["value"].as_str(), Some(r.remaining), "{}: the remaining value is not the shipped one", r.key);
        assert_ne!(r.arm, r.remaining, "{}: the shipped value is listed as removed", r.key);
    }
    // every removed arm has left its key's candidates (the engine no longer implements it)
    for r in rows.iter().copied() {
        let (sec, key) = r.key.split_once('.').expect("section.KEY");
        let cands = ledger[sec][key]["candidates"].as_array().expect("candidates");
        assert!(cands.iter().all(|c| c.as_str() != Some(r.arm)), "{}: the removed arm {} is still a candidate", r.key, r.arm);
    }
}

/// (4)
#[test]
fn an_arm_removed_in_a_later_release_is_refused_naming_that_release() {
    const KEY65: &str = "spawner.ABILITY_BOMB_FUSE";
    const ARM65: &str = "client15535_tick_after_fuse";
    const REMAINING65: &str = "client16402_two_ticks_after_fuse";
    let names_all_four = |e: &str| {
        for want in [KEY65, ARM65, ARMS_REMOVED_IN_0_1_65, REMAINING65] {
            assert!(e.contains(want), "the refusal does not name {want:?}: {e}");
        }
        assert!(!e.contains(ARMS_REMOVED_IN), "the refusal names the older release: {e}");
    };
    let o: BTreeMap<String, String> = [(KEY65.to_string(), format!("\"{ARM65}\""))].into_iter().collect();
    names_all_four(&Calib::shipped_with_overrides(&o).expect_err("an override naming the removed arm loaded"));
    let o: BTreeMap<String, String> = [(KEY65.to_string(), format!("\"{REMAINING65}\""))].into_iter().collect();
    Calib::shipped_with_overrides(&o).unwrap_or_else(|e| panic!("the remaining value does not load: {e}"));
    let mut s = BattleState::try_new(7, config()).expect("the battle");
    s.tick();
    let v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a save is JSON");
    let mut carried = v.clone();
    carried["calib"]["ability_bomb_fuse"] = serde_json::Value::String("Client15535TickAfterFuse".to_string());
    names_all_four(&BattleState::load(&serde_json::to_vec(&carried).unwrap()).expect_err("a save carrying the removed arm loaded"));
    let mut missing = v;
    assert!(missing["calib"].as_object_mut().expect("the calib").remove("ability_bomb_fuse").is_some(), "the save has no ability_bomb_fuse");
    let e = BattleState::load(&serde_json::to_vec(&missing).unwrap()).expect_err("a save missing the removed arm's field loaded");
    names_all_four(&e);
    assert!(e.contains("saved before"), "{e}");
}
