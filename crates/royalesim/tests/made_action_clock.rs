//! actions.SUB_TICK_DELAY_ROUNDING = client172612006_made_next_tick: on the 17.456 table an object made during the tick
//! counts its delayed actions from the tick after it is made (state.rs `Calib::made_clock_lag`, read by `phase_reap`,
//! `guard_release`, `guard_bind`, `dismount_pass` and combat.rs `step_projectiles`).
//!
//! THE LAW, measured on client 17.456 (parity r115, 42 recorded 17.456 battles). An area made during a tick (a death's,
//! the one a press makes, a thrown spear's) shows its whole LifeDuration on its first frame, where an area a play casts
//! shows its life less a tick; and the delayed actions of a made object act one tick after floor(ms / 50) from the tick
//! it is made:
//!   - the Suspicious Bush, 18 of 18 deaths: its last frame D - 1, its death area's first frame D (1000 of 1000), goblin
//!     B (575 ms, RelativeX +1) first on D + 12 and goblin A (625 ms, RelativeX -1) on D + 13;
//!   - the Little Prince, 43 of 43 presses: the press issued on P, his area's first frame P + 1 (1000 of 1000), the
//!     guard (800 ms) first on P + 18;
//!   - the Evo Elite Barbarians, 5 of 5 spears: the trail's first two areas (150 and 310 ms) on the spear's steps 4
//!     and 7;
//!   - controls, objects a play casts: the Graveyard's Skeletons on the cast tick + floor(delay / 50) (2200 to 8200, 4
//!     casts), the Evo Zap's 50 and 1450 ms areas on the cast tick + 1 and + 29 (4 casts).
//!
//! The 17.456 export shortened each of those made objects' delays by 50 ms (the bush's 675 and 625, the guard's 850, the
//! spear's 200, the Hero Dark Prince mount's blow 500), so the client keeps the 16.635 ticks; floor_from_creation reads
//! the new values a tick early. The arm plays as floor_from_creation on the older tables.
//!
//! THE SCENES, each on the 17.456 table under its own arms (and the 16.635 table for the gate), at level 16:
//!   - a Red bush walking into a Blue princess tower's reach, its death tick D and its goblins' first ticks;
//!   - a Blue Little Prince held on one point, pressed on P, his guard's first tick;
//!   - an evolved Blue Elite Barbarians throwing at a Red Elixir Collector, the spear steps on which its trail's first
//!     two areas are made;
//!   - a Blue Hero Dark Prince pressed on P, the tick its mount's blow is put down (the blow's row, 450 ms, is 16.635's
//!     500 less a tick; not in the recorded set);
//!   - a Blue Graveyard cast, its Skeletons' first ticks.
//!
//! WHAT IS PINNED:
//!   1. the bush: under the candidate goblin B on D + 12 and goblin A on D + 13 (the area born on D + 1); under
//!      floor_from_creation on D + 11 and D + 12 (born on D); on the 16.635 table both arms give D + 12 and D + 13;
//!   2. the guard: under the candidate on P + 18, under floor_from_creation on P + 17; on the 16.635 table P + 18 under
//!      both;
//!   3. the spear: under the candidate its trail's first two areas on steps 4 and 7, under floor_from_creation on 3 and
//!      6; on the 16.635 table 4 and 7 under both;
//!   4. the mount's blow: under the candidate a tick later than under floor_from_creation, on the tick the 16.635 table
//!      gives under both;
//!   5. the Graveyard (a cast) puts its Skeletons down on the same ticks under both arms;
//!   6. the arm reads by its ledger name and the shipped value is unchanged;
//!   7. every table the ledger lists for cards.CARD_TABLE takes the lag under the candidate if and only if it is a
//!      table of the 17.456 client (build 172612006; `CardTable::is_client_17456`), so a later content table of that
//!      client that the predicate leaves out goes red here; the ledger lists exactly two such tables, the 17.456 one and
//!      the Season 90 one;
//!   8. the Season 90 table (cards-172612006-20261207, the same client's rows): the bush's goblins on D + 12 and D + 13
//!      and the guard on P + 18 under the candidate, D + 11 / D + 12 and P + 17 under floor_from_creation, as on the
//!      17.456 table.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! made_action_clock`):
//!   * `made_clock_from_made_tick` -- the candidate counts a made object's delays from the tick it is made, as
//!     floor_from_creation: (1) to (4), (6), (7) and (8) go red, (5) stays green.
//!   * `client17456_season90_table_left_out` -- `CardTable::is_client_17456` leaves the Season 90 table out: (7) and (8)
//!     go red, (1) to (6) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, CardTable, SubTickDelayRounding};
use royalesim::{EntityId, Team};

