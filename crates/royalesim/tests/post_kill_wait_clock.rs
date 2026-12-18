//! THE ONE CLOCK OF THE POST-KILL WAIT (combat.POST_KILL_WAIT_CLOCK = client16635_visits_from_removal; state.rs
//! `phase_target_with`, `swing_outlives_loss`, combat.rs `load_timer_held`) and the cast that ends it
//! (combat.CAST_ENDS_WAIT = client16635_cleared; state.rs `start_ability`), on the 16.635 table, level 11.
//!
//! THE LAW, read on the waits of 450 recorded 16.635 battles (some 56,000): as its target leaves the battle a unit whose
//! progress is 1 or more starts a wait, unless its last Target phase kept that target only because it had hit it, the shots in
//! flight being lethal to it. The wait counts the Target phases the unit takes, one on every tick its load timer runs: L, the
//! first frame without the target, and four more hold the progress, the fifth after L reads 0, the sixth has the next target.
//! A knock that lands with the kill does not end it (about 70 units thrown by the death blow of the Golem or Golemite they
//! killed), nor does a stun that lands with it (14, an Inferno Tower's ramp kept at 2800 through a Lightning's among them).
//! A hero's cast started inside it does (two Hero Mini P.E.K.K.A.s walked on the first tick after it).
//!
//! WHAT IS PINNED, under the new arm and, for each, the old one's reading (from_the_find, waits_on):
//!   1. a Knight that kills a Golem and is thrown by its death blow holds his progress on L .. L + 4 while he slides, reads 0 on
//!      L + 5 and holds a Golemite on L + 6; from_the_find reads 0 on L;
//!   2. a Musketeer whose shot is in flight at a Guard with its shield up, the Guard gone by another hand, waits the same; with
//!      the shield down the shot was lethal, she had hit him, and she takes the next enemy on L + 1 with her swing running on.
//!      from_the_find frees her in both;
//!   3. an Inferno Tower whose Knight dies on the tick a hit's stun lands on it keeps its progress through the stun and reads 0 on
//!      the fourth tick its load timer runs after it; from_the_find reads 0 on L;
//!   4. a Hero Mini P.E.K.K.A. pressed on the tick after a kill holds the next enemy on the first free tick of his cast and
//!      walks; under waits_on he still waits there;
//!   5. both keys' arms by their ledger names, what the ledger ships, and the older tables on the old arms.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! post_kill_wait_clock`):
//!   * `wait_ended_by_knock` -- a knock or a stun that lands with the kill drops the swing: (1) and (3) go red.
//!   * `wait_after_cast` -- the cast leaves the rest of the wait to serve: (4) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, FORM_HERO};
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, CastEndsWait, PostKillWaitClock};
use royalesim::{EntityId, Team};

