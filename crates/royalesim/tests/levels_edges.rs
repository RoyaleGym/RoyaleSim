//! A MIRROR IN A MAX-LEVEL DECK (card.rs `CardGlobals::mirror_cap_to_max_level`, `CardDb::check_copy_levels`; state.rs
//! `resolve_card`, the Mirror arm; calibration match.MIRROR_LEVEL_BEYOND_MAX = ladder_tail), on the 16.635 and the
//! 17.456 table under each client's arms, and the key's old arm, refuse_play, one override away.
//!
//! THE CLIENT'S ROWS (the same in both packs): globals.csv MIRROR_LEVEL_OFFSET 1, MIRROR_EVO_LEVEL_OFFSET 1,
//! MIRROR_CAP_TO_MAX_LEVEL FALSE; rarities.csv's PowerLevelMultiplier runs four entries past every LevelCount (Common:
//! 450, 495, 545, 600 for unified 17 to 20). Client 15.535.29 put a level-16 Mirror's copy of a level-16 Knight down at
//! 17 (3105 = 690 x 450 %), uncapped. The live max-level cards stand at 17 (card.rs `LEVELS_PAST_COUNT`), so a Mirror
//! of a max-level deck copies at 18, on the column's next entry, 495 %. The engine refused that copy (InvalidLevel, its
//! hand slot priced -1): it held the copy to the levels a card is PLAYED at, one past the count.
//!
//! WHAT IS PINNED:
//!   1. both tables carry MIRROR_CAP_TO_MAX_LEVEL FALSE and the four-entry Common tail; the same table saying TRUE, or
//!      not saying, loads without its Mirror, the reason naming the row;
//!   2. a level-17 deck's Mirror after a Knight, a Musketeer (Rare) and a P.E.K.K.A (Epic) resolves to the copy at 18
//!      for the copied card's cost plus 1, the hand prices it so, the play is taken, debits that, and the copy stands at
//!      18 with its base x 495 %: 3415, 1395 and 7271 (the original at 17, x 450 %: 3105, 1269, 6610); 18 is still no
//!      level a card is played at (`check_levels`);
//!   3. a charged Evo Mirror of the same deck puts the Evo Knight down at 18 (MIRROR_EVO_LEVEL_OFFSET 1), 3415;
//!   4. a battle saved with the level-18 copy on the board loads to its hash and runs on hash for hash;
//!   5. the ledger ships ladder_tail, loads refuse_play (the engine through 0.1.68) by override and refuses a name it
//!      has no code for; under refuse_play a level-17 deck's Mirror is refused InvalidLevel, priced -1, its play
//!      refused with nothing debited and no copy put down, and a level-16 deck's Mirror still copies at 17 (3105).
//!
//! PLANTS (named at their cfg sites; proven in the batched plant run):
//!   * `mirror_copy_play_range` (state.rs `resolve_card`): the copy held to a play's levels (`check_levels`), the old
//!     arm whatever the key says: (2), (3) and (4) go red (the copy refused InvalidLevel).
//!   * `mirror_beyond_max_unread` (state.rs `resolve_card`): the key not read, every copy on its ladder's tail: (5)
//!     goes red (refuse_play's level-17 Mirror is taken).
//!   * `mirror_cap_flag_unread` (card.rs, the Mirror's loader): the table's MIRROR_CAP_TO_MAX_LEVEL is not read: (1) goes
//!     red (the Mirror loads on TRUE and without the row).
mod common;

use common::*;
use royalesim::card::{CardDb, CardSource, FORM_EVOLUTION};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, DeployError, MirrorLevelBeyondMax};
use std::collections::BTreeMap;
use royalesim::Team;

const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];
/// A clear point of Blue's own half, and another where the copies go down.
const OWN: (i32, i32) = (9500, 9500);
const OWN2: (i32, i32) = (5500, 10500);

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A Blue deck whose first card is `first` and whose fifth is the Mirror: playing slot 0 brings the Mirror into slot 0.
fn deck(first: &str) -> Vec<String> {
    let rest = ["Archer", "Giant", "Bomber", "Mirror", "Valkyrie", "HogRider", "Minions"];
    std::iter::once(first).chain(rest).map(String::from).collect()
}