const SHIPPED: SubTickDelayRounding = SubTickDelayRounding::FloorFromCreation;
const CANDIDATE: SubTickDelayRounding = SubTickDelayRounding::Client172612006MadeNextTick;
const T17: CardTable = CardTable::Client172612006;
const T90: CardTable = CardTable::Client172612006Dec07;
const T16: CardTable = CardTable::Client160635007Nov03;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// `table` under its own arms, actions.SUB_TICK_DELAY_ROUNDING = `arm`, everything at level 16, `deck` for both sides
/// with `forms`.
fn config_for(table: CardTable, arm: SubTickDelayRounding, deck: &[&str], forms: [u8; 8]) -> BattleConfig {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut c = BattleConfig::with_cards(db);
    c.calib = calib;
    assert_eq!(c.calib.card_table, table, "cards.CARD_TABLE names the table");
    c.calib.sub_tick_delay_rounding = arm;
    if !deck.is_empty() {
        let d: Vec<String> = deck.iter().map(|s| s.to_string()).collect();
        c.decks = [d.clone(), d];
        c.forms = [forms.to_vec(), forms.to_vec()];
    }
    c.card_level = [16, 16];
    c.tower_level = [16, 16];
    c
}

// ---------------------------------------------------------------------------
// (1) the Suspicious Bush's death area

/// A Red bush walking at the Blue princess tower on the engine's right: its death tick D, its death area's `born`, and
/// each goblin as (ticks after D, the side of the area's point it stands on in x: +1 or -1), in the order they come.
fn bush(table: CardTable, arm: SubTickDelayRounding) -> (u32, u32, Vec<(u32, i32)>) {
    let mut s = BattleState::new(0, config_for(table, arm, &[], [0; 8]));
    let w = s.arena().width / 2;
    let tp = s.entities().find(|v| v.team == Team::Blue && v.card == "PrincessTower" && v.pos.x >= w).map(|v| v.pos).expect("a tower");
    let b = s.scenario_spawn_now(Team::Red, "SuspiciousBush", Vec2::new(tp.x, tp.y + 5000 * K), None).expect("the bush");
    let mut d0 = None;
    for _ in 0..150 {
        s.tick();
        if s.entity(b).is_none() {
            d0 = Some(s.tick_count() - 1);
            break;
        }
    }
    let d0 = d0.expect("the scene drifted: the bush never died");
    let areas: Vec<(Vec2, u32)> = s
        .spells()
        .iter()
        .filter(|sp| sp.team == Team::Red)
        .filter_map(|sp| match sp.motion {
            SpellMotion::Scheduled { pos, born, .. } => Some((pos, born)),
            _ => None,
        })
        .collect();
    assert_eq!(areas.len(), 1, "one death area after the bush's death");
    let (p, born) = areas[0];
    let (mut seen, mut goblins): (Vec<EntityId>, Vec<(u32, i32)>) = (Vec::new(), Vec::new());
    for k in 1..=16u32 {
        s.tick();
        for e in s.entities().filter(|e| e.team == Team::Red && e.card == "BushGoblin") {
            if !seen.contains(&e.id) {
                seen.push(e.id);
                goblins.push((k, ((e.pos.x - p.x) / K).signum()));
            }
        }
    }
    (d0, born, goblins)
}

