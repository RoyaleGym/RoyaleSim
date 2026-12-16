//! THE EVO ARCHER QUEEN (the 17.456 client's Season 90 table alone; tools/extract_cards.py `squad_block`; card.rs
//! `SquadCloakDef`, `squad_member_of`; state.rs `press_ability_button`, `fire_ability`, `evo_created`,
//! `ScheduledAction::OwnBuff`), on calibration `client_arms("17.456-20261207")` (common::calib_17456_20261207) at level
//! 11, and THE EVOLVED CHAMPION'S SLOT (globals EVO_CHAMPION_SLOT_TRANSFORM_ENABLED; state.rs `BattleState::try_new`).
//!
//! Read off the table and measured on recordings of client 17.456 (49 plays, 81 presses): the group's run and her cloak's
//! tick (combat.SQUAD_CLOAK_TRIGGER), the members' deploy stagger (formation.MEMBER_DELAY_LIST), a Ranger's cast a tick after
//! hers (status.SQUAD_MEMBER_CAST = client172612006_next_tick), which Ranger stands where (formation.EXPLICIT_OFFSETS_FRAME =
//! client172612006_left_lane_x_mirror_both_seats). Not measured: the slot rule (match.EVO_CHAMPION_SLOT). Pinned here:
//!   1. the Season 90 table loads the form: her button (1 elixir, CastTime 933, TriggerDelay 50, the squad's cloak), her
//!      two Rangers as one record (119 hitpoints and 41 damage at level 1; a free button, CastTime 933, TriggerDelay
//!      200, KeepCurrentTarget, its cloak), the table's offsets, the stagger 100, the slot global; the 17.456 and 16.635
//!      tables load none of it and refuse an Archer Queen marked form 1;
//!   2. an evolved Archer Queen entry plays the base card, then the squad (her DarkElixirCost 1), then the base again;
//!      the squad's hitpoints at level 11 are 1000 / 304 / 304, and the Rangers leave their deploys 2 and 4 ticks after
//!      her;
//!   3. her Rangers come down 1.6 tiles behind her, 1.2 tiles to each side, and the first, whose deploy ends first, on the
//!      arena's outer side in either lane for either side (the shipped side-1 arm: Blue's on her right in both lanes);
//!   4. her press (row k = P + k, P the cast's first frame, as tests/archer_queen_cape.rs): 1 elixir; her column is the
//!      base cape's (progress 0 through her cast, 1040 on P + 18, 140 a tick through P + 73, 50 from P + 74); each
//!      Ranger, free at the run, plays P as an ordinary tick, is held P + 1 .. P + 17 and keeps its target; her cloak lands
//!      on P + 4, theirs on P + 5, and no enemy targets one of the three while hers is on (her P + 4 .. P + 73, a Ranger a
//!      tick later); a cloaked Ranger attacks at 2.8 times its rate; a second press is refused, the charge spent. Under the
//!      shipped press_path a Ranger's whole press is a tick earlier. Pressed on her first frame, while all three deploy: each
//!      Ranger casts from its own
//!      first free tick (2 and 4 ticks after her) and is cloaked 4 ticks after its cast's first frame, as she is;
//!   5. a Ranger dead before the run takes no cloak while the other does; her death after the run leaves both Rangers
//!      cloaked and fighting;
//!   6. a Clone copies a Ranger as a Ranger and her as the base Archer Queen;
//!   7. a battle saved with the squad on the board and her cloak due restores to the same hashes;
//!   8. the deck rule: beside an evolved champion one more evolution, hero or champion is taken, two are refused naming
//!      the global; a deck without one is unchanged, and a table whose global is false checks nothing.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_archer_queen`):
//!   - squad_block_unread -> 1 red (the form is refused, so 2 to 7 are red too);
//!   - squad_members_uncloaked -> 4 and 5 red (the Rangers stay targetable);
//!   - squad_cloak_trigger_whole_ticks -> 4 red (the cloaks land on P + 5);
//!   - member_delay_list_unread -> 1 and 2 red (all three deploys end on one tick);
//!   - squad_member_cloned_as_queen -> 6 red (a cloned Ranger comes out as an Archer Queen);
//!   - squad_button_base_ability -> 4 red (the press reads the base card's TriggerDelay 200: the group runs on P + 3);
//!   - squad_member_cast_next_tick -> 4 red, both tests (a Ranger's cast a tick after a run that found it free, and
//!     every Ranger's cloak 3 ticks after its cast's first frame);
//!   - squad_member_casts_on_the_run -> 4 red (a free Ranger still casts from the run's tick);
//!   - explicit_mirror_side1_only -> 3 red (Blue's first Ranger on her right in the left lane);
//!   - evo_champion_slot_unchecked -> 8 red (the refused decks are taken);
//!   - evo_champion_slot_ungated -> 8 red (the table whose global is false refuses them).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, CardDb, CardSource, EMBEDDED_CARDS_172612006_20261207_JSON, FORM_EVOLUTION};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable, DeployError, ExplicitOffsetsFrame, SquadMemberCast};
use royalesim::{EntityId, Team};

