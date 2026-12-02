//! spells.WAVE_AREA_MODEL = client16635_ring_chain: AN ARROWS WAVE IS TEN PROJECTILES ON A RING, each landing on its own
//! (state.rs `ring_volley_of`, spell.rs `ring_volley` and `volley_step`).
//!
//! THE LAW, measured on client 16.635 (parity r107, the oracle's il-mg-16635 set, 225 Arrows casts): the cast draws
//! rnd(359) from the client's generator once a projectile, 30 draws, wave by wave and projectile by projectile (225 of 225
//! casts left the generator where those draws put it). Projectile 0's ring point is the tap; projectile i's is the tap plus
//! (3500 - 840, 0) turned 40 x (i - 1) degrees; each aims at its ring point plus (0, 840) turned by its draw (the offset
//! from the tap kept within 3150), and flies at 1100 a tick from the caster's king tower centre plus (the offset's x >> 2,
//! its y). Its damage lands on 1400 about its RING POINT, on victims that also stand in 3500 about the tap, each at most
//! once a wave. Replayed, 1,103 of 1,105 victim waves fall on the client's tick; the single disc puts 809 there.
//!
//! THE SCENE: 16.635's table, levels 11, past the opening lockout. Blue casts Arrows (`spawn_unit`, so its objects are made
//! in the Spawn phase of the next tick, the cast's tick, and step once in that tick's Projectile phase) with the client's
//! generator set just before that tick. The victim is Red's left princess tower on (3500, 25500): it never moves, a square
//! of half-side 1000 (spells.CROWN_SQUARE_HALF_SIDE = client16635_collision_radius) reached strictly
//! (spells.CROWN_TOWER_SPELL_REACH = client_square_1000_strict). Its hp is read after each tick call, the cast's tick
//! being call 1: a projectile that lands on its n-th update (call n) shows its damage after call n (Resolve runs in the
//! landing tick).
//!
//! WHAT IS PINNED:
//!   1. under client16635_ring_chain an Arrows cast advances the client's generator by exactly 30 steps of rnd(359) on its
//!      tick (computed here, step by step); under single_disc_one_hit_per_wave by none;
//!   2. a victim off the ring's centre takes each wave's hit on the tick the volley's arithmetic gives (19, 23, 27),
//!      where the single disc's is a tick earlier (18, 22, 26), one hit a wave;
//!   3. each victim is hit at most once a wave: with four arrows of each wave reaching the tower over two ticks (three on
//!      one tick), it takes three hits in all, each one hit's damage;
//!   4. the arm reads by its ledger name and is the shipped value (parity r107); the single disc still loads by override,
//!      and the ledger's other two candidates are refused.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test arrows_ring_volley`):
//!   * `arrows_one_flight_per_wave` -- the new arm draws and still flies each wave as its one flight from the king tower's
//!     centre: (2) and (3) go red; (1) and (4) stay green.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{
    BattleConfig, BattleState, Calib, CardTable, CrownSquareHalfSide, CrownTowerSpellReach, ProjectileStep, WaveAreaModel,
};
use royalesim::{EntityId, Team};
use std::collections::BTreeMap;

const DECK: [&str; 8] = ["Arrows", "Knight", "Archers", "Musketeer", "Fireball", "Giant", "Minions", "Zap"];
/// Blue's king tower centre, native: where the waves start from.
const KING: (i32, i32) = (9000, 3000);
/// Red's left princess tower, native, and its square's half-side.
const TOWER: (i32, i32) = (3500, 25500);
const TOWER_HALF: i32 = 1000;
/// Tick calls read after the cast: past the last landing.
const TICKS: u32 = 32;

/// Scene A, for (1) and (2): the tap and the generator's state before the cast's tick.
const TAP_A: (i32, i32) = (6500, 22500);
const STATE_A: u32 = 0x5EED_1107;
/// Scene B, for (3).
const TAP_B: (i32, i32) = (4500, 23500);
const STATE_B: u32 = 20_261_202;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// One step of the client's battle generator: s = -1 when s is 0; s ^= s << 13; s ^= s >> 17 (arithmetic, on the signed
/// value); s ^= s << 5. A draw rnd(n) is |s| mod n of the new state; the state alone is what (1) compares.
fn client_step(s: u32) -> u32 {
    let mut x = if s == 0 { -1i32 } else { s as i32 };
    x ^= x.wrapping_shl(13);
    x ^= x >> 17;
    x ^= x.wrapping_shl(5);
    x as u32
}

/// 16.635's table, levels 11, spells.WAVE_AREA_MODEL = `arm`, past the deploy lockout.
fn battle(arm: WaveAreaModel) -> BattleState {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the 16.635 table loads"));
    cfg.calib.card_table = table;
    cfg.calib.wave_area_model = arm;
    let deck: Vec<String> = DECK.iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(0, cfg).expect("the decks load");
    past_deploy_lockout(&mut s);
    s
}