/// Plant: made_clock_from_made_tick.
#[test]
fn a_bushs_goblins_come_on_the_death_tick_plus_12_and_13_under_the_candidate() {
    let (d, born, g) = bush(T17, CANDIDATE);
    assert_eq!(born, d + 1, "the death area's clock starts on the tick after the death");
    assert_eq!(g, vec![(12, 1), (13, -1)], "goblin B (575 ms, RelativeX +1) on D + 12, goblin A (625 ms) on D + 13, as the client");
    let (d, born, g) = bush(T17, SHIPPED);
    assert_eq!(born, d, "floor_from_creation: the clock starts on the death tick");
    assert_eq!(g, vec![(11, 1), (12, -1)], "floor_from_creation reads the 17.456 delays a tick early");
    for arm in [SHIPPED, CANDIDATE] {
        let (d, born, g) = bush(T16, arm);
        assert_eq!(born, d, "the 16.635 table: born on the death tick under {arm:?}");
        assert_eq!(g, vec![(12, 1), (13, -1)], "the 16.635 table (625 and 675 ms) under {arm:?}: the same ticks");
    }
}

// ---------------------------------------------------------------------------
// (2) the Little Prince's guard

const LP_DECK: [&str; 8] = ["LittlePrince", "Knight", "Archers", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];

/// A Blue Little Prince held on (14500, 10500), pressed on P (the tick the press is issued on): his guard's first
/// frame, in ticks after P.
fn guard(table: CardTable, arm: SubTickDelayRounding) -> u32 {
    let at = n(14500, 10500);
    let mut s = BattleState::try_new(0, config_for(table, arm, &LP_DECK, [0; 8])).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let lp = s.scenario_spawn_now(Team::Blue, "LittlePrince", at, None).expect("the Little Prince");
    for _ in 0..30 {
        assert!(s.debug_set_pos(lp, at));
        s.tick();
    }
    let p = s.tick_count() - 1;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..40 {
        assert!(s.debug_set_pos(lp, at));
        s.tick();
        if !find_live(&s, Team::Blue, "ChampionGuard").is_empty() {
            return s.tick_count() - 1 - p;
        }
    }
    panic!("no guard came");
}

/// Plant: made_clock_from_made_tick.
#[test]
fn the_guard_comes_on_the_press_plus_18_under_the_candidate() {
    assert_eq!(guard(T17, CANDIDATE), 18, "the 17.456 guard (800 ms) on P + 18, as the client");
    assert_eq!(guard(T17, SHIPPED), 17, "floor_from_creation reads the 800 ms a tick early");
    for arm in [SHIPPED, CANDIDATE] {
        assert_eq!(guard(T16, arm), 18, "the 16.635 table (850 ms) under {arm:?}");
    }
}

// ---------------------------------------------------------------------------
// (3) the Evo Elite Barbarians' spear trail

/// An evolved Blue Elite Barbarians put down on (9000, 8500) with a Red Elixir Collector on (9000, 14500), Blue's
/// princess towers down: the steps of the first spear's flight on which its trail's first and second areas are made.
fn trail(table: CardTable, arm: SubTickDelayRounding) -> (u16, u16) {
    let mut s = BattleState::new(7, config_for(table, arm, &[], [0; 8]));
    past_deploy_lockout(&mut s);
    s.scenario_set_tower_hp(Team::Blue, 1, 0).unwrap();
    s.scenario_set_tower_hp(Team::Blue, 2, 0).unwrap();
    s.scenario_spawn_now(Team::Red, "Elixir Collector", n(9000, 14500), None).expect("the Collector");
    s.spawn_unit(Team::Blue, "AngryBarbarians_EV1", n(9000, 8500), None).expect("the form");
    let mut spear: Option<Option<EntityId>> = None;
    let (mut first, mut second) = (None, None);
    for _ in 0..120 {
        s.tick();
        let found = s.projectiles().iter().find(|p| p.trail.is_some() && !matches!(spear, Some(f) if p.firer != f)).map(|p| (p.firer, p.trail.expect("a trail")));
        if let Some((firer, tr)) = found {
            spear = Some(firer);
            if tr.next >= 1 && first.is_none() {
                first = Some(tr.steps);
            }
            if tr.next >= 2 && second.is_none() {
                second = Some(tr.steps);
                break;
            }
        } else if spear.is_some() {
            break;
        }
    }
    (first.expect("the trail's first area"), second.expect("the trail's second area"))
}

