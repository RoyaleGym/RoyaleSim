//! A SHOT WHOSE ROW SAYS NoDeflect PASSES A DEFLECTING CHAMPION'S AREA (calibration combat.DEFLECT_ROW_BEHAVIOUR;
//! tools/extract_cards.py `no_deflect`, card.rs `CardDef::shot_no_deflect` and `CustomShotDef::no_deflect`, combat.rs
//! `fire` and `step_projectiles`).
//!
//! THE ROWS (projectiles DeflectBehaviour, clients 16.635 and 17.456, identical): ElectroDragonProjectile,
//! ElectroSpiritProjectile, FireSpiritsProjectile, IceSpiritsProjectile and its _EV1, HealSpiritProjectile (the unit the
//! Heal card puts down), SuperArcherChargeArrow, SuperMiniPekkaHit, the Wall Breakers' blasts (the Evo Wall Breakers'
//! runner's too) and the Princess's decoration (PrincessProjectileDeco, her Projectile column) say NoDeflect; her real
//! arrow flies on her CustomFirstProjectile row, PrincessProjectile, which says nothing, as the Musketeer's, the Ice
//! Wizard's and the towers' rows say nothing. The Monk's Deflect area catches an enemy shot at him and sends it back
//! (combat.DEFLECT_CATCH); a NoDeflect shot is neither caught nor sent back: it flies to him, lands on its arrival at
//! 35 % (his ShieldBoostMonk, DamageReduction 65, truncated) and goes on as it would on anyone.
//! Read off the rows, not measured: no capture shows a deflecting Monk against one of these shooters.
//!
//! THE SCENES: the 16.635 and the 17.456 table under their clients' arms (`calib_for_table`), levels 11. Blue's Monk is
//! held on MONK and pressed after LEAD ticks (P the press); his deflect window opens on P + 14 and runs 80 ticks.
//!   * The Electro Dragon: red's, held on ED (3,500 up his lane). Its level-11 shot is 192 (75 on the ladder). Every
//!     ED shot at him from P + 20 to P + 90 flies on after a tick that leaves it inside his 1,500 area, lands on its
//!     arrival for 192 x 35 / 100 = 67, and nothing goes back: the dragon keeps its 1,049.
//!   * The spirits: a red Fire Spirit (215, its splash 2,300) or Ice Spirit (110, 1,500, its Freeze) put down on SPIRIT
//!     on P + 20, 2,500 up his lane; a blue Knight held on KNIGHT, 1,100 behind him. The spirit's splash lands on its
//!     arrival round him: he loses 75 (38), the Knight the whole 215 (110) on the same tick, and the Ice Spirit's Freeze
//!     reaches the Knight.
//!   * The Princess: red's, held on PRINCESS (8,500 up his lane). Her arrow (168, PrincessProjectile) is caught and goes
//!     back at her: he loses 58, she 168. The NoDeflect of her Projectile column does not ride it.
//!   * The save: the Electro Dragon's scene saved with a shot in flight at the deflecting Monk loads to its hash and runs
//!     hash for hash; the loaded battle's shot passes too.
//!
//! On the frozen 15.535 table (no flag carried; its rows set it on the same shots) every shot still turns: the
//! table test states it.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! deflect_rows`):
//!   * `no_deflect_unread` (combat.rs `step_projectiles`: every shot at him caught and sent back, as before):
//!     `an_electro_dragons_shot_passes_a_deflecting_monk_and_nothing_goes_back`,
//!     `a_spirits_splash_lands_round_a_deflecting_monk` and
//!     `a_battle_saved_with_a_no_deflect_shot_in_flight_resumes_hash_for_hash_and_the_shot_passes` red.
//!   * `no_deflect_from_deco` (combat.rs `fire`: the shot takes its card's Projectile-column flag on its
//!     CustomFirstProjectile row too): `a_princesss_arrow_still_turns_on_a_deflecting_monk` red.
//!   * `no_deflect_row_unread` (card.rs: the row's flag dropped at the load):
//!     `the_tables_mark_no_deflect_on_exactly_the_rows_that_name_it` and the three plant-`no_deflect_unread` tests red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const TABLES: [CardTable; 2] = [CardTable::Client160635007Nov03, CardTable::Client172612006];
const DECK: [&str; 8] = ["Monk", "Knight", "ElectroDragon", "FireSpirits", "IceSpirits", "Princess", "Musketeer", "Arrows"];
/// The ticks from the scene's start to the press, at least.
const LEAD: u32 = 30;
/// The deflect's area radius (the Monk's Deflect AEO Radius 1500), SUBTILES.
const AREA: i64 = 1500 * K as i64;
const MONK: (i32, i32) = (9500, 11500);
const ED: (i32, i32) = (9500, 15000);
const SPIRIT: (i32, i32) = (9500, 14000);
const KNIGHT: (i32, i32) = (9500, 10400);
const PRINCESS: (i32, i32) = (9500, 20000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// `table` under its client's arms, levels 11, past the deploy lockout.
fn battle(table: CardTable) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    let calib = calib_for_table(&cfg.cards);
    cfg.set_calib(calib);
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s
}