const LEVEL: i32 = 11;
const QUEEN: &str = "ArcherQueen_EV1";
const RANGER: &str = "ArcherQueen_EV1_Ranger";

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn table() -> CardDb {
    CardDb::load_table(CardTable::Client172612006Dec07).unwrap_or_else(|e| panic!("the Season 90 table does not load: {e}"))
}

/// A config on `db` under its own client's arms (common::calib_for_table), both sides at level 11.
fn config_on(db: CardDb, blue: &[&str], forms: &[u8], red: &[&str]) -> BattleConfig {
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.decks = [blue.iter().map(|s| s.to_string()).collect(), red.iter().map(|s| s.to_string()).collect()];
    cfg.forms = [forms.to_vec(), Vec::new()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    cfg
}

/// Blue's deck: four cards, so each is in hand from the start and back in its slot after its play.
const BLUE: [&str; 4] = ["ArcherQueen", "Knight", "Clone", "Musketeer"];
const RED: [&str; 8] = ["Knight", "Musketeer", "Archers", "Giant", "Fireball", "Arrows", "Minions", "Zap"];

/// A battle on the Season 90 table, Blue's Archer Queen marked evolved, past the opening lockout.
fn battle() -> BattleState {
    battle_with(|_| {})
}

/// `battle` with `edit` laid over its config.
fn battle_with(edit: impl FnOnce(&mut BattleConfig)) -> BattleState {
    let mut cfg = config_on(table(), &BLUE, &[1, 0, 0, 0], &RED);
    edit(&mut cfg);
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"));
    past_deploy_lockout(&mut s);
    s
}

fn idx(db: &CardDb, name: &str) -> u16 {
    db.index(name).unwrap_or_else(|| panic!("{name} does not load"))
}

/// (1) Plants: squad_block_unread, member_delay_list_unread.
#[test]
fn the_season_90_table_loads_the_evo_archer_queen_and_no_other_table_does() {
    let db = table();
    assert!(db.rejected_evolutions.iter().all(|(n, _)| n != QUEEN), "the form is refused: {:?}", db.rejected_evolutions);
    let base = idx(&db, "ArcherQueen");
    let form = db.form_card(base, FORM_EVOLUTION).expect("the Season 90 table loads the Evo Archer Queen");
    let f = db.get(form);
    assert_eq!((f.name.as_str(), f.elixir, f.rarity.as_str()), (QUEEN, 5, "Champion"));
    assert_eq!(f.evo.as_ref().map(|e| (e.base, e.cycles, e.cloned_as)), Some((base, 1, Some(base))), "DarkElixirCost 1, ClonedVersion ArcherQueen");
    let ranger = idx(&db, RANGER);
    let members: Vec<(u16, i32, i32)> = f.summon_members.as_ref().expect("her play's members").iter().map(|m| (m.unit, m.offset_x, m.offset_y)).collect();
    assert_eq!(members, vec![(form, 0, 0), (ranger, -1200, 1600), (ranger, 1200, 1600)], "the Queen and two of one Ranger, the table's offsets");
    assert!(f.summon_offsets_x_mirrored, "CharactersOffsetsXMirrored");
    assert_eq!(f.formation.summon_deploy_delay_ms, 100, "SummonCharactersDelayList [0, 100, 200]: a stagger of 100");
    // Her button.
    let a = f.ability.as_ref().expect("her button");
    assert_eq!((a.cost, a.cast_ms, a.trigger_ms, a.keep_target), (1, 933, 50, false));
    let AbilityEffect::SquadCloak(sq) = &a.effect else { panic!("her button is not the squad's cloak: {:?}", a.effect) };
    assert_eq!((sq.member, sq.run_delay_ms, sq.buff_delay_ms, sq.delivered_delay_ms, sq.buff.time_ms), (ranger, 0, 200, 200, 3500));
    let cloak = &db.buffs[sq.buff.buff as usize];
    let AbilityEffect::SelfBuff { buff: cape } = db.get(base).ability.as_ref().expect("the base cape").effect else { panic!("the base Queen's cape") };
    assert!(cloak.invisible && *cloak == db.buffs[cape.buff as usize], "her cloak is the base cape's numbers: {cloak:?}");
    assert!(db.is_champion(form) && db.is_champion(base));
    // Her Rangers: one record, its own row's stats and its own free button.
    let r = db.get(ranger);
    assert!(r.summon_only && r.evo.as_ref().is_some_and(|e| e.cloned_as.is_none()), "a summon-only member that a Clone copies as itself");
    assert_eq!((r.rarity.as_str(), r.hitpoints, r.damage, r.projectile.is_some()), ("Common", 119, 41, true));
    let ra = r.ability.as_ref().expect("the Ranger's button");
    assert_eq!((ra.cost, ra.cast_ms, ra.trigger_ms, ra.keep_target), (0, 933, 200, true));
    let AbilityEffect::SelfBuff { buff } = ra.effect else { panic!("the Ranger's button is not its cloak: {:?}", ra.effect) };
    assert!(db.buffs[buff.buff as usize].invisible && buff.time_ms == 3500, "the Ranger's cloak");
    assert_eq!((db.squad_of(form), db.squad_of(ranger), db.squad_of(base)), (Some(form), Some(form), None));
    assert_eq!(db.globals.evo_champion_slot_transform, Some(true), "the table's EVO_CHAMPION_SLOT_TRANSFORM_ENABLED");
    // No other table loads her, nor the global.
    for t in [CardTable::Client172612006, CardTable::Client160635007Nov03] {
        let other = CardDb::load_table(t).expect("the table");
        let b = idx(&other, "ArcherQueen");
        assert_eq!(other.form_card(b, FORM_EVOLUTION), None, "{t:?} loads an Evo Archer Queen");
        assert!(other.index(QUEEN).is_none() && other.index(RANGER).is_none(), "{t:?} loads her records");
        assert_eq!(other.globals.evo_champion_slot_transform, None, "{t:?} carries the slot global");
        assert!(other.cards.iter().all(|c| !matches!(c.ability.as_ref().map(|a| &a.effect), Some(AbilityEffect::SquadCloak(_)))));
    }
}

/// (1) The 17.456 and 16.635 tables refuse an Archer Queen marked form 1.
#[test]
fn the_older_tables_refuse_an_archer_queen_marked_evolved() {
    for t in [CardTable::Client172612006, CardTable::Client160635007Nov03] {
        let cfg = config_on(CardDb::load_table(t).expect("the table"), &BLUE, &[1, 0, 0, 0], &RED);
        let e = BattleState::try_new(7, cfg).expect_err("an Archer Queen marked evolved");
        assert!(e.contains("ArcherQueen has no evolution that loads"), "{t:?}: {e}");
    }
}

/// The Blue units new since `before`, by card name, sorted.
fn new_units(s: &BattleState, before: &[EntityId]) -> Vec<(String, EntityId)> {
    let mut out: Vec<(String, EntityId)> = s.entities().filter(|e| e.team == Team::Blue && !before.contains(&e.id)).map(|e| (e.card.to_string(), e.id)).collect();
    out.sort();
    out
}

/// (2) Plants: squad_block_unread, member_delay_list_unread.
#[test]
fn an_evolved_archer_queen_plays_the_base_card_then_her_squad() {
    let mut s = battle();
    s.scenario_set_evo_plays(Team::Blue, "ArcherQueen", 0).expect("an evolved entry");
    assert_eq!(s.evo_counters(Team::Blue)[0].cycles, 1, "her DarkElixirCost");
    let mut spot = 0;
    let mut play = |s: &mut BattleState| -> Vec<(String, EntityId)> {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        spot += 1;
        s.deploy(Team::Blue, "ArcherQueen", n([3500, 9000, 14500][spot % 3], 9500)).expect("the play");
        s.tick();
        let new = new_units(s, &before);
        tick_until_refilled(s, Team::Blue);
        new
    };
    let names = |v: &[(String, EntityId)]| v.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>();
    let first = play(&mut s);
    assert_eq!(names(&first), ["ArcherQueen"], "the first play is the base card");
    let squad = play(&mut s);
    assert_eq!(names(&squad), [QUEEN, RANGER, RANGER], "the second play is her squad");
    assert_eq!(names(&play(&mut s)), ["ArcherQueen"], "the third is the base card again");
    let hp: Vec<i32> = squad.iter().map(|(_, id)| s.entity(*id).expect("alive").max_hp).collect();
    assert_eq!(hp, [1000, 304, 304], "391 and 119 at level 11 (256 %)");
    // Each one's deploy end, in frames from its creation: hers the base Queen's, the Rangers' 2 and 4 later.
    let base = deploy_ends(1, 0);
    let evo = deploy_ends(2, 1);
    assert_eq!(base.len(), 1, "{base:?}");
    let (q, mut r) = (evo[0], evo[1..].to_vec());
    r.sort();
    assert_eq!((q, r[0] - q, r[1] - q), (base[0], 2, 4), "her deploy the base Queen's, the Rangers 100 and 200 ms after: {evo:?}, the base {base:?}");
}

/// A play of Blue's Archer Queen with `plays` basic plays counted (`expect` units: 1 the base, 2 the squad): the frame each
/// unit it put down leaves its deploy, counted from the frame it appears, hers first.
fn deploy_ends(expect: usize, plays: u8) -> Vec<i32> {
    let mut s = battle();
    s.scenario_set_evo_plays(Team::Blue, "ArcherQueen", plays).expect("an evolved entry");
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "ArcherQueen", n(7500, 9500)).expect("the play");
    s.tick();
    let mut units = new_units(&s, &before);
    assert_eq!(units.len(), if expect == 1 { 1 } else { 3 }, "{units:?}");
    units.sort_by_key(|(c, _)| c != "ArcherQueen" && c != QUEEN);
    let mut ends = vec![None; units.len()];
    for k in 0..60 {
        for (j, (_, id)) in units.iter().enumerate() {
            if ends[j].is_none() && !s.entity(*id).expect("alive").deploying {
                ends[j] = Some(k);
            }
        }
        s.tick();
    }
    ends.into_iter().map(|e| e.expect("every unit leaves its deploy")).collect()
}

