//! THE OPT-IN EXPORT'S COLUMNS DO WHAT THEY SAY (state/extras.rs; py.rs `state_json(extra=True)`): each value is read and
//! then held against what the battle goes on to do, on the 16.635 table and on the 17.456 one where its card needs it.
//!
//! THE CHECKS, and the plant (`clash_plant`) that turns each one red:
//!   1. the rows: the plain rows are the first values of the extra ones, every row kind is as long as its name lists, every
//!      code has a name, and reading moves nothing (the state hash and the save);
//!   2. life_ms: a Cannon, a Tombstone, an Evo Goblin Drill through its digs, a Skeleton Barrel's drain and a hit between are
//!      gone on the tick they say -- life_remainder_unread;
//!   3. the attack clocks: attack_ms grows by attack_step_ms and the hit falls on the tick hit_ticks names, at a plain rate,
//!      raged, slowed, on a Ram Rider's rider and on a Dagger Duchess -- hit_ticks_plain_rate;
//!   4. buff_rows: a Zap, a Freeze and an Ice Spirit's freeze, one index of the table, read their own row; a buff with no
//!      clock reads 0; a Poison's pulse falls when pulse_ms says and takes what it says -- buff_row_unsaid,
//!      no_clock_buff_shown, pulse_clock_unread;
//!   5. save and load: a loaded battle gives the same extra rows on that tick and on every one after it; a save without the
//!      rows (one made before 0.1.73) loads and reads the joined name until the buff is applied again -- buff_row_unsaid;
//!   6. next_unit_ms, spawner_state, payout_ms: a Goblin Hut, a Tombstone, an Evo Witch, an Elixir Collector, each from its
//!      deploy -- hut_clock_unread, payout_unread;
//!   7. the ability columns: a Hero Musketeer's cast and turret, a Golden Knight's chain, a Hero Valkyrie's spin, a Skeleton
//!      King's circle -- ability_run_unread, cast_unread;
//!   8. stage, stage_left: an Inferno Tower's and an Evo Inferno Dragon's next hit deals its stage's damage --
//!      stage_by_ramp;
//!   9. hide_state, hide_ms: a Tesla goes under when it says -- hide_clock_unread;
//!  10. the enchant: the bonus comes on the attack enchant_next names, and the enchant ends when enchant_ms says --
//!      enchant_next_off;
//!  11. the counters: an Evo Musketeer's snipes, a Skeleton King's souls, a Dagger Duchess's daggers and their recharge, a
//!      Hero Mini P.E.K.K.A.'s bar -- counters_unread;
//!  12. who holds a unit: an Evo Goblin Cage's captive, a Fisherman's catch, the units of an Evo Giant Snowball's ball --
//!      holder_unread;
//!  13. land_ticks, land_x, land_y: a Hog Rider's leap and a Bandit's dash -- landing_unread;
//!  14. a taunt, a Ronin's counter, an Evo Mega Knight's uppercut, a newborn -- special_unread;
//!  15. a shot lands on the tick ticks_left says for the damage it says, on a troop and on a crown tower, and a shot whose
//!      crown tower takes only a share of it (a Hero Bowler's siege shell, half) says that share -- shot_damage_no_tower_share,
//!      shot_ticks_short;
//!  16. the spell objects: each does its next thing on effect_ticks and is gone on left_ticks; every arrow of the Arrows
//!      lands on its own -- spell_effect_unread, arrows_unlisted;
//!  17. what is coming down has a countdown, and what it becomes stands there then -- area_unlisted;
//!  18. refill_ms and ability_windows -- refill_unread;
//!  19. the base of every unit type -- bases_by_forms_alone;
//!  20. z and vz: a flier at its height, a leap, a dash, a thrown unit and a flier the Vines
//!      and a net hold down, a Fireball and its arc, a volley's arrows and an Evo Cannon's bombs, the units against the
//!      heights of a second engine, the shots against ones the 17.456 client shows too;
//!      z always goes where vz said -- heights_of_rows_alone; a table that does not say how its shots fly
//!      gives null for them; a shot keeps the height its target had when it went -- missing_heights_read, aimed_height_unkept; a bola and a hook -- rider_row_unread;
//!  21. what is kept for a reader alone moves nothing: a battle with it and one without it play on to the same hashes;
//!  22. reach, radius and a roll's box against what is hit and what is not, a chain's hops, an object's strikes left and the
//!      unit it rides on, and the tiebreak through its states -- shot_reach_off, spell_radius_off, roll_box_square, hops_unread,
//!      strikes_unread, tiebreak_unread;
//!  23. the uid and the level of a shot and a spell; how far an area reaches, whose it is and where it stands; a deploy, the
//!      Vines' hold, a Ronin's counter and the second clocks each end when they say -- shot_level_unread, area_shape_unread,
//!      area_owner_unread, hold_clocks_unread, special_unread.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_EVOLUTION, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::extras::*;
use royalesim::state::{BattleConfig, BattleState, CardTable, HAND_SIZE};
use royalesim::{EntityId, Team};

const T635: CardTable = CardTable::Client160635007Nov03;
const T456: CardTable = CardTable::Client172612006Dec07;
const FILL: [&str; 9] = ["Knight", "Archer", "Giant", "Musketeer", "MiniPekka", "HogRider", "Fireball", "Zap", "Minions"];

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// A battle on `table` under its client's arms: blue's deck starts with `card` (as `form`), both sides at level 11, past the
/// deploy lockout, full elixir, crown towers that no scene here can fell; `edit` changes the setup.
fn scene_with(table: CardTable, cards: &[(&str, u8)], edit: impl FnOnce(&mut BattleConfig)) -> BattleState {
    let db = CardDb::load_table(table).expect("the table loads");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    let mut deck: Vec<String> = cards.iter().map(|c| c.0.to_string()).collect();
    deck.extend(FILL.iter().filter(|c| !cards.iter().any(|x| x.0 == **c)).take(8 - cards.len()).map(|c| c.to_string()));
    let mut forms: Vec<u8> = cards.iter().map(|c| c.1).collect();
    forms.resize(8, 0);
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [forms.clone(), forms];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    edit(&mut cfg);
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("{table:?}: the deck does not load: {e}"));
    let lockout = s.config().calib.deploy_lockout_ticks as u32;
    s.scenario_set_tick(lockout);
    for t in [Team::Blue, Team::Red] {
        s.scenario_set_elixir_milli(t, 10_000);
        for k in 0..3 {
            s.scenario_set_tower_hp(t, k, 1_000_000).unwrap();
        }
    }
    s
}

fn scene(table: CardTable, cards: &[(&str, u8)]) -> BattleState {
    scene_with(table, cards, |_| {})
}

fn put(s: &mut BattleState, team: Team, unit: &str, x: i32, y: i32) -> EntityId {
    s.scenario_spawn_now(team, unit, n(x, y), None).unwrap_or_else(|e| panic!("{unit}: {e:?}"))
}

/// Play `unit` down: what its card's play starts (a cage's catch, a Musketeer's snipes) comes with it.
fn played(s: &mut BattleState, team: Team, unit: &str, x: i32, y: i32) -> EntityId {
    s.spawn_unit(team, unit, n(x, y), None).unwrap_or_else(|e| panic!("{unit}: {e:?}"));
    s.tick();
    find_live(s, team, unit)[0].id
}

fn x(s: &BattleState, id: EntityId) -> UnitExtras {
    s.unit_extras(id).expect("it lives")
}

fn lives(s: &BattleState, id: EntityId) -> bool {
    s.entity(id).is_some()
}

fn hp(s: &BattleState, id: EntityId) -> i64 {
    s.entity(id).map_or(0, |e| i64::from(e.hp) + i64::from(e.shield))
}

/// Keep `id` on its point at full hitpoints.
fn hold(s: &mut BattleState, id: EntityId, x: i32, y: i32) {
    if let Some(full) = s.entity(id).map(|e| e.max_hp) {
        assert!(s.debug_set_pos(id, n(x, y)));
        assert!(s.debug_set_hp(id, full));
    }
}

// ---------------------------------------------------------------------------------------------------------------- 2. life

/// Run until `id` is gone; every reading of life_ms on the way must name that tick.
fn dies_when_it_says(s: &mut BattleState, id: EntityId, what: &str, cap: u32) -> u32 {
    let dt = i64::from(s.config().calib.tick_ms);
    let mut said: Vec<(u32, i64)> = Vec::new();
    for k in 0..cap {
        if !lives(s, id) {
            for (at, v) in said {
                assert!(v > 0, "{what}: no life left said {at} ticks in, {k} ticks before its end");
                assert_eq!(i64::from(at) * dt + v, i64::from(k) * dt, "{what}: {at} ticks in it gave itself {v} ms, and was gone after {k}");
            }
            return k;
        }
        said.push((k, x(s, id).life_ms));
        s.tick();
    }
    panic!("{what}: still there after {cap} ticks");
}

#[test]
fn a_unit_is_gone_on_the_tick_its_life_says() {
    for table in [T635, T456] {
        for unit in ["Cannon", "Tombstone", "Tesla", "Elixir Collector", "GoblinHut"] {
            let mut s = scene(table, &[(unit, 0)]);
            s.spawn_unit(Team::Blue, unit, n(9000, 5000), None).unwrap_or_else(|e| panic!("{unit}: {e:?}"));
            s.tick();
            let id = find_live(&s, Team::Blue, unit)[0].id;
            let k = dies_when_it_says(&mut s, id, &format!("{table:?} {unit}"), 3000);
            assert!(k > 300, "{table:?} {unit}: gone after {k} ticks");
        }
    }
}

#[test]
fn an_evo_goblin_drills_digs_are_in_its_life_and_a_hit_shortens_it() {
    let mut s = scene(T635, &[("GoblinDrill", FORM_EVOLUTION)]);
    let id = put(&mut s, Team::Blue, "GoblinDrill_EV1", 9000, 8000);
    let k = dies_when_it_says(&mut s, id, "the Evo Goblin Drill", 2000);
    assert!(k > 100, "its digs stop its drain ({k} ticks)");
    // a hit of a tenth of a Cannon's hitpoints takes a tenth of its life, to the drain's step
    let mut s = scene(T635, &[("Cannon", 0)]);
    let id = put(&mut s, Team::Blue, "Cannon", 9000, 5000);
    s.tick();
    let (a, e) = (x(&s, id).life_ms, s.entity(id).unwrap());
    let (hp, max) = (e.hp, e.max_hp);
    assert!(s.debug_set_hp(id, hp - max / 10));
    let b = x(&s, id).life_ms;
    assert!((a - b - a / 10).abs() <= 100, "{a} ms before the hit, {b} after");
    dies_when_it_says(&mut s, id, "the Cannon after a hit", 2000);
}

#[test]
fn a_skeleton_barrel_drains_once_it_has_reached_its_target() {
    let mut s = scene(T635, &[("SkeletonBalloon", 0)]);
    let id = put(&mut s, Team::Blue, "SkeletonBalloon", 3500, 22000);
    assert_eq!(x(&s, id).life_ms, 0, "nothing drains it on its way");
    for _ in 0..400 {
        if x(&s, id).life_ms > 0 {
            break;
        }
        s.tick();
    }
    // out of the towers' hands: nothing but its own drain touches it
    let dt = i64::from(s.config().calib.tick_ms);
    let (v, before) = (x(&s, id).life_ms, hp(&s, id));
    assert!(v > 0 && v <= 1000, "{v} ms from its first hit");
    s.tick();
    if lives(&s, id) && before - hp(&s, id) <= before / 9 {
        assert!(x(&s, id).life_ms <= v - dt, "{v} ms, then {}", x(&s, id).life_ms);
    }
}

// --------------------------------------------------------------------------------------------------------- 3. attack clocks

/// Run `ticks` with `foe` held: attack_ms must grow by attack_step_ms, and each hit of `id` must fall on the tick hit_ticks
/// named at every reading since the one before it. Returns the hits seen and the steps read.
fn swings(s: &mut BattleState, id: EntityId, foe: EntityId, at: (i32, i32), ticks: u32, what: &str) -> (usize, Vec<i64>) {
    use royalesim::entity::AttackPhase;
    let (mut hits, mut steps) = (0, Vec::new());
    let mut said: Vec<(u32, i64)> = Vec::new();
    for k in 0..ticks {
        hold(s, foe, at.0, at.1);
        let a = x(s, id);
        let before = s.entity(id).unwrap();
        let (phase, target) = (before.attack_phase, before.target);
        assert_eq!((a.attack_ms, a.attack_load_ms), (i64::from(before.attack_ms), i64::from(before.attack_load_ms)), "{what}: the raw counters");
        if phase != AttackPhase::Idle && target == Some(foe) && a.hit_ticks > 0 {
            said.push((k, a.hit_ticks));
        } else {
            said.clear();
        }
        s.tick();
        let Some(after) = s.entity(id) else { break };
        let b = x(s, id);
        if phase != AttackPhase::Idle && after.attack_phase != AttackPhase::Idle && a.attack_ms > 0 {
            assert_eq!(b.attack_ms - a.attack_ms, a.attack_step_ms, "{what}: tick {k}: attack_ms {} to {}", a.attack_ms, b.attack_ms);
            if !steps.contains(&a.attack_step_ms) {
                steps.push(a.attack_step_ms);
            }
        }
        if after.attack_phase == AttackPhase::Cooldown {
            let now = i64::from(k) + 1;
            // a rate that changed under way (a buff landing) makes the older readings' rate another
            let step = a.attack_step_ms;
            for (at, v) in said.iter().filter(|_| steps.len() == 1 || step > 0).rev().take(3) {
                assert_eq!(i64::from(*at) + v, now, "{what}: {v} ticks said after {at}, the hit came after {now}");
            }
            assert_eq!(b.attack_ms / b.hit_speed_ms.max(1), a.attack_ms / a.hit_speed_ms.max(1) + 1, "{what}: the hit falls where the counter passes a cycle");
            hits += 1;
            said.clear();
        }
    }
    (hits, steps)
}