fn hp(s: &BattleState, id: EntityId) -> i32 {
    s.entity(id).map_or(0, |e| e.hp)
}

fn hold(s: &mut BattleState, units: &[(EntityId, (i32, i32))]) {
    for &(id, at) in units {
        assert!(s.debug_set_pos(id, n(at)), "the scene drifted: a held unit is gone");
    }
}

/// Blue's Monk on MONK with the red `shooter` held on `at`, held through LEAD ticks and pressed: (battle, Monk,
/// shooter, P, the Monk's first loss to the shooter before the press, 0 if none).
fn pressed(table: CardTable, shooter: &str, at: (i32, i32)) -> (BattleState, EntityId, EntityId, u32, i32) {
    let mut s = battle(table);
    let monk = s.scenario_spawn_now(Team::Blue, "Monk", n(MONK), None).expect("the Monk");
    let red = s.scenario_spawn_now(Team::Red, shooter, n(at), None).unwrap_or_else(|e| panic!("{table:?}: the {shooter}: {e:?}"));
    let start = s.tick_count();
    let mut bare = 0;
    while s.tick_count() < start + LEAD || bare == 0 {
        assert!(s.tick_count() < start + 200, "{table:?}: the scene drifted: the {shooter} never hit the Monk");
        hold(&mut s, &[(monk, MONK), (red, at)]);
        let before = hp(&s, monk);
        s.tick();
        if bare == 0 {
            bare = before - hp(&s, monk);
        }
    }
    hold(&mut s, &[(monk, MONK), (red, at)]);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let p = s.tick_count();
    s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: the press: {e:?}"));
    (s, monk, red, p, bare)
}

/// What the ED scene saw from P to P + 90: (the Monk's losses with their ticks, the dragon's lowest hp, whether any shot
/// went back, the points (after a tick they flew on) of the ED shots at him that later landed, each with the tick it
/// landed on).
#[derive(Debug, Default)]
struct EdRun {
    losses: Vec<(u32, i32)>,
    ed_low: i32,
    back: bool,
    flown_inside: usize,
}

