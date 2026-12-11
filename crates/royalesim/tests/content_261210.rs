//! THE CLIENT'S 2026-12-10 CONTENT (17.456.261210) AS THE ENGINE LOADS IT, on both 17.456 tables (CardTable::
//! Client172612006, cards-172612006.5, and the Season 90 table CardTable::Client172612006Dec07, .3), at level 11.
//!
//! THE ROWS (tests/test_content_261210.py reads them off the files): the P.E.K.K.A. 1520 hitpoints, 339 damage, 5500
//! sight; the Bowler's Speed 60 (the Knight's); the Skeleton King's damage 87; the Little Prince's shot 43; the Golden
//! Knight's damage 72 and dash 144; the Hero Ice Wizard's cube 32 hitpoints, its kill timer 4500 ms, its row's LifeTime
//! 3450 ms, and no slow when its freeze ends; the Evo Cannon's bombs land at their areas' 2050, 1850 and 1950 ms,
//! each dropping its shot 750 ms in through a flight area (tests/evo_cannon_drop.rs runs the barrage); the Evo Battle
//! Ram's follow-up bump (tests/evo_ram_follow_up.rs), the Barbarian King's gated stuns (tests/barbarian_king.rs (5)) and
//! the Evo Cannon's drop modelled, so not listed as keys read without a model.
//! Level 11 is the Common ladder's 256 % (each table's level scaling; the floor of base x 256 / 100). The 16.635
//! default table keeps the figures before the update.
//!
//! WHAT IS PINNED:
//!   1. the headline figures at level 1 and level 11 on both 17.456 tables, and the old ones on the 16.635 table;
//!   2. the Hero Ice Wizard's cube: its kill at 4500 ms, its unit's drain over 3450 ms and 32 hitpoints, its freeze
//!      leaving nothing; on the 16.635 table 5000 ms both, 104 hitpoints and the after-slow;
//!   3. the Evo Cannon's nine bombs on their areas' lives, and the Evo Battle Ram's `follow_up`, the King's
//!      `special_stun` and the Evo Cannon's `drop_ms` off the list of keys the engine reads without modelling.
//!
//! PLANTS (proven in the batched plant run):
//!   * `ice_after_slow_required` -- a freeze that leaves nothing is refused, and the 17.456 Hero Ice Wizard with it:
//!     (2) goes red.
//!   * `ice_cube_drain_from_kill` -- the cube drains over its kill's 4500 ms, not its row's 3450: (2) goes red.
//!   * `ice_cube_one_life_clock` -- the cube is killed on its row's 3450 ms, not its timer's 4500: (2) goes red.
#![allow(unexpected_cfgs)]

use royalesim::card::{AbilityEffect, CardDb, FORM_EVOLUTION, FORM_HERO};
use royalesim::fixed::milli;
use royalesim::state::CardTable;

const LEVEL: i32 = 11;
const TABLES_17456: [CardTable; 2] = [CardTable::Client172612006, CardTable::Client172612006Dec07];

fn table(t: CardTable) -> CardDb {
    CardDb::load_table(t).unwrap_or_else(|e| panic!("{t:?} does not load: {e}"))
}

/// (level-1 base, its level-11 figure) of card `name` on `db`.
fn at(db: &CardDb, name: &str, base: i32) -> (i32, i32) {
    let i = db.index(name).unwrap_or_else(|| panic!("{name} is a card"));
    (base, db.scaled(i, LEVEL, base).unwrap_or_else(|e| panic!("{name} at level {LEVEL}: {e}")))
}

/// (1) The update's figures, as the loaded cards carry them.
#[test]
fn the_17456_tables_load_the_20261210_figures() {
    for t in TABLES_17456 {
        let db = table(t);
        let c = |n: &str| db.get(db.index(n).unwrap_or_else(|| panic!("{t:?}: {n} is a card"))).clone();
        let (pekka, knight, bowler) = (c("Pekka"), c("Knight"), c("Bowler"));
        assert_eq!((pekka.hitpoints, pekka.damage, pekka.sight_range), (1520, 339, milli(5500)), "{t:?}: the P.E.K.K.A.");
        assert_eq!(at(&db, "Pekka", pekka.hitpoints), (1520, 3891), "{t:?}: the P.E.K.K.A.'s hitpoints at 11");
        assert_eq!(at(&db, "Pekka", pekka.damage), (339, 867), "{t:?}: the P.E.K.K.A.'s damage at 11");
        assert_eq!(bowler.speed, knight.speed, "{t:?}: the Bowler walks at the Knight's Speed 60");
        assert_eq!(at(&db, "SkeletonKing", c("SkeletonKing").damage), (87, 222), "{t:?}: the Skeleton King");
        let lp = c("LittlePrince");
        assert!(lp.projectile.is_some(), "{t:?}: the Little Prince shoots");
        assert_eq!(at(&db, "LittlePrince", lp.damage), (43, 110), "{t:?}: the Little Prince's shot");
        let gk = c("GoldenKnight");
        assert_eq!(at(&db, "GoldenKnight", gk.damage), (72, 184), "{t:?}: the Golden Knight");
    }
    let old = table(CardTable::Client160635007Nov03);
    let c = |n: &str| old.get(old.index(n).expect("a card")).clone();
    let (pekka, giant, bowler) = (c("Pekka"), c("Giant"), c("Bowler"));
    assert_eq!((pekka.hitpoints, pekka.damage, pekka.sight_range), (1469, 329, milli(5000)), "16.635: the P.E.K.K.A.");
    assert_eq!(bowler.speed, giant.speed, "16.635: the Bowler walks at the Giant's Speed 45");
    assert_eq!((c("SkeletonKing").damage, c("GoldenKnight").damage, c("LittlePrince").damage), (80, 66, 41), "16.635");
}