/// Plant: made_clock_from_made_tick.
#[test]
fn the_spears_trail_comes_on_its_steps_4_and_7_under_the_candidate() {
    assert_eq!(trail(T17, CANDIDATE), (4, 7), "the 17.456 trail (150 and 310 ms) on steps 4 and 7, as the client");
    assert_eq!(trail(T17, SHIPPED), (3, 6), "floor_from_creation reads them a tick early");
    for arm in [SHIPPED, CANDIDATE] {
        assert_eq!(trail(T16, arm), (4, 7), "the 16.635 table (200 and 360 ms) under {arm:?}");
    }
}

// ---------------------------------------------------------------------------
// (4) the Hero Dark Prince's mount blow

const DP_DECK: [&str; 8] = ["DarkPrince", "Knight", "Archers", "Giant", "Musketeer", "Minions", "Fireball", "Zap"];

/// A Blue Hero Dark Prince stood up on (14500, 11500) and pressed on P (the tick the press is issued on): the tick after
/// P on which its mount's blow is put down (the mount's deploy projectile in the spell list).
fn blow(table: CardTable, arm: SubTickDelayRounding) -> u32 {
    let at = n(14500, 11500);
    let mut forms = [0u8; 8];
    forms[0] = FORM_HERO;
    let mut s = BattleState::try_new(7, config_for(table, arm, &DP_DECK, forms)).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "DarkPrince", at).expect("the play");
    let mut stood = false;
    for _ in 0..120 {
        s.tick();
        let found = find_live(&s, Team::Blue, "DarkPrince_hero").first().map(|e| (e.id, e.deploying));
        if let Some((id, deploying)) = found {
            assert!(s.debug_set_pos(id, at));
            if !deploying {
                stood = true;
                break;
            }
        }
    }
    assert!(stood, "no hero stood up");
    let mount = s.cards().index("DarkPrinceHero_Mount").expect("the mount row");
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let p = s.tick_count() - 1;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    for _ in 0..30 {
        s.tick();
        if s.spells().iter().any(|sp| sp.team == Team::Blue && sp.card == mount) {
            return s.tick_count() - 1 - p;
        }
    }
    panic!("no blow was put down");
}

/// Plant: made_clock_from_made_tick.
#[test]
fn the_mounts_blow_lands_on_the_16635_tick_under_the_candidate() {
    let old = blow(T16, SHIPPED);
    assert_eq!(blow(T16, CANDIDATE), old, "the 16.635 table (500 ms): the same tick under both arms");
    assert_eq!(blow(T17, CANDIDATE), old, "the 17.456 blow (450 ms) on the 16.635 tick, the shortened row's law");
    assert_eq!(blow(T17, SHIPPED), old - 1, "floor_from_creation reads the 450 ms a tick early");
}

// ---------------------------------------------------------------------------
// (5) the Graveyard: a cast

/// A Blue Graveyard cast on (14500, 22000): each Skeleton's first tick after the cast's.
fn graveyard(arm: SubTickDelayRounding) -> Vec<u32> {
    let mut s = BattleState::new(0, config_for(T17, arm, &[], [0; 8]));
    past_deploy_lockout(&mut s);
    let c = s.tick_count();
    s.spawn_unit(Team::Blue, "Graveyard", n(14500, 22000), None).expect("the cast");
    let mut seen: Vec<EntityId> = Vec::new();
    let mut out = Vec::new();
    for _ in 0..200 {
        s.tick();
        for e in s.entities().filter(|e| e.team == Team::Blue && e.card.contains("Skeleton")) {
            if !seen.contains(&e.id) {
                seen.push(e.id);
                out.push(s.tick_count() - 1 - c);
            }
        }
    }
    out
}