fn run_ed(s: &mut BattleState, monk: EntityId, ed: EntityId, p: u32) -> EdRun {
    let mut out = EdRun { ed_low: hp(s, ed), ..EdRun::default() };
    while s.tick_count() < p + 90 {
        hold(s, &[(monk, MONK), (ed, ED)]);
        let before = hp(s, monk);
        s.tick();
        let now = s.tick_count();
        let lost = before - hp(s, monk);
        if lost > 0 {
            out.losses.push((now, lost));
        }
        out.ed_low = out.ed_low.min(hp(s, ed));
        out.back |= s.projectiles().iter().any(|q| q.deflected);
        // A shot at him that flew on after this tick's step while its point stands inside his area.
        if now >= p + 15 {
            out.flown_inside += s.projectiles().iter().filter(|q| q.target == monk && !q.deflected && q.pos.dist2(n(MONK)) < AREA * AREA).count();
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 1. the tables

/// The loaded records whose shot's own row says NoDeflect, sorted.
fn flagged(db: &CardDb) -> Vec<String> {
    let mut v: Vec<String> = db.cards.iter().filter(|c| c.shot_no_deflect).map(|c| c.name.clone()).collect();
    v.sort();
    v.dedup();
    v
}

/// Plant: no_deflect_row_unread.
#[test]
fn the_tables_mark_no_deflect_on_exactly_the_rows_that_name_it() {
    let want = [
        "ElectroDragon",
        "ElectroDragon_EV1",
        "ElectroSpirit",
        "FireSpirits",
        "HealSpirit",
        "IceSpirits",
        "IceSpirits_EV1",
        "Princess",
        "Princess_EV1",
        "SuperArcher",
        "SuperMiniPekka",
        "Wallbreaker_mini",
        "Wallbreakers",
        "Wallbreakers_EV1",
    ];
    for table in TABLES {
        let db = CardDb::load_table(table).expect("the table loads");
        let got = flagged(&db);
        assert_eq!(got, want, "{table:?}: the records whose Projectile row says NoDeflect");
        for name in ["Musketeer", "IceWizard", "Archer", "BabyDragon", "Bowler", "RoyalGiant", "Monk", "Firecracker"] {
            let c = db.get(db.index(name).unwrap_or_else(|| panic!("{table:?}: {name} loads")));
            assert!(!c.shot_no_deflect, "{table:?}: {name}'s row names no NoDeflect");
        }
        // The Princess's real arrow (PrincessProjectile) and the Evo Princess's (Princess_EV1_Projectile) name no flag,
        // where both Projectile columns (the decorations) say NoDeflect.
        for name in ["Princess", "Princess_EV1"] {
            let c = db.get(db.index(name).expect("the Princess loads"));
            let custom = c.custom_first_projectile.unwrap_or_else(|| panic!("{table:?}: {name}'s CustomFirstProjectile"));
            assert!(c.shot_no_deflect && !custom.no_deflect, "{table:?}: {name}: the decoration says NoDeflect, her arrow nothing");
        }
    }
    // The frozen 15.535 table carries no flag: there every shot still turns (a stated gap; its rows set it).
    let db = cards();
    assert!(flagged(&db).is_empty(), "the 15.535 table carries no NoDeflect: {:?}", flagged(&db));
}

// ---------------------------------------------------------------------------
// 2. the Electro Dragon

/// Plants: no_deflect_unread, no_deflect_row_unread.
#[test]
fn an_electro_dragons_shot_passes_a_deflecting_monk_and_nothing_goes_back() {
    for table in TABLES {
        let (mut s, monk, ed, p, bare) = pressed(table, "ElectroDragon", ED);
        assert_eq!(bare, 192, "{table:?}: the level-11 Electro Dragon's shot (75 on the ladder)");
        let full = s.entity(ed).expect("the dragon").max_hp;
        assert_eq!(full, 1049, "{table:?}: the level-11 Electro Dragon's hitpoints");
        let run = run_ed(&mut s, monk, ed, p);
        let inside: Vec<i32> = run.losses.iter().filter(|(t, _)| *t >= p + 20 && *t <= p + 90).map(|(_, l)| *l).collect();
        assert!(inside.len() >= 2, "{table:?}: the scene drifted: {} ED shots landed in the window: {run:?}", inside.len());
        assert!(inside.iter().all(|l| *l == 192 * 35 / 100), "{table:?}: each lands at 35 %, 67: {run:?}");
        assert!(!run.back, "{table:?}: no shot goes back at the dragon: {run:?}");
        assert_eq!(run.ed_low, full, "{table:?}: the dragon loses nothing: {run:?}");
        assert!(run.flown_inside >= 2, "{table:?}: an ED shot flies on inside his 1,500 area, uncaught: {run:?}");
    }
}

// ---------------------------------------------------------------------------
// 3. the spirits

/// Plants: no_deflect_unread, no_deflect_row_unread.
#[test]
fn a_spirits_splash_lands_round_a_deflecting_monk() {
    for table in TABLES {
        for (spirit, dmg) in [("FireSpirits", 215), ("IceSpirits", 110)] {
            let mut s = battle(table);
            let monk = s.scenario_spawn_now(Team::Blue, "Monk", n(MONK), None).expect("the Monk");
            let knight = s.scenario_spawn_now(Team::Blue, "Knight", n(KNIGHT), None).expect("the Knight");
            let held = [(monk, MONK), (knight, KNIGHT)];
            for _ in 0..LEAD {
                hold(&mut s, &held);
                s.tick();
            }
            hold(&mut s, &held);
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            let p = s.tick_count();
            s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("{table:?}: the press: {e:?}"));
            let mut landed: Option<(i32, i32, bool)> = None;
            let mut back = false;
            while s.tick_count() < p + 80 && landed.is_none() {
                if s.tick_count() == p + 20 {
                    s.scenario_spawn_now(Team::Red, spirit, n(SPIRIT), None).unwrap_or_else(|e| panic!("{table:?}: the {spirit}: {e:?}"));
                }
                hold(&mut s, &held);
                let (m, k) = (hp(&s, monk), hp(&s, knight));
                s.tick();
                back |= s.projectiles().iter().any(|q| q.deflected);
                let (dm, dk) = (m - hp(&s, monk), k - hp(&s, knight));
                if dm > 0 || dk > 0 {
                    let names = &s.cards().buff_names;
                    let frozen = s.entity(knight).expect("the Knight").buffs.iter().any(|b| b.id > 0 && b.ms > 0 && names[usize::from(b.id) - 1].contains("Freeze"));
                    landed = Some((dm, dk, frozen));
                }
            }
            let (dm, dk, frozen) = landed.unwrap_or_else(|| panic!("{table:?}: the scene drifted: the {spirit} never landed by P + 80"));
            assert_eq!(dm, dmg * 35 / 100, "{table:?}: the {spirit}'s {dmg} lands on the deflecting Monk at 35 %");
            assert_eq!(dk, dmg, "{table:?}: the {spirit}'s splash reaches the Knight beside him whole, on the same tick");
            assert_eq!(frozen, spirit == "IceSpirits", "{table:?}: the {spirit}'s buff reaches the Knight (the Ice Spirit's Freeze)");
            assert!(!back, "{table:?}: nothing goes back");
        }
    }
}

// ---------------------------------------------------------------------------
// 4. the Princess

/// Her real arrow flies on PrincessProjectile, which names no flag: it is caught and goes back at her, for its whole 168.
/// Plant: no_deflect_from_deco (it takes her decoration's NoDeflect, passes, and nothing goes back).
#[test]
fn a_princesss_arrow_still_turns_on_a_deflecting_monk() {
    for table in TABLES {
        let (mut s, monk, princess, p, bare) = pressed(table, "Princess", PRINCESS);
        assert_eq!(bare, 168, "{table:?}: the level-11 Princess's arrow");
        let full = hp(&s, princess);
        let mut back = false;
        let mut monk_loss = 0;
        while s.tick_count() < p + 90 && hp(&s, princess) == full {
            hold(&mut s, &[(monk, MONK), (princess, PRINCESS)]);
            let before = hp(&s, monk);
            s.tick();
            if s.tick_count() >= p + 14 && monk_loss == 0 {
                monk_loss = before - hp(&s, monk);
            }
            back |= s.projectiles().iter().any(|q| q.deflected && q.target == princess);
        }
        assert!(back, "{table:?}: her arrow goes back at her");
        assert_eq!(monk_loss, 168 * 35 / 100, "{table:?}: it lands on him at 35 %, 58");
        assert_eq!(full - hp(&s, princess), 168, "{table:?}: it lands on her whole");
    }
}

// ---------------------------------------------------------------------------
// 5. the save

/// Plants: no_deflect_unread, no_deflect_row_unread.
#[test]
fn a_battle_saved_with_a_no_deflect_shot_in_flight_resumes_hash_for_hash_and_the_shot_passes() {
    for table in TABLES {
        let (mut s, monk, ed, p, _) = pressed(table, "ElectroDragon", ED);
        // On to the first ED shot at him in flight inside the window.
        while !(s.tick_count() >= p + 15 && s.projectiles().iter().any(|q| q.target == monk && q.no_deflect)) {
            assert!(s.tick_count() < p + 80, "{table:?}: the scene drifted: no ED shot in flight in the window");
            hold(&mut s, &[(monk, MONK), (ed, ED)]);
            s.tick();
        }
        let mut b = BattleState::load(&s.save()).unwrap_or_else(|e| panic!("{table:?}: the save loads: {e}"));
        assert_eq!(b.state_hash(), s.state_hash(), "{table:?}: the loaded battle's hash");
        assert!(b.projectiles().iter().any(|q| q.target == monk && q.no_deflect), "{table:?}: the shot's flag crosses the save");
        let full = hp(&b, ed);
        for t in 0..30 {
            hold(&mut s, &[(monk, MONK), (ed, ED)]);
            hold(&mut b, &[(monk, MONK), (ed, ED)]);
            s.tick();
            b.tick();
            assert_eq!(b.state_hash(), s.state_hash(), "{table:?}: tick {t} after the load");
            assert!(!b.projectiles().iter().any(|q| q.deflected), "{table:?}: the loaded battle sends nothing back (tick {t})");
        }
        assert_eq!(hp(&b, ed), full, "{table:?}: the dragon loses nothing after the load");
    }
}