/// (3) Plant: explicit_mirror_side1_only. The first Ranger's side of her, in the arena's x, per owner and lane.
#[test]
fn her_first_ranger_comes_down_on_the_outer_side_in_either_lane_for_either_side() {
    let first = |s: &BattleState, team: Team, tap: (i32, i32)| {
        let m = s.formation_preview(team, QUEEN, n(tap.0, tap.1)).expect("the squad's formation");
        let (q, a, b) = (m[0].1, m[1].1, m[2].1);
        assert_eq!((m[1].2, m[2].2), (1100, 1200), "the first Ranger's deploy ends first");
        assert_eq!((a.x - q.x, a.y), (q.x - b.x, b.y), "one to each side");
        assert_eq!((a.y - q.y) / K, if team == Team::Blue { -1600 } else { 1600 }, "behind her");
        (a.x - q.x) / K
    };
    let s = battle();
    // The recorded taps' columns: side 0 and side 1, the arena's left and right.
    let outer = [(Team::Blue, (4500, 9500), -1200), (Team::Blue, (12500, 5500), 1200), (Team::Red, (5500, 20500), -1200), (Team::Red, (13500, 21500), 1200)];
    for (team, tap, want) in outer {
        assert_eq!(first(&s, team, tap), want, "{team:?} at {tap:?}");
    }
    // The shipped arm mirrors side 1 alone: Blue's first Ranger stands on the inner side of the left lane.
    let s = battle_with(|c| c.calib.explicit_offsets_frame = ExplicitOffsetsFrame::OwnerFrameNegatedSide1LeftLaneXMirror);
    let old: Vec<i32> = outer.iter().map(|(team, tap, _)| first(&s, *team, *tap)).collect();
    assert_eq!(old, [1200, 1200, -1200, 1200], "the side-1 arm");
}

