//! THE BARBARIAN KING (client 17.456: a Champion, 7 elixir; tools/extract_cards.py `champion_arc_pull`, `rage_quest`;
//! card.rs `ArcPullDef`, `RageQuestDef`, `convert_champion_ability`; state.rs `arc_pull_point`, `pull_pick`,
//! `pull_landing`, `pull_pass`, `pull_air_slots`, `note_rage_play`), at level 11.
//!
//! THE LAW, read off the client 17.456 rows. No 17.456 capture exists yet, so nothing here is measured: every timing the
//! rows do not settle is a ledger key at `hypothesis`, its value the reading the rows and the measured champions argue for.
//!   - His row: 1375 hitpoints and 150 damage at level 1 (136 before the 17.456.261209 content), a swing every 1500 ms (LoadTime 1000), range 1600, sight 5500,
//!     the Knight's speed (60), radius 750, mass 18, no pushback, ground targets only, a 1000 ms deploy.
//!   - His button: 3 elixir, one use, CastTime 1200, TriggerDelay 300, KeepCurrentTarget. On the trigger T, six ticks
//!     after the press P (combat.ARC_PULL_TRIGGER), two areas go down 2000 ahead of him (actions.TEAM_Y_DIRECTION). The pull area claims
//!     every enemy troop, air or ground, whose centre is within 5500 and its own radius of its point on T + 1, and on
//!     S = T + 2 stuns each 700 ms and carries it in 14 equal steps (S + 1 .. S + 14) to the point of a ring of 800 about
//!     the area's point on the line to where it stood, where a 250 ms stun lands (status.ARC_PULL_CLOCK,
//!     status.ARC_PULL_PATH, status.ARC_PULL_LANDING). No building is pulled (status.ARC_PULL_BUILDINGS). A carried unit is
//!     no ground target (targeting.ARC_PULL_FLIGHT_TARGETABILITY). The slash area strikes once, 220 level-scaled (170 before 17.456.261209), on every
//!     enemy within 2000 of the point, on T + 12 (spells.OFFSET_ONE_HIT_AREA).
//!   - His rage quest: the fourth card his enemy plays from his creation on, a spell as a troop, hangs the Rage spell's
//!     buff on him for 999999 ms on its tick (actions.RAGE_QUEST_COUNT); his own side's plays count nothing.
//!
//! THE 17.456 TABLE: the engine's 17.456 table (CardTable::Client172612006, data/derived/cards-172612006.json) under
//! client_arms("17.456"): cards.CARD_TABLE = client172612006 and status.BUFF_PULSE_AMOUNT = per_pulse (tests/common
//! `calib_17456`). Its card ids are the 16.635 table's with the King appended, so his id is the first after the 16.635
//! catalogue. A 16.635 battle runs on the 16.635 table under the shipped ledger (tests/common `calib_for_table`).
//!
//! THE SCENE (the pull, `pull_scene`): blue's princess towers down (so no tower shot lands on the scene); the blue King on
//! (9000, 10500), his point (9000, 12500); red Knights A on (9000, 14500) and B on (11500, 12000) (B the nearer: his
//! target), a red Baby Dragon over the river on (5500, 15000) and a red Cannon on (9500, 17800), both in reach and out of
//! reach of the King, and a red Knight C on (6000, 19500), out of the pull's reach. Each is held on its point until the
//! trigger, then let go.
//!
//! WHAT IS PINNED:
//!   1. under the 17.456 table the King, his id the first after the 16.635 catalogue, deploys with his row's stats at
//!      level 11 and a champion's button of 3 elixir (a plain read of the rows, but for the button);
//!   2. his button: (a) the trigger on P + 6, the slash area on the point 2000 ahead; (b) Knights A and B and the Baby
//!      Dragon stunned from S and carried S + 1 .. S + 14 in even steps to their ring points, the Cannon and Knight C
//!      left where they are; (c) the slash's level-scaled 220 on each carried unit on T + 12 and on no tick before;
//!      (d) the King lets his held Knight B go while it is carried;
//!   3. his rage quest: a play before his creation and four of his own side count nothing; the third red play leaves him
//!      calm, the fourth (after a spell among them) hangs the rage buff on him;
//!   4. a 16.635 battle, where the card does not exist, is untouched: the 16.635 table has no such card, and a battle
//!      whose decks hold only cards the two tables write alike (`PLAIN_BLUE`, `PLAIN_RED`) plays alike tick for tick
//!      (every entity's id, card, side, point and hitpoints; not the state hash, which hashes card slots, and the
//!      towers' slots sit one on past the King's: tests/hash_continuity.rs's WHY) on the 16.635 table under the shipped
//!      ledger and on the 17.456 table under its client's arms, and it keeps no pull and no rage quest.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test barbarian_king`):
//!   * `arc_pull_unread` -- the loader drops his button: (1) goes red.
//!   * `arc_pull_trigger_whole_ticks` -- his trigger counts whole ticks (P + 7): (2a) goes red.
//!   * `arc_pull_unstunned` -- the pull's start lands no stun: (2b) goes red.
//!   * `arc_pull_lands_on_point` -- every carried unit lands on the point itself: (2b) goes red.
//!   * `arc_pull_takes_buildings` -- the Cannon in reach is pulled too: (2b) goes red.
//!   * `arc_pull_slash_storm_clock` -- the slash takes the storm's clock and never lands: (2c) goes red.
//!   * `arc_pull_flight_ground_target` -- a carried unit stays a ground target: (2d) goes red.
//!   * `rage_quest_unread` -- no play counts: (3) goes red.
//!   * `rage_quest_counts_own` -- his own side's plays count too: (3) goes red.
//!   * `rage_quest_unguarded` -- every troop is counted as though it held a quest: (4) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, ArcPullDef, CardDb, CardSource, ARC_PULL_SLASH, EMBEDDED_CARDS_160635007_20261103_JSON};
use royalesim::entity::EntityKind;
use royalesim::fixed::{milli, mul_div, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

const KING: &str = "BarbarianKing";
const BLUE: [&str; 8] = ["BarbarianKing", "Knight", "Archer", "Musketeer", "Fireball", "Arrows", "Minions", "Zap"];
const RED: [&str; 8] = ["Knight", "BabyDragon", "Cannon", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"];
/// The decks of (4), neither holding the King: cards whose records, and every unit, projectile and area each names, the
/// 16.635 and the 17.456 tables write byte for byte alike.
const PLAIN_BLUE: [&str; 8] = ["Knight", "Archer", "Musketeer", "Giant", "Fireball", "Arrows", "Minions", "Zap"];
const PLAIN_RED: [&str; 8] = ["Knight", "BabyDragon", "Cannon", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"];
const LEVEL: i32 = 11;

/// The scene's points, native.
const KAT: (i32, i32) = (9000, 10500);
const A_AT: (i32, i32) = (9000, 14500);
const B_AT: (i32, i32) = (11500, 12000);
const DRAGON_AT: (i32, i32) = (5500, 15000);
const CANNON_AT: (i32, i32) = (9500, 17800);
const C_AT: (i32, i32) = (6000, 19500);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// The 16.635 table, as the engine compiles it in.
fn table_16635() -> CardDb {
    CardDb::from_json_str(EMBEDDED_CARDS_160635007_20261103_JSON, CardSource::DerivedJson).expect("the 16.635 table")
}

/// The 17.456 table this file runs on (the module note): the engine's.
fn table_17456() -> CardDb {
    CardDb::load_table(CardTable::Client172612006).unwrap_or_else(|e| panic!("the 17.456 table does not load: {e}"))
}

/// A battle on `db` under its own client's arms (tests/common `calib_for_table`).
fn battle(db: CardDb, blue: &[&str], red: &[&str]) -> BattleState {
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.decks = [blue.iter().map(|s| s.to_string()).collect(), red.iter().map(|s| s.to_string()).collect()];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"))
}

/// The King's button as the table loads it.
fn arc_pull(s: &BattleState) -> ArcPullDef {
    match card_stat(s, KING).ability.as_ref().map(|a| &a.effect) {
        Some(AbilityEffect::ArcPull(d)) => *d,
        other => panic!("the King's button is not an arc pull: {other:?}"),
    }
}

/// (1) Plant: arc_pull_unread.
#[test]
fn under_the_17456_table_the_king_deploys_with_his_rows_stats_and_a_champions_button() {
    let mut s = battle(table_17456(), &BLUE, &RED);
    let (c, knight) = (card_stat(&s, KING).clone(), card_stat(&s, "Knight").clone());
    assert_eq!((c.elixir, c.rarity.as_str(), c.hitpoints, c.damage, c.hit_speed_ms, c.load_time_ms), (7, "Champion", 1375, 150, 1500, 1000));
    assert_eq!((c.range, c.sight_range, c.collision_radius, c.mass, c.deploy_time_ms), (milli(1600), milli(5500), milli(750), Some(18), 1000));
    assert!(c.attacks_ground && !c.attacks_air && c.ignore_pushback && c.speed == knight.speed, "{c:?}");
    let idx = s.cards().index(KING).expect("the King is a card");
    assert_eq!(Some(idx), table_16635().index("PrincessTower"), "the King's id: the first after the 16.635 catalogue");
    assert!(s.cards().is_champion(idx), "the King's row carries no champion's button");
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, KING, n(KAT), None).expect("the King's deploy");
    s.tick();
    let k = find_live(&s, Team::Blue, KING).first().map(|e| (e.id, e.max_hp, e.hp, e.deploying)).expect("the King on the board");
    let full = s.cards().scaled(idx, LEVEL, 1375).expect("his level-11 hitpoints");
    assert_eq!((k.1, k.2, k.3), (full, full, true), "the King's first frame: max hp, hp, deploying");
    let buttons = s.ability_buttons(Team::Blue);
    assert!(
        buttons.iter().any(|b| b.champion && b.cost == 3 && b.form == idx && b.hero == Some(k.0)),
        "no 3-elixir champion's button behind the King: {:?}",
        buttons.iter().map(|b| (b.form, b.champion, b.cost, b.hero)).collect::<Vec<_>>()
    );
}

/// One tick of the pull scene: the tick run and, per watched unit, its point and stun, and the King's target.
#[derive(Clone, Debug)]
struct Row {
    tick: u32,
    units: Vec<Option<(Vec2, i32, i32)>>,
    king_target: Option<EntityId>,
}

/// What `pull_scene` recorded.
struct Run {
    /// The tick the press was issued after (the last one run before it).
    press: u32,
    /// The trigger: the tick the slash area first stands.
    trigger: u32,
    /// The slash area's point.
    at: Vec2,
    king_at: Vec2,
    /// Knight A, Knight B, the Baby Dragon, the Cannon, Knight C.
    ids: Vec<EntityId>,
    rows: Vec<Row>,
}

impl Run {
    fn row(&self, tick: u32) -> &Row {
        self.rows.iter().find(|r| r.tick == tick).unwrap_or_else(|| panic!("the scene drifted: no row for tick {tick}"))
    }
    /// Unit `k`'s (point, stun, hp) after `tick`.
    fn unit(&self, tick: u32, k: usize) -> (Vec2, i32, i32) {
        self.row(tick).units[k].unwrap_or_else(|| panic!("the scene drifted: unit {k} gone after tick {tick}"))
    }
}

fn record(s: &BattleState, ids: &[EntityId], king: EntityId) -> Row {
    let units = ids.iter().map(|id| s.entity(*id).map(|e| (e.pos, e.stun_ms, e.hp))).collect();
    Row { tick: s.tick_count() - 1, units, king_target: s.entity(king).and_then(|e| e.target) }
}

fn slash_at(s: &BattleState, king_card: u16) -> Option<Vec2> {
    s.spells().iter().find_map(|sp| match sp.motion {
        SpellMotion::Attached { pos, part, .. } if sp.card == king_card && part == ARC_PULL_SLASH => Some(pos),
        _ => None,
    })
}

fn pull_scene() -> Run {
    let mut s = battle(table_17456(), &BLUE, &RED);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    past_deploy_lockout(&mut s);
    let king = s.scenario_spawn_now(Team::Blue, KING, n(KAT), None).expect("the King");
    let spots = [A_AT, B_AT, DRAGON_AT, CANNON_AT, C_AT];
    let names = ["Knight", "Knight", "BabyDragon", "Cannon", "Knight"];
    let ids: Vec<EntityId> = spots.iter().zip(names).map(|(p, name)| s.scenario_spawn_now(Team::Red, name, n(*p), None).expect(name)).collect();
    let hold = |s: &mut BattleState| {
        assert!(s.debug_set_pos(king, n(KAT)));
        for (id, p) in ids.iter().zip(spots) {
            assert!(s.debug_set_pos(*id, n(p)), "the scene drifted: a red unit died before the press");
        }
    };
    // The King held past his deploy.
    for _ in 0..40 {
        hold(&mut s);
        s.tick();
    }
    assert_eq!(s.entity(king).and_then(|e| e.target), Some(ids[1]), "the scene drifted: Knight B is not the King's target");
    hold(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let press = s.tick_count() - 1;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let king_card = s.cards().index(KING).expect("the King is a card");
    let mut rows = Vec::new();
    let mut trigger = None;
    let mut at = None;
    while s.tick_count() < press + 40 {
        // Held until the trigger, let go from then on.
        if trigger.is_none() {
            hold(&mut s);
        }
        s.tick();
        rows.push(record(&s, &ids, king));
        if trigger.is_none() {
            if let Some(p) = slash_at(&s, king_card) {
                trigger = Some(s.tick_count() - 1);
                at = Some(p);
            }
        }
    }
    let king_at = s.entity(king).map_or(n(KAT), |e| e.pos);
    Run { press, trigger: trigger.expect("the scene drifted: the slash area never stood"), at: at.expect("its point"), king_at, ids, rows }
}

/// (2a) Plant: arc_pull_trigger_whole_ticks.
#[test]
fn the_kings_areas_go_down_on_the_press_plus_6_two_tiles_ahead_of_him() {
    let run = pull_scene();
    assert_eq!(run.trigger, run.press + 6, "the trigger from the press {}", run.press);
    assert_eq!(run.at, Vec2::new(n(KAT).x, n(KAT).y + milli(2000)), "the areas' point: 2000 ahead of the King on {:?}", run.king_at);
}

/// Where `pull_landing` puts a unit whose arc starts on `from` (the ring point toward it), for a point on land.
fn ring_point(at: Vec2, from: Vec2, ring: i32) -> Vec2 {
    let d = from.sub(at);
    let len = d.len();
    if len == 0 {
        at
    } else {
        at.add(Vec2::new(mul_div(d.x, ring, len), mul_div(d.y, ring, len)))
    }
}

/// (2b) Plants: arc_pull_unstunned, arc_pull_lands_on_point, arc_pull_takes_buildings.
#[test]
fn the_pull_stuns_its_enemies_and_carries_them_in_even_steps_to_the_ring_and_leaves_buildings() {
    let run = pull_scene();
    let s = battle(table_17456(), &BLUE, &RED);
    let d = arc_pull(&s);
    let (t, start, steps) = (run.trigger, run.trigger + 2, (d.pull_ms / 50) as u32);
    assert_eq!(steps, 14, "the arc's 700 ms");
    // Knight A, Knight B, the Baby Dragon: stunned from the start, never before; carried; landed on the ring.
    for k in 0..3 {
        let (from, stun, _) = run.unit(start, k);
        assert_eq!(run.unit(start - 1, k).1, 0, "unit {k} stunned before the pull's start");
        assert!(stun > 0, "unit {k} not stunned on the pull's start S = {start}");
        let to = ring_point(run.at, from, d.ring);
        for j in 1..=steps {
            let want = Vec2::new(from.x + mul_div(to.x - from.x, j as i32, steps as i32), from.y + mul_div(to.y - from.y, j as i32, steps as i32));
            assert_eq!(run.unit(start + j, k).0, want, "unit {k} on S + {j}: from {from:?} to {to:?}");
        }
        let landed = run.unit(start + steps, k).0;
        assert!((landed.sub(run.at).len() - d.ring).abs() <= 2, "unit {k} landed off the ring: {landed:?}, the point {:?}", run.at);
        assert!(run.unit(start + steps, k).1 > 0, "unit {k} not stunned on its landing");
    }
    // The Cannon stands where it stood; Knight C, out of reach, is nowhere near the ring.
    let cannon = run.unit(t, 3).0;
    for j in 0..=steps {
        assert_eq!(run.unit(start + j, 3).0, cannon, "the Cannon moved on S + {j}");
    }
    assert!(run.unit(start + steps, 4).0.sub(run.at).len() > milli(4000), "Knight C was pulled");
}

/// (2c) Plant: arc_pull_slash_storm_clock.
#[test]
fn the_slash_strikes_each_carried_unit_once_on_the_trigger_plus_12() {
    let run = pull_scene();
    let s = battle(table_17456(), &BLUE, &RED);
    let idx = s.cards().index(KING).expect("the King is a card");
    let slash = s.cards().scaled(idx, LEVEL, 220).expect("the slash at level 11");
    let t = run.trigger;
    for k in 0..3 {
        for tick in t..t + 12 {
            assert_eq!(run.unit(tick, k).2, run.unit(t, k).2, "unit {k} hit on T + {} before the slash", tick - t);
        }
        assert_eq!(run.unit(t + 11, k).2 - run.unit(t + 12, k).2, slash, "unit {k}'s loss on T + 12");
    }
}

/// (2d) Plant: arc_pull_flight_ground_target.
#[test]
fn the_king_lets_his_carried_target_go_while_it_is_in_the_air() {
    let run = pull_scene();
    let start = run.trigger + 2;
    assert_eq!(run.row(start).king_target, Some(run.ids[1]), "the scene drifted: the King lost Knight B before the pull");
    for j in 1..=14 {
        let held = run.row(start + j).king_target;
        assert!(held != Some(run.ids[0]) && held != Some(run.ids[1]), "the King holds a carried Knight on S + {j}: {held:?}");
    }
}

/// Does the King carry his rage buff?
fn raged(s: &BattleState, king: EntityId, buff: u16) -> bool {
    s.entity(king).is_some_and(|e| e.buffs.iter().any(|b| b.id == buff + 1 && b.ms > 0))
}

/// (3) Plants: rage_quest_unread, rage_quest_counts_own.
#[test]
fn the_fourth_card_his_enemy_plays_hangs_the_rage_on_him_and_his_own_count_nothing() {
    let mut s = battle(table_17456(), &BLUE, &RED);
    let rage = arc_pull(&s).rage;
    assert_eq!((rage.required, rage.buff.time_ms), (4, 999_999), "the quest's requirement and its buff's time");
    past_deploy_lockout(&mut s);
    // A red play before the King exists counts nothing.
    s.spawn_unit(Team::Red, "Knight", n((2000, 22000)), None).expect("a red play");
    s.tick();
    let king = s.scenario_spawn_now(Team::Blue, KING, n((9000, 9000)), None).expect("the King");
    s.tick();
    // Four of his own side's plays count nothing.
    for x in [3000, 5000, 13000, 15000] {
        s.spawn_unit(Team::Blue, "Knight", n((x, 11000)), None).expect("a blue play");
        s.tick();
    }
    assert!(!raged(&s, king, rage.buff.buff), "his own side's plays raged him");
    // Three red plays, a spell among them: still calm. The fourth: raged, on its own tick.
    s.spawn_unit(Team::Red, "Knight", n((16000, 22000)), None).expect("red play 1");
    s.tick();
    s.spawn_unit(Team::Red, "Zap", n((9000, 29000)), None).expect("red play 2 (a spell)");
    s.tick();
    s.spawn_unit(Team::Red, "Archer", n((5000, 21000)), None).expect("red play 3");
    s.tick();
    assert!(!raged(&s, king, rage.buff.buff), "raged after three enemy plays (one before his creation)");
    s.spawn_unit(Team::Red, "Musketeer", n((13000, 21000)), None).expect("red play 4");
    assert!(raged(&s, king, rage.buff.buff), "not raged on the fourth enemy play");
    for _ in 0..40 {
        s.tick();
    }
    assert!(raged(&s, king, rage.buff.buff), "his rage did not hold");
}

/// Does a battle keep a pull or a rage quest (its snapshot's `warps`, where an empty list is not written)?
fn keeps_king_state(s: &BattleState) -> bool {
    let snap: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    let warps = &snap["warps"];
    warps.get("pulls").is_some() || warps.get("rages").is_some()
}

/// What a battle plays, by name: each entity's id, card, side, point and hitpoints, in the battle's own order.
fn play_print(s: &BattleState) -> Vec<String> {
    s.entities().map(|e| format!("{:?} {} {:?} {:?} {}", e.id, e.card, e.team, e.pos, e.hp)).collect()
}

/// The battle of (4) on `db`, under its client's arms: both sides play, one tick apart, and it runs 300 ticks: what it
/// plays after each tick (`play_print`), and whether it kept a pull or a rage quest after its plays or at its end.
fn plain_battle(db: CardDb) -> (Vec<Vec<String>>, bool) {
    let mut s = battle(db, &PLAIN_BLUE, &PLAIN_RED);
    past_deploy_lockout(&mut s);
    let plays: [(Team, &str, (i32, i32)); 6] = [
        (Team::Blue, "Giant", (14500, 9000)),
        (Team::Red, "Knight", (14500, 23000)),
        (Team::Blue, "Musketeer", (12000, 9000)),
        (Team::Red, "BabyDragon", (11000, 24000)),
        (Team::Red, "Zap", (14500, 9000)),
        (Team::Blue, "Knight", (3500, 9000)),
    ];
    let mut hashes = Vec::new();
    for (team, card, p) in plays {
        s.spawn_unit(team, card, n(p), None).unwrap_or_else(|e| panic!("{card}: {e:?}"));
        s.tick();
        hashes.push(play_print(&s));
    }
    let mut kept = keeps_king_state(&s);
    for _ in 0..300 {
        s.tick();
        hashes.push(play_print(&s));
    }
    kept |= keeps_king_state(&s);
    (hashes, kept)
}

/// (4) Plant: rage_quest_unguarded.
#[test]
fn a_16635_battle_where_the_card_does_not_exist_is_untouched() {
    let plain = table_16635();
    assert!(plain.index(KING).is_none(), "the 16.635 table holds the King");
    assert!((0..plain.cards.len() as u16).all(|i| !matches!(plain.get(i).ability.as_ref().map(|a| &a.effect), Some(AbilityEffect::ArcPull(_)))));
    let (a, kept) = plain_battle(plain);
    let (b, _) = plain_battle(table_17456());
    assert_eq!(a.len(), b.len());
    if let Some(k) = (0..a.len()).find(|&k| a[k] != b[k]) {
        panic!("the 16.635 battle plays otherwise on the 17.456 table, from its step {k}: {:?} vs {:?}", a[k], b[k]);
    }
    assert!(!kept, "a 16.635 battle keeps a pull or a rage quest");
}