#[test]
fn a_swing_hits_on_the_tick_its_clock_says() {
    for (unit, buff) in [("Knight", None), ("Musketeer", None), ("Musketeer", Some("Rage")), ("MiniPekka", None), ("Archer", None)] {
        let mut s = scene(T635, &[(unit, 0), ("Rage", 0), ("Giant", 0)]);
        let foe = put(&mut s, Team::Red, "Giant", 9000, 14000);
        let id = put(&mut s, Team::Blue, unit, 9000, 12600);
        let mut all = (0, Vec::new());
        for round in 0..3 {
            if let (Some(b), 1) = (buff, round) {
                s.spawn_unit(Team::Blue, b, n(9000, 12600), None).unwrap();
            }
            let (h, st) = swings(&mut s, id, foe, (9000, 14000), 60, &format!("{unit} {buff:?}"));
            all.0 += h;
            all.1.extend(st);
        }
        assert!(all.0 >= 3, "{unit}: {} hits", all.0);
        assert!(all.1.contains(&50), "{unit}: a plain tick is 50: {:?}", all.1);
        assert_eq!(all.1.contains(&65), buff.is_some(), "{unit}: a raged one 65: {:?}", all.1);
    }
}

#[test]
fn a_rider_reads_its_mounts_buffs_and_a_duchess_her_burst() {
    // the Ram's slow is the rider's clock's (rider.MOUNT_BUFFS_ON_CLOCK), which hit_speed_pct does not show
    let mut s = scene(T635, &[("RamRider", 0), ("Snowball", 0)]);
    s.spawn_unit(Team::Blue, "RamRider", n(9000, 9000), None).unwrap();
    s.tick();
    for _ in 0..30 {
        s.tick();
    }
    let rider = s.entities().find(|e| e.attached_to.is_some()).expect("the rider").id;
    assert_eq!(x(&s, rider).attack_step_ms, 50);
    let mount = s.entity(rider).unwrap().attached_to.unwrap();
    let p = s.entity(mount).unwrap().pos;
    s.spawn_unit(Team::Red, "Snowball", p, None).unwrap();
    let mut slowed = false;
    for _ in 0..60 {
        s.tick();
        if s.entity(mount).is_some_and(|e| e.buffs.iter().any(|b| !b.is_empty())) && lives(&s, rider) {
            slowed |= x(&s, rider).attack_step_ms < 50 && s.entity_extras(rider).unwrap()[5] == 100;
        }
    }
    assert!(slowed, "the rider's attack clock never slowed with its mount's buff");
    // a Dagger Duchess: her rate is her burst's while she has daggers
    let mut s = scene_with(T635, &[("Giant", 0)], |c| c.tower_troops = [Some("DaggerDuchess".into()), None]);
    let tower = s.tower_ids(Team::Blue)[1].unwrap();
    let at = s.entity(tower).unwrap().pos;
    let spot = (at.x / K, at.y / K + 4000);
    let foe = put(&mut s, Team::Red, "Giant", spot.0, spot.1);
    let full = x(&s, tower).charges;
    assert!(full > 1 && x(&s, tower).recharge_ms == 0, "she starts with all her daggers: {full}");
    let (hits, steps) = swings(&mut s, tower, foe, spot, 260, "the Dagger Duchess");
    assert!(hits > full as usize && steps.len() > 1, "{hits} hits at rates {steps:?}");
    assert!(x(&s, tower).charges < full && x(&s, tower).recharge_ms > 0, "her daggers are spent");
}

// ------------------------------------------------------------------------------------------------------------ 4. buff rows

/// The named buff rows on `id`.
fn rows(s: &BattleState, id: EntityId) -> Vec<(String, i64)> {
    x(s, id).buff_rows.into_iter().map(|b| (b.row.unwrap_or_default(), b.ms)).collect()
}

#[test]
fn every_application_reads_its_own_row_where_the_table_merges_them() {
    for (spell, row) in [("Zap", "ZapFreeze"), ("Freeze", "Freeze")] {
        let mut s = scene(T635, &[(spell, 0), ("Giant", 0)]);
        let id = put(&mut s, Team::Red, "Giant", 9000, 12000);
        s.spawn_unit(Team::Blue, spell, n(9000, 12000), None).unwrap();
        let mut seen = false;
        for _ in 0..60 {
            s.tick();
            let got = rows(&s, id);
            let plain: Vec<&str> = s.entity(id).unwrap().buffs.iter().filter(|b| b.id > 0).map(|b| s.config().cards.buff_names[b.id as usize - 1].as_str()).collect();
            assert_eq!(got.len(), plain.len());
            if let Some(k) = plain.iter().position(|p| p.contains('|') && p.split('|').any(|m| m == row)) {
                assert_eq!(got[k].0, row, "{spell}: {plain:?}");
                seen = true;
            }
        }
        assert!(seen, "{spell} hung nothing the table merges");
    }
}

#[test]
fn a_buff_with_no_clock_reads_0_and_an_idle_buff_too() {
    let mut s = scene(T635, &[("GoblinCage", FORM_EVOLUTION), ("Knight", FORM_EVOLUTION)]);
    let knight = put(&mut s, Team::Blue, "Knight_EV1", 2000, 4000);
    s.tick();
    let idle = rows(&s, knight);
    assert_eq!(idle, vec![("Knight_Fortify_EV1".to_string(), 0)], "the Evo Knight's own buff, until he attacks");
    let cage = played(&mut s, Team::Blue, "GoblinCage_EV1", 9000, 8000);
    let caught = put(&mut s, Team::Red, "Giant", 9000, 9500);
    let mut inside = false;
    for _ in 0..200 {
        s.tick();
        if !lives(&s, caught) || !lives(&s, cage) {
            break;
        }
        let e = s.entity(caught).unwrap();
        if e.buffs.iter().any(|b| b.ms > i32::MAX / 8) {
            inside = true;
            assert!(x(&s, caught).buff_rows.iter().any(|b| b.ms == 0), "{:?}", x(&s, caught).buff_rows);
            assert!(x(&s, caught).buff_rows.iter().all(|b| b.ms < 1 << 28));
        }
    }
    assert!(inside, "the cage hid no captive");
}

#[test]
fn a_pulse_falls_when_it_says_and_takes_what_it_says() {
    let mut s = scene(T635, &[("Poison", 0), ("Giant", 0)]);
    // out of every tower's reach: the pulses alone touch it
    let id = put(&mut s, Team::Red, "Giant", 9000, 18500);
    s.spawn_unit(Team::Blue, "Poison", n(9000, 18500), None).unwrap();
    let dt = i64::from(s.config().calib.tick_ms);
    let mut pulses = 0;
    for _ in 0..200 {
        assert!(s.debug_set_pos(id, n(9000, 18500)));
        let a = x(&s, id).buff_rows;
        let before = hp(&s, id);
        s.tick();
        let lost = before - hp(&s, id);
        let due: i64 = a.iter().filter(|b| b.pulse > 0 && b.pulse_ms <= dt).map(|b| b.pulse).sum();
        assert_eq!(lost, due, "said {a:?}, lost {lost}");
        pulses += i64::from(due > 0);
    }
    assert!(pulses >= 5, "{pulses} pulses");
}

// --------------------------------------------------------------------------------------------------------- 5. save and load

/// Every extra value of the frame, as text.
fn all_extras(s: &BattleState) -> String {
    let mut o = String::new();
    let mut ids: Vec<EntityId> = s.entities().map(|e| e.id).collect();
    ids.sort_by_key(|id| id.index);
    for id in ids {
        x(s, id).values(&mut o);
        o.push('\n');
    }
    for k in 0..s.projectiles().len() {
        s.shot_extras(k, &FlightRow::default()).unwrap().values(&mut o);
        o.push('\n');
    }
    for k in 0..s.spells().len() {
        s.spell_extras(k, &FlightRow::default()).unwrap().values(&mut o);
        o.push('\n');
    }
    rows_text(&s.area_extras(), &mut o);
    for t in [Team::Blue, Team::Red] {
        rows_text(&s.button_windows(t), &mut o);
        o.push_str(&s.refill_ms(t).to_string());
    }
    o
}

#[test]
fn a_loaded_battle_gives_the_rows_the_saved_one_gives() {
    let mut s = scene(T635, &[("Zap", 0), ("Freeze", 0), ("Giant", 0), ("Witch", FORM_EVOLUTION)]);
    let id = put(&mut s, Team::Red, "Giant", 9000, 12000);
    put(&mut s, Team::Blue, "Witch_EV1", 9000, 8000);
    put(&mut s, Team::Blue, "Musketeer", 8000, 8000);
    s.spawn_unit(Team::Blue, "Freeze", n(9000, 12000), None).unwrap();
    s.spawn_unit(Team::Red, "Zap", n(9000, 8000), None).unwrap();
    let mut merged = 0;
    for k in 0..240 {
        s.tick();
        let mut b = BattleState::load(&s.save()).expect("its own save loads");
        assert_eq!(all_extras(&b), all_extras(&s), "tick {k}: a loaded battle reads otherwise");
        merged += usize::from(lives(&s, id) && rows(&s, id).iter().any(|r| r.0 == "Freeze"));
        if k % 40 == 20 {
            let mut a = s.clone();
            for j in 0..60 {
                a.tick();
                b.tick();
                assert_eq!(all_extras(&b), all_extras(&a), "tick {k} + {j}: a loaded battle goes on otherwise");
                assert_eq!(a.state_hash(), b.state_hash());
            }
        }
    }
    assert!(merged > 10, "the Freeze stood on the Giant for {merged} saves");
}

/// `v` without any "row" key: what a save made before RoyaleSim 0.1.73 holds.
fn without_rows(v: &mut serde_json::Value) -> usize {
    match v {
        serde_json::Value::Object(o) => usize::from(o.remove("row").is_some()) + o.values_mut().map(without_rows).sum::<usize>(),
        serde_json::Value::Array(a) => a.iter_mut().map(without_rows).sum(),
        _ => 0,
    }
}