/// (3)
#[test]
fn her_rangers_come_down_behind_her_to_each_side() {
    let s = battle();
    for tap in [(5500, 9500), (12500, 9500), (3500, 12500)] {
        let m = s.formation_preview(Team::Blue, QUEEN, n(tap.0, tap.1)).expect("the squad's formation");
        let names: Vec<&str> = m.iter().map(|(c, _, _)| c.as_str()).collect();
        assert_eq!(names, [QUEEN, RANGER, RANGER]);
        let q = m[0].1;
        let mut rel: Vec<(i32, i32)> = m[1..].iter().map(|(_, p, _)| ((p.x - q.x) / K, (p.y - q.y) / K)).collect();
        rel.sort();
        assert_eq!(rel, [(-1200, -1600), (1200, -1600)], "Blue's Rangers 1.6 tiles behind her, 1.2 to each side (tap {tap:?})");
        // Each member's deploy timer: its DeployTime 1000 and its place's stagger (formation.MEMBER_DELAY_LIST).
        let deploys: Vec<i32> = m.iter().map(|(_, _, d)| *d).collect();
        assert_eq!(deploys, [1000, 1100, 1200], "the delay list [0, 100, 200] on DeployTime 1000 (tap {tap:?})");
    }
}

/// The squad put down by the spawner at `at` and run until all three stand deployed: (her, the two Rangers).
fn squad(s: &mut BattleState, team: Team, at: (i32, i32)) -> (EntityId, [EntityId; 2]) {
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.spawn_unit(team, QUEEN, n(at.0, at.1), None).expect("the squad");
    for _ in 0..60 {
        s.tick();
        let new: Vec<_> = s.entities().filter(|e| e.team == team && !before.contains(&e.id)).map(|e| (e.card.to_string(), e.id, e.deploying)).collect();
        if new.len() == 3 && new.iter().all(|(_, _, d)| !d) {
            let q = new.iter().find(|(c, _, _)| c == QUEEN).expect("her").1;
            let r: Vec<EntityId> = new.iter().filter(|(c, _, _)| c == RANGER).map(|(_, id, _)| *id).collect();
            assert_eq!(r.len(), 2, "{new:?}");
            return (q, [r[0], r[1]]);
        }
    }
    panic!("the squad never stood");
}