/// What one cast showed.
#[derive(Debug)]
struct Cast {
    /// The client's generator after the cast's tick.
    rng_after: Option<u32>,
    /// Each spell object after the cast's tick: (its tap, its projectiles in the air). A flight counts one.
    waves: Vec<(Vec2, usize)>,
    /// The tower's hp drops: (the tick call, counted from the cast's tick as 1, the drop).
    drops: Vec<(u32, i32)>,
}

/// One Blue Arrows cast at `tap` (native) under `arm`, the client's generator set to `state` just before the cast's tick.
fn cast(arm: WaveAreaModel, tap: (i32, i32), state: u32) -> Cast {
    let mut s = battle(arm);
    let calib = &s.config().calib;
    assert_eq!(calib.crown_tower_spell_reach, CrownTowerSpellReach::Square1000Strict, "the scene's hit test moved");
    assert_eq!(calib.crown_square_half_side, CrownSquareHalfSide::Client16635CollisionRadius, "the scene's hit test moved");
    assert_eq!(calib.projectile_step, ProjectileStep::ClientNativeTruncated, "the scene's flight law moved");
    assert_eq!(s.arena().king_tower_pos(Team::Blue), n(KING.0, KING.1), "the scene drifted: Blue's king is not on {KING:?}");
    let (tower, radius): (EntityId, i32) = s
        .entities()
        .find(|e| e.team == Team::Red && e.kind == EntityKind::PrincessTower && e.pos == n(TOWER.0, TOWER.1))
        .map(|e| (e.id, e.radius))
        .expect("the scene drifted: no Red princess tower on (3500, 25500)");
    assert_eq!(radius, TOWER_HALF * K, "the scene drifted: the tower's square is not of half-side {TOWER_HALF}");
    let hp = |s: &BattleState| s.entity(tower).expect("the tower stands").hp;
    s.scenario_set_client_rng(state);
    s.spawn_unit(Team::Blue, "Arrows", n(tap.0, tap.1), None).expect("the cast");
    let mut out = Cast { rng_after: None, waves: Vec::new(), drops: Vec::new() };
    for k in 1..=TICKS {
        let before = hp(&s);
        s.tick();
        if k == 1 {
            out.rng_after = s.client_rng_state();
            out.waves = s
                .spells()
                .iter()
                .filter_map(|sp| match &sp.motion {
                    SpellMotion::Volley { tap, arrows, .. } => Some((*tap, arrows.len())),
                    SpellMotion::Flight { aim, .. } => Some((*aim, 1)),
                    _ => None,
                })
                .collect();
        }
        let after = hp(&s);
        if after < before {
            out.drops.push((k, before - after));
        }
    }
    out
}

fn ticks(c: &Cast) -> Vec<u32> {
    c.drops.iter().map(|d| d.0).collect()
}

/// (1) Plant: none reddens it (arrows_one_flight_per_wave still draws).
#[test]
fn an_arrows_cast_advances_the_client_generator_by_thirty_draws_under_the_ring_arm_and_by_none_under_the_disc() {
    let mut want = STATE_A;
    for _ in 0..30 {
        want = client_step(want);
    }
    // The derivation's own value (the client's generator run in Python, 30 rnd(359) from 0x5EED1107): the step above is
    // the client's.
    assert_eq!(want, 0x482B_629C, "the test's generator step is not the client's");
    let ring = cast(WaveAreaModel::Client16635RingChain, TAP_A, STATE_A);
    assert_eq!(ring.rng_after, Some(want), "client16635_ring_chain: the cast's tick did not draw 30 times from {STATE_A:#010x}");
    let disc = cast(WaveAreaModel::SingleDiscOneHitPerWave, TAP_A, STATE_A);
    assert_eq!(disc.rng_after, Some(STATE_A), "single_disc_one_hit_per_wave drew from the client's generator");
}