/// A battle on `table` under its client's arms, every deck entry at `level` (the Mirror's `mirror_form` 0 or
/// FORM_EVOLUTION), `first` played at OWN from slot 0, the Mirror in slot 0 after it, Blue at 10 elixir.
fn after_playing(table: CardTable, first: &str, level: i32, mirror_form: u8) -> BattleState {
    after_playing_under(table, first, level, mirror_form, None)
}

/// `after_playing` with match.MIRROR_LEVEL_BEYOND_MAX set to `arm` (None: the arm the table's calibration ships).
fn after_playing_under(table: CardTable, first: &str, level: i32, mirror_form: u8, arm: Option<MirrorLevelBeyondMax>) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    let mut calib = calib_for_table(&cfg.cards);
    if let Some(arm) = arm {
        calib.mirror_level_beyond_max = arm;
    }
    cfg.set_calib(calib);
    cfg.decks = [deck(first), deck(first)];
    cfg.forms[0] = vec![0, 0, 0, 0, mirror_form, 0, 0, 0];
    cfg.shuffle_decks = false;
    cfg.card_level = [level, level];
    cfg.tower_level = [16, 16];
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10000);
    s.deploy_slot(Team::Blue, 0, at(OWN)).unwrap_or_else(|e| panic!("{table:?}: play the {first}: {e:?}"));
    s.scenario_set_elixir_milli(Team::Blue, 10000);
    assert_eq!(s.hand(Team::Blue)[0], "Mirror", "{table:?}: the Mirror came up from the queue");
    s
}

fn idx(s: &BattleState, name: &str) -> u16 {
    s.cards().index(name).unwrap_or_else(|| panic!("{name} does not load"))
}

/// Blue's live units of record `name`, as (level, max_hp), in creation order.
fn levels_and_hp(s: &BattleState, name: &str) -> Vec<(i32, i32)> {
    let mut v = find_live(s, Team::Blue, name);
    v.sort_by_key(|e| e.team_seq);
    v.iter().map(|e| (e.level, e.max_hp)).collect()
}

// ---------------------------------------------------------------------------
// 1. the rows

/// Plant: mirror_cap_flag_unread.
#[test]
fn both_tables_leave_the_copy_uncapped_and_a_table_that_caps_it_or_does_not_say_loads_no_mirror() {
    for table in TABLES {
        let db = CardDb::load_table(table).expect("the table loads");
        let g = &db.globals;
        assert_eq!(
            (g.mirror_level_offset, g.mirror_evo_level_offset, g.mirror_cap_to_max_level),
            (Some(1), Some(1), Some(false)),
            "{table:?}: globals.csv MIRROR_LEVEL_OFFSET, MIRROR_EVO_LEVEL_OFFSET, MIRROR_CAP_TO_MAX_LEVEL"
        );
        let common = db.rarity("Common").expect("the Common row");
        assert_eq!((common.level_count, common.tail.clone()), (16, vec![450, 495, 545, 600]), "{table:?}: the Common column past its count");
        assert!(db.index("Mirror").is_some_and(|i| db.get(i).is_mirror()), "{table:?}: the Mirror loads");
        let (text, _) = CardDb::table_text(table).expect("the table's text");
        let base: serde_json::Value = serde_json::from_str(&text).expect("the table parses");
        for (cap, want) in [(Some(true), "MIRROR_CAP_TO_MAX_LEVEL is TRUE"), (None, "needs the table's MIRROR_CAP_TO_MAX_LEVEL")] {
            let mut data = base.clone();
            match cap {
                Some(b) => data["globals"]["MIRROR_CAP_TO_MAX_LEVEL"] = b.into(),
                None => {
                    data["globals"].as_object_mut().unwrap().remove("MIRROR_CAP_TO_MAX_LEVEL");
                }
            }
            let db = CardDb::from_json_str(&data.to_string(), CardSource::DerivedJson).expect("the edited table parses");
            assert!(db.index("Mirror").is_none(), "{table:?}, cap {cap:?}: no Mirror");
            let why = db.rejected.iter().find(|(n, _)| n == "Mirror").map(|(_, w)| w.as_str());
            assert!(why.is_some_and(|w| w.contains(want)), "{table:?}, cap {cap:?}: {why:?}");
        }
    }
}