/// One frame of a squad unit from the press: its attack progress, its stun (the cast's hold), its target, whether any
/// live enemy targets it, whether it carries an Invisible buff (its cloak), and whether it still deploys.
#[derive(Clone, Copy, Debug)]
struct Row {
    attack_ms: i32,
    stun_ms: i32,
    target: Option<EntityId>,
    held: bool,
    alive: bool,
    cloaked: bool,
    deploying: bool,
}

fn row(s: &BattleState, id: EntityId) -> Row {
    let held = s.entities().any(|e| e.team == Team::Red && e.target == Some(id));
    match s.entity(id) {
        Some(v) => {
            let cloaked = v.buffs.iter().any(|b| b.id > 0 && b.ms > 0 && s.cards().buffs[(b.id - 1) as usize].invisible);
            Row { attack_ms: v.attack_ms, stun_ms: v.stun_ms, target: v.target, held, alive: true, cloaked, deploying: v.deploying }
        }
        None => Row { attack_ms: 0, stun_ms: 0, target: None, held: false, alive: false, cloaked: false, deploying: false },
    }
}

/// The first row of `rows` that `f` holds on.
fn first(rows: &[Row], f: impl Fn(&Row) -> bool) -> Option<usize> {
    rows.iter().position(f)
}

/// The press scene: Blue's squad at (3500, 12500), Red's Knight and Musketeer walking at it, both kept alive (topped up
/// each frame). `before_press` edits the battle once both enemies hold one of the squad, the press follows; `each` runs
/// on every frame after the press, before its tick. Returns (the battle, her, the Rangers, the enemies, the Rangers'
/// targets before the press, the rows per unit: her, Ranger 0, Ranger 1).
#[allow(clippy::type_complexity)]
fn press_scene(
    before_press: impl FnOnce(&mut BattleState, EntityId, [EntityId; 2]),
    each: impl FnMut(usize, &mut BattleState, EntityId, [EntityId; 2]),
) -> (BattleState, EntityId, [EntityId; 2], [Option<EntityId>; 2], [Vec<Row>; 3]) {
    press_scene_in(battle(), before_press, each)
}

