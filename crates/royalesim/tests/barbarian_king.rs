//! THE BARBARIAN KING (client 17.456: a Champion, 7 elixir; tools/extract_cards.py `champion_arc_pull`, `rage_quest`;
//! card.rs `ArcPullDef`, `RageQuestDef`, `convert_champion_ability`; state.rs `arc_pull_point`, `pull_pick`,
//! `pull_landing`, `pull_pass`, `pull_air_slots`, `note_rage_play`), at level 11.
//!
//! THE READING, off the client 17.456 rows: each timing the rows do not settle is a ledger key, and this file runs the
//! ledger's shipped value of each, the reading the rows and the measured champions argued for before the client was recorded
//! (`battle` selects them). The recordings kept the trigger, the slash, the even steps and the buildings' stand, and replaced
//! the pull's clock, its landings, its contact and the King's own target: those arms, which client_arms("17.456") runs, are
//! tests/barbarian_king_pull.rs's and tests/keep_target_cast.rs's.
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
//!   - The units his pull spares its stun (the 17.456.261210 rows, characters/barbarian_king.toml): each of the pull's
//!     two stuns stands behind an ActionFilter whose Condition is `has_data(ZapMachine) || has_data(InfernoDragon_EV1)`.
//!     Its false branch is the stun above (BarbarianKing_Stun: SpeedMultiplier, HitSpeedMultiplier and
//!     SpawnSpeedMultiplier -100); its true branch spawns BarbarianKing_Stun_special_no_reset for the same 700 and 250
//!     ms: SpeedMultiplier and SpawnSpeedMultiplier -100 and GameTagsToSet NO_MOVE, NO_ATTACK, NO_SUMMON, with no
//!     HitSpeedMultiplier. That row is no hold under the shipped status.FULL_STOP_BUFF_IS_STUN, so Sparky and the Evo
//!     Inferno Dragon take none of a stun's resets (the Sparky keeps its load, the dragon its count and its target), and
//!     its NO_ATTACK stops their attack (status.NO_ATTACK_BUFF: no swing starts, the one under way is dropped every
//!     tick, the load timer runs).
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
//! THE SPARED SCENE (`spared_scene`, for (5)): blue's princess towers down; the blue King on (9000, 10500), held there for
//! the whole run; red's Knight K on (12000, 11000), a Sparky on (6000, 17500) and an Evo Inferno Dragon on (12000,
//! 13500), each within the pull's reach of its point (9000, 12500). For SPARED_PRE_ROLL ticks before the press the three
//! are held on their points: the Sparky, out of its reach of every blue unit, loads in full (its load timer 0); the
//! dragon, in its reach of the King, burns him, its count passing 9. From the trigger on they are let go, and before
//! every tick the King's and the three's hitpoints are topped up, so the dragon, the slash and the King's swings kill
//! nothing (no attack clock reads the hitpoints).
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
//!      ledger and on the 17.456 table under its client's arms, and it keeps no pull and no rage quest;
//!   5. the units the pull spares: one pull takes a Knight, a Sparky loaded in full and an Evo Inferno Dragon whose count
//!      is past 9 (the scene `spared_scene`). The Knight's stun reads 700 on the pull's start S and 250 on its landing
//!      S + 14, as everyone's. The Sparky and the dragon are never stunned; they carry the special row 700 ms from S and
//!      250 ms from S + 14 (its slot gone on S + 19) and keep their targets. The row lands in S's Resolve, after S's
//!      Attack phase (where the dragon still hits), and runs out in S + 19's, so from S + 1 to S + 19 their swing stands
//!      Idle at progress 0 and the Sparky's load timer at 0. The dragon's count does not move until its first hit after
//!      the hold, on S + 27: its fresh swing starts on S + 20 at progress 50 (HitSpeed 400), its load timer having run
//!      through the hold. The Sparky enters on S + 20 at LoadTime + 50 with its timer at LoadTime (its whole load
//!      credited, no reload) and shoots on S + 39, where its swing reaches HitSpeed (the shot sets its timer back to
//!      LoadTime); under the stun's recharge (combat.LOAD_FIRST_HIT_HOLD) its timer would read LoadTime from S on.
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
//!   * `arc_pull_spared_unread` -- has_data is not read, so the Sparky and the dragon take the full stun: (5) goes red.
//!   * `no_attack_buff_unread` -- NO_ATTACK is not read, so the dragon burns the King through the hold: (5) goes red.
//!   * `no_attack_runs_stun_resets` -- the special row lands as a stun, with its resets: (5) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{AbilityEffect, ArcPullDef, CardDb, CardSource, ARC_PULL_SLASH, EMBEDDED_CARDS_160635007_20261103_JSON};
use royalesim::entity::{AttackPhase, EntityKind};
use royalesim::fixed::{milli, mul_div, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable};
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

