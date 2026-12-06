//! A UNIT'S BUFF LIST GROWS PAST FOUR ROWS (status.rs `MAX_BUFFS_PER_ENTITY`, entity.rs `grow_buffs`;
//! state.rs `land_buff`).
//!
//! THE CLIENT'S DATA: no row caps how many buffs one unit carries, and the 17.456 table routinely
//! stacks five and more: the Goblin Curse's circle hangs TWO rows (the damage-and-slow in the
//! area's `buff`, its goblin mark in `buff2`), then Poison, the Snowball's slow
//! (IceWizardSlowDown, SpeedMultiplier -30) and the Earthquake (SpeedMultiplier -50) sit on one
//! victim together. The engine once held four slots per entity and DROPPED the fifth: a Knight
//! under the curse, Poison and the Snowball slow never took the Earthquake cast on it (its
//! speed stayed 70 while a neighbour went to 50), and an Archer Queen's press under the same
//! stack spent its elixir while ArcherQueenRapid never landed.
//!
//! WHAT IS PINNED:
//!   1. a red Knight under Poison and the Snowball slow carries those two rows at 70 speed / 70
//!      hit-speed (the Snowball's -30); the Goblin Curse then hangs its two rows (its damage and
//!      its mark), and the Earthquake cast right after lands too -- the FIFTH row -- while the
//!      first four still stand, and the speed composes to the Earthquake's 50;
//!   2. the group grows by MAX_BUFFS_PER_ENTITY slots (the view lists eight slots, five live);
//!      a re-application of a row already carried refreshes its slot and takes no new one;
//!   3. a battle saved with a grown group loads to the same state hash and resumes identically;
//!   4. `resolve_buff_groups` fills the two group columns for a snapshot saved with the old
//!      fixed-width layout and refuses one whose slot column fits neither;
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile
//! gate --test buff_cap`):
//!   * `buff_group_growth_disabled` -- a full group drops the new row: (1) and (2) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, SpellShape};
use royalesim::entity::Entities;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::status::{BuffSlot, MAX_BUFFS_PER_ENTITY};
use royalesim::{EntityId, Team};