/// `press_scene` in the battle `s`.
#[allow(clippy::type_complexity)]
fn press_scene_in(
    mut s: BattleState,
    before_press: impl FnOnce(&mut BattleState, EntityId, [EntityId; 2]),
    mut each: impl FnMut(usize, &mut BattleState, EntityId, [EntityId; 2]),
) -> (BattleState, EntityId, [EntityId; 2], [Option<EntityId>; 2], [Vec<Row>; 3]) {
    let (q, r) = squad(&mut s, Team::Blue, (3500, 12500));
    let k = s.scenario_spawn_now(Team::Red, "Knight", n(3500, 16000), None).expect("the Knight");
    let m = s.scenario_spawn_now(Team::Red, "Musketeer", n(3500, 18000), None).expect("the Musketeer");
    let mine = [q, r[0], r[1]];
    let mut waited = 0;
    while ![k, m].iter().all(|e| s.entity(*e).is_some_and(|v| v.target.is_some_and(|t| mine.contains(&t)))) {
        for e in [k, m] {
            let top = s.entity(e).expect("held alive").max_hp;
            s.debug_set_hp(e, top);
        }
        s.tick();
        waited += 1;
        assert!(waited < 200, "both enemies take one of the squad as their target");
    }
    // The Rangers' first targets: an enemy each, held through the run.
    let mut waited = 0;
    while !r.iter().all(|x| s.entity(*x).is_some_and(|v| v.target.is_some())) {
        s.tick();
        waited += 1;
        assert!(waited < 100, "both Rangers take a target");
    }
    before_press(&mut s, q, r);
    let targets = [s.entity(r[0]).and_then(|v| v.target), s.entity(r[1]).and_then(|v| v.target)];
    let b = s.ability_buttons(Team::Blue);
    assert_eq!(b.len(), 1, "one button: the Archer Queen's");
    assert!(b[0].champion && b[0].available && b[0].hero == Some(q), "her button, charged, on her: {:?}", b[0]);
    s.scenario_set_elixir_milli(Team::Blue, 5_000);
    s.press_ability_button(Team::Blue, 0).expect("the press is taken");
    let (raw, unit) = s.elixir_raw(Team::Blue);
    assert_eq!(raw, 4 * unit, "the press costs 1 elixir");
    let mut rows: [Vec<Row>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for f in 0..100 {
        each(f, &mut s, q, r);
        for e in [k, m] {
            if let Some(top) = s.entity(e).map(|v| v.max_hp) {
                s.debug_set_hp(e, top);
            }
        }
        s.tick();
        for (j, id) in mine.iter().enumerate() {
            rows[j].push(row(&s, *id));
        }
    }
    (s, q, r, targets, rows)
}

/// (4) Plants: squad_members_uncloaked, squad_cloak_trigger_whole_ticks, squad_button_base_ability,
/// squad_member_cast_next_tick, squad_member_casts_on_the_run.
#[test]
fn her_press_cloaks_her_on_p_plus_4_and_both_rangers_a_tick_later() {
    her_press(battle(), 1);
}

/// (4) The shipped press_path: a Ranger free at the run casts from the run's tick, so all three cloaks land on P + 4.
#[test]
fn under_the_shipped_press_path_her_press_cloaks_all_three_on_p_plus_4() {
    her_press(battle_with(|c| c.calib.squad_member_cast = SquadMemberCast::PressPath), 0);
}

/// The press's frames in the battle `s`, each Ranger's whole press `late` ticks after hers.
fn her_press(s: BattleState, late: usize) {
    let (s, _q, _r, targets, rows) = press_scene_in(s, |_, _, _| {}, |_, _, _, _| {});
    let trace = |j: usize| rows[j].iter().enumerate().map(|(k, r)| (k, r.attack_ms, r.stun_ms, r.held)).collect::<Vec<_>>();
    let queen = &rows[0];
    // Her column is the base cape's (tests/archer_queen_cape.rs).
    assert!(queen[..17].iter().all(|r| r.attack_ms == 0), "no attack progress through her cast P..P + 16: {:?}", trace(0));
    assert_eq!(queen[18].attack_ms, 1040, "a fresh entry at the cloaked rate on P + 18: {:?}", trace(0));
    assert!((19..=73).all(|k| queen[k].attack_ms - queen[k - 1].attack_ms == 140), "2.8 times her rate through P + 73: {:?}", trace(0));
    assert!((74..queen.len()).all(|k| queen[k].attack_ms - queen[k - 1].attack_ms == 50), "her own rate from P + 74: {:?}", trace(0));
    for j in 1..3 {
        let r = &rows[j];
        assert!(r.iter().all(|x| x.alive), "Ranger {j} lives through the scene");
        // Its cast holds it for as long as hers holds her (933 ms in whole ticks), and its target is kept; its cloak lands 4
        // ticks after its cast's first frame.
        assert!((0..late).all(|k| r[k].stun_ms == 0), "Ranger {j} plays the run's tick: {:?}", trace(j));
        assert!((late..=16 + late).all(|k| r[k].stun_ms > 0) && r[17 + late].stun_ms == 0, "Ranger {j} held through P + {}: {:?}", 16 + late, trace(j));
        assert!((late..=17 + late).all(|k| r[k].attack_ms == r[late].attack_ms), "Ranger {j}'s swing frozen through its cast: {:?}", trace(j));
        assert_eq!(r[17 + late].target, targets[j - 1], "Ranger {j} keeps its target through its cast");
        // Cloaked and attacking: 2.8 times its rate (HitSpeed 1300: 140 a tick), from its cast's end to its cloak's.
        let fast = (20 + late..=73 + late).filter(|&k| r[k].attack_ms - r[k - 1].attack_ms == 140).count();
        assert!(fast >= 40, "Ranger {j} attacks at 2.8 times its rate while cloaked ({fast} frames): {:?}", trace(j));
        assert!((75 + late..r.len()).all(|k| r[k].attack_ms - r[k - 1].attack_ms != 140), "Ranger {j} at its own rate after it: {:?}", trace(j));
    }
    assert!(queen[..4].iter().any(|r| r.held), "an enemy still holds her before the cloaks land: {:?}", trace(0));
    for (j, unit) in rows.iter().enumerate() {
        let on = 4 + if j == 0 { 0 } else { late };
        assert_eq!(first(unit, |r| r.cloaked), Some(on), "unit {j}'s cloak lands on P + {on}: {:?}", trace(j));
        assert!(unit.iter().take(70 + on).skip(on).all(|r| !r.held), "no enemy targets unit {j} from P + {on} to P + {}: {:?}", 69 + on, trace(j));
    }
    assert_eq!(s.check_ability_button(Team::Blue, 0), Err(DeployError::AbilitySpent), "one charge: a second press is refused");
}

/// (4) Plant: squad_member_cast_next_tick. Her squad played and her button pressed on her first frame, while all three
/// still deploy: her cast starts on her first free tick Q and her group runs then; each Ranger, still deploying at the
/// run, starts its cast on its own first free tick (2 and 4 ticks after hers, its stagger) and is cloaked 4 ticks after
/// that, as she is 4 ticks after hers: one count from a cast's first frame, whether the run found the Ranger free or not.
#[test]
fn a_ranger_still_deploying_at_the_run_is_cloaked_4_ticks_after_its_own_cast() {
    let mut s = battle();
    s.scenario_set_evo_plays(Team::Blue, "ArcherQueen", 1).expect("an evolved entry");
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "ArcherQueen", n(3500, 9500)).expect("the play");
    s.tick();
    let mut units = new_units(&s, &before);
    units.sort_by_key(|(c, _)| c != QUEEN);
    let names: Vec<&str> = units.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, [QUEEN, RANGER, RANGER], "the squad, on its first frame");
    assert!(units.iter().all(|(_, id)| s.entity(*id).expect("alive").deploying), "all three deploy");
    s.press_ability_button(Team::Blue, 0).expect("a press on her first frame is taken");
    let mut rows: Vec<Vec<Row>> = vec![Vec::new(); 3];
    for _ in 0..60 {
        s.tick();
        for (j, (_, id)) in units.iter().enumerate() {
            rows[j].push(row(&s, *id));
        }
    }
    let trace = |j: usize| rows[j].iter().enumerate().map(|(k, r)| (k, r.deploying, r.stun_ms, r.cloaked)).collect::<Vec<_>>();
    // Each unit's first frame out of its deploy, its cast's first frame, and its cloak's.
    let at = |j: usize| {
        let out = first(&rows[j], |r| !r.deploying).unwrap_or_else(|| panic!("unit {j} leaves its deploy: {:?}", trace(j)));
        let cast = first(&rows[j], |r| r.stun_ms > 0).unwrap_or_else(|| panic!("unit {j} casts: {:?}", trace(j)));
        let cloak = first(&rows[j], |r| r.cloaked).unwrap_or_else(|| panic!("unit {j} is cloaked: {:?}", trace(j)));
        (out, cast, cloak)
    };
    let (q_out, q, q_cloak) = at(0);
    // Her first free tick is the frame after the one she leaves her deploy on (the deploy countdown runs after the
    // Status phase that reads a waiting press), as the Hero Musketeer's measured press on her first frame.
    assert_eq!(q, q_out + 1, "her cast from her first free tick: {:?}", trace(0));
    assert_eq!(q_cloak, q + 4, "her cloak 4 ticks after her cast's first frame (her group's run): {:?}", trace(0));
    let mut casts = Vec::new();
    for (j, ranger) in rows.iter().enumerate().skip(1) {
        let (out, cast, cloak) = at(j);
        assert!(out > q, "Ranger {j} still deploys at the run: {:?}", trace(j));
        assert_eq!(cast, out + 1, "Ranger {j}'s cast from its own first free tick, as a waiting press's: {:?}", trace(j));
        assert_eq!(cloak, cast + 4, "Ranger {j}'s cloak 4 ticks after its own cast's first frame: {:?}", trace(j));
        assert!((cast..cast + 17).all(|k| ranger[k].stun_ms > 0) && ranger[cast + 17].stun_ms == 0, "Ranger {j} held 17 frames: {:?}", trace(j));
        casts.push(cast - q);
    }
    casts.sort();
    assert_eq!(casts, [2, 4], "the Rangers' casts 2 and 4 ticks after hers, their deploy stagger");
}