/// (2) Plant: arrows_one_flight_per_wave.
///
/// THE DERIVATION (THE LAW's arithmetic run in Python, apart from the engine: the client's generator from 0x5EED1107,
/// Blue's king (9000, 3000), the tap (6500, 22500)). The single disc flies 19,659 from the king's centre to the tap: 17
/// steps of 1100 leave 959, so it lands on update 18, and the waves on 18, 22, 26 (a wave's 200 and 400 ms wait 4 and 8
/// updates first). The tap is 2,828 from the tower's square, inside 3500, so every wave's disc takes it. The ring:
/// projectile 0 lands on the tap, 2,828 from the square, outside 1400; only projectiles 4 and 5 of each wave reach it
/// (ring points (5170, 24804), 670 from the square, and (4002, 23409), 1,091). Wave 0's 4 flies from (8457, 5275) to
/// (4331, 24775), 19,931 (17 steps leave 1,231 > 1100, so update 19), its 5 from (8235, 3754) to (3441, 23254), 20,080
/// (update 19); waves 1 and 2's 4 and 5 land on updates 23 and 27 (their own draws, 19 updates of flight after the
/// wait). So the tower's hits are on 19, 23, 27, one a wave (4 and 5 land on one tick; the second finds the tower
/// struck). Every projectile's distance to the square is at least 309 from 1400, and the tap's from 3500.
#[test]
fn a_victim_off_the_rings_centre_is_hit_on_the_tick_the_volley_gives_not_the_discs() {
    let disc = cast(WaveAreaModel::SingleDiscOneHitPerWave, TAP_A, STATE_A);
    assert_eq!(ticks(&disc), vec![18, 22, 26], "the scene drifted: the single disc's hits are not on 18, 22, 26: {disc:?}");
    let one = disc.drops[0].1;
    assert!(disc.drops.iter().all(|d| d.1 == one), "the scene drifted: the disc's hits differ: {disc:?}");
    let ring = cast(WaveAreaModel::Client16635RingChain, TAP_A, STATE_A);
    assert_eq!(ticks(&ring), vec![19, 23, 27], "client16635_ring_chain: the hits are not on the volley's ticks: {ring:?}");
    assert!(ring.drops.iter().all(|d| d.1 == one), "client16635_ring_chain: a wave's hit is not one hit ({one}): {ring:?}");
    assert_eq!(ring.waves, vec![(n(TAP_A.0, TAP_A.1), 10); 3], "client16635_ring_chain: not three waves of ten on the tap");
}

/// (3) Plant: arrows_one_flight_per_wave.
///
/// THE DERIVATION (as for (2), from 20261202, the tap (4500, 23500), 1,000 from the tower's square). Four projectiles of
/// each wave reach the square within 1400: 0 (its ring point the tap, 1,000), 3 ((4962, 26118), 462), 4 ((3170, 25804),
/// 0) and 5 ((2002, 24409), 506). Wave 0's 0 lands on update 19 (from (9210, 3000) to (5340, 23500), 20,862) and its 3, 4
/// and 5 on 20; wave 1's 0 and 3 on 23 and its 4 and 5 on 24; wave 2's 0 and 3 on 27, its 4 and 5 on 28. The single disc
/// (20,988 from the king's centre to the tap) lands on 20, 24, 28. So the tower takes one hit on 19, 23 and 27 and
/// none on 20, 24, 28, where the arrows that come after the first of their wave find it struck, on its tick (23, 27) and
/// on the next (20, 24, 28).
#[test]
fn each_victim_is_hit_at_most_once_a_wave() {
    let disc = cast(WaveAreaModel::SingleDiscOneHitPerWave, TAP_B, STATE_B);
    assert_eq!(ticks(&disc), vec![20, 24, 28], "the scene drifted: the single disc's hits are not on 20, 24, 28: {disc:?}");
    let one = disc.drops[0].1;
    assert!(disc.drops.iter().all(|d| d.1 == one), "the scene drifted: the disc's hits differ: {disc:?}");
    let ring = cast(WaveAreaModel::Client16635RingChain, TAP_B, STATE_B);
    assert_eq!(ring.drops, vec![(19, one), (23, one), (27, one)], "client16635_ring_chain: not one hit a wave on 19, 23, 27");
}

/// spells.WAVE_AREA_MODEL overridden to `value` (JSON text).
fn overrides(value: &str) -> BTreeMap<String, String> {
    [("spells.WAVE_AREA_MODEL".to_string(), value.to_string())].into_iter().collect()
}

/// (4)
#[test]
fn client16635_ring_chain_reads_by_its_ledger_name() {
    assert_eq!(WaveAreaModel::from_calibration_name("client16635_ring_chain"), Some(WaveAreaModel::Client16635RingChain));
    let disc = WaveAreaModel::from_calibration_name("single_disc_one_hit_per_wave");
    assert_eq!(disc, Some(WaveAreaModel::SingleDiscOneHitPerWave));
    // shipped since parity r107
    assert_eq!(Calib::shipped().wave_area_model, WaveAreaModel::Client16635RingChain, "the shipped value moved");
    assert_eq!(config().calib.wave_area_model, WaveAreaModel::Client16635RingChain);
    let o = overrides("\"single_disc_one_hit_per_wave\"");
    let (c, _) = Calib::shipped_with_overrides(&o).expect("the old arm still loads by override");
    assert_eq!(c.wave_area_model, WaveAreaModel::SingleDiscOneHitPerWave);
    for refused in ["ten_subareas_dedupe", "ten_subareas_no_dedupe"] {
        let o = overrides(&format!("\"{refused}\""));
        let e = Calib::shipped_with_overrides(&o).expect_err(refused);
        assert!(e.contains("no engine implementation"), "{refused}: {e}");
    }
}