/// A battle on `db` under its own client's arms (tests/common `calib_for_table`), the pull's three keys at their shipped
/// values and targeting.KEEP_TARGET_CAST_SEARCH at `searches` (the module note).
fn battle(db: CardDb, blue: &[&str], red: &[&str]) -> BattleState {
    let (calib, shipped) = (calib_for_table(&db), Calib::shipped());
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.arc_pull_clock = shipped.arc_pull_clock;
    cfg.calib.arc_pull_landing = shipped.arc_pull_landing;
    cfg.calib.arc_pull_contact = shipped.arc_pull_contact;
    // before RoyaleSim 0.1.73 the shipped one
    cfg.calib.keep_target_cast_search = royalesim::state::KeepTargetCastSearch::Searches;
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

/// The spared scene's red deck (its units are set down with `scenario_spawn_now`; the deck only names the cards).
const SPARED_RED: [&str; 8] = ["Knight", "ZapMachine", "InfernoDragon", "Archer", "Musketeer", "Fireball", "Arrows", "Zap"];
const K_AT: (i32, i32) = (12000, 11000);
const SPARKY_AT: (i32, i32) = (6000, 17500);
const EVO_AT: (i32, i32) = (12000, 13500);
/// The ticks the spared scene holds its units before the press: the Sparky's load (3000 ms, 60 ticks) runs out, and the
/// dragon hits the King well past 9 times.
const SPARED_PRE_ROLL: u32 = 120;

/// One watched unit after one tick of the spared scene.
#[derive(Clone, Debug)]
struct Watch {
    stun: i32,
    phase: AttackPhase,
    progress: i32,
    load: i32,
    target: Option<EntityId>,
    /// (buff index, ms) of every live slot.
    buffs: Vec<(u16, i32)>,
    /// The Evo Inferno Dragon's count (entity.rs `combo_ix`, off the snapshot).
    count: u64,
}

/// What `spared_scene` recorded: the trigger, the King, and per tick run (from the press on) the `Watch` of Knight K, the
/// Sparky and the dragon.
struct Spared {
    trigger: u32,
    king: EntityId,
    rows: Vec<(u32, [Option<Watch>; 3])>,
}

impl Spared {
    fn at(&self, tick: u32, k: usize) -> &Watch {
        let row = self.rows.iter().find(|r| r.0 == tick).unwrap_or_else(|| panic!("the scene drifted: no row for tick {tick}"));
        row.1[k].as_ref().unwrap_or_else(|| panic!("the scene drifted: unit {k} gone after tick {tick}"))
    }
}

fn spared_scene() -> Spared {
    let mut s = battle(table_17456(), &BLUE, &SPARED_RED);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    past_deploy_lockout(&mut s);
    let king = s.scenario_spawn_now(Team::Blue, KING, n(KAT), None).expect("the King");
    let spots = [K_AT, SPARKY_AT, EVO_AT];
    let names = ["Knight", "ZapMachine", "InfernoDragon_EV1"];
    let ids: Vec<EntityId> = spots.iter().zip(names).map(|(p, name)| s.scenario_spawn_now(Team::Red, name, n(*p), None).expect(name)).collect();
    let ids = [ids[0], ids[1], ids[2]];
    let top_up = |s: &mut BattleState, all: &[EntityId]| {
        for id in all {
            if let Some(max) = s.entity(*id).map(|e| e.max_hp) {
                assert!(s.debug_set_hp(*id, max));
            }
        }
    };
    let hold = |s: &mut BattleState| {
        for (id, p) in ids.iter().zip(spots) {
            assert!(s.debug_set_pos(*id, n(p)), "the scene drifted: a red unit died before the press");
        }
    };
    let all = [king, ids[0], ids[1], ids[2]];
    for _ in 0..SPARED_PRE_ROLL {
        assert!(s.debug_set_pos(king, n(KAT)));
        hold(&mut s);
        top_up(&mut s, &all);
        s.tick();
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let press = s.tick_count() - 1;
    s.press_ability_button(Team::Blue, 0).expect("the press");
    let king_card = s.cards().index(KING).expect("the King is a card");
    let mut rows = Vec::new();
    let mut trigger = None;
    while s.tick_count() < press + 70 {
        assert!(s.debug_set_pos(king, n(KAT)));
        if trigger.is_none() {
            hold(&mut s);
        }
        top_up(&mut s, &all);
        s.tick();
        let snap: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
        let watch = |id: EntityId| {
            s.entity(id).map(|e| Watch {
                stun: e.stun_ms,
                phase: e.attack_phase,
                progress: e.attack_ms,
                load: e.attack_load_ms,
                target: e.target,
                buffs: e.buffs.iter().filter(|b| b.id != 0).map(|b| (b.id - 1, b.ms)).collect(),
                count: snap["ents"]["combo_ix"][id.index as usize].as_u64().unwrap_or(0),
            })
        };
        rows.push((s.tick_count() - 1, [watch(ids[0]), watch(ids[1]), watch(ids[2])]));
        if trigger.is_none() && slash_at(&s, king_card).is_some() {
            trigger = Some(s.tick_count() - 1);
        }
    }
    Spared { trigger: trigger.expect("the scene drifted: the slash area never stood"), king, rows }
}

/// (5) Plants: arc_pull_spared_unread, no_attack_buff_unread, no_attack_runs_stun_resets.
#[test]
fn the_pull_holds_sparky_and_the_evo_inferno_dragon_without_a_stun_and_they_keep_their_load_and_count() {
    let s = battle(table_17456(), &BLUE, &SPARED_RED);
    let d = arc_pull(&s);
    let sp = d.spared.expect("the 17.456.261210 pull spares two rows");
    // The rows: the two named records, each the row's own; their buff, its two times, the Knight's stun beside it.
    let named: Vec<&str> = sp.rows().iter().map(|&k| s.cards().get(k).unit_name.as_str()).collect();
    assert_eq!(named, ["ZapMachine", "InfernoDragon_EV1"], "the rows has_data names");
    assert_eq!((sp.air_stun.time_ms, sp.land_stun.time_ms, sp.air_stun.buff), (700, 250, sp.land_stun.buff), "the special row's times");
    assert_eq!((d.air_stun.time_ms, d.land_stun.time_ms), (700, 250), "everyone's stun's times");
    let special = s.cards().buffs[sp.air_stun.buff as usize];
    assert_eq!(
        (special.speed_pct, special.hit_speed_pct, special.spawn_speed_pct, special.no_attack, special.enable_stacking),
        (-100, 0, -100, true, true),
        "BarbarianKing_Stun_special_no_reset as loaded"
    );
    assert_eq!(s.cards().buff_names[sp.air_stun.buff as usize], "BarbarianKing_Stun_special_no_reset");
    let stun = s.cards().buffs[d.air_stun.buff as usize];
    assert_eq!((stun.speed_pct, stun.hit_speed_pct, stun.spawn_speed_pct, stun.no_attack), (-100, -100, -100, false), "BarbarianKing_Stun");
    // No row of the older tables carries NO_ATTACK.
    assert!(table_16635().buffs.iter().all(|b| !b.no_attack), "a 16.635 buff carries NO_ATTACK");
    assert!(cards().buffs.iter().all(|b| !b.no_attack), "a 15.535.29 buff carries NO_ATTACK");

    let run = spared_scene();
    let (t, special_id) = (run.trigger, sp.air_stun.buff);
    let start = t + 2;
    for tick in start.saturating_sub(3)..start + 45 {
        let w: Vec<String> = (0..3).map(|k| format!("{:?}", run.rows.iter().find(|r| r.0 == tick).and_then(|r| r.1[k].clone()))).collect();
        eprintln!("S{:+} {} | K {} | Sparky {} | Evo {}", tick as i64 - start as i64, tick, w[0], w[1], w[2]);
    }
    let carries = |w: &Watch| w.buffs.iter().find(|(b, _)| *b == special_id).map(|(_, ms)| *ms);
    // Knight K: everyone's stun, 700 on S and 250 on S + 14, no special row.
    assert_eq!(run.at(start - 1, 0).stun, 0, "Knight K stunned before the pull's start");
    assert_eq!((run.at(start, 0).stun, run.at(start + 14, 0).stun), (700, 250), "Knight K's stuns on S and S + 14");
    assert!((start..start + 20).all(|tick| carries(run.at(tick, 0)).is_none()), "Knight K carries the special row");
    // The scene before the pull: the Sparky loaded in full and idle, the dragon past 9 on the King.
    let (sparky0, evo0) = (run.at(start - 1, 1).clone(), run.at(start - 1, 2).clone());
    assert_eq!((sparky0.load, sparky0.phase), (0, AttackPhase::Idle), "the scene drifted: the Sparky is not loaded and idle");
    assert!(evo0.count >= 9 && evo0.target == Some(run.king), "the scene drifted: the dragon's count {} on {:?}", evo0.count, evo0.target);
    let count = run.at(start, 2).count;
    for k in [1, 2] {
        for tick in start..start + 45 {
            assert_eq!(run.at(tick, k).stun, 0, "unit {k} stunned on S + {}", tick - start);
        }
        // The special row: 700 ms from S, 250 from S + 14, gone on S + 19.
        for j in 0..14 {
            assert_eq!(carries(run.at(start + j, k)), Some(700 - 50 * j as i32), "unit {k}'s special row on S + {j}");
        }
        for j in 14..19 {
            assert_eq!(carries(run.at(start + j, k)), Some(250 - 50 * (j as i32 - 14)), "unit {k}'s special row on S + {j}");
        }
        assert_eq!(carries(run.at(start + 19, k)), None, "unit {k}'s special row on S + 19");
        // No swing from S + 1 to S + 19: on every tick the row is on in the Attack phase (it lands in S's Resolve, after
        // S's Attack phase, and the start's row still reads 50 ms in S + 14's, where the landing's lands in its Resolve; it
        // runs out in S + 19's Resolve), the swing stands Idle at progress 0.
        for j in 1..=19 {
            let w = run.at(start + j, k);
            assert_eq!((w.phase, w.progress), (AttackPhase::Idle, 0), "unit {k}'s swing on S + {j}");
        }
    }
    // The dragon: its hit on S (count 16 in the scene) lands in S's Attack phase, before the row. It keeps the King, its
    // target, and its count through the hold and up to its next hit; its load timer runs (LoadTime - 50 on S + 1,
    // LoadTime - 950 on S + 19). On S + 20 a fresh swing (its LoadTime 1200 is longer than its HitSpeed 400, and its
    // timer, 200, is within one cycle: progress 0 + 50), the hit on S + 27, 7 ticks later, moves the count on.
    let (evo_lt, evo_hs) = (card_stat(&s, "InfernoDragon_EV1").load_time_ms, card_stat(&s, "InfernoDragon_EV1").hit_speed_ms);
    assert_eq!((evo_lt, evo_hs), (1200, 400), "the Evo Inferno Dragon's row");
    assert_eq!(run.at(start, 2).phase, AttackPhase::Cooldown, "the scene drifted: the dragon's hit on S");
    for tick in start..=start + 26 {
        assert_eq!(run.at(tick, 2).target, Some(run.king), "the dragon's target on S + {}", tick - start);
        assert_eq!(run.at(tick, 2).count, count, "the dragon's count on S + {}", tick - start);
    }
    assert_eq!((run.at(start + 1, 2).load, run.at(start + 19, 2).load), (evo_lt - 50, evo_lt - 950), "the dragon's load timer runs through the hold");
    let evo20 = run.at(start + 20, 2);
    assert_eq!((evo20.phase, evo20.progress), (AttackPhase::Windup, 50), "the dragon's swing on S + 20");
    let evo_fire = (start + 1..start + 45).find(|&tick| run.at(tick, 2).phase == AttackPhase::Cooldown).expect("the dragon hits again");
    assert_eq!((evo_fire, run.at(evo_fire, 2).progress), (start + 27, evo_hs), "the dragon's first hit after the hold");
    assert_eq!(run.at(evo_fire, 2).count, count + 1, "the dragon's count after its hit");
    // The Sparky: its load timer stays 0 through the hold (no recharge), its target the King from S + 4 on. On S + 20 it
    // enters with its whole load credited (progress LoadTime + 50, the timer LoadTime), and its swing runs out on S + 39
    // (HitSpeed - 50 on S + 38), where the shot's reload sets its timer back to LoadTime. Under the stun's recharge
    // (combat.LOAD_FIRST_HIT_HOLD) its timer would read LoadTime from S on, held through the stun.
    let (sparky_lt, sparky_hs) = (card_stat(&s, "ZapMachine").load_time_ms, card_stat(&s, "ZapMachine").hit_speed_ms);
    for j in 0..=19 {
        assert_eq!(run.at(start + j, 1).load, 0, "the Sparky's load timer on S + {j}");
    }
    for j in 4..=19 {
        assert_eq!(run.at(start + j, 1).target, Some(run.king), "the Sparky's target on S + {j}");
    }
    let w = |j: u32| {
        let w = run.at(start + j, 1);
        (w.phase, w.progress, w.load)
    };
    assert_eq!(w(20), (AttackPhase::Windup, sparky_lt + 50, sparky_lt), "the Sparky's entry on S + 20");
    assert_eq!(w(38), (AttackPhase::Windup, sparky_hs - 50, sparky_lt - 18 * 50), "the Sparky's swing on S + 38");
    assert_eq!(w(39), (AttackPhase::Idle, 0, sparky_lt), "the Sparky's shot on S + 39");
}