/// (5) Plant: squad_members_uncloaked.
#[test]
fn a_ranger_dead_before_the_run_takes_no_cloak_and_her_death_leaves_the_rangers_fighting() {
    // A Ranger killed before the press: the other cloaks, its button's run reaching it alone.
    let (s, _q, r, _, rows) = press_scene(|s, _, r| assert!(s.debug_set_hp(r[0], 0)), |_, _, _, _| {});
    assert!(!rows[1][0].alive && rows[2][0].alive, "Ranger 0 is dead before the run");
    assert!(rows[2].iter().take(74).skip(5).all(|x| !x.held), "the living Ranger cloaks: {:?}", rows[2]);
    assert!(s.entity(r[0]).is_none());
    // Her death on P + 1, after the run: both Rangers cloak from P + 5 and fight on, their button spent with hers.
    let (s, q, r, _, rows) = press_scene(|_, _, _| {}, |f, s, q, _| {
        if f == 1 {
            assert!(s.debug_set_hp(q, 0));
        }
    });
    assert!(s.entity(q).is_none() && rows[0][2..].iter().all(|x| !x.alive), "she is dead from P + 1");
    for (j, ranger) in rows.iter().enumerate().skip(1) {
        assert!(ranger.iter().all(|x| x.alive), "Ranger {j} lives on");
        assert!(ranger.iter().take(74).skip(5).all(|x| !x.held), "Ranger {j} cloaks from P + 5: {ranger:?}");
        assert!(ranger[80..].iter().any(|x| x.attack_ms > 0), "Ranger {j} fights on");
    }
    assert!(r.iter().all(|x| s.entity(*x).is_some()));
}