const LEVEL: i32 = 11;
/// The red Knight's point, deep in red's half: out of every blue tower's reach, as the audit
/// probe placed it.
const AT: (i32, i32) = (3500, 22000);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn deck(names: [&str; 8]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

/// A battle on the 17.456 table under its own client's arms (tests/common `calib_for_table`).
fn battle() -> BattleState {
    let db = CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib_for_table(&cfg.cards);
    cfg.decks = [
        deck(["GoblinCurse", "Poison", "Snowball", "Earthquake", "Knight", "Archer", "Giant", "Zap"]),
        deck(["Knight", "Archer", "Giant", "Musketeer", "Minions", "Fireball", "Valkyrie", "HogRider"]),
    ];
    cfg.card_level = [LEVEL, LEVEL];
    cfg.tower_level = [LEVEL, LEVEL];
    BattleState::try_new(5, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"))
}

/// Every buff row `card`'s spell hangs on a victim (the area's `buff` and `buff2`, or the
/// projectile's), through a zero-fuse wrapper (the Goblin Curse's).
fn buffs_of(s: &BattleState, card: &str) -> Vec<u16> {
    fn hit_of(shape: &SpellShape) -> Option<&royalesim::card::SpellHit> {
        match shape {
            SpellShape::AreaEffect { hit } | SpellShape::PulsingAreaEffect { hit, .. } | SpellShape::Echo { hit, .. } => Some(hit),
            SpellShape::Projectile { hit, .. } => hit.as_ref(),
            SpellShape::Fuse { then, .. } => hit_of(then),
            other => panic!("unexpected shape {other:?}"),
        }
    }
    let def = card_stat(s, card);
    let hit = def.spell.as_ref().and_then(|d| hit_of(&d.shape)).unwrap_or_else(|| panic!("{card}: no spell hit"));
    [hit.buff, hit.buff2].into_iter().flatten().map(|b| b.buff).collect()
}

/// The scene: a red Knight held on AT with its hitpoints topped up every tick, the spells cast
/// on its point in order. Returns the battle, the Knight, the four cards' buff rows, and the
/// speed / hit-speed percents of the Knight.
struct Scene {
    s: BattleState,
    knight: EntityId,
    curse: Vec<u16>,
    poison: u16,
    snow: u16,
    quake: u16,
}

fn scene() -> Scene {
    let mut s = battle();
    past_deploy_lockout(&mut s);
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(AT), None).expect("the Knight");
    let curse = buffs_of(&s, "GoblinCurse");
    assert_eq!(curse.len(), 2, "the Goblin Curse hangs two rows");
    let poison = buffs_of(&s, "Poison");
    let snow = buffs_of(&s, "Snowball");
    let quake = buffs_of(&s, "Earthquake");
    assert_eq!((poison.len(), snow.len(), quake.len()), (1, 1, 1), "one row each");
    Scene { s, knight, curse, poison: poison[0], snow: snow[0], quake: quake[0] }
}

/// Tick `s` for `ticks` while the Knight stands on AT at full hitpoints (it takes the curse's
/// and the Poison's pulses; the scene pins buffs, not deaths).
fn held(sc: &mut Scene, ticks: u32) {
    for _ in 0..ticks {
        let Some(max) = sc.s.entity(sc.knight).map(|v| v.max_hp) else { return };
        assert!(sc.s.debug_set_pos(sc.knight, n(AT)), "the Knight still stands");
        assert!(sc.s.debug_set_hp(sc.knight, max), "the Knight is topped up");
        sc.s.tick();
    }
}

/// The Knight's live buff ids, sorted, and the number of slots its group holds (the live ones
/// plus the empties).
fn on_the_knight(sc: &Scene) -> (Vec<u16>, usize) {
    let view = sc.s.entity(sc.knight).expect("the Knight lives");
    let mut ids: Vec<u16> = view.buffs.iter().filter(|b| !b.is_empty()).map(|b| b.id - 1).collect();
    ids.sort_unstable();
    (ids, view.buffs.len())
}

/// The Knight's speed and hit-speed percents (state.rs `entity_extras`).
fn percents(sc: &Scene) -> (i64, i64) {
    let e = sc.s.entity_extras(sc.knight).expect("the Knight lives");
    (e[4], e[5])
}

/// Tick until `want` of the Knight's slots are live (each cast's area applies on the tick after
/// it lands, so wait, don't hope).
fn until_slots(sc: &mut Scene, want: usize) {
    for _ in 0..400 {
        if on_the_knight(sc).0.len() >= want {
            return;
        }
        held(sc, 1);
    }
    panic!("the Knight never carried {want} live slots (has {})", on_the_knight(sc).0.len());
}

#[test]
fn a_fifth_distinct_buff_row_still_lands_on_the_17456_table() {
    // (1), (2) Two rows first, then the Goblin Curse's two and the Earthquake's fifth. The 70 /
    // 50 are the client rows' composition: the Snowball's slow is SpeedMultiplier -30, the
    // Earthquake's -50 (a neighbour under the same casts went 70 -> 50 in the client-data
    // audit's run). The Snowball's roll lands on its own clock and the curse's rows are
    // short-lived, so each cast waits for its rows, and the curse is cast right before the
    // Earthquake.
    let mut sc = scene();
    sc.s.spawn_unit(Team::Blue, "Poison", n(AT), None).expect("the Poison");
    sc.s.spawn_unit(Team::Blue, "Snowball", n(AT), None).expect("the Snowball");
    let mut want: Vec<u16> = [sc.poison, sc.snow].to_vec();
    want.sort_unstable();
    until_slots(&mut sc, 2);
    let (ids, len) = on_the_knight(&sc);
    assert_eq!(ids, want, "the Poison and the Snowball slow");
    assert_eq!(len, 4, "four slots, none dropped yet");
    assert_eq!(percents(&sc), (70, 70), "the Snowball's -30 on speed and hit speed");

    sc.s.spawn_unit(Team::Blue, "GoblinCurse", n(AT), None).expect("the curse");
    held(&mut sc, 1);
    sc.s.spawn_unit(Team::Blue, "Earthquake", n(AT), None).expect("the Earthquake");
    until_slots(&mut sc, 5);
    want.extend([sc.curse[0], sc.curse[1], sc.quake]);
    want.sort_unstable();
    let (ids, len) = on_the_knight(&sc);
    assert_eq!(ids, want, "the curse's two rows and the Earthquake's fifth, none dropped");
    assert_eq!(len, 4 + MAX_BUFFS_PER_ENTITY, "the group grew by one step of {}", MAX_BUFFS_PER_ENTITY);
    assert_eq!(percents(&sc), (50, 70), "the Earthquake's -50 on speed alone");

    // A row already carried refreshes its slot: the count and the group size do not move.
    sc.s.spawn_unit(Team::Blue, "Poison", n(AT), None).expect("the Poison again");
    held(&mut sc, 20);
    let (ids, len) = on_the_knight(&sc);
    assert_eq!(ids, want, "a re-applied Poison refreshes its slot");
    assert_eq!(len, 4 + MAX_BUFFS_PER_ENTITY, "no second slot for the same row");
}

#[test]
fn a_battle_saved_with_a_grown_group_resumes_identically() {
    // (3) The five live rows over eight slots round-trip: the snapshot carries the group
    // columns (entity.rs `buff_offs` / `buff_lens`) and the loaded battle hashes and runs as
    // the saved one did.
    let mut sc = scene();
    let mut want: Vec<u16> = [sc.poison, sc.snow].to_vec();
    want.sort_unstable();
    sc.s.spawn_unit(Team::Blue, "Poison", n(AT), None).expect("the Poison");
    sc.s.spawn_unit(Team::Blue, "Snowball", n(AT), None).expect("the Snowball");
    until_slots(&mut sc, 2);
    sc.s.spawn_unit(Team::Blue, "GoblinCurse", n(AT), None).expect("the curse");
    held(&mut sc, 1);
    sc.s.spawn_unit(Team::Blue, "Earthquake", n(AT), None).expect("the Earthquake");
    until_slots(&mut sc, 5);
    want.extend([sc.curse[0], sc.curse[1], sc.quake]);
    want.sort_unstable();
    assert_eq!(on_the_knight(&sc), (want.clone(), 4 + MAX_BUFFS_PER_ENTITY));

    let blob = sc.s.save();
    let saved_hash = sc.s.state_hash();
    let mut loaded = BattleState::load(&blob).unwrap_or_else(|e| panic!("the saved battle does not load: {e}"));
    assert_eq!(loaded.state_hash(), saved_hash, "the loaded battle hashes as the saved one");
    let view = loaded.entity(sc.knight).expect("the Knight lives in the loaded battle");
    let mut ids: Vec<u16> = view.buffs.iter().filter(|b| !b.is_empty()).map(|b| b.id - 1).collect();
    ids.sort_unstable();
    assert_eq!(ids, want, "all five rows came back");
    assert_eq!(view.buffs.len(), 4 + MAX_BUFFS_PER_ENTITY, "the grown group came back");

    let knight = sc.knight;
    let step = |s: &mut BattleState, k: EntityId| {
        let Some(max) = s.entity(k).map(|v| v.max_hp) else { return };
        let _ = (s.debug_set_pos(k, n(AT)), s.debug_set_hp(k, max));
        s.tick();
    };
    for _ in 0..100 {
        step(&mut sc.s, knight);
        step(&mut loaded, knight);
        assert_eq!(sc.s.state_hash(), loaded.state_hash(), "resumed battle diverged at tick {}", sc.s.tick_count());
    }
}

#[test]
fn the_group_columns_fill_from_the_old_fixed_width_layout() {
    // (4) A snapshot saved before the columns existed carries MAX_BUFFS_PER_ENTITY slots per
    // entity in one flat column; `resolve_buff_groups` (state.rs `load_with`) rebuilds the two
    // columns, keeps a saved grown layout, and refuses a column that fits neither.
    let mut e = Entities::new();
    e.alive.push(false);
    e.alive.push(false);
    e.alive.push(false);
    for _ in 0..3 * MAX_BUFFS_PER_ENTITY {
        e.buffs.push(BuffSlot::default());
    }
    e.resolve_buff_groups(3).expect("the old fixed-width layout");
    assert_eq!(e.buff_offs, vec![0u32, 4, 8], "one offset per entity at the old width");
    assert_eq!(e.buff_lens, vec![4u8, 4, 4], "the old width each");
    assert_eq!(e.buff_slots(1).len(), 4, "the middle group");

    // A wrong slot count is refused, not read past.
    let mut short = Entities::new();
    short.alive.push(false);
    for _ in 0..5 {
        short.buffs.push(BuffSlot::default());
    }
    let err = short.resolve_buff_groups(1).expect_err("five slots for one entity is neither layout");
    assert!(err.contains("fixed width"), "{err}");

    // A saved grown layout verifies and keeps its shape.
    let mut grown = Entities::new();
    grown.alive.push(false);
    grown.alive.push(false);
    for _ in 0..(4 + MAX_BUFFS_PER_ENTITY + 4) {
        grown.buffs.push(BuffSlot::default());
    }
    grown.buff_offs = vec![0, 4 + MAX_BUFFS_PER_ENTITY as u32];
    grown.buff_lens = vec![4 + MAX_BUFFS_PER_ENTITY as u8, 4];
    grown.resolve_buff_groups(2).expect("a grown layout fits");
    assert_eq!(grown.buff_slots(0).len(), 4 + MAX_BUFFS_PER_ENTITY, "the grown group");

    // A group that runs past the column is refused.
    let mut past = Entities::new();
    past.alive.push(false);
    past.buffs.push(BuffSlot::default());
    past.buff_offs = vec![0];
    past.buff_lens = vec![8];
    let err = past.resolve_buff_groups(1).expect_err("a group past the column end");
    assert!(err.contains("does not fit"), "{err}");
}