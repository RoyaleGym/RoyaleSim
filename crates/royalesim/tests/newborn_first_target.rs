//! A NEWBORN'S FIRST TARGET AND THE TICK'S LANDING SHOTS -- calibration targeting.NEWBORN_FIRST_TARGET, state.rs
//! `create_emissions`, `first_update`, `tick_landing_deaths`.
//!
//! THE READING (client 15.535.29, 966 newborns): a newborn never takes an enemy that is gone on its birth tick (19 of 19
//! passed over; 0 of 966 named an absent id). The engine's periodic emission scans at the end of Move, before the
//! Projectile phase, so it can take an enemy a shot kills later in the tick (sp-form-Tombstone-hero-nopress-s0 t242).
//!
//! The scene: a Blue Tombstone emitting, a Red Knight held near its emission point (hitpoints topped up) and a Red Giant
//! held a little farther; a Blue Musketeer shoots the Knight. A probe finds the Musketeer's spawn delay for which one of
//! its shots lands on a tick the Tombstone emits; on that tick the Knight is set to the shot's damage, so the landing
//! kills it. The newborn's target after that tick:
//!   client15535_tick_survivors: the Giant; scan_at_emission: not the Giant (the dying Knight).
//!
//! client172612006_kamikaze_seen (the tables of client 16.635 and newer; state.rs `phase_reap`, `materialise_released`): what a kamikaze's hit
//! leaves still sees it. The recorded case, client 17.456: a Battle Ram on (4811, 11927) broke a Goblin Hut on (6500, 10500)
//! and died of the hit; the hut's Spear Goblin stood on the hut's point on its first frame, in its attack (progress 1,150,
//! load timer 1,100), facing (-195, 165); its progress stood for 5 frames, read 0 on the 6th, and it stepped on the 7th.
//!
//! PLANT (regression): newborn_takes_tick_deaths -> `a_newborn_passes_over_an_enemy_the_ticks_landing_shot_kills_under_client15535_tick_survivors` red.
//!   RUSTFLAGS='--cfg clash_plant="newborn_takes_tick_deaths"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!   --test newborn_first_target
//! PLANT (regression): newborn_misses_kamikaze ->
//!   `a_huts_goblin_enters_its_attack_at_the_ram_that_broke_it_under_client172612006_kamikaze_seen` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::card::CardDb;
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, NewbornFirstTarget};
use royalesim::{EntityId, Team};

fn at(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

const TOMB: (i32, i32) = (9000, 10000);
const KNIGHT: (i32, i32) = (9000, 13300);
const GIANT: (i32, i32) = (9000, 13900);
const MUSKETEER: (i32, i32) = (13000, 11000);

struct Run {
    /// Ticks (k) on which a Blue Skeleton was emitted.
    emits: Vec<usize>,
    /// Ticks on which a Musketeer shot landed on the Knight.
    lands: Vec<usize>,
    /// The Skeletons emitted on `kill` and their targets after it.
    newborn: Vec<Option<EntityId>>,
    giant: EntityId,
}

/// The scene with the Musketeer spawned `delay` ticks in, under `arm`; `kill`: the tick whose start sets the Knight to
/// the shot's damage.
fn run(arm: NewbornFirstTarget, delay: usize, kill: Option<usize>) -> Run {
    let mut cfg = config();
    cfg.calib.newborn_first_target = arm;
    let mut s = BattleState::new(5, cfg);
    // Blue's princess towers down: no tower shot lands on the Knight (the king's reach stops short of it).
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.scenario_spawn_now(Team::Blue, "Tombstone", at(TOMB), None).expect("the Tombstone");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", at(KNIGHT), None).expect("the Knight");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", at(GIANT), None).expect("the Giant");
    let mut musk = None;
    let mut out = Run { emits: Vec::new(), lands: Vec::new(), newborn: Vec::new(), giant };
    let skels = |s: &BattleState| s.entities().filter(|e| e.team == Team::Blue && e.card == "Skeleton").map(|e| e.id).collect::<Vec<_>>();
    for k in 0..260usize {
        if k == delay {
            musk = Some(s.scenario_spawn_now(Team::Blue, "Musketeer", at(MUSKETEER), None).expect("the Musketeer"));
        }
        if s.entity(knight).is_none() {
            break;
        }
        assert!(s.debug_set_pos(knight, at(KNIGHT)) && s.debug_set_pos(giant, at(GIANT)));
        if let Some(m) = musk {
            assert!(s.debug_set_pos(m, at(MUSKETEER)));
        }
        let top = s.entity(knight).expect("the Knight").max_hp;
        let dmg = musk.and_then(|m| s.projectiles().iter().find(|p| p.firer == Some(m)).map(|p| p.damage)).unwrap_or(1);
        let hp = if kill == Some(k) { dmg } else { top };
        assert!(s.debug_set_hp(knight, hp));
        let before = skels(&s);
        s.tick();
        let now = skels(&s);
        let new: Vec<EntityId> = now.iter().copied().filter(|id| !before.contains(id)).collect();
        if !new.is_empty() {
            out.emits.push(k);
        }
        if s.entity(knight).map_or(0, |e| e.hp) < hp {
            out.lands.push(k);
        }
        if kill == Some(k) {
            out.newborn = new.iter().map(|id| s.entity(*id).and_then(|e| e.target)).collect();
        }
    }
    out
}