/// (6) Plant: squad_member_cloned_as_queen.
#[test]
fn a_clone_copies_a_ranger_as_a_ranger_and_her_as_the_base_queen() {
    let mut s = battle();
    let (q, r) = squad(&mut s, Team::Blue, (9000, 9500));
    let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    let at = s.entity(q).expect("her").pos;
    s.spawn_unit(Team::Blue, "Clone", at, None).expect("the Clone");
    let mut copies: Vec<String> = Vec::new();
    for _ in 0..40 {
        s.tick();
        copies = s.entities().filter(|e| e.team == Team::Blue && e.cloned && !before.contains(&e.id)).map(|e| e.card.to_string()).collect();
        if !copies.is_empty() {
            break;
        }
    }
    copies.sort();
    assert_eq!(copies, ["ArcherQueen", RANGER, RANGER], "the copies: her ClonedVersion, the Rangers as themselves");
    assert!(r.iter().all(|x| s.entity(*x).is_some()));
}

/// (7)
#[test]
fn a_battle_saved_with_the_squad_and_her_cloak_due_restores_to_the_same_hashes() {
    let mut s = battle();
    let (_q, _r) = squad(&mut s, Team::Blue, (3500, 9500));
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).expect("the press");
    s.tick();
    s.tick();
    // Saved on P + 1: the squad's group and her cloak, due on P + 4, stand in the blob.
    let blob = s.save();
    let text = String::from_utf8_lossy(&blob);
    assert!(text.contains("\"squads\"") && text.contains("OwnBuff"), "the squad and her cloak are in the save");
    let mut back = BattleState::load(&blob).unwrap_or_else(|e| panic!("the battle loads: {e}"));
    assert_eq!(back.state_hash(), s.state_hash(), "the restored battle hashes as the saved one");
    for _ in 0..80 {
        s.tick();
        back.tick();
        assert_eq!(back.state_hash(), s.state_hash(), "the restored battle runs as the saved one, tick {}", s.tick_count());
    }
}

/// A battle's verdict on the Season 90 table, under its arms: Blue's deck, its forms.
fn verdict(db: CardDb, deck: &[&str], forms: &[u8]) -> Result<(), String> {
    BattleState::try_new(7, config_on(db, deck, forms, &RED)).map(|_| ())
}

/// (8) Plants: evo_champion_slot_unchecked, evo_champion_slot_ungated.
#[test]
fn beside_an_evolved_champion_one_more_special_card_is_taken() {
    let deck = ["ArcherQueen", "Skeletons", "Knight", "Musketeer", "GoldenKnight", "Arrows", "Minions", "Zap"];
    // Taken: one evolution beside her; a champion beside her.
    assert_eq!(verdict(table(), &deck[..4], &[1, 1, 0, 0]), Ok(()));
    assert_eq!(verdict(table(), &["ArcherQueen", "GoldenKnight", "Knight", "Zap"], &[1, 0, 0, 0]), Ok(()));
    // Refused, naming the global: an evolution and a hero beside her; an evolution and a champion beside her.
    for (d, f) in [(&deck[..4], &[1u8, 1, 2, 0][..]), (&deck[..5], &[1u8, 1, 0, 0, 0][..])] {
        let e = verdict(table(), d, f).expect_err("two more special cards beside an evolved champion");
        assert!(e.contains("EVO_CHAMPION_SLOT_TRANSFORM_ENABLED") && e.contains("2 more"), "{e}");
    }
    // Unchanged: a deck without an evolved champion; the base Archer Queen beside three specials.
    assert_eq!(verdict(table(), &["Skeletons", "Knight", "Musketeer", "Zap"], &[1, 1, 2, 0]), Ok(()));
    assert_eq!(verdict(table(), &["ArcherQueen", "Skeletons", "Knight", "Musketeer"], &[0, 1, 1, 0]), Ok(()));
    // A table whose global is false checks nothing (the rule is the table's, not the card's).
    let off = EMBEDDED_CARDS_172612006_20261207_JSON.replace("\"EVO_CHAMPION_SLOT_TRANSFORM_ENABLED\": true", "\"EVO_CHAMPION_SLOT_TRANSFORM_ENABLED\": false");
    assert_ne!(off, EMBEDDED_CARDS_172612006_20261207_JSON, "the table carries the global");
    let off = CardDb::from_json_str(&off, CardSource::DerivedJson).expect("the edited table");
    assert_eq!(off.globals.evo_champion_slot_transform, Some(false));
    assert_eq!(verdict(off, &deck[..4], &[1, 1, 2, 0]), Ok(()), "no rule where the global is false");
}