/// (2) Plants: ice_after_slow_required, ice_cube_drain_from_kill, ice_cube_one_life_clock.
#[test]
fn the_17456_hero_ice_wizards_cube_dies_at_4500_drains_over_3450_and_leaves_no_slow() {
    let cube_of = |db: &CardDb, what: &str| {
        let base = db.index("IceWizard").expect("the Ice Wizard");
        let form = db.form_card(base, FORM_HERO).unwrap_or_else(|| panic!("{what}: the hero form loads: {:?}", db.rejected_forms));
        match db.get(form).ability.as_ref().map(|a| &a.effect) {
            Some(AbilityEffect::IceCube(d)) => *d,
            other => panic!("{what}: its button is the ice cube: {other:?}"),
        }
    };
    for t in TABLES_17456 {
        let db = table(t);
        let d = cube_of(&db, &format!("{t:?}"));
        let unit = db.get(d.unit);
        assert_eq!((d.life_ms, unit.lifetime_ms, unit.hitpoints), (4500, Some(3450), 32), "{t:?}: the cube's kill, drain and row");
        assert_eq!(db.scaled(d.unit, LEVEL, unit.hitpoints), Ok(81), "{t:?}: the cube's hitpoints at 11");
        assert!(d.after.is_none(), "{t:?}: the freeze leaves no slow: {:?}", d.after);
    }
    let old = table(CardTable::Client160635007Nov03);
    let d = cube_of(&old, "16.635");
    let unit = old.get(d.unit);
    assert_eq!((d.life_ms, unit.lifetime_ms, unit.hitpoints), (5000, Some(5000), 104), "16.635: the cube");
    assert!(d.after.is_some_and(|a| a.time_ms == 2000), "16.635: the freeze leaves its slow for 2000 ms: {:?}", d.after);
}

/// (3) The Evo Cannon's bombs, and none of the update's keys read without a model.
#[test]
fn the_17456_tables_time_the_cannon_bombs_on_their_areas_and_list_the_unmodelled_keys() {
    for t in TABLES_17456 {
        let db = table(t);
        let cannon = db.form_card(db.index("Cannon").expect("the Cannon"), FORM_EVOLUTION).unwrap_or_else(|| panic!("{t:?}: the Evo Cannon loads"));
        let b = db.get(cannon).evo.as_ref().and_then(|e| e.barrage.as_ref()).unwrap_or_else(|| panic!("{t:?}: its barrage"));
        let lives: Vec<i32> = b.bombs.iter().map(|x| x.life_ms).collect();
        assert_eq!(lives, [2050, 1850, 1850, 2050, 2050, 1950, 1850, 1950, 2050], "{t:?}: the bombs' clocks");
        let listed = |rec: &str, key: &str| db.unmodelled.iter().any(|(r, k)| r == rec && k == key);
        assert!(!listed("BattleRam_EV1", "evolutions[].evo_ram.follow_up"), "{t:?}: the ram's follow-up listed: {:?}", db.unmodelled);
        assert!(!db.unmodelled.iter().any(|(_, k)| k.contains("special_stun")), "{t:?}: the King's gated stuns listed: {:?}", db.unmodelled);
        assert!(!db.unmodelled.iter().any(|(_, k)| k.contains("drop_ms")), "{t:?}: the Evo Cannon's drop listed: {:?}", db.unmodelled);
        assert!(b.bombs.iter().all(|x| x.drop.is_some_and(|d| d.drop_ms == 750 && d.drop_ms + d.flight_ms == x.life_ms)), "{t:?}: the drops: {:?}", b.bombs);
    }
    let old = table(CardTable::Client160635007Nov03);
    let cannon = old.form_card(old.index("Cannon").expect("the Cannon"), FORM_EVOLUTION).expect("16.635: the Evo Cannon");
    let lives: Vec<i32> = old.get(cannon).evo.as_ref().and_then(|e| e.barrage.as_ref()).expect("its barrage").bombs.iter().map(|x| x.life_ms).collect();
    assert_eq!(lives, [1300, 1100, 1100, 1300, 1300, 1200, 1100, 1200, 1300], "16.635: the bombs' clocks");
    assert!(!old.unmodelled.iter().any(|(_, k)| k.contains("special_stun") || k.contains("follow_up") || k.contains("drop_ms")), "16.635: {:?}", old.unmodelled);
}