/// The probe: a Musketeer spawn delay and a tick on which his shot lands as the Tombstone emits.
fn probe() -> (usize, usize) {
    for delay in 0..80 {
        let r = run(NewbornFirstTarget::ScanAtEmission, delay, None);
        if let Some(&t) = r.emits.iter().find(|t| **t > delay + 30 && r.lands.contains(t)) {
            return (delay, t);
        }
    }
    panic!("the scene drifted: no shot lands on an emission tick");
}

/// Plant: newborn_takes_tick_deaths.
#[test]
fn a_newborn_passes_over_an_enemy_the_ticks_landing_shot_kills_under_client15535_tick_survivors() {
    let (delay, t) = probe();
    let new = run(NewbornFirstTarget::Client15535TickSurvivors, delay, Some(t));
    assert!(!new.newborn.is_empty(), "the scene drifted: no Skeleton emitted on the kill's tick");
    assert!(new.newborn.iter().all(|x| *x == Some(new.giant)), "client15535_tick_survivors: the newborn did not take the Giant: {:?}", new.newborn);
    // NOT VACUOUS: scan_at_emission takes the dying Knight.
    let old = run(NewbornFirstTarget::ScanAtEmission, delay, Some(t));
    assert!(old.newborn.iter().any(|x| *x != Some(old.giant)), "scan_at_emission: the newborn took the Giant anyway: {:?}", old.newborn);
}

#[test]
fn the_ledger_ships_hit_order_and_the_older_tables_play_kamikaze_seen_as_client15535_tick_survivors() {
    let mut c = Calib::shipped();
    // what it does: tests/births_in_hit_order.rs
    assert_eq!(c.newborn_first_target, NewbornFirstTarget::Client16635HitOrder);
    c.newborn_first_target = NewbornFirstTarget::Client172612006KamikazeSeen;
    assert!(c.newborn_sees_kamikaze());
    for older in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = older;
        assert!(!c.newborn_sees_kamikaze(), "{older:?}");
    }
}

/// One frame of the hut's Spear Goblin: its point, its facing (native), its attack progress and its load timer.
type Frame = ((i32, i32), (i32, i32), i32, i32);

/// A red Battle Ram held on (4811, 11927) at a blue Goblin Hut on (6500, 10500) of 1 hitpoint, on `table` under its client's
/// arms with targeting.NEWBORN_FIRST_TARGET = `arm`: the hut's Spear Goblin on its first 7 frames.
fn broken_hut(table: CardTable, arm: NewbornFirstTarget) -> Vec<Frame> {
    broken_hut_cloned(table, arm, 0, None).frames
}

/// `broken_hut` with the Ram held out of its reach for `wait` ticks first (on (4000, 14000), inside the Clone's circle) and a red
/// Clone cast on it before tick `cast`: the goblin's frames, the tick the Ram broke the hut on, how
/// many Battle Rams stood after that tick, and the first tick after which two did.
struct BrokenHut {
    frames: Vec<Frame>,
    broke: usize,
    rams: usize,
    two_rams: Option<usize>,
}