// ---------------------------------------------------------------------------
// 2. the copy at 18

/// Plant: mirror_copy_play_range.
#[test]
fn a_level_17_decks_mirror_puts_its_copy_down_at_18_on_the_columns_next_entry() {
    // (card, its cost, its level-1 hitpoints, x 450 % at 17, x 495 % at 18): a Common, a Rare and an Epic, each on the
    // Common column these tables give every card's stats. The P.E.K.K.A.'s row is each table's own: 1469 on 16.635, 1520
    // on 17.456 from its 2026-12-10 content (17.456.261210).
    for table in TABLES {
        let pekka = if table == CardTable::Client172612006 { ("Pekka", 7, 1520, 6840, 7524) } else { ("Pekka", 7, 1469, 6610, 7271) };
        for (first, cost, base, at17, at18) in [("Knight", 3, 690, 3105, 3415), ("Musketeer", 4, 282, 1269, 1395), pekka] {
            let mut s = after_playing(table, first, 17, 0);
            let case = format!("{table:?} {first}");
            let card = idx(&s, first);
            assert_eq!(card_stat(&s, first).hitpoints, base, "{case}: the row's hitpoints");
            assert!(s.cards().check_levels(card, 18).is_err(), "{case}: 18 is no level a card is played at");
            let play = s.resolve_play(Team::Blue, 0).unwrap_or_else(|e| panic!("{case}: the copy at 18: {e:?}"));
            assert_eq!((play.in_slot, play.card, play.level, play.cost), (idx(&s, "Mirror"), card, 18, cost + 1), "{case}");
            assert_eq!(s.hand_costs(Team::Blue)[0], cost + 1, "{case}: the hand prices the copy");
            let (before, unit) = s.elixir_raw(Team::Blue);
            s.deploy_slot(Team::Blue, 0, at(OWN2)).unwrap_or_else(|e| panic!("{case}: the Mirror: {e:?}"));
            assert_eq!(before - s.elixir_raw(Team::Blue).0, (cost + 1) as i64 * unit, "{case}: the copy's cost plus the Mirror's");
            run_until(&mut s, 20, |s| find_live(s, Team::Blue, first).len() == 2);
            assert_eq!(levels_and_hp(&s, first), vec![(17, at17), (18, at18)], "{case}: the original at 17, the copy at 18");
        }
    }
}

/// Plant: mirror_copy_play_range.
#[test]
fn a_charged_evo_mirror_of_a_level_17_deck_puts_the_evo_knight_down_at_18() {
    for table in TABLES {
        let mut s = after_playing(table, "Knight", 17, FORM_EVOLUTION);
        s.scenario_set_evo_plays(Team::Blue, "Mirror", 2).expect("the Mirror charged");
        let play = s.resolve_play(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: the evolved copy at 18: {e:?}"));
        assert_eq!((play.card, play.level, play.cost), (idx(&s, "Knight_EV1"), 18, 4), "{table:?}");
        s.deploy_slot(Team::Blue, 0, at(OWN2)).unwrap_or_else(|e| panic!("{table:?}: the charged Mirror: {e:?}"));
        run_until(&mut s, 20, |s| !find_live(s, Team::Blue, "Knight_EV1").is_empty());
        assert_eq!(levels_and_hp(&s, "Knight_EV1"), vec![(18, 3415)], "{table:?}: the Evo Knight at 18, 690 x 495 %");
    }
}

// ---------------------------------------------------------------------------
// 4. the save

/// Plant: mirror_copy_play_range.
#[test]
fn a_battle_saved_with_the_level_18_copy_resumes_hash_for_hash() {
    for table in TABLES {
        let mut s = after_playing(table, "Knight", 17, 0);
        s.deploy_slot(Team::Blue, 0, at(OWN2)).unwrap_or_else(|e| panic!("{table:?}: the Mirror: {e:?}"));
        run_until(&mut s, 20, |s| find_live(s, Team::Blue, "Knight").len() == 2);
        assert_eq!(levels_and_hp(&s, "Knight"), vec![(17, 3105), (18, 3415)], "{table:?}");
        let mut b = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("{table:?}: the save loads: {e}"));
        assert_eq!(b.state_hash(), s.state_hash(), "{table:?}: the loaded battle's hash");
        assert_eq!(levels_and_hp(&b, "Knight"), vec![(17, 3105), (18, 3415)], "{table:?}: the copy crosses the save");
        for t in 0..60 {
            s.tick();
            b.tick();
            assert_eq!(b.state_hash(), s.state_hash(), "{table:?}: tick {t} after the load");
        }
    }
}