const NEW: PostKillWaitClock = PostKillWaitClock::Client16635VisitsFromRemoval;
const OLD: PostKillWaitClock = PostKillWaitClock::FromTheFind;

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// A level-11 battle on the 16.635 table past the opening lockout, the two keys at `clock` and `cast`, every princess tower down.
fn battle(clock: PostKillWaitClock, cast: CastEndsWait) -> BattleState {
    let db = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib.post_kill_wait_clock = clock;
    cfg.calib.cast_ends_wait = cast;
    let deck: Vec<String> = ["MiniPekka", "Knight", "Archer", "Giant", "Musketeer", "HogRider", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.forms = [vec![FORM_HERO, 0, 0, 0, 0, 0, 0, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"));
    past_deploy_lockout(&mut s);
    for team in [Team::Blue, Team::Red] {
        for k in [1, 2] {
            s.scenario_set_tower_hp(team, k, 0).expect("a princess tower down");
        }
    }
    s.tick();
    s
}

/// One frame of a unit: its progress, its load timer, its live target, its point, and whether a hold is on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frame {
    ms: i32,
    load: i32,
    target: Option<EntityId>,
    at: Vec2,
    held: bool,
}

fn frame(s: &BattleState, id: EntityId) -> Frame {
    let e = s.entity(id).expect("alive");
    Frame { ms: e.attack_ms, load: e.attack_load_ms, target: e.target.filter(|t| s.entity(*t).is_some()), at: e.pos, held: e.stun_ms > 0 }
}

fn hold(s: &mut BattleState, id: EntityId, p: (i32, i32)) {
    let top = s.entity(id).expect("held alive").max_hp;
    assert!(s.debug_set_pos(id, n(p)) && s.debug_set_hp(id, top));
}

/// The Knight's frames from the Golem's death on, and a red Knight held in his sight all along, farther than the Golem.
fn thrown(arm: PostKillWaitClock) -> (Vec<Frame>, EntityId) {
    let mut s = battle(arm, CastEndsWait::Client16635Cleared);
    let (k_at, g_at) = ((9000, 12000), (9000, 14200));
    let knight = s.scenario_spawn_now(Team::Blue, "Knight", n(k_at), None).expect("the Knight");
    let golem = s.scenario_spawn_now(Team::Red, "Golem", n(g_at), None).expect("the Golem");
    let o_at = (13500, 11000);
    let other = s.scenario_spawn_now(Team::Red, "Knight", n(o_at), None).expect("the red Knight");
    for _ in 0..200 {
        hold(&mut s, knight, k_at);
        hold(&mut s, other, o_at);
        assert!(s.debug_set_pos(golem, n(g_at)) && s.debug_set_hp(golem, 1));
        s.tick();
        if s.entity(golem).is_none() {
            let mut out = vec![frame(&s, knight)];
            for _ in 0..8 {
                hold(&mut s, other, o_at);
                s.tick();
                out.push(frame(&s, knight));
            }
            return (out, other);
        }
    }
    panic!("the scene drifted: the Knight never killed the Golem");
}

/// (1) Plant: wait_ended_by_knock.
#[test]
fn a_knight_thrown_by_the_golem_he_killed_holds_his_progress_through_the_wait() {
    let (f, other) = thrown(NEW);
    let p = f[0].ms;
    assert!(p > 0, "client16635_visits_from_removal: the knock dropped the swing: {f:?}");
    assert!(f[..5].iter().all(|x| x.ms == p && x.target.is_none()), "L .. L + 4 hold {p} and no target: {f:?}");
    assert!(f[2..6].iter().all(|x| x.at != f[0].at), "the scene drifted: the death blow did not throw him: {f:?}");
    assert!(f[5].ms == 0 && f[5].target.is_none(), "L + 5 reads 0: {f:?}");
    assert_eq!(f[6].target, Some(other), "L + 6 holds the next target: {f:?}");
    // The knock's own tick reads the progress it ended at (combat.ATTACK_COUNTERS_SHOWN = client16635_row_clocks), the next 0.
    assert_eq!(thrown(OLD).0[2].ms, 0, "from_the_find: the knock dropped the swing");
}

/// The Musketeer's frames from the Guard's death on, two blue Zaps killing him as her shot flies, his hitpoints at 1 and his shield
/// at `shield` till then; and the next enemy, a Knight.
fn shot_away(arm: PostKillWaitClock, shield: i32) -> (Vec<Frame>, EntityId) {
    (0..80).find_map(|cast| shot_away_by_zaps(arm, shield, cast)).expect("the scene drifted: no Zaps land under a flying shot")
}

/// `shot_away` with the Zaps cast before tick `cast`; None when they kill at another moment.
fn shot_away_by_zaps(arm: PostKillWaitClock, shield: i32, cast: usize) -> Option<(Vec<Frame>, EntityId)> {
    let mut s = battle(arm, CastEndsWait::Client16635Cleared);
    let (m_at, g_at, k_at) = ((9000, 9000), (9000, 14000), (11500, 13500));
    let m = s.scenario_spawn_now(Team::Blue, "Musketeer", n(m_at), None).expect("the Musketeer");
    let guard = s.scenario_spawn_now(Team::Red, "SkeletonWarriors", n(g_at), None).expect("the Guard");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", n(k_at), None).expect("the Knight");
    for k in 0..100 {
        if k == cast {
            // In their radius of the Guard, out of it of the Knight; the first breaks a shield, the second kills.
            for _ in 0..2 {
                s.spawn_unit(Team::Blue, "Zap", n((7000, 14000)), None).expect("a Zap");
            }
        }
        hold(&mut s, m, m_at);
        hold(&mut s, knight, k_at);
        assert!(s.debug_set_pos(guard, n(g_at)) && s.debug_set_hp(guard, 1) && s.debug_set_shield(guard, shield));
        let flies = |s: &BattleState| s.projectiles().iter().any(|p| p.firer == Some(m));
        let flew = flies(&s);
        s.tick();
        if s.entity(guard).is_none() {
            // Her shot in flight on the tick she last looked at him, and still.
            if !(flew && flies(&s)) {
                return None;
            }
            let mut out = vec![frame(&s, m)];
            for _ in 0..7 {
                hold(&mut s, knight, k_at);
                s.tick();
                out.push(frame(&s, m));
            }
            return Some((out, knight));
        }
    }
    None
}

/// (2)
#[test]
fn a_shot_a_shield_stands_against_leaves_its_shooter_the_wait() {
    let (f, knight) = shot_away(NEW, 1);
    let p = f[0].ms;
    assert!(p > 0 && f[..5].iter().all(|x| x.ms == p && x.target.is_none()), "L .. L + 4 hold {p} and no target: {f:?}");
    assert_eq!((f[5].ms, f[5].target), (0, None), "L + 5 reads 0: {f:?}");
    assert_eq!(f[6].target, Some(knight), "L + 6 holds the next target: {f:?}");
    for (arm, shield) in [(NEW, 0), (OLD, 0), (OLD, 1)] {
        let (f, knight) = shot_away(arm, shield);
        assert_eq!((f[1].ms, f[1].target), (f[0].ms + 50, Some(knight)), "{arm:?}, shield {shield}: L + 1 runs on at the next enemy: {f:?}");
    }
}

/// The Inferno Tower's frames from its Knight's death on, a red Electro Wizard's hit landing on that tick, `delay` ticks picked so.
fn stunned(arm: PostKillWaitClock) -> Vec<Frame> {
    let (t_at, k_at, w_at) = ((9000, 9500), (9000, 13000), (9000, 14000));
    let run = |delay: usize, kill: Option<usize>| -> (Vec<usize>, Vec<Frame>) {
        let mut s = battle(arm, CastEndsWait::Client16635Cleared);
        let tower = s.scenario_spawn_now(Team::Blue, "InfernoTower", n(t_at), None).expect("the Inferno Tower");
        let knight = s.scenario_spawn_now(Team::Red, "Knight", n(k_at), None).expect("the Knight");
        let mut wizard = None;
        let (mut both, mut out, mut was) = (Vec::new(), Vec::new(), 0);
        for k in 0..140 {
            if k == delay {
                wizard = Some(s.scenario_spawn_now(Team::Red, "ElectroWizard", n(w_at), None).expect("the Electro Wizard"));
            }
            let top = s.entity(tower).expect("the tower").max_hp;
            assert!(s.debug_set_hp(tower, top));
            if let Some(w) = wizard.filter(|_| out.is_empty()) {
                hold(&mut s, w, w_at);
            } else if let Some(w) = wizard.filter(|w| s.entity(*w).is_some()) {
                // One stun is the scene's: he is gone once it has landed.
                assert!(s.debug_set_hp(w, 0));
            }
            if s.entity(knight).is_some() {
                hold(&mut s, knight, k_at);
                if kill == Some(k) {
                    assert!(s.debug_set_hp(knight, 1));
                }
            }
            let before = s.entity(knight).map(|e| e.hp);
            s.tick();
            let f = frame(&s, tower);
            if before.is_some() && s.entity(knight).is_none() {
                assert_eq!(kill, Some(k), "the scene drifted: the Knight died on {k}");
                out.push(f);
            } else if !out.is_empty() {
                out.push(f);
            }
            let hit = before.zip(s.entity(knight).map(|e| e.hp)).is_some_and(|(a, b)| b < a);
            let stun = s.entity(tower).expect("the tower").stun_ms;
            if hit && stun > was {
                both.push(k);
            }
            was = stun;
        }
        (both, out)
    };
    for delay in 0..60 {
        if let Some(&k) = run(delay, None).0.first() {
            let out = run(delay, Some(k)).1;
            assert!(!out.is_empty(), "the scene drifted: the Knight outlived the hit on {k}");
            return out;
        }
    }
    panic!("the scene drifted: no Electro Wizard's hit lands on a tick of the tower's own hit");
}

/// (3) Plant: wait_ended_by_knock.
#[test]
fn an_inferno_tower_stunned_as_its_knight_dies_keeps_its_progress_through_the_stun() {
    let f = stunned(NEW);
    let p = f[0].ms;
    assert!(p > 0 && f[0].held, "client16635_visits_from_removal: L holds the progress and the stun: {f:?}");
    // L + 1 runs its load timer once more, the stun's ticks stand it, and it runs from the release on.
    let runs: Vec<usize> = (1..f.len()).filter(|&k| f[k].load < f[k - 1].load).collect();
    assert_eq!(runs[0], 1, "the tick after the stun's runs the load timer: {f:?}");
    let last = runs[4];
    assert!(runs[1] > 2, "the scene drifted: no tick of the stun stood the load timer: {runs:?}");
    assert!(f[..last].iter().all(|x| x.ms == p && x.target.is_none()), "the progress stands to the fifth such tick, {last}: {f:?}");
    assert_eq!((f[last].ms, f[last].target), (0, None), "the fifth clears it: {f:?}");
    assert_eq!(stunned(OLD)[0].ms, 0, "from_the_find: the stun restarts the ramp");
}

/// The hero pressed on the tick after he kills a Knight, another 3,500 off: his frames from the press's tick on, and that one.
fn pressed_in_the_wait(cast: CastEndsWait) -> (Vec<Frame>, EntityId) {
    let mut s = battle(NEW, cast);
    let (h_at, a_at, b_at) = ((9500, 9500), (9500, 10900), (9500, 14500));
    let hero = s.scenario_spawn_now(Team::Blue, "MiniPekka_hero", n(h_at), None).expect("the hero");
    let a = s.scenario_spawn_now(Team::Red, "Knight", n(a_at), None).expect("the first Knight");
    let b = s.scenario_spawn_now(Team::Red, "Knight", n(b_at), None).expect("the second Knight");
    for _ in 0..200 {
        hold(&mut s, hero, h_at);
        hold(&mut s, b, b_at);
        assert!(s.debug_set_pos(a, n(a_at)) && s.debug_set_hp(a, 1));
        s.tick();
        if s.entity(a).is_none() {
            assert!(frame(&s, hero).ms > 0, "the scene drifted: no progress at the kill");
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            s.press_ability_button(Team::Blue, 0).expect("the press");
            let mut out = Vec::new();
            for _ in 0..40 {
                hold(&mut s, b, b_at);
                s.tick();
                out.push(frame(&s, hero));
            }
            return (out, b);
        }
    }
    panic!("the scene drifted: the hero never killed the Knight");
}

/// (4) Plant: wait_after_cast.
#[test]
fn a_cast_started_inside_the_wait_ends_it() {
    let free = |f: &[Frame]| f.iter().position(|x| x.held).and_then(|a| f[a..].iter().position(|x| !x.held).map(|k| a + k)).expect("the cast ends");
    let (f, b) = pressed_in_the_wait(CastEndsWait::Client16635Cleared);
    let k = free(&f) + 1;
    assert!(f[..k].iter().all(|x| x.target.is_none()), "no target through the cast: {f:?}");
    assert_eq!((f[k].target, f[k].ms), (Some(b), 0), "client16635_cleared: the first free tick {k} takes the second Knight: {f:?}");
    assert_ne!(f[k].at, f[k - 1].at, "and he walks on it: {f:?}");
    let (f, b) = pressed_in_the_wait(CastEndsWait::WaitsOn);
    assert!(f[k].target.is_none() && f[k + 1].target.is_none(), "waits_on: the wait goes on after the cast: {f:?}");
    assert!(f[k + 2..].iter().any(|x| x.target == Some(b)), "waits_on: and ends: {f:?}");
}

/// (5)
#[test]
fn the_arms_read_by_their_ledger_names_and_act_on_the_tables_of_client_16635_and_newer() {
    assert_eq!(PostKillWaitClock::from_calibration_name("client16635_visits_from_removal"), Some(NEW));
    assert_eq!(PostKillWaitClock::from_calibration_name("from_the_find"), Some(OLD));
    assert_eq!(CastEndsWait::from_calibration_name("client16635_cleared"), Some(CastEndsWait::Client16635Cleared));
    assert_eq!(CastEndsWait::from_calibration_name("waits_on"), Some(CastEndsWait::WaitsOn));
    let mut c = Calib::shipped();
    assert_eq!((c.post_kill_wait_clock, c.cast_ends_wait), (NEW, CastEndsWait::Client16635Cleared));
    assert!(c.wait_counts_visits() && c.cast_clears_wait());
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        c.card_table = table;
        assert!(c.wait_counts_visits() && c.cast_clears_wait(), "{table:?}");
    }
    for table in [CardTable::Client15535, CardTable::Client160402017Install] {
        c.card_table = table;
        assert!(!c.wait_counts_visits() && !c.cast_clears_wait(), "{table:?}");
    }
}