#[test]
fn a_cast_graveyard_keeps_its_ticks_under_the_candidate() {
    let shipped = graveyard(SHIPPED);
    assert!(shipped.len() >= 10, "the scene drifted: {shipped:?}");
    let gaps: Vec<u32> = shipped.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(&gaps[..4], &[10, 12, 10, 12], "2200, 2700, 3300, 3800, 4400 ms: floor(delay / 50) apart: {shipped:?}");
    assert_eq!(graveyard(CANDIDATE), shipped, "a cast's area keeps floor(delay / 50) under the candidate");
}

// ---------------------------------------------------------------------------
// (6) the ledger

#[test]
fn the_arm_reads_by_its_ledger_name_and_the_default_is_unchanged() {
    assert_eq!(SubTickDelayRounding::from_calibration_name("client172612006_made_next_tick"), Some(CANDIDATE));
    assert_eq!(royalesim::state::Calib::shipped().sub_tick_delay_rounding, SHIPPED, "the shipped value is floor_from_creation");
    let o: std::collections::BTreeMap<String, String> =
        [("actions.SUB_TICK_DELAY_ROUNDING".to_string(), "\"client172612006_made_next_tick\"".to_string())].into_iter().collect();
    let (c, _) = royalesim::state::Calib::shipped_with_overrides(&o).expect("the candidate is in the ledger");
    assert_eq!(c.sub_tick_delay_rounding, CANDIDATE);
    assert_eq!(c.made_clock_lag(), 0, "on the shipped table (16.635) the candidate adds nothing");
    let mut c17 = c.clone();
    c17.card_table = T17;
    assert_eq!(c17.made_clock_lag(), 1, "on the 17.456 table it adds a tick");
}

// ---------------------------------------------------------------------------
// (7) every table of the 17.456 client

#[test]
fn every_table_of_the_17456_client_takes_the_lag() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/calibration.json")).expect("the ledger");
    let v: serde_json::Value = serde_json::from_str(&text).expect("the ledger is JSON");
    let names: Vec<&str> = v["cards"]["CARD_TABLE"]["candidates"]
        .as_array()
        .expect("cards.CARD_TABLE lists its tables")
        .iter()
        .map(|n| n.as_str().expect("a table name"))
        .collect();
    let mut c = royalesim::state::Calib::shipped();
    c.sub_tick_delay_rounding = CANDIDATE;
    let mut of_17456 = 0;
    for name in names {
        let table = CardTable::from_calibration_name(name).unwrap_or_else(|| panic!("{name}: the ledger's table loads"));
        // The 17.456 client's tables are build 172612006's: its first table and any later content table of it.
        let want = name.starts_with("client172612006");
        assert_eq!(table.is_client_17456(), want, "{name}: CardTable::is_client_17456");
        c.card_table = table;
        assert_eq!(c.made_clock_lag(), u32::from(want), "{name}: the candidate's lag");
        of_17456 += usize::from(want);
    }
    // Vacuity: the ledger lists both tables of the 17.456 client, its first one and the Season 90 one.
    assert_eq!(of_17456, 2, "the 17.456 client's two tables in cards.CARD_TABLE's candidates");
}

// ---------------------------------------------------------------------------
// (8) the Season 90 table

/// Plants: made_clock_from_made_tick, client17456_season90_table_left_out.
#[test]
fn on_the_season_90_table_the_bush_and_the_guard_keep_the_16635_ticks_under_the_candidate() {
    assert_eq!(T90.calibration_name(), "client172612006_20261207");
    let (d, born, g) = bush(T90, CANDIDATE);
    assert_eq!(born, d + 1, "the Season 90 table: the death area's clock starts on the tick after the death");
    assert_eq!(g, vec![(12, 1), (13, -1)], "the Season 90 table: goblin B on D + 12, goblin A on D + 13");
    let (d, born, g) = bush(T90, SHIPPED);
    assert_eq!(born, d, "the Season 90 table, floor_from_creation: born on the death tick");
    assert_eq!(g, vec![(11, 1), (12, -1)], "the Season 90 table, floor_from_creation: a tick early");
    assert_eq!(guard(T90, CANDIDATE), 18, "the Season 90 guard (800 ms) on P + 18");
    assert_eq!(guard(T90, SHIPPED), 17, "the Season 90 guard under floor_from_creation on P + 17");
}