// ---------------------------------------------------------------------------
// 5. the old arm, one override away

/// Plant: mirror_beyond_max_unread.
#[test]
fn the_old_refuse_play_arm_loads_by_override_and_refuses_a_level_17_decks_mirror() {
    let key = |arm: &str| BTreeMap::from([("match.MIRROR_LEVEL_BEYOND_MAX".to_string(), format!("\"{arm}\""))]);
    assert_eq!(Calib::shipped().mirror_level_beyond_max, MirrorLevelBeyondMax::LadderTail, "the arm the ledger ships");
    let (old, _) = Calib::shipped_with_overrides(&key("refuse_play")).unwrap_or_else(|e| panic!("refuse_play by override: {e}"));
    assert_eq!(old.mirror_level_beyond_max, MirrorLevelBeyondMax::RefusePlay, "the override reaches the field");
    let why = Calib::shipped_with_overrides(&key("clamp")).map(|_| ()).expect_err("an arm with no code is refused");
    assert!(why.contains("match.MIRROR_LEVEL_BEYOND_MAX.value = clamp has no engine implementation"), "{why}");
    for table in TABLES {
        // Level 17: the copy at 18 is past a play's levels, so the Mirror is refused, priced -1, debits nothing, stays
        // in hand and puts nothing down.
        let mut s = after_playing_under(table, "Knight", 17, 0, Some(old.mirror_level_beyond_max));
        let play = s.resolve_play(Team::Blue, 0);
        assert!(matches!(play, Err(DeployError::InvalidLevel(_))), "{table:?}: level 17 under refuse_play: {play:?}");
        assert_eq!(s.hand_costs(Team::Blue)[0], -1, "{table:?}: no play resolves from the Mirror's slot");
        let before = s.elixir_raw(Team::Blue);
        let out = s.deploy_slot(Team::Blue, 0, at(OWN2));
        assert!(matches!(out, Err(DeployError::InvalidLevel(_))), "{table:?}: the Mirror's play: {out:?}");
        assert_eq!(s.elixir_raw(Team::Blue), before, "{table:?}: a refused Mirror debits nothing");
        assert_eq!(s.hand(Team::Blue)[0], "Mirror", "{table:?}: a refused Mirror stays in hand");
        for _ in 0..40 {
            s.tick();
        }
        assert_eq!(levels_and_hp(&s, "Knight"), vec![(17, 3105)], "{table:?}: the Knight alone, no copy");
        // Level 16: the copy at 17 is a play's level, so both arms put it down (690 x 450 % = 3105).
        let mut s = after_playing_under(table, "Knight", 16, 0, Some(old.mirror_level_beyond_max));
        let play = s.resolve_play(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: level 16 under refuse_play: {e:?}"));
        assert_eq!((play.card, play.level, play.cost), (idx(&s, "Knight"), 17, 4), "{table:?}");
        s.deploy_slot(Team::Blue, 0, at(OWN2)).unwrap_or_else(|e| panic!("{table:?}: the Mirror: {e:?}"));
        run_until(&mut s, 20, |s| find_live(s, Team::Blue, "Knight").len() == 2);
        assert_eq!(levels_and_hp(&s, "Knight"), vec![(16, 2822), (17, 3105)], "{table:?}: the original at 16, the copy at 17");
    }
}