fn broken_hut_cloned(table: CardTable, arm: NewbornFirstTarget, wait: usize, cast: Option<usize>) -> BrokenHut {
    let db = CardDb::load_table(table).expect("the table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg.calib.newborn_first_target = arm;
    let mut s = BattleState::new(0, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    let hut = s.scenario_spawn_now(Team::Blue, "GoblinHut", at((6500, 10500)), None).expect("the hut");
    let ram = s.scenario_spawn_now(Team::Red, "BattleRam", at((4811, 11927)), None).expect("the Ram");
    let mut two_rams = None;
    for k in 0..60 {
        let top = s.entity(ram).expect("the Ram").max_hp;
        if cast == Some(k) {
            s.spawn_unit(Team::Red, "Clone", at((4811, 11927)), None).expect("a red Clone");
        }
        let on = if k < wait { (4000, 14000) } else { (4811, 11927) };
        assert!(s.debug_set_hp(hut, 20) && s.debug_set_hp(ram, top) && s.debug_set_pos(ram, at(on)));
        let before: Vec<EntityId> = s.entities().map(|e| e.id).collect();
        s.tick();
        let rams = s.entities().filter(|e| e.card == "BattleRam").count();
        if rams >= 2 && two_rams.is_none() {
            two_rams = Some(k);
        }
        if s.entity(ram).is_none() {
            assert!(s.entity(hut).is_none(), "the scene drifted: the hut outlived the Ram's hit");
            let goblin = s.entities().find(|e| e.team == Team::Blue && !before.contains(&e.id)).map(|e| e.id).expect("the hut's Spear Goblin");
            let mut out = Vec::new();
            for _ in 0..7 {
                let e = s.entity(goblin).expect("the goblin lives");
                out.push(((e.pos.x / K, e.pos.y / K), (e.facing.x, e.facing.y), e.attack_ms, e.attack_load_ms));
                s.tick();
            }
            return BrokenHut { frames: out, broke: k, rams, two_rams };
        }
    }
    panic!("the scene drifted: the Ram never broke the hut");
}

/// A Clone whose copies are made on the very tick the Ram breaks the hut, and dies of it, makes none of the Ram, which stands in
/// its slot through that tick for the hut's goblin to see; one a tick earlier makes one. Plant: clone_copies_the_dead_ram.
#[test]
fn a_clone_on_the_tick_the_ram_breaks_the_hut_copies_no_ram() {
    let table = CardTable::Client172612006;
    for arm in [NewbornFirstTarget::Client172612006KamikazeSeen, NewbornFirstTarget::Client15535TickSurvivors] {
        const WAIT: usize = 5;
        let plain = broken_hut_cloned(table, arm, WAIT, None);
        assert_eq!((plain.broke, plain.rams, plain.two_rams), (WAIT, 0, None), "{arm:?}: the Ram breaks the hut as it comes in reach");
        // A Clone makes its copies on the tick it is cast for: this one on the break's own.
        let on_it = broken_hut_cloned(table, arm, WAIT, Some(WAIT));
        assert_eq!((on_it.broke, on_it.rams, on_it.two_rams), (WAIT, 0, None), "{arm:?}: a Clone on the break's own tick");
        assert_eq!(on_it.frames, plain.frames, "{arm:?}: the goblin meets the same board");
        // NOT VACUOUS: a tick earlier the Ram still lives, and is copied.
        let before = broken_hut_cloned(table, arm, WAIT, Some(WAIT - 1));
        assert_eq!(before.two_rams, Some(WAIT - 1), "{arm:?}: a Clone a tick before the break");
    }
}

/// Plant: newborn_misses_kamikaze.
#[test]
fn a_huts_goblin_enters_its_attack_at_the_ram_that_broke_it_under_client172612006_kamikaze_seen() {
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let f = broken_hut(table, NewbornFirstTarget::Client172612006KamikazeSeen);
        assert_eq!(f[0], ((6500, 10500), (-195, 165), 1150, 1100), "{table:?}: its first frame: {f:?}");
        assert!(f[..6].iter().all(|x| x.0 == (6500, 10500)) && f[6].0 != (6500, 10500), "{table:?}: it steps on its 7th frame: {f:?}");
        assert_eq!(f.iter().map(|x| x.2).collect::<Vec<_>>(), [1150, 1150, 1150, 1150, 1150, 0, 0], "{table:?}: its progress: {f:?}");
        // NOT VACUOUS: client15535_tick_survivors finds the Ram gone, and the goblin walks off at once.
        let old = broken_hut(table, NewbornFirstTarget::Client15535TickSurvivors);
        assert!(old[0].0 != (6500, 10500) && old[0].2 == 0, "client15535_tick_survivors: {old:?}");
    }
    assert_eq!(NewbornFirstTarget::from_calibration_name("client172612006_kamikaze_seen"), Some(NewbornFirstTarget::Client172612006KamikazeSeen));
}