#[test]
fn an_older_save_loads_and_reads_the_joined_name_until_the_buff_comes_again() {
    let mut s = scene(T635, &[("Zap", 0), ("Freeze", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Red, "Giant", 9000, 12000);
    s.spawn_unit(Team::Blue, "Freeze", n(9000, 12000), None).unwrap();
    run_until(&mut s, 60, |s| rows(s, id).iter().any(|r| r.0 == "Freeze"));
    let mut v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a save is JSON");
    assert!(without_rows(&mut v) > 0, "the save says the Freeze's row");
    let mut old = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect("a save with no rows loads");
    assert_eq!(old.state_hash(), s.state_hash(), "the row is no part of the hash");
    let joined = rows(&old, id)[0].0.clone();
    assert!(joined.contains("Freeze|") || joined.contains("|Freeze"), "{joined}");
    old.spawn_unit(Team::Blue, "Zap", n(9000, 12000), None).unwrap();
    run_until(&mut old, 60, |s| rows(s, id).iter().any(|r| r.0 == "ZapFreeze"));
}

// ------------------------------------------------------------------------------------------- 6. what a unit puts down next

/// Run `ticks`: whenever next_unit_ms reads one tick or less, new units of `team` stand after the tick, and between two
/// readings with no unit it falls by a tick. Returns how many times it came.
fn puts_down_when_it_says(s: &mut BattleState, id: EntityId, ticks: u32, what: &str) -> usize {
    let dt = i64::from(s.config().calib.tick_ms);
    let mut came = 0;
    for k in 0..ticks {
        if !lives(s, id) {
            break;
        }
        let a = x(s, id);
        let old: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.tick();
        if !lives(s, id) {
            break;
        }
        let b = x(s, id);
        let made = s.entities().filter(|e| e.spawned_by == Some(id) && !old.contains(&e.id)).count();
        if a.next_unit_ms > 0 && a.next_unit_ms <= dt {
            assert!(made > 0 || a.spawner_state > 0, "{what}: tick {k}: {} ms said and nothing came", a.next_unit_ms);
            came += usize::from(made > 0);
        } else {
            assert!(made == 0 || a.spawner_state == 2, "{what}: tick {k}: {made} came with {} ms said", a.next_unit_ms);
            if a.next_unit_ms > 0 && a.spawner_state == b.spawner_state {
                assert_eq!(b.next_unit_ms, a.next_unit_ms - dt, "{what}: tick {k}");
            }
            came += usize::from(made > 0);
        }
    }
    came
}

#[test]
fn a_spawner_puts_its_next_unit_down_when_it_says() {
    for (card, form, unit) in [("Tombstone", 0, "Tombstone"), ("Witch", 0, "Witch"), ("Witch", FORM_EVOLUTION, "Witch_EV1"), ("FirespiritHut", 0, "FirespiritHut"), ("BarbarianHut", 0, "BarbarianHut"), ("DarkWitch", 0, "DarkWitch")] {
        let mut s = scene(T635, &[(card, form)]);
        s.spawn_unit(Team::Blue, unit, n(9000, 5000), None).unwrap_or_else(|e| panic!("{unit}: {e:?}"));
        s.tick();
        let id = find_live(&s, Team::Blue, unit)[0].id;
        assert!(x(&s, id).next_unit_ms > 0 && s.entity(id).unwrap().deploy_ms > 0, "{unit}: it says so while it deploys");
        let came = puts_down_when_it_says(&mut s, id, 500, unit);
        assert!(came >= 2, "{unit}: {came} times");
    }
}

#[test]
fn a_goblin_hut_says_what_its_clock_is_for() {
    let mut s = scene(T635, &[("GoblinHut", 0), ("Giant", 0)]);
    s.spawn_unit(Team::Blue, "GoblinHut", n(9000, 8000), None).unwrap();
    s.tick();
    let id = find_live(&s, Team::Blue, "GoblinHut")[0].id;
    assert_eq!(x(&s, id).spawner_state, 1, "{:?}", SPAWNER_STATES);
    assert_eq!(s.entity_extras(id).unwrap()[0], 0, "spawn_ms keeps its 0");
    assert_eq!(puts_down_when_it_says(&mut s, id, 80, "the hut alone"), 0);
    assert_eq!((x(&s, id).spawner_state, x(&s, id).next_unit_ms), (2, 0), "with nobody in reach it sleeps");
    let foe = put(&mut s, Team::Red, "Giant", 9000, 12000);
    let mut came = 0;
    for _ in 0..40 {
        hold(&mut s, foe, 9000, 12000);
        came += puts_down_when_it_says(&mut s, id, 5, "the hut with an enemy");
    }
    assert!(came >= 3, "{came} waves");
    assert_eq!(x(&s, id).spawner_state, 3);
}

#[test]
fn an_elixir_collector_pays_when_it_says() {
    let mut s = scene(T635, &[("Elixir Collector", 0)]);
    s.spawn_unit(Team::Blue, "Elixir Collector", n(9000, 5000), None).unwrap();
    s.tick();
    let id = find_live(&s, Team::Blue, "Elixir Collector")[0].id;
    let (dt, mut paid) = (i64::from(s.config().calib.tick_ms), 0);
    for k in 0..700 {
        s.scenario_set_elixir_milli(Team::Blue, 3000);
        let a = x(&s, id).payout_ms;
        assert!(a > 0, "tick {k}");
        s.tick();
        let (mana, unit) = s.elixir_raw(Team::Blue);
        let gained = mana * 1000 / unit - 3000;
        assert_eq!(gained >= 1000, a <= dt, "tick {k}: {a} ms said, {gained} thousandths gained");
        paid += i64::from(gained >= 1000);
    }
    assert_eq!(paid, 2);
}

// ----------------------------------------------------------------------------------------------------------- 7. abilities

/// Press blue's button 0.
fn press(s: &mut BattleState) -> EntityId {
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("the press: {e:?}"))
}

#[test]
fn a_hero_musketeers_cast_and_turret_come_when_they_say() {
    let mut s = scene(T635, &[("Musketeer", FORM_HERO)]);
    let id = put(&mut s, Team::Blue, "Musketeer_hero", 9000, 9000);
    for _ in 0..30 {
        s.tick();
    }
    assert_eq!((x(&s, id).cast_ticks, x(&s, id).effect_ticks, x(&s, id).ability_phase), (0, 0, 0));
    press(&mut s);
    let due = x(&s, id).effect_ticks;
    assert!(due > 1, "the turret is {due} ticks off");
    let (mut turret, mut held) = (None, Vec::new());
    for k in 1..=40i64 {
        let a = x(&s, id);
        assert_eq!(a.effect_ticks, (due - k + 1).max(0), "tick {k}");
        let at = s.entity(id).unwrap().pos;
        s.tick();
        if a.cast_ticks > 0 {
            assert_eq!(s.entity(id).unwrap().pos, at, "tick {k}: she stands in her cast");
            held.push(a.cast_ticks);
        }
        if turret.is_none() && s.entities().any(|e| s.config().cards.get(e.card_idx).unit_name == "MusketeerTurret") {
            turret = Some(k);
        }
    }
    assert_eq!(turret, Some(due), "the turret's tick");
    assert!(held.len() > 5 && held.windows(2).all(|w| w[1] == w[0] - 1) && *held.last().unwrap() == 1, "{held:?}");
}

#[test]
fn a_golden_knights_chain_counts_its_dashes_down() {
    let mut s = scene(T635, &[("GoldenKnight", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "GoldenKnight", 9000, 9000);
    let foes: Vec<EntityId> = [(9000, 12000), (11500, 13500), (7000, 14000)].iter().map(|p| put(&mut s, Team::Red, "Giant", p.0, p.1)).collect();
    for _ in 0..3 {
        s.tick();
    }
    press(&mut s);
    let (mut phases, mut left, mut hits) = (Vec::new(), Vec::new(), 0);
    for _ in 0..80 {
        let before: i64 = foes.iter().map(|f| hp(&s, *f)).sum();
        let a = x(&s, id);
        s.tick();
        let b = x(&s, id);
        if a.ability_phase == 3 && b.ability_phase == 4 {
            hits += 1;
            assert_eq!(b.ability_left, a.ability_left - 1, "a landed dash is one less to make");
            assert!(foes.iter().map(|f| hp(&s, *f)).sum::<i64>() < before, "and it hits");
        }
        if phases.last() != Some(&b.ability_phase) {
            phases.push(b.ability_phase);
            left.push(b.ability_left);
        }
    }
    assert!(hits >= 2, "{hits} dashes: {phases:?} {left:?}");
    assert_eq!(*phases.last().unwrap(), 0, "and it ends: {phases:?}");
}

#[test]
fn a_skeleton_kings_circle_raises_as_many_as_he_holds_souls_and_says_how_many_are_left() {
    let mut s = scene(T635, &[("SkeletonKing", 0), ("Skeletons", 0)]);
    let id = put(&mut s, Team::Blue, "SkeletonKing", 9000, 6000);
    for k in 0..5 {
        let v = put(&mut s, Team::Red, "Skeletons", 3000 + 500 * k, 20000);
        s.debug_set_hp(v, 0);
        s.tick();
    }
    for _ in 0..60 {
        s.tick();
    }
    let souls = x(&s, id).souls;
    assert!(souls >= 5, "{souls} souls of five deaths");
    let due = {
        press(&mut s);
        x(&s, id).effect_ticks
    };
    for _ in 0..due {
        s.tick();
    }
    let a = x(&s, id);
    assert_eq!(a.ability_phase, 4);
    let area = s.area_extras().into_iter().find(|r| AREA_KINDS[r.kind as usize] == "souls").expect("his circle is listed");
    assert_eq!((area.count, area.left_ticks), (a.ability_left, a.ability_phase_ticks));
    let def = s.config().cards.get(s.entity(id).unwrap().card_idx).ability.clone();
    let Some(royalesim::card::AbilityEffect::SoulSummon(sd)) = def.map(|d| d.effect) else { panic!("his button") };
    assert_eq!(a.ability_left, i64::from(sd.base) + souls);
    let mut left = a.ability_left;
    for k in 0..a.ability_phase_ticks {
        let old = s.live_count();
        s.tick();
        let b = x(&s, id);
        assert_eq!(left - b.ability_left, s.live_count() as i64 - old as i64, "tick {k}: a copy stands for each one fewer");
        left = b.ability_left;
    }
    assert_eq!((left, x(&s, id).ability_phase), (0, 0), "the last one on the tick it said");
}

// --------------------------------------------------------------------------------------------------------------- 8. stages

#[test]
fn an_inferno_hits_for_the_stage_it_says() {
    for (card, form, unit, y) in [("InfernoTower", 0, "InfernoTower", 13000), ("InfernoDragon", 0, "InfernoDragon", 12500), ("InfernoDragon", FORM_EVOLUTION, "InfernoDragon_EV1", 12500)] {
        let mut s = scene(T635, &[(card, form), ("Golem", 0)]);
        let id = put(&mut s, Team::Blue, unit, 9000, 9500);
        let foe = put(&mut s, Team::Red, "Golem", 9000, y);
        let e = s.entity(id).unwrap();
        let (idx, level) = (e.card_idx, e.level);
        let c = s.config().cards.get(idx).clone();
        let mut seen = Vec::new();
        for _ in 0..if form == 0 { 200 } else { 700 } {
            hold(&mut s, foe, 9000, y);
            hold(&mut s, id, 9000, 9500);
            let before = hp(&s, foe);
            // the stage the hit is dealt at: read after the step that makes it, so the one before plus that step
            let a = x(&s, id);
            s.tick();
            let lost = before - hp(&s, foe);
            if a.hit_ticks != 1 || lost <= 0 {
                continue;
            }
            let stage = if form == 0 && a.stage_left > 0 && a.stage_left <= a.attack_step_ms { a.stage + 1 } else { a.stage };
            let base = match (c.evo.as_ref().and_then(|v| v.stages), c.variable_damage) {
                (Some(st), _) => st.damages[stage as usize - 1],
                (None, Some(vd)) => [c.damage, vd.damage2, vd.damage3][stage as usize - 1],
                _ => panic!("{unit} has no stages"),
            };
            assert_eq!(lost, i64::from(s.config().cards.scaled(idx, level, base).unwrap()), "{unit}: stage {stage}");
            if seen.last() != Some(&stage) {
                seen.push(stage);
            }
        }
        let want: Vec<i64> = if form == 0 { vec![1, 2, 3] } else { vec![1, 2, 3, 4] };
        assert_eq!(seen, want, "{unit}: the stages it went through");
    }
}

// ----------------------------------------------------------------------------------------------------------------- 9. hide

#[test]
fn a_tesla_goes_under_when_it_says() {
    let mut s = scene(T635, &[("Tesla", 0), ("Knight", 0)]);
    let id = put(&mut s, Team::Blue, "Tesla", 9000, 6000);
    let foe = put(&mut s, Team::Red, "Knight", 9000, 10000);
    let mut up = false;
    for _ in 0..60 {
        hold(&mut s, foe, 9000, 10000);
        s.tick();
        up |= x(&s, id).hide_state == 0 && s.entity(id).unwrap().target.is_some();
    }
    assert!(up, "it came up for the Knight");
    s.debug_set_hp(foe, 1);
    run_until(&mut s, 100, |s| !lives(s, foe));
    let mut went = false;
    for _ in 0..60 {
        let a = x(&s, id);
        s.tick();
        let b = x(&s, id);
        if a.hide_state == 0 && b.hide_state == 1 {
            assert!(a.hide_ms <= 50, "{} ms said a tick before it went under", a.hide_ms);
            went = true;
        } else if a.hide_state == 0 && a.hide_ms > 50 && s.entity(id).unwrap().target.is_none() {
            assert_eq!(b.hide_ms, a.hide_ms - 50);
        }
    }
    assert!(went && s.entity(id).unwrap().hidden);
}

// -------------------------------------------------------------------------------------------------------------- 10. enchant

#[test]
fn an_enchants_bonus_comes_on_the_attack_it_names_and_it_ends_when_it_says() {
    let mut s = scene(T635, &[("GiantBuffer", 0), ("Knight", 0), ("Golem", 0)]);
    let giant = put(&mut s, Team::Blue, "GiantBuffer", 9000, 8000);
    let id = put(&mut s, Team::Blue, "Knight", 9500, 10500);
    let foe = put(&mut s, Team::Red, "Golem", 9500, 12200);
    let (mut plain, mut bonus) = (Vec::new(), Vec::new());
    for _ in 0..400 {
        hold(&mut s, foe, 9500, 12200);
        hold(&mut s, giant, 9000, 8000);
        hold(&mut s, id, 9500, 10800);
        let before = hp(&s, foe);
        let a = x(&s, id);
        s.tick();
        let (b, lost) = (x(&s, id), before - hp(&s, foe));
        if a.hit_ticks == 1 && a.enchant_next > 0 && lost > 0 {
            assert_eq!(b.enchant_count, a.enchant_count + 1);
            assert_eq!(a.enchant_uid, s.entity(giant).unwrap().uid());
            if a.enchant_next == 1 { bonus.push(lost) } else { plain.push(lost) }
        }
    }
    assert!(bonus.len() >= 2 && plain.len() >= 4, "{bonus:?} {plain:?}");
    assert!(bonus.iter().min() > plain.iter().max(), "a bonus hit is the larger: {bonus:?} {plain:?}");
    // the giant gone, the enchant runs out on the tick it says
    s.debug_set_hp(giant, 0);
    s.tick();
    assert!(!lives(&s, giant));
    let said = x(&s, id).enchant_ms;
    assert!(said > 0, "it has a clock now");
    for _ in 0..said / 50 {
        assert!(s.entity(id).unwrap().enchant.is_some());
        hold(&mut s, id, 9500, 10800);
        s.tick();
    }
    assert!(s.entity(id).unwrap().enchant.is_none(), "{said} ms");
    assert_eq!((x(&s, id).enchant_uid, x(&s, id).enchant_next), (-1, 0));
}

// ------------------------------------------------------------------------------------------------------------- 11. counters

#[test]
fn an_evo_musketeers_snipes_and_a_mini_pekkas_bar_count() {
    let mut s = scene(T635, &[("Musketeer", FORM_EVOLUTION), ("Golem", 0)]);
    // played, not put down: a unit of a scene has none
    s.spawn_unit(Team::Blue, "Musketeer_EV1", n(9000, 5000), None).unwrap();
    s.tick();
    let id = find_live(&s, Team::Blue, "Musketeer_EV1")[0].id;
    let full = x(&s, id).snipes_left;
    assert!(full > 0);
    let foe = put(&mut s, Team::Red, "Golem", 9000, 14500);
    let mut left = full;
    for _ in 0..300 {
        hold(&mut s, foe, 9000, 14500);
        hold(&mut s, id, 9000, 5000);
        let shots = s.projectiles().len();
        s.tick();
        let now = x(&s, id).snipes_left;
        if now < left {
            assert_eq!(now, left - 1);
            assert!(s.projectiles().len() >= shots, "a snipe left");
            left = now;
        }
    }
    assert_eq!(left, 0, "all of them fired at a target out of her own reach");
    let mut s = scene(T635, &[("MiniPekka", FORM_HERO)]);
    let id = put(&mut s, Team::Blue, "MiniPekka_hero", 9000, 4000);
    let mut filled = 0;
    for k in 0..900 {
        hold(&mut s, id, 9000, 4000);
        let a = x(&s, id);
        s.tick();
        let b = x(&s, id);
        if a.quest_ms > 0 {
            assert_eq!(b.quest_count > a.quest_count || b.quest_ms > a.quest_ms, a.quest_ms <= 50, "tick {k}: {} ms", a.quest_ms);
            filled += i64::from(a.quest_ms <= 50);
        }
    }
    assert!(filled >= 1, "his bar filled {filled} times");
}

#[test]
fn a_duchess_takes_a_dagger_back_when_her_recharge_says() {
    let mut s = scene_with(T635, &[("Giant", 0)], |c| c.tower_troops = [Some("DaggerDuchess".into()), None]);
    let tower = s.tower_ids(Team::Blue)[1].unwrap();
    let at = s.entity(tower).unwrap().pos;
    let spot = (at.x / K, at.y / K + 4000);
    let foe = put(&mut s, Team::Red, "Giant", spot.0, spot.1);
    for _ in 0..60 {
        hold(&mut s, foe, spot.0, spot.1);
        s.tick();
    }
    s.debug_set_hp(foe, 1);
    run_until(&mut s, 100, |s| !lives(s, foe));
    let mut back = 0;
    for _ in 0..200 {
        let a = x(&s, tower);
        s.tick();
        let b = x(&s, tower);
        if a.recharge_ms > 0 && a.attack_ms == 0 && b.attack_ms == 0 {
            assert_eq!(b.charges > a.charges, a.recharge_ms <= 50, "{} ms, {} then {}", a.recharge_ms, a.charges, b.charges);
            back += i64::from(b.charges > a.charges);
        }
    }
    assert!(back >= 1 && x(&s, tower).recharge_ms == 0, "{back} back, and none to come");
}

// --------------------------------------------------------------------------------------------------------------- 12. holders

#[test]
fn a_captive_says_who_holds_it_and_how() {
    // an Evo Goblin Cage: taken, drawn in, inside, let go
    let mut s = scene(T635, &[("GoblinCage", FORM_EVOLUTION), ("Giant", 0)]);
    let cage = played(&mut s, Team::Blue, "GoblinCage_EV1", 9000, 8000);
    let id = put(&mut s, Team::Red, "Giant", 9000, 9800);
    let uid = s.entity(cage).unwrap().uid();
    let mut states = Vec::new();
    for k in 0..400 {
        let a = x(&s, id);
        if k == 150 {
            s.debug_set_hp(cage, 0);
        }
        s.tick();
        if !lives(&s, id) {
            break;
        }
        let b = x(&s, id);
        if a.held_ticks > 0 {
            assert_eq!(a.held_state != b.held_state, a.held_ticks == 1, "tick {k}: {} for {} ticks, then {}", a.held_state, a.held_ticks, b.held_state);
        }
        if (1..=3).contains(&b.held_state) {
            assert_eq!(b.held_by_uid, uid);
        }
        if states.last() != Some(&b.held_state) {
            states.push(b.held_state);
        }
        let full = s.entity(id).unwrap().max_hp;
        s.debug_set_hp(id, full);
    }
    // (nothing holds it while the cage deploys)
    let names: Vec<&str> = states.iter().skip_while(|k| **k == 0).map(|k| HELD_STATES[*k as usize]).collect();
    assert_eq!(names, vec!["taken", "drawn", "inside", "let_go", "none"]);
    // a Fisherman
    let mut s = scene(T635, &[("Fisherman", 0), ("Giant", 0)]);
    let by = put(&mut s, Team::Blue, "Fisherman", 9000, 8000);
    let id = put(&mut s, Team::Red, "Giant", 9000, 13500);
    let mut drawn = 0;
    for k in 0..120 {
        let (a, from) = (x(&s, id), s.entity(id).unwrap().pos);
        s.tick();
        let (b, at) = (x(&s, id), s.entity(id).unwrap().pos);
        if b.held_state == 2 {
            assert_eq!(b.held_by_uid, s.entity(by).unwrap().uid());
            drawn += 1;
        } else {
            assert_eq!((b.held_by_uid, b.held_state), (-1, 0));
        }
        // a Giant walks 45 a tick: a longer step is the hook's
        assert!((from.y - at.y).abs() <= 120 * K || a.held_state == 2 || b.held_state == 2, "tick {k}: {from:?} to {at:?} and nobody holds it");
    }
    assert!(drawn > 3, "he drew it for {drawn} ticks");
    // an Evo Giant Snowball's ball
    let mut s = scene(T635, &[("Snowball", FORM_EVOLUTION), ("Knight", 0)]);
    let id = put(&mut s, Team::Red, "Knight", 9000, 13000);
    s.spawn_unit(Team::Blue, "Snowball_EV1", n(9000, 12500), None).unwrap();
    let (mut seen, mut ends) = (0, 0);
    for k in 0..80 {
        let a = x(&s, id);
        s.tick();
        let b = x(&s, id);
        if a.held_state >= 2 {
            seen += 1;
            assert_eq!(a.held_ticks == 1, b.held_state == 0, "tick {k}: {} ticks said", a.held_ticks);
            ends += i64::from(b.held_state == 0);
        }
    }
    assert!(seen > 5 && ends == 1, "{seen} ticks held, let go {ends} times");
}

// -------------------------------------------------------------------------------------------------------------- 13. landings

#[test]
fn a_leap_and_a_dash_land_where_and_when_they_say() {
    // where a recorded Hog Rider's river hop began (tests/jump16402.rs)
    let mut s = scene(T635, &[("HogRider", 0)]);
    let id = put(&mut s, Team::Blue, "HogRider", 9500, 12500);
    let mut landed = 0;
    for _ in 0..120 {
        let a = x(&s, id);
        s.tick();
        let (b, e) = (x(&s, id), s.entity(id).unwrap());
        if a.land_ticks > 1 {
            assert_eq!((b.land_ticks, b.land_x, b.land_y), (a.land_ticks - 1, a.land_x, a.land_y));
        } else if a.land_ticks == 1 {
            assert!(!e.jumping, "it lands");
            assert!((e.pos.x - a.land_x as i32).abs() <= 200 * K && (e.pos.y - a.land_y as i32).abs() <= 200 * K, "at ({}, {}), not {:?}", a.land_x, a.land_y, e.pos);
            landed += 1;
        }
    }
    assert_eq!(landed, 1);
    let mut s = scene(T635, &[("Assassin", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "Assassin", 9000, 7000);
    let foe = put(&mut s, Team::Red, "Giant", 9000, 12500);
    let mut dashed = 0;
    for _ in 0..80 {
        hold(&mut s, foe, 9000, 12500);
        let a = x(&s, id);
        s.tick();
        let b = x(&s, id);
        if a.land_ticks > 0 {
            assert_eq!(b.land_ticks, a.land_ticks - 1, "a dash at a unit that stands");
            if a.land_ticks == 1 {
                let p = s.entity(id).unwrap().pos;
                assert!((p.x - a.land_x as i32).abs() <= 10 * K && (p.y - a.land_y as i32).abs() <= 10 * K, "it stops where it said: {p:?}, not ({}, {})", a.land_x, a.land_y);
                dashed += 1;
            }
        }
    }
    assert_eq!(dashed, 1);
}

// --------------------------------------------------------------------------------------------------------------- 14. others

#[test]
fn a_taunt_a_counter_an_uppercut_and_a_newborn_count_down() {
    // the Hero Knight's taunt
    let mut s = scene(T635, &[("Knight", FORM_HERO), ("Giant", 0), ("MiniPekka", 0)]);
    let hero = put(&mut s, Team::Blue, "Knight_hero", 9000, 9000);
    let id = put(&mut s, Team::Red, "MiniPekka", 10500, 11500);
    // a Giant targets only buildings: the taunt is on him and does not turn him
    let deaf = put(&mut s, Team::Red, "Giant", 7500, 11500);
    for _ in 0..3 {
        s.tick();
    }
    press(&mut s);
    let mut taunted = 0;
    for _ in 0..200 {
        for u in [hero, id, deaf] {
            let full = s.entity(u).unwrap().max_hp;
            s.debug_set_hp(u, full);
        }
        let a = x(&s, id);
        if a.taunt_ticks > 0 {
            assert_eq!(a.taunted_by_uid, s.entity(hero).unwrap().uid());
            taunted += 1;
        }
        assert_eq!((x(&s, deaf).taunted_by_uid, x(&s, deaf).taunt_ticks), (-1, 0));
        assert_ne!(s.entity(deaf).unwrap().target, Some(hero));
        s.tick();
        let b = x(&s, id);
        if a.taunt_ticks > 0 {
            assert_eq!(b.taunt_ticks, a.taunt_ticks - 1);
            assert_eq!(s.entity(id).unwrap().target, Some(hero));
        }
    }
    assert!(taunted > 10);
    // an Evo Mega Knight's uppercut comes on the attack special_count says
    let mut s = scene(T635, &[("MegaKnight", FORM_EVOLUTION), ("Golem", 0)]);
    let id = put(&mut s, Team::Blue, "MegaKnight_EV1", 9000, 9000);
    let foe = put(&mut s, Team::Red, "Golem", 9000, 11000);
    let mut threw = 0;
    for _ in 0..300 {
        let full = s.entity(foe).map(|e| e.max_hp).unwrap();
        s.debug_set_hp(foe, full);
        let a = x(&s, id);
        s.tick();
        if a.hit_ticks == 1 && s.entity(id).unwrap().attack_phase == royalesim::entity::AttackPhase::Cooldown {
            let b = x(&s, id);
            assert_eq!(b.special_count < a.special_count, a.special_count > 1, "{} then {}", a.special_count, b.special_count);
            for _ in 0..3 {
                s.tick();
            }
            if a.special_count == 1 {
                assert!(x(&s, foe).z > 0, "the attack it named throws the Golem");
                threw += 1;
            }
        }
    }
    assert!(threw >= 1, "{threw} uppercuts");
    // a Golemite is nobody's target until it says
    let mut s = scene(T635, &[("Golem", 0)]);
    let golem = put(&mut s, Team::Red, "Golem", 9000, 12000);
    let id = put(&mut s, Team::Blue, "Musketeer", 9000, 8000);
    for _ in 0..30 {
        hold(&mut s, golem, 9000, 12000);
        s.tick();
    }
    s.debug_set_hp(golem, 0);
    s.tick();
    let young = s.entities().find(|e| e.spawned_by.is_none() && e.team == Team::Red && e.kind == royalesim::entity::EntityKind::Troop).expect("a Golemite").id;
    let said = x(&s, young).untargetable_ticks;
    assert!(said > 0, "{said}");
    let mut first = None;
    for k in 1..=said + 20 {
        s.tick();
        let free = x(&s, young).untargetable_ticks == 0;
        assert_eq!(free, k >= said, "after {k} ticks of {said}");
        if first.is_none() && s.entity(id).unwrap().target.is_some_and(|t| s.entity(t).is_some_and(|e| e.team == Team::Red && e.kind == royalesim::entity::EntityKind::Troop)) {
            first = Some(k);
        }
    }
    assert_eq!(first, Some(said + 1), "she takes one on the first tick she may");
}

// ----------------------------------------------------------------------------------------------------------------- 15. shots

#[test]
fn a_shot_lands_when_it_says_for_what_it_says() {
    for (unit, foe, spot) in [("Musketeer", "Golem", (9000, 14000)), ("Wizard", "Golem", (9000, 13500)), ("Musketeer", "tower", (0, 0)), ("ElectroDragon", "Golem", (9000, 12500))] {
        let mut s = scene(T635, &[(unit, 0), ("Golem", 0)]);
        let (id, target, at) = if foe == "tower" {
            let t = s.tower_ids(Team::Red)[1].unwrap();
            let p = s.entity(t).unwrap().pos;
            let at = (p.x / K, p.y / K - 6000);
            (put(&mut s, Team::Blue, unit, at.0, at.1), t, at)
        } else {
            let t = put(&mut s, Team::Red, foe, spot.0, spot.1);
            (put(&mut s, Team::Blue, unit, 9000, 9000), t, (9000, 9000))
        };
        let mut said: std::collections::BTreeMap<i64, (i64, i64, i64)> = Default::default();
        let mut landed = 0;
        for k in 0..160i64 {
            hold(&mut s, id, at.0, at.1);
            if foe != "tower" {
                hold(&mut s, target, spot.0, spot.1);
            }
            let before = hp(&s, target);
            s.tick();
            let lost = before - hp(&s, target);
            let mine: Vec<ShotExtras> = (0..s.projectiles().len()).filter(|j| s.projectiles()[*j].firer == Some(id)).map(|j| s.shot_extras(j, &FlightRow::default()).unwrap()).collect();
            let due: Vec<(i64, i64, i64)> = said.values().copied().filter(|q| q.0 == k).collect();
            let gone: Vec<i64> = said.iter().filter(|(u, _)| !mine.iter().any(|m| m.uid == **u)).map(|(u, _)| *u).collect();
            assert_eq!(gone.len(), due.len(), "{unit} at {foe}: after {k} ticks");
            if !due.is_empty() {
                assert_eq!(lost, due.iter().map(|d| d.1).sum::<i64>(), "{unit} at {foe}: the damage said");
                landed += 1;
            }
            for u in gone {
                said.remove(&u);
            }
            for m in mine {
                assert_eq!(m.firer_uid, s.entity(id).unwrap().uid());
                assert_eq!(m.exact, i64::from(foe == "tower" || m.kind == 1), "{unit}: {m:?}");
                let at = k + m.ticks_left;
                let first = said.entry(m.uid).or_insert((at, m.damage, m.kind));
                assert_eq!(first.0, at, "{unit} at {foe}: the tick it said first stands: {m:?}");
            }
        }
        assert!(landed >= 2, "{unit} at {foe}: {landed} landings");
    }
    // A Musketeer's shot deals its whole damage to a crown tower, so the share is not seen above. A Hero Bowler's siege
    // shells take half theirs off one (tests/hero_bowler.rs: 192 of 384 at level 11): each says the half, and every
    // drop of the tower is what a shell said.
    let mut s = scene(T635, &[("Bowler", FORM_HERO)]);
    let tower = s.entities().find(|e| e.team == Team::Red && e.kind == royalesim::entity::EntityKind::PrincessTower && e.pos.x < n(9000, 0).x).expect("red's left princess tower").id;
    let hero = played(&mut s, Team::Blue, "Bowler_hero", 3500, 14500);
    for _ in 0..40 {
        hold(&mut s, hero, 3500, 14500);
        s.tick();
    }
    s.press_ability_button(Team::Blue, 0).unwrap_or_else(|e| panic!("the press: {e:?}"));
    let (mut said, mut drops) = (std::collections::BTreeSet::new(), Vec::new());
    for _ in 0..200 {
        let before = hp(&s, tower);
        s.tick();
        let lost = before - hp(&s, tower);
        for j in 0..s.projectiles().len() {
            let q = &s.projectiles()[j];
            if q.firer == Some(hero) && q.target == tower {
                let m = s.shot_extras(j, &FlightRow::default()).unwrap();
                assert!(m.crown_damage < m.unit_damage, "the scene drifted: the shell's whole damage on the tower: {m:?}");
                assert_eq!(m.damage, m.crown_damage, "a shell at a crown tower says the tower's share: {m:?}");
                said.insert(m.damage);
            }
        }
        if lost > 0 {
            drops.push(lost);
        }
    }
    assert!(!said.is_empty() && drops.len() >= 2, "vacuous: {said:?} said, {drops:?} dropped");
    assert!(drops.iter().all(|d| said.contains(d)), "the tower lost {drops:?}, the shells said {said:?}");
}

// ---------------------------------------------------------------------------------------------------------------- 16. spells

/// Cast `spell` at (x, y) and follow each object: effect_ticks and left_ticks fall by one a tick, and the object is gone on
/// the tick left_ticks names. Returns what it cast did to `foe` on the ticks an effect was said for, and how many effects
/// were said for a tick the object stays past.
fn follows(table: CardTable, spell: &str, at: (i32, i32), foe: &str, ticks: u32) -> (usize, usize, i64, usize) {
    let mut s = scene(table, &[(spell, 0), (foe, 0)]);
    let id = put(&mut s, Team::Red, foe, at.0, at.1);
    s.spawn_unit(Team::Blue, spell, n(at.0, at.1), None).unwrap_or_else(|e| panic!("{spell}: {e:?}"));
    let (mut gone, mut effects, mut lost_then, mut early) = (0, 0, 0, 0);
    for k in 0..ticks {
        hold(&mut s, id, at.0, at.1);
        let a: Vec<SpellExtras> = (0..s.spells().len()).map(|j| s.spell_extras(j, &FlightRow::default()).unwrap()).collect();
        let before = hp(&s, id);
        // a Lightning's bolt falls on the tick named and stands among the shots for the tick it takes to land
        let bolt = (0..s.projectiles().len()).any(|j| s.shot_extras(j, &FlightRow::default()).unwrap().ticks_left == 1);
        s.tick();
        let b: Vec<SpellExtras> = (0..s.spells().len()).map(|j| s.spell_extras(j, &FlightRow::default()).unwrap()).collect();
        let lost = before - hp(&s, id);
        for q in a.iter().filter(|q| q.uid > 0) {
            match b.iter().find(|w| w.uid == q.uid) {
                None => {
                    assert_eq!(q.left_ticks, 1, "{spell}: tick {k}: {q:?} is gone");
                    gone += 1;
                }
                Some(w) => assert_eq!(w.left_ticks, q.left_ticks - 1, "{spell}: tick {k}: {q:?} then {w:?}"),
            }
            if q.effect_ticks == 1 {
                effects += 1;
                lost_then += lost;
                early += usize::from(q.left_ticks > 1);
            }
        }
        let said: i64 = a.iter().filter(|q| q.effect_ticks == 1).count() as i64;
        assert!(lost == 0 || said > 0 || bolt || a.iter().all(|q| q.damage == 0), "{spell}: tick {k}: {lost} lost and no effect said: {a:?}");
    }
    (gone, effects, lost_then, early)
}

#[test]
fn a_spell_object_does_its_next_thing_when_it_says() {
    for (table, spell) in [(T635, "Fireball"), (T635, "Rocket"), (T635, "Lightning"), (T635, "Snowball"), (T635, "Arrows"), (T635, "Poison"), (T456, "Fireball"), (T456, "Arrows")] {
        let (gone, effects, lost, early) = follows(table, spell, (9000, 12000), "Golem", 260);
        assert!(gone > 0 && effects > 0, "{table:?} {spell}: {gone} gone, {effects} effects");
        // a pulsing area and a striking one act before they end: their next effect is not their end
        assert!(early > 0 || !(spell == "Poison" || spell == "Lightning"), "{table:?} {spell}: every effect said for its end ({effects})");
        assert!(lost > 0 || spell == "Poison" || spell == "Lightning", "{table:?} {spell}: took nothing on the ticks it named");
    }
}

#[test]
fn every_arrow_lands_on_its_own_tick_and_point() {
    for table in [T635, T456] {
        let mut s = scene(table, &[("Arrows", 0)]);
        s.spawn_unit(Team::Blue, "Arrows", n(9000, 20000), None).unwrap();
        let mut said: std::collections::BTreeMap<(i64, i64, i64), i64> = Default::default();
        let (mut landed, mut most) = (0, 0);
        for k in 0..120i64 {
            s.tick();
            let mut now = std::collections::BTreeSet::new();
            for j in 0..s.spells().len() {
                let e = s.spell_extras(j, &FlightRow::default()).unwrap();
                most = most.max(e.arrows.len());
                assert_eq!(e.hits_left, e.arrows.len() as i64);
                for a in &e.arrows {
                    let key = (e.uid, a.aim_x, a.aim_y);
                    now.insert(key);
                    assert_eq!(*said.entry(key).or_insert(k + a.ticks_left), k + a.ticks_left, "an arrow's tick stands");
                }
            }
            let gone: Vec<_> = said.iter().filter(|(q, _)| !now.contains(*q)).map(|(q, v)| (*q, *v)).collect();
            for (q, v) in gone {
                assert_eq!(v, k, "it lands when it said");
                said.remove(&q);
                landed += 1;
            }
        }
        assert!(landed >= 10 && most >= 3, "{table:?}: {landed} arrows, {most} at once");
    }
}

// ----------------------------------------------------------------------------------------------------------- 17. coming down

#[test]
fn what_comes_down_is_listed_with_its_countdown_and_what_it_becomes() {
    // the Hero Balloon's trooper
    let mut s = scene(T635, &[("Balloon", FORM_HERO), ("Knight", 0)]);
    put(&mut s, Team::Blue, "Balloon_hero", 9000, 14000);
    let foe = put(&mut s, Team::Red, "Knight", 9000, 18500);
    for _ in 0..20 {
        hold(&mut s, foe, 9000, 18500);
        s.tick();
    }
    press(&mut s);
    check_arrivals(&mut s, "throw", 120, |s| hold(s, foe, 9000, 18500));
    // an Evo Furnace's spirits
    let mut s = scene(T635, &[("FirespiritHut", FORM_EVOLUTION), ("Golem", 0)]);
    let f = played(&mut s, Team::Blue, "FirespiritHut_EV1", 9000, 9000);
    let foe = put(&mut s, Team::Red, "Golem", 9000, 13500);
    check_arrivals(&mut s, "spirit", 200, |s| {
        hold(s, foe, 9000, 13500);
        hold(s, f, 9000, 9000);
    });
    // a Hero Ice Wizard's cube
    let mut s = scene(T635, &[("IceWizard", FORM_HERO), ("Golem", 0)]);
    put(&mut s, Team::Blue, "IceWizard_hero", 9000, 9000);
    let foe = put(&mut s, Team::Red, "Golem", 9000, 13500);
    for _ in 0..60 {
        hold(&mut s, foe, 9000, 13500);
        s.tick();
    }
    press(&mut s);
    check_arrivals(&mut s, "cube", 60, |s| hold(s, foe, 9000, 13500));
    // a Little Prince's guard
    let mut s = scene(T635, &[("LittlePrince", 0)]);
    put(&mut s, Team::Blue, "LittlePrince", 9000, 9000);
    for _ in 0..3 {
        s.tick();
    }
    press(&mut s);
    check_arrivals(&mut s, "guard", 60, |_| {});
}

/// Run `ticks`: a listed `kind` falls by one a tick, and on its last a new unit of the kind it becomes stands near its aim.
fn check_arrivals(s: &mut BattleState, kind: &str, ticks: u32, mut each: impl FnMut(&mut BattleState)) {
    let mut came = 0;
    for k in 0..ticks {
        each(s);
        let a: Vec<AreaExtras> = s.area_extras().into_iter().filter(|r| AREA_KINDS[r.kind as usize] == kind).collect();
        let old: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.tick();
        for r in &a {
            assert!(r.becomes >= 0 && r.count > 0 && r.left_ticks > 0, "{r:?}");
            if r.left_ticks == 1 {
                let unit = &s.config().cards.get(r.becomes as u16).unit_name;
                let near = s.entities().any(|e| !old.contains(&e.id) && s.config().cards.get(e.card_idx).unit_name == *unit && (i64::from(e.pos.x) - r.aim_x).abs() < i64::from(1500 * K) && (i64::from(e.pos.y) - r.aim_y).abs() < i64::from(2500 * K));
                assert!(near, "{kind}: tick {k}: no {unit} at {r:?}");
                came += 1;
            }
        }
    }
    assert!(came > 0, "{kind}: never came");
}

// ------------------------------------------------------------------------------------------------------- 18. hand and buttons

#[test]
fn an_empty_slot_fills_when_it_says_and_a_button_opens_when_it_says() {
    let mut s = scene(T635, &[("MegaMinion", FORM_HERO)]);
    let held = |s: &BattleState, k: usize| s.hand_card(Team::Blue, k).map(|c| s.config().cards.get(c).name.clone());
    // the first empty slot fills at once, the second waits for the refill's clock
    let mut waited = Vec::new();
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        let slot = (0..HAND_SIZE).find(|k| held(&s, *k).is_ok_and(|c| s.check_deploy(Team::Blue, &c, n(9000, 8000)).is_ok())).expect("a playable card");
        let card = held(&s, slot).unwrap();
        s.deploy(Team::Blue, &card, n(9000, 8000)).expect("the play");
        s.tick();
        let mut k = 0;
        while s.hand_card(Team::Blue, slot).is_err() && k < 200 {
            let said = s.refill_ms(Team::Blue);
            s.tick();
            assert_eq!(s.hand_card(Team::Blue, slot).is_ok(), said <= 50, "{said} ms said");
            k += 1;
        }
        waited.push(k);
    }
    assert!(waited[1] > 5 && waited[1] < 200, "{waited:?}");
    let mut s = scene(T635, &[("MegaMinion", FORM_HERO), ("Giant", 0)]);
    put(&mut s, Team::Blue, "MegaMinion_hero", 9000, 9000);
    let foe = put(&mut s, Team::Red, "Giant", 9000, 13000);
    let mut opened = false;
    for _ in 0..400 {
        hold(&mut s, foe, 9000, 13000);
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        let w = s.button_windows(Team::Blue)[0].clone();
        let free = s.check_ability_button(Team::Blue, 0).is_ok();
        assert!(!(w.opens_ticks > 0 && free), "{w:?} and the press is taken");
        if w.opens_ticks == 1 {
            s.tick();
            assert_eq!(s.button_windows(Team::Blue)[0].opens_ticks, 0);
            opened = true;
        }
        s.tick();
    }
    assert!(opened, "his button never opened");
}

// ------------------------------------------------------------------------------------------------------------ 19. base units

#[test]
fn every_unit_type_names_its_base() {
    for table in [T635, T456, CardTable::Client15535] {
        let db = CardDb::load_table(table).unwrap();
        let (text, _) = CardDb::table_text(table).unwrap();
        let (names, _) = royalesim::py::unit_types_of(&db);
        let bases = royalesim::py::unit_bases_of(&db, &text, &names).unwrap();
        assert_eq!(names.len(), bases.len());
        let of = |n: &str| names.iter().position(|x| x == n).map(|k| bases[k].as_str());
        for b in &bases {
            assert!(names.contains(b), "{table:?}: {b} is no unit type");
            assert_eq!(of(b), Some(b.as_str()), "{table:?}: a base is its own");
        }
        for n in ["Skeleton", "Graveyard_rework_Skeleton", "SkeletonKingSkeleton", "SkeletonArmy_EV1_Soldier", "SkeletonArmy_EV1_Spectral", "Skeleton_EV1"] {
            if let Some(b) = of(n) {
                assert_eq!(b, "Skeleton", "{table:?}: {n}");
            }
        }
        for (n, b) in [("KnightHero", "Knight"), ("Knight_EV1", "Knight"), ("BowlerHero_Siege", "Bowler"), ("WizardHero_air", "Wizard"), ("MusketeerTurret", "MusketeerTurret"), ("Golem", "Golem"), ("Golemite", "Golemite"), ("KingTower", "KingTower"), ("electro_dragon_ev1", "ElectroDragon")] {
            if let Some(got) = of(n) {
                assert_eq!(got, b, "{table:?}: {n}");
            }
        }
    }
}

// --------------------------------------------------------------------------------------------------------------- 20. heights

/// The heights of `id` over `ticks`, each where the last one's vz said.
fn heights(s: &mut BattleState, id: EntityId, ticks: u32, what: &str, mut each: impl FnMut(&mut BattleState)) -> Vec<i64> {
    let mut out = Vec::new();
    for k in 0..ticks {
        each(s);
        let a = x(s, id);
        s.tick();
        if !lives(s, id) {
            break;
        }
        let b = x(s, id);
        assert_eq!(b.z, a.z + a.vz, "{what}: tick {k}: {} and {} a tick, then {}", a.z, a.vz, b.z);
        out.push(b.z);
    }
    out
}

/// The part of `z` off `own`, with nothing but `own` around it.
fn off(z: &[i64], own: i64) -> Vec<i64> {
    let a = z.iter().position(|v| *v != own).unwrap_or(z.len());
    let b = z.iter().rposition(|v| *v != own).map_or(a, |b| b + 1);
    z[a..b].to_vec()
}

#[test]
fn a_unit_stands_as_high_as_it_says() {
    let mut s = scene(T635, &[("BabyDragon", 0)]);
    let id = put(&mut s, Team::Blue, "BabyDragon", 9000, 5000);
    assert_eq!(heights(&mut s, id, 20, "a flier", |_| {}), vec![3500; 20]);
    // a Hog Rider over the river
    let mut s = scene(T635, &[("HogRider", 0)]);
    let id = put(&mut s, Team::Blue, "HogRider", 9500, 12500);
    let z = off(&heights(&mut s, id, 120, "the Hog Rider", |_| {}), 0);
    assert!(z.len() >= 10 && z[..4] == [500, 1000, 1500, 1750] && z[z.len() - 3..] == [1750, 1500, 1000], "{z:?}");
    assert!((2500..=4000).contains(z.iter().max().unwrap()), "{z:?}");
    // a Mega Knight's dash
    let mut s = scene(T635, &[("MegaKnight", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "MegaKnight", 9000, 7000);
    let foe = put(&mut s, Team::Red, "Giant", 9000, 12500);
    let z = heights(&mut s, id, 60, "the Mega Knight", |s| hold(s, foe, 9000, 12500));
    assert_eq!(off(&z, 0), vec![500, 1000, 1500, 2000, 2250, 2500, 2750, 3000, 2750, 2500, 2250, 2000, 1500, 1000, 500]);
    // his evolution's uppercut
    let mut s = scene(T635, &[("MegaKnight", FORM_EVOLUTION), ("Golem", 0)]);
    put(&mut s, Team::Blue, "MegaKnight_EV1", 9000, 9000);
    let foe = put(&mut s, Team::Red, "Golem", 9000, 11000);
    let z = heights(&mut s, foe, 300, "the Golem", |s| {
        let full = s.entity(foe).map_or(1, |e| e.max_hp);
        s.debug_set_hp(foe, full);
    });
    let up = z.iter().position(|v| *v > 0).expect("he throws it");
    // its last step goes below the ground, as the second engine's does
    assert_eq!(z[up..up + 20], [1687, 3178, 4474, 5575, 6480, 7190, 7705, 8024, 8148, 8060, 7776, 7297, 6623, 5753, 4688, 3428, 1972, 321, -1543, 0]);
    // an Evo Royal Hog's fall, 12 ticks after the blow that starts it
    let mut s = scene(T635, &[("RoyalHogs", FORM_EVOLUTION)]);
    s.spawn_unit(Team::Blue, "RoyalHogs_EV1", n(9000, 8000), None).expect("the hogs");
    for _ in 0..30 {
        s.tick();
    }
    let id = s.entities().find(|e| e.team == Team::Blue && e.flying).expect("a hog in the air").id;
    let less = s.entity(id).unwrap().max_hp * 98 / 100;
    assert!(s.debug_set_hp(id, less));
    let z = heights(&mut s, id, 20, "the hog", |_| {});
    let a = z.iter().position(|v| *v < 4000).expect("it falls");
    assert_eq!(z[a..a + 11], [3600, 3200, 2800, 2400, 2000, 1600, 1200, 800, 400, 0, 0]);
    // the Vines hold a flier on the ground
    let mut s = scene(T635, &[("Vines", 0), ("BabyDragon", 0)]);
    let id = put(&mut s, Team::Red, "BabyDragon", 9000, 12000);
    s.spawn_unit(Team::Blue, "Vines", n(9000, 12000), None).unwrap();
    let z = heights(&mut s, id, 120, "the caught Baby Dragon", |_| {});
    assert_eq!(off(&z, 3500), vec![0; 40], "40 ticks");
    // and so does an Evo Hunter's net, which lets it down and up again over four ticks
    let mut s = scene(T635, &[("Hunter", FORM_EVOLUTION), ("ElectroDragon", 0)]);
    let by = played(&mut s, Team::Blue, "Hunter_EV1", 9000, 9000);
    let id = put(&mut s, Team::Red, "ElectroDragon", 9000, 12000);
    let z = heights(&mut s, id, 160, "the netted Electro Dragon", |s| {
        for u in [by, id] {
            let full = s.entity(u).map_or(1, |e| e.max_hp);
            s.debug_set_hp(u, full);
        }
    });
    let a = z.iter().position(|v| *v < 3500).expect("he nets it");
    let mut want = vec![2625, 1750, 875];
    want.extend([0; 54]);
    want.extend([875, 1750, 2625, 3500]);
    assert_eq!(z[a..a + want.len()], want[..], "down and up again by quarters, as the client's shots at a netted unit say too");
}

#[test]
fn a_fireball_flies_the_arc_it_says() {
    let mut s = scene(T635, &[("Fireball", 0)]);
    s.spawn_unit(Team::Blue, "Fireball", n(9000, 23000), None).unwrap();
    let f = FlightRow { gravity: 50, ..FlightRow::default() };
    let height = |s: &BattleState| s.spell_extras(0, &f).map(|e| (e.z.unwrap(), e.vz.unwrap(), e.left_ticks)).unwrap();
    let mut z: Vec<i64> = Vec::new();
    for _ in 0..80 {
        let said = (!s.spells().is_empty()).then(|| height(&s)).map(|(z, vz, left)| (z + vz, left));
        s.tick();
        match (said, s.spells().is_empty()) {
            (Some((next, _)), false) => assert_eq!(height(&s).0, next),
            (Some((next, left)), true) => assert_eq!((next, left), (0, 1), "it comes down on its point"),
            _ => {}
        }
        if !s.spells().is_empty() {
            z.push(height(&s).0);
        }
    }
    // straight up the arena, 600 a tick over 20000: 33 whole ticks, g 50
    assert!(z.len() > 25 && z[0] >= 4200, "{z:?}");
    let t = z.iter().enumerate().max_by_key(|q| q.1).unwrap().0;
    assert!((z.len() / 3..z.len() * 2 / 3).contains(&t), "its top is in the middle: {z:?}");
}

#[test]
fn a_bola_and_a_hook_fly_as_high_as_they_should() {
    // a RamRiderBola leaves from its row's ConstantHeight, 3000
    let mut s = scene(T635, &[("RamRider", 0), ("Giant", 0)]);
    let reads = royalesim::py::read_names(s.cards(), &CardDb::table_text(T635).expect("the table").0, T635).expect("the reads");
    played(&mut s, Team::Blue, "RamRider", 9000, 9000);
    put(&mut s, Team::Red, "Giant", 9000, 13500);
    let mut first = None;
    for _ in 0..120 {
        s.tick();
        if let Some(p) = s.projectiles().iter().find(|p| p.firer_card.is_some_and(|c| s.cards().get(c).unit_name == "RamRider")) {
            first = Some(s.shot_heights(p, &reads.shot_flight(p)));
            break;
        }
    }
    let (start, z, _) = first.expect("she throws it");
    assert_eq!((start, z), (3000, 3000));
    // a Fisherman's hook: its flight counts from where it appears, 450 for its first two ticks (client 17.456)
    let mut s = scene(T635, &[("Fisherman", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "Fisherman", 13307, 8084);
    let foe = put(&mut s, Team::Red, "Giant", 14709, 13889);
    let mut seen = Vec::new();
    for _ in 0..80 {
        hold(&mut s, id, 13307, 8084);
        hold(&mut s, foe, 14709, 13889);
        s.tick();
        if let Some(k) = s.projectiles().iter().position(|p| p.hook == Some(id)) {
            seen.push(s.shot_extras(k, &FlightRow { start: 450, ..FlightRow::default() }).unwrap().z.unwrap());
        }
    }
    assert_eq!(seen[..6], [450, 450, 375, 300, 225, 150], "{seen:?}");
}

#[test]
fn a_shot_flies_on_at_the_height_of_a_target_that_is_gone() {
    let mut s = scene(T635, &[("Musketeer", 0), ("BabyDragon", 0)]);
    let id = put(&mut s, Team::Blue, "Musketeer", 9000, 12000);
    let foe = put(&mut s, Team::Red, "BabyDragon", 9000, 18000);
    let f = FlightRow { start: 450, ..FlightRow::default() };
    let shot = |s: &BattleState| s.projectiles().iter().position(|p| p.firer == Some(id)).map(|k| s.shot_extras(k, &f).unwrap());
    for _ in 0..80 {
        hold(&mut s, foe, 9000, 18000);
        s.tick();
        if shot(&s).is_some() {
            break;
        }
    }
    s.tick();
    let mut last = shot(&s).expect("it flies");
    assert!(last.ticks_left >= 3, "{last:?}");
    s.debug_set_hp(foe, 0);
    s.tick();
    assert!(!lives(&s, foe));
    // its slot goes to a unit on the ground
    let next = put(&mut s, Team::Red, "Knight", 3500, 22000);
    assert_eq!(next.index, foe.index);
    let mut flew = 0;
    while let Some(e) = shot(&s).filter(|e| e.uid == last.uid) {
        assert_eq!(e.z.unwrap(), last.z.unwrap() + last.vz.unwrap());
        (last, flew) = (e, flew + 1);
        s.tick();
    }
    assert!(flew >= 2 && last.z.unwrap() + last.vz.unwrap() == 3500, "{flew} {last:?}");
    // and at the ground at a flier the Vines held there as it died, whatever its row says
    let mut s = scene(T635, &[("Musketeer", 0), ("BabyDragon", 0), ("Vines", 0)]);
    let id = put(&mut s, Team::Blue, "Musketeer", 9000, 12000);
    let foe = put(&mut s, Team::Red, "BabyDragon", 9000, 18000);
    s.spawn_unit(Team::Blue, "Vines", n(9000, 18000), None).unwrap();
    let shot = |s: &BattleState| s.projectiles().iter().position(|p| p.firer == Some(id)).map(|k| s.shot_extras(k, &f).unwrap());
    let mut flying = None;
    for _ in 0..120 {
        hold(&mut s, foe, 9000, 18000);
        hold(&mut s, id, 9000, 12000);
        s.tick();
        flying = shot(&s).filter(|e| e.ticks_left >= 3 && x(&s, foe).grounded_ms > 400 && x(&s, foe).z == 0);
        if flying.is_some() {
            break;
        }
    }
    let uid = flying.expect("a shot at it on the ground").uid;
    s.debug_set_hp(foe, 0);
    let mut end = None;
    for _ in 0..20 {
        s.tick();
        match shot(&s).filter(|e| e.uid == uid) {
            Some(e) => end = Some(e.z.unwrap() + e.vz.unwrap()),
            None => break,
        }
    }
    assert_eq!(end, Some(0));
}

#[test]
fn heights_are_null_only_where_the_table_does_not_say_how_a_thing_flies() {
    // (table, a shot's height is a number, a cast spell's is, a thrown spell's is)
    for (table, shot, cast, thrown) in [
        (CardTable::Client15535, false, true, false),
        (CardTable::Client160402017Install, false, false, false),
        (T635, true, true, true),
        (T456, true, true, true),
    ] {
        let mut s = scene(table, &[("Musketeer", 0), ("Fireball", 0), ("Log", 0)]);
        let reads = royalesim::py::read_names(s.cards(), &CardDb::table_text(table).expect("the table").0, table).expect("the reads");
        let id = put(&mut s, Team::Blue, "Musketeer", 9000, 9000);
        put(&mut s, Team::Red, "Giant", 9000, 14000);
        s.spawn_unit(Team::Blue, "Fireball", n(9000, 20000), None).unwrap();
        s.spawn_unit(Team::Blue, "Log", n(5000, 12000), None).unwrap();
        let mut seen = [0; 3];
        for _ in 0..60 {
            s.tick();
            for (k, p) in s.projectiles().iter().enumerate().filter(|(_, p)| p.firer == Some(id)) {
                let e = s.shot_extras(k, &reads.shot_flight(p)).unwrap();
                assert_eq!((e.z.is_some(), e.vz.is_some()), (shot, shot), "{table:?}: a shot");
                seen[0] += 1;
            }
            for (k, q) in s.spells().iter().enumerate() {
                let e = s.spell_extras(k, &reads.spell_flight(q)).unwrap();
                let (log, want) = if s.cards().get(q.card).name == "Log" { (2, thrown) } else { (1, cast) };
                assert_eq!((e.z.is_some(), e.vz.is_some()), (want, want), "{table:?}: {}", s.cards().get(q.card).name);
                seen[log] += 1;
            }
        }
        assert!(seen.iter().all(|k| *k > 0), "{table:?}: {seen:?}");
    }
}

#[test]
fn arrows_bombs_and_bolts_stand_as_high_as_they_should() {
    // a red volley at (5500, 12500), every arrow of a wave at one height; ArrowsSpell's Gravity is 50
    let f = FlightRow { gravity: 50, ..FlightRow::default() };
    let mut s = scene(T635, &[("Arrows", 0)]);
    s.spawn_unit(Team::Red, "Arrows", n(5500, 12500), None).unwrap();
    let mut seen = Vec::new();
    for _ in 0..40 {
        s.tick();
        if let Some(e) = s.spells().iter().position(|q| q.team == Team::Red).and_then(|j| s.spell_extras(j, &f)) {
            let z: Vec<i64> = e.arrows.iter().map(|a| a.z.unwrap()).collect();
            assert!(z.windows(2).all(|w| w[0] == w[1]), "{z:?}");
            seen.extend(z.first().copied());
        }
    }
    let first = seen.iter().position(|z| *z != 4200).expect("it flies");
    assert_eq!(seen[first..first + 4], [4270, 4290, 4260, 4180], "{seen:?}");
    // an Evo Cannon's bombs, by what each drops a tick and from where
    let mut s = scene(T635, &[("Cannon", FORM_EVOLUTION)]);
    s.spawn_unit(Team::Blue, "Cannon_EV1", n(9000, 9000), None).unwrap();
    let mut falls: std::collections::BTreeMap<i32, Vec<i64>> = Default::default();
    for _ in 0..120 {
        s.tick();
        for j in 0..s.spells().len() {
            if let royalesim::spell::SpellMotion::Flight { pos, .. } = &s.spells()[j].motion {
                let (x, e) = (pos.x / K, s.spell_extras(j, &f).unwrap());
                falls.entry(x).or_default().push(e.z.unwrap());
            }
        }
    }
    for (x, top, a_tick, ticks) in [(1500, 80_000, 3076, 26), (6500, 80_000, 3636, 22), (5000, 70_000, 2916, 24)] {
        let z = falls.get(&x).unwrap_or_else(|| panic!("no bomb at {x}: {falls:?}"));
        let from = z.iter().rposition(|v| *v == top).expect("it starts up there");
        let mut want: Vec<i64> = (0..=ticks).map(|k| top - a_tick * k).collect();
        want.push(0);
        assert_eq!(z[from..], want[..], "the bomb at {x}");
    }
    // a Lightning's bolt, for the one tick it stands
    let mut s = scene(T635, &[("Lightning", 0), ("Giant", 0)]);
    put(&mut s, Team::Red, "Giant", 9000, 19000);
    s.spawn_unit(Team::Blue, "Lightning", n(9000, 19000), None).unwrap();
    let mut bolts = Vec::new();
    for _ in 0..40 {
        s.tick();
        bolts.extend((0..s.projectiles().len()).map(|j| s.shot_extras(j, &FlightRow::default()).unwrap()).map(|e| (e.z, e.vz)));
    }
    assert_eq!(bolts, [(Some(10), Some(-10))]);
}

#[test]
fn a_shots_height_goes_where_its_vz_said_and_ends_on_its_target() {
    for (unit, foe, at, start) in [("Musketeer", "Golem", (9000, 14000), 450), ("BabyDragon", "Cannon", (9000, 12000), 5400), ("Musketeer", "BabyDragon", (9000, 14000), 450)] {
        let mut s = scene(T635, &[(unit, 0), (foe, 0)]);
        let id = put(&mut s, Team::Blue, unit, 9000, 9000);
        let target = put(&mut s, Team::Red, foe, at.0, at.1);
        let f = FlightRow { start: if unit == "BabyDragon" { 1900 } else { 450 }, ..FlightRow::default() };
        let end = if foe == "BabyDragon" { 3500 } else { 0 };
        let mut said: std::collections::BTreeMap<u32, i64> = Default::default();
        let (mut seen, mut flew) = (0, 0);
        for _ in 0..120 {
            hold(&mut s, id, 9000, 9000);
            hold(&mut s, target, at.0, at.1);
            s.tick();
            let mut now: std::collections::BTreeMap<u32, i64> = Default::default();
            for p in s.projectiles().iter().filter(|p| p.firer == Some(id)) {
                let (from, z, vz) = s.shot_heights(p, &f);
                assert_eq!(from, start, "{unit}: it leaves from its firer's height and its row's");
                match said.get(&p.tag.uid) {
                    Some(next) => {
                        assert_eq!(z, *next, "{unit} at {foe}");
                        flew += 1;
                    }
                    None => {
                        assert_eq!(z, start);
                        seen += 1;
                    }
                }
                now.insert(p.tag.uid, z + vz);
            }
            for (uid, z) in &said {
                assert!(now.contains_key(uid) || *z == end, "{unit} at {foe}: gone at {z}, not {end}");
            }
            said = now;
        }
        assert!(seen >= 2 && flew >= 4, "{unit} at {foe}: {seen} shots, {flew} steps");
    }
}

/// `v` without what is kept for a reader alone, as a save made before RoyaleSim 0.1.73 has it.
fn without_shown(v: &mut serde_json::Value) -> usize {
    match v {
        serde_json::Value::Object(o) => {
            let here = ["shown", "throws_shown"].iter().filter(|k| o.remove(**k).is_some()).count();
            here + o.values_mut().map(without_shown).sum::<usize>()
        }
        serde_json::Value::Array(a) => a.iter_mut().map(without_shown).sum(),
        _ => 0,
    }
}

#[test]
fn what_is_kept_for_a_reader_moves_nothing() {
    let mut s = scene(T635, &[("MegaKnight", FORM_EVOLUTION), ("Hunter", FORM_EVOLUTION), ("HogRider", 0), ("Monk", 0), ("Balloon", FORM_HERO), ("BabyDragon", 0)]);
    for (team, unit, x, y) in [
        (Team::Blue, "MegaKnight_EV1", 9000, 9000),
        (Team::Red, "Knight", 9000, 11000),
        (Team::Blue, "HogRider", 3500, 13000),
        (Team::Red, "BabyDragon", 12000, 18000),
        (Team::Blue, "Hunter_EV1", 12000, 14000),
        (Team::Blue, "Musketeer", 14500, 12000),
        (Team::Red, "Monk", 14500, 18500),
        (Team::Blue, "Balloon_hero", 6000, 14000),
        (Team::Red, "Knight", 6000, 18500),
    ] {
        put(&mut s, team, unit, x, y);
    }
    let mut stripped = 0;
    for k in 0..200 {
        if k == 20 {
            press(&mut s);
        }
        s.tick();
        if k % 8 != 3 {
            continue;
        }
        let mut v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a save is JSON");
        let n = without_shown(&mut v);
        if n == 0 {
            continue;
        }
        stripped += n;
        let mut bare = BattleState::load(&serde_json::to_vec(&v).unwrap()).expect("a save without it loads");
        let mut with = BattleState::load(&s.save()).expect("its own save loads");
        assert_eq!(bare.state_hash(), with.state_hash(), "tick {k}: it is in no hash");
        if k % 40 == 3 {
            // to the end of the battle
            while !with.is_done() {
                bare.tick();
                with.tick();
                assert_eq!(bare.state_hash(), with.state_hash(), "from tick {k}: a rule read it");
            }
            assert!(bare.is_done());
        }
    }
    assert!(stripped > 20, "{stripped} values stripped");
}

// ----------------------------------------------------------------------------------------------- 22. how far, and how many more

/// Put `unit` down for red at each point, cast or fire `act`, run `ticks`, and give back what each lost at most in one tick.
fn losses(s: &mut BattleState, ids: &[(EntityId, i32, i32)], ticks: u32, mut each: impl FnMut(&mut BattleState)) -> Vec<i64> {
    let mut most = vec![0i64; ids.len()];
    for _ in 0..ticks {
        for (id, px, py) in ids {
            hold(s, *id, *px, *py);
        }
        each(s);
        let before: Vec<i64> = ids.iter().map(|i| hp(s, i.0)).collect();
        s.tick();
        for (k, id) in ids.iter().enumerate() {
            most[k] = most[k].max(before[k] - hp(s, id.0));
        }
    }
    most
}

#[test]
fn a_spell_hits_as_far_as_its_radius_and_a_roll_as_its_box_says() {
    let f = FlightRow::default();
    // a Fireball between two Giants, one a little inside its radius and one a little outside, edge to point
    let mut s = scene(T635, &[("Fireball", 0), ("Giant", 0)]);
    s.spawn_unit(Team::Blue, "Fireball", n(9000, 21000), None).unwrap();
    s.tick();
    let e = s.spell_extras(0, &f).unwrap();
    let (r, g) = (e.radius as i32 / K, s.config().cards.get(s.config().cards.index("Giant").unwrap()).collision_radius / K);
    let (near, far) = ((9000 + r + g - 200, 21000), (9000 - r - g - 200, 21000));
    let ids = [near, far].map(|p| (put(&mut s, Team::Red, "Giant", p.0, p.1), p.0, p.1));
    let lost = losses(&mut s, &ids, 60, |_| {});
    assert_eq!(lost, vec![e.damage, 0], "radius {r}");
    // the same on a crown tower: its own figure
    let mut s = scene(T635, &[("Fireball", 0)]);
    let tower = s.tower_ids(Team::Red)[1].unwrap();
    let p = s.entity(tower).unwrap().pos;
    s.spawn_unit(Team::Blue, "Fireball", p, None).unwrap();
    s.tick();
    let (want, mut most) = (s.spell_extras(0, &f).unwrap().crown_damage, 0);
    for _ in 0..80 {
        let before = hp(&s, tower);
        s.tick();
        most = most.max(before - hp(&s, tower));
    }
    assert!(want > 0 && most == want, "{most}, not {want}");
    // a Log: half its width from its line, and nothing past it
    let mut s = scene(T635, &[("Log", 0), ("Giant", 0)]);
    s.spawn_unit(Team::Blue, "Log", n(9000, 12000), None).unwrap();
    s.tick();
    let e = s.spell_extras(0, &f).unwrap();
    let w = e.half_w as i32 / K;
    assert!(w > 500 && e.half_h > 0 && e.radius == 0, "{e:?}");
    let (near, far) = ((9000 + w + g - 150, 19000), (9000 - w - g - 150, 19000));
    let ids = [near, far].map(|p| (put(&mut s, Team::Red, "Giant", p.0, p.1), p.0, p.1));
    let lost = losses(&mut s, &ids, 80, |_| {});
    assert_eq!(lost, vec![e.damage, 0], "half width {w}");
}

#[test]
fn a_straight_shot_hits_as_far_from_its_line_as_its_reach_says() {
    let mut s = scene(T635, &[("Bowler", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "Bowler", 9000, 14000);
    let first = put(&mut s, Team::Red, "Giant", 9000, 18000);
    for _ in 0..80 {
        hold(&mut s, id, 9000, 14000);
        hold(&mut s, first, 9000, 18000);
        s.tick();
        if s.projectiles().iter().any(|p| p.firer == Some(id)) {
            break;
        }
    }
    let k = s.projectiles().iter().position(|p| p.firer == Some(id)).unwrap();
    let e = s.shot_extras(k, &FlightRow::default()).unwrap();
    assert_eq!(PROJECTILE_KINDS[e.kind as usize], "straight");
    let (r, g) = (e.reach as i32 / K, s.entity(first).unwrap().radius / K);
    let (near, far) = ((9000 + r + g - 200, 18600), (9000 - r - g - 200, 18600));
    let ids = [near, far].map(|p| (put(&mut s, Team::Red, "Giant", p.0, p.1), p.0, p.1));
    // this boulder alone: gone on the tick it says
    let lost = losses(&mut s, &ids, e.ticks_left as u32, |s| hold(s, first, 9000, 18000));
    assert_eq!(lost, vec![e.unit_damage, 0], "reach {r}");
}

#[test]
fn a_chain_hops_as_often_as_it_says() {
    let mut s = scene(T635, &[("ElectroDragon", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "ElectroDragon", 9000, 14500);
    let foes: Vec<(EntityId, i32, i32)> = (0..5).map(|k| (9000 + 1600 * (k % 2), 18000 + 900 * k)).map(|(a, b)| (put(&mut s, Team::Red, "Giant", a, b), a, b)).collect();
    let mut left: std::collections::BTreeMap<i64, i64> = Default::default();
    let mut hops = 0;
    for _ in 0..200 {
        for (f, a, b) in &foes {
            hold(&mut s, *f, *a, *b);
        }
        hold(&mut s, id, 9000, 14500);
        s.tick();
        for k in 0..s.projectiles().len() {
            let e = s.shot_extras(k, &FlightRow::default()).unwrap();
            if PROJECTILE_KINDS[e.kind as usize] != "chain" || left.contains_key(&e.uid) {
                continue;
            }
            if let Some(before) = left.get(&e.parent_uid) {
                assert_eq!(e.hops_left, before - 1, "a hop is one fewer to come");
                hops += 1;
            }
            left.insert(e.uid, e.hops_left);
        }
    }
    assert!(hops >= 4 && left.values().any(|v| *v == 0), "{hops} hops, {left:?}");
}

#[test]
fn a_spell_object_counts_what_it_still_does_and_names_the_unit_it_rides_on() {
    let f = FlightRow::default();
    // a Lightning's strikes, one fewer on each tick it names
    let mut s = scene(T635, &[("Lightning", 0), ("Giant", 0)]);
    for (a, b) in [(8000, 19000), (9000, 19500), (10000, 19000)] {
        put(&mut s, Team::Red, "Giant", a, b);
    }
    s.spawn_unit(Team::Blue, "Lightning", n(9000, 19000), None).unwrap();
    let mut struck = 0;
    for _ in 0..80 {
        let a = (!s.spells().is_empty()).then(|| s.spell_extras(0, &f).unwrap());
        s.tick();
        let b = (!s.spells().is_empty()).then(|| s.spell_extras(0, &f).unwrap());
        if let (Some(a), Some(b)) = (a, b) {
            assert_eq!(a.hits_left - b.hits_left, i64::from(a.effect_ticks == 1), "{a:?} then {b:?}");
            struck += i64::from(a.effect_ticks == 1);
        }
    }
    assert!(struck >= 2, "{struck} strikes");
    // a Hero Ice Golem's storm rides on him
    let mut s = scene(T635, &[("IceGolemite", FORM_HERO)]);
    let id = put(&mut s, Team::Blue, "IceGolemite_hero", 9000, 9000);
    for _ in 0..5 {
        s.tick();
    }
    press(&mut s);
    let mut rode = 0;
    for _ in 0..60 {
        s.tick();
        for k in 0..s.spells().len() {
            let e = s.spell_extras(k, &f).unwrap();
            if e.owner_uid >= 0 {
                assert_eq!(e.owner_uid, s.entity(id).unwrap().uid());
                rode += 1;
            }
        }
    }
    assert!(rode > 10, "{rode}");
}

#[test]
fn a_level_battle_goes_through_the_tiebreak_it_says() {
    let mut s = scene(T635, &[("Knight", 0)]);
    let c = &s.config().calib;
    let end = ((c.regular_time_s + c.overtime_s) * 1000 / c.tick_ms) as u32;
    s.scenario_set_tick(end - 40);
    // the weakest tower blue's: level ones drain for a tick and end in a draw
    for (t, all) in [(Team::Blue, [3000, 1400, 2000]), (Team::Red, [3000, 2000, 2000])] {
        for (k, v) in all.into_iter().enumerate() {
            s.scenario_set_tower_hp(t, k, v).unwrap();
        }
    }
    let mut seen = vec![s.tiebreak_state()];
    let mut drained = 0;
    for k in 0..2000 {
        if s.is_done() {
            break;
        }
        let (now, towers) = (TIEBREAK_STATES[s.tiebreak_state()], s.tower_hp(Team::Blue)[1]);
        let play = (0..HAND_SIZE).find_map(|k| s.hand_card(Team::Blue, k).ok()).map(|c| s.config().cards.get(c).name.clone()).unwrap();
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        assert!(now == "none" || s.check_deploy(Team::Blue, &play, n(9000, 8000)).is_err(), "{now}: a play is taken");
        s.tick();
        let fell = s.tower_hp(Team::Blue)[1] < towers;
        assert!(s.is_done() || fell == (now == "drains"), "tick {k}: {now}, and the towers {}", if fell { "fall" } else { "stand" });
        drained += u32::from(fell);
        if seen.last() != Some(&s.tiebreak_state()) {
            seen.push(s.tiebreak_state());
        }
    }
    assert!(seen.contains(&1) && seen.contains(&2) && drained > 3, "{seen:?}, {drained} ticks of drain");
}

// ------------------------------------------------------------------------------------------- 23. whose, how far, and until when

/// The frame's areas of `kind`.
fn areas(s: &BattleState, kind: &str) -> Vec<AreaExtras> {
    s.area_extras().into_iter().filter(|a| AREA_KINDS[a.kind as usize] == kind).collect()
}

/// Run until an area of `kind` is on the board, each unit of `held` kept on its point.
fn until_area(s: &mut BattleState, kind: &str, held: &[(EntityId, i32, i32)], cap: u32) -> AreaExtras {
    for _ in 0..cap {
        for (id, a, b) in held {
            hold(s, *id, *a, *b);
        }
        s.tick();
        if let Some(a) = areas(s, kind).first() {
            return a.clone();
        }
    }
    panic!("no {kind} in {cap} ticks");
}

fn radius_of(s: &BattleState, id: EntityId) -> i32 {
    s.entity(id).unwrap().radius / K
}

#[test]
fn a_shot_and_a_spell_say_their_level_and_keep_their_uid() {
    let f = FlightRow::default();
    let mut s = scene_with(T635, &[("Musketeer", 0), ("Giant", 0), ("Fireball", 0)], |c| c.card_level = [11, 13]);
    let a = put(&mut s, Team::Blue, "Musketeer", 9000, 12500);
    let b = put(&mut s, Team::Red, "Musketeer", 9000, 18000);
    let mut seen: std::collections::BTreeMap<i64, (i64, i64, i64)> = Default::default();
    let mut last = 0;
    for k in 0..160 {
        hold(&mut s, a, 9000, 12500);
        hold(&mut s, b, 9000, 18000);
        if k == 20 || k == 60 {
            s.spawn_unit(Team::Blue, "Fireball", n(9000, 18000), None).unwrap();
        }
        s.tick();
        for j in 0..s.projectiles().len() {
            let e = s.shot_extras(j, &f).unwrap();
            let by = if e.firer_uid == s.entity(a).unwrap().uid() { a } else if e.firer_uid == s.entity(b).unwrap().uid() { b } else { continue };
            assert_eq!(e.level, i64::from(s.entity(by).unwrap().level));
            let row = (e.level, e.unit_damage, e.firer_uid);
            match seen.get(&e.uid) {
                Some(was) => assert_eq!(*was, row, "a uid stays with its shot"),
                None => {
                    assert!(e.uid > last, "{} after {last}: a uid is never given twice", e.uid);
                    last = e.uid;
                    seen.insert(e.uid, row);
                }
            }
        }
    }
    let of = |level: i64| seen.values().find(|v| v.0 == level).copied();
    let (low, high) = (of(11).expect("blue's shots are level 11"), of(13).expect("red's are level 13"));
    assert!(high.1 > low.1 && seen.len() > 4, "{low:?} {high:?}");
    // two Fireballs, one after the other: two uids, each kept to its end
    let mut s = scene(T635, &[("Fireball", 0)]);
    let mut uids: Vec<i64> = Vec::new();
    for k in 0..120 {
        if k == 1 || k == 20 {
            s.spawn_unit(Team::Blue, "Fireball", n(9000, 20000), None).unwrap();
        }
        s.tick();
        let now: Vec<i64> = (0..s.spells().len()).map(|j| s.spell_extras(j, &f).unwrap().uid).collect();
        for u in now {
            if !uids.contains(&u) {
                uids.push(u);
            }
        }
    }
    assert_eq!(uids.len(), 2, "{uids:?}");
}

#[test]
fn a_logs_box_is_as_deep_as_it_says() {
    let f = FlightRow::default();
    let mut s = scene(T635, &[("Log", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Red, "Giant", 9000, 18500);
    let g = radius_of(&s, id);
    s.spawn_unit(Team::Blue, "Log", n(9000, 12000), None).unwrap();
    let mut before: Option<i32> = None;
    for _ in 0..120 {
        hold(&mut s, id, 9000, 18500);
        let full = hp(&s, id);
        s.tick();
        let rolls = |q: &royalesim::spell::Spell| if let royalesim::spell::SpellMotion::Rolling { pos, .. } = &q.motion { Some(pos.y / K) } else { None };
        let Some((j, y)) = s.spells().iter().enumerate().find_map(|(j, q)| rolls(q).map(|y| (j, y))) else { continue };
        let e = s.spell_extras(j, &f).unwrap();
        let h = e.half_h as i32 / K;
        assert!(h > 0 && e.half_w > 0);
        if hp(&s, id) < full {
            let was = before.expect("it rolled before it hit");
            assert!(y + h + g >= 18500 && was + h + g < 18500, "it hit with its middle at {y}, after {was}: {h} deep, the Giant {g} wide");
            return;
        }
        before = Some(y);
    }
    panic!("the Log never hit");
}

#[test]
fn an_area_reaches_as_far_as_it_says_and_names_its_owner() {
    let card = |s: &BattleState, name: &str| s.config().cards.index(name).unwrap() as i64;
    // an Evo Dart Goblin's poison, on the tick its countdown names
    let mut s = scene(T635, &[("BlowdartGoblin", FORM_EVOLUTION), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "BlowdartGoblin_EV1", 9000, 17600);
    let foe = put(&mut s, Team::Red, "Giant", 9000, 21500);
    let a = until_area(&mut s, "poison", &[(id, 9000, 17600), (foe, 9000, 21500)], 60);
    assert_eq!((a.team, a.card_id), (0, card(&s, "BlowdartGoblin_EV1")));
    let (r, g, at) = (a.radius as i32 / K, radius_of(&s, foe), (a.x as i32 / K, a.y as i32 / K));
    // (each dart's area takes the units in it a little before its damage lands: the next darts' take these)
    let units = [(at.0 + r + g - 150, at.1), (at.0 - r - g - 150, at.1)].map(|p| (put(&mut s, Team::Red, "Giant", p.0, p.1), p.0, p.1));
    let lost = losses(&mut s, &units, 100, |s| {
        hold(s, id, 9000, 17600);
        hold(s, foe, 9000, 21500);
    });
    assert!(lost[0] > 0 && lost[1] == 0, "the poison: {lost:?}, radius {r}");
    // an Evo Baby Dragon's wind: a rectangle ahead of him
    let mut s = scene(T635, &[("BabyDragon", FORM_EVOLUTION), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "BabyDragon_EV1", 9000, 16000);
    let foe = put(&mut s, Team::Red, "Giant", 9000, 18500);
    let held = [(id, 9000, 16000), (foe, 9000, 18500)];
    let a = until_area(&mut s, "wind", &held, 60);
    assert_eq!((a.owner_uid, a.team, a.card_id, a.radius), (s.entity(id).unwrap().uid(), 0, card(&s, "BabyDragon_EV1"), 0));
    let (w, h, at) = (a.half_w as i32 / K, a.half_h as i32 / K, (a.x as i32 / K, a.y as i32 / K));
    let points = [(at.0 + w - 150, at.1 + 1500), (at.0 + w + g + 150, at.1 + 1500), (at.0, at.1 + h - 150), (at.0, at.1 + h + g + 150)];
    let units = points.map(|p| (put(&mut s, Team::Red, "Giant", p.0, p.1), p.0, p.1));
    for _ in 0..4 {
        for (id, px, py) in held.iter().chain(&units) {
            hold(&mut s, *id, *px, *py);
        }
        s.tick();
    }
    let blown = units.map(|u| x(&s, u.0).buff_rows.iter().any(|b| b.row.as_deref() == Some("BabyDragon_EV1_wind_buff_negative")));
    assert_eq!(blown, [true, false, true, false], "half of it {w} by {h}");
    // a Hero Knight's taunt, which takes who stands in it on its first tick
    let mut s = scene(T635, &[("Knight", FORM_HERO), ("MiniPekka", 0)]);
    let id = put(&mut s, Team::Blue, "Knight_hero", 9000, 9000);
    let first = put(&mut s, Team::Red, "MiniPekka", 9000, 12000);
    let (r, g) = (6500, radius_of(&s, first));
    let near = (first, 9000 + r + g - 150, 9000);
    let far = (put(&mut s, Team::Red, "MiniPekka", 9000 - r - g - 150, 9000), 9000 - r - g - 150, 9000);
    let held = [(id, 9000, 9000), near, far];
    for _ in 0..3 {
        for (u, px, py) in held {
            hold(&mut s, u, px, py);
        }
        s.tick();
    }
    press(&mut s);
    let a = until_area(&mut s, "taunt", &held, 60);
    assert_eq!((a.owner_uid, a.team, a.card_id, a.radius), (s.entity(id).unwrap().uid(), 0, i64::from(s.card_of(id).unwrap()), i64::from(r * K)));
    let at = s.entity(id).unwrap().pos;
    assert_eq!((a.x, a.y), (i64::from(at.x), i64::from(at.y)));
    let mut taken = [false; 2];
    for _ in 0..6 {
        for (u, px, py) in held {
            hold(&mut s, u, px, py);
        }
        s.tick();
        for (k, u) in [near, far].into_iter().enumerate() {
            taken[k] |= x(&s, u.0).taunt_ticks > 0;
        }
    }
    assert_eq!(taken, [true, false], "the taunt's radius {r}");
    // an Evo Electro Giant's pulse: it takes a level as its growing edge passes
    let mut s = scene(T635, &[("ElectroGiant", FORM_EVOLUTION), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "ElectroGiant_EV1", 9000, 18500);
    let units = [(9000, 21100), (11900, 21000)].map(|p| (put(&mut s, Team::Red, "Giant", p.0, p.1), p.0, p.1));
    let a = until_area(&mut s, "pulse", &[(id, 9000, 18500), units[0], units[1]], 80);
    assert_eq!((a.owner_uid, a.card_id), (s.entity(id).unwrap().uid(), card(&s, "ElectroGiant_EV1")));
    let (mut before, mut passed) = (a.radius as i32 / K, 0);
    for _ in 0..12 {
        for (u, px, py) in [(id, 9000, 18500), units[0], units[1]] {
            hold(&mut s, u, px, py);
        }
        let levels = units.map(|u| s.entity(u.0).unwrap().level);
        s.tick();
        let Some(a) = areas(&s, "pulse").first().cloned() else { break };
        let now = a.radius as i32 / K;
        for (k, (u, px, py)) in units.into_iter().enumerate() {
            let edge = royalesim::fixed::isqrt(((px - 9000) as i64).pow(2) + ((py - 18500) as i64).pow(2)) as i32 - radius_of(&s, u);
            if s.entity(u).unwrap().level < levels[k] {
                assert!(now + 60 >= edge && before <= edge + 60, "it grew from {before} to {now}, the Giant's edge at {edge}");
                passed += 1;
            }
        }
        before = now;
    }
    assert_eq!(passed, 2, "both Giants lose a level");
}

/// Every event `count` sees within `ticks` comes on the tick after the clock of `id` reads its last tick (`clock`), and the
/// clock read nothing else on the way there than itself running down.
fn comes_when_it_says(s: &mut BattleState, ticks: u32, what: &str, clock: impl Fn(&BattleState) -> i64, happened: impl Fn(&BattleState) -> bool, mut each: impl FnMut(&mut BattleState)) -> u32 {
    let dt = i64::from(s.config().calib.tick_ms);
    let mut events = 0;
    let mut on = happened(s);
    for k in 0..ticks {
        each(s);
        let said = clock(s);
        s.tick();
        let now = happened(s);
        if now && !on {
            assert_eq!(said, dt, "{what}: it came after {k} ticks, with {said} ms said");
            events += 1;
        }
        on = now;
    }
    events
}

#[test]
fn a_deploy_the_vines_a_counter_and_the_second_clocks_end_when_they_say() {
    use royalesim::entity::AttackPhase;
    let f = FlightRow::default();
    // a deploy: the whole of it from the play
    for unit in ["Giant", "Musketeer", "Cannon"] {
        let mut s = scene(T635, &[(unit, 0)]);
        s.spawn_unit(Team::Blue, unit, n(9000, 8000), None).unwrap();
        s.tick();
        let id = find_live(&s, Team::Blue, unit)[0].id;
        let (total, mut k) = (x(&s, id).deploy_total_ms, 1);
        assert!(total > 0, "{unit}");
        while s.entity(id).unwrap().deploy_ms > 0 {
            assert_eq!(x(&s, id).deploy_total_ms, total, "{unit}");
            s.tick();
            k += 1;
        }
        assert_eq!(k * 50, total, "{unit}: it deployed for {k} ticks");
        assert_eq!(x(&s, id).deploy_total_ms, 0, "{unit}");
    }
    // the Vines: a flier is one again on the tick it says
    let mut s = scene(T635, &[("Vines", 0), ("BabyDragon", 0)]);
    let id = put(&mut s, Team::Red, "BabyDragon", 9000, 18500);
    s.spawn_unit(Team::Blue, "Vines", n(9000, 18500), None).unwrap();
    let mut held = 0;
    for _ in 0..120 {
        hold(&mut s, id, 9000, 18500);
        let said = x(&s, id).grounded_ms;
        s.tick();
        if said > 0 {
            assert_eq!(x(&s, id).grounded_ms, said - 50);
            assert_eq!(s.entity(id).unwrap().status_flags & 512 != 0 || said > 2000, said > 50, "{said} ms said");
            held += 1;
        }
    }
    assert!(held > 30, "{held}");
    // a Ronin's counter: a blow hurts him while its clock runs and not once it is ready
    let mut s = scene(T635, &[("Ronin", 0), ("Knight", 0)]);
    let id = put(&mut s, Team::Blue, "Ronin", 9000, 9000);
    let foe = put(&mut s, Team::Red, "Knight", 9000, 10300);
    let mut seen = [0; 2];
    for _ in 0..400 {
        hold(&mut s, id, 9000, 9000);
        hold(&mut s, foe, 9000, 10300);
        let (said, due, before) = (x(&s, id).parry_ms, x(&s, foe).hit_ticks == 1, hp(&s, id));
        s.tick();
        if due && s.entity(foe).unwrap().attack_phase == AttackPhase::Cooldown {
            assert_eq!(hp(&s, id) < before, said > 0, "{said} ms said");
            seen[usize::from(said > 0)] += 1;
        }
    }
    assert!(seen[0] >= 2 && seen[1] >= 2, "{seen:?}");
    // the second clocks
    let kind = |s: &BattleState, id: EntityId, kind: &str| {
        (0..s.projectiles().len()).any(|k| s.projectiles()[k].firer == Some(id) && PROJECTILE_KINDS[s.shot_extras(k, &f).unwrap().kind as usize] == kind)
    };
    let mut s = scene(T635, &[("Fisherman", 0), ("Giant", 0)]);
    let id = put(&mut s, Team::Blue, "Fisherman", 9000, 8000);
    put(&mut s, Team::Red, "Giant", 9000, 14000);
    s.tick();
    let hooks = comes_when_it_says(&mut s, 60, "the Fisherman's hook", |s| x(s, id).special_ms, |s| kind(s, id, "hook"), |s| hold(s, id, 9000, 8000));
    let mut s = scene(T635, &[("Hunter", FORM_EVOLUTION), ("Giant", 0)]);
    let id = played(&mut s, Team::Blue, "Hunter_EV1", 9000, 8000);
    let foe = put(&mut s, Team::Red, "Giant", 9000, 12500);
    let nets = comes_when_it_says(&mut s, 220, "the Evo Hunter's net", |s| x(s, id).special_ms, |s| kind(s, id, "net"), |s| {
        hold(s, id, 9000, 8000);
        hold(s, foe, 9000, 12500);
    });
    let mut s = scene(T635, &[("ElectroGiant", FORM_EVOLUTION)]);
    let id = put(&mut s, Team::Blue, "ElectroGiant_EV1", 9000, 8000);
    let pulses = comes_when_it_says(&mut s, 200, "the Evo Electro Giant's pulse", |s| x(s, id).special_ms, |s| !areas(s, "pulse").is_empty(), |_| {});
    let mut s = scene(T635, &[("GiantBuffer", 0), ("Musketeer", 0)]);
    let id = put(&mut s, Team::Blue, "GiantBuffer", 9000, 8000);
    let friend = put(&mut s, Team::Blue, "Musketeer", 8000, 6000);
    let launches = comes_when_it_says(&mut s, 330, "the Rune Giant's enchant", |s| x(s, id).special_ms, |s| kind(s, id, "enchant"), |s| {
        hold(s, id, 9000, 8000);
        hold(s, friend, 8000, 6000);
    });
    assert_eq!((hooks, nets >= 1, pulses, launches >= 1), (1, true, 2, true), "{hooks} {nets} {pulses} {launches}");
}
