//! AN AREA DOES NOT REACH A UNIT ON THE TICK IT IS MADE (spells.AREA_NEWBORN = client16635_unseen_until_next; entity.rs
//! `unindexed`, spell.rs `impact`, combat.rs `splash_passing_sq`, state.rs `ring_pass`), on the tables of client 16.635 and
//! newer.
//!
//! THE LAW, measured on recorded battles of client 16.635 (13 of 13 cases): no area's pulse, splash, ring or death blast takes
//! a unit made during its tick, after that tick's plays were put down, nor the character a deploy area makes (an Ice Wizard)
//! on the tick of its play; the next one does. An Evo Tesla's ring lands a tick after it is read, so it takes a unit played
//! inside it from its second frame, and it neither takes nor marks a squad member that waits out its stagger.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! area_newborn`):
//!   - ring_takes_newborn -> `a_ring_strikes_a_unit_played_inside_it_on_its_second_frame` red;
//!   - last_wait_tick_unhit -> `a_member_is_hit_on_the_tick_its_wait_ends` red;
//!   - impact_takes_newborn -> `a_wizard_played_in_a_poison_is_first_pulsed_a_scan_later` and
//!     `a_fireball_passes_a_wizard_on_the_tick_of_its_play` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{AreaNewborn, BattleConfig, BattleState};
use royalesim::Team;

const NEW: AreaNewborn = AreaNewborn::Client16635UnseenUntilNext;
const OLD: AreaNewborn = AreaNewborn::LiveSpawnsPassedByPulses;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn battle(arm: AreaNewborn) -> BattleState {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Tesla".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.area_newborn = arm;
    under_16635(&mut cfg);
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// A red `card` played on `at` (by a spawn that plays the card), and the frames, counted from its first, on which it loses
/// hitpoints, over `frames` of them. It is held on the point.
fn losses(s: &mut BattleState, card: &str, at: Vec2, frames: usize) -> Vec<(usize, i32)> {
    let before: Vec<_> = find_live(s, Team::Red, card).iter().map(|e| e.id).collect();
    s.spawn_unit(Team::Red, card, at, None).expect("the play");
    let (mut id, mut out, mut k) = (None, Vec::new(), 0);
    for _ in 0..frames + 5 {
        if let Some(i) = id {
            if s.entity(i).is_none() {
                break;
            }
            assert!(s.debug_set_pos(i, at));
        }
        let hp = id.and_then(|i| s.entity(i)).map(|e| e.hp);
        s.tick();
        match id {
            None => {
                let new = find_live(s, Team::Red, card).iter().find(|e| !before.contains(&e.id)).map(|e| (e.id, e.max_hp - e.hp));
                if let Some((i, lost)) = new {
                    id = Some(i);
                    if lost > 0 {
                        out.push((0, lost));
                    }
                }
            }
            Some(i) => {
                k += 1;
                let now = s.entity(i).map_or(0, |e| e.hp);
                if now < hp.expect("it stood") {
                    out.push((k, hp.expect("it stood") - now));
                }
            }
        }
    }
    assert!(id.is_some(), "the {card} never came");
    out
}

/// An Evo Tesla up and its ring grown past 2000, a red Knight is played 1500 from it: 148 on its second frame, under the old
/// arm on its first. Plant: ring_takes_newborn.
#[test]
fn a_ring_strikes_a_unit_played_inside_it_on_its_second_frame() {
    let hit = |arm: AreaNewborn| {
        let mut s = battle(arm);
        s.spawn_unit(Team::Blue, "Tesla_EV1", n(9000, 11000), None).expect("the Tesla");
        for _ in 0..41 {
            s.tick();
        }
        let t = find_live(&s, Team::Blue, "Tesla_EV1")[0].id;
        let bait = s.scenario_spawn_now(Team::Red, "Knight", n(9000, 13500), None).expect("the bait");
        let mut struck = false;
        for _ in 0..120 {
            let top = s.entity(bait).expect("the bait").max_hp;
            assert!(s.debug_set_pos(bait, n(9000, 13500)) && s.debug_set_hp(bait, top));
            s.tick();
            if top - s.entity(bait).expect("the bait").hp == 148 {
                struck = true;
                break;
            }
        }
        assert!(struck && s.entity(t).is_some(), "the scene drifted: no ring reached the bait");
        let l = losses(&mut s, "Knight", n(10500, 11000), 6);
        l.iter().find(|x| x.1 >= 148).map(|x| x.0)
    };
    assert_eq!(hit(NEW), Some(1), "the new arm");
    assert_eq!(hit(OLD), Some(0), "the old arm");
    assert_eq!(config().calib.area_newborn, NEW, "shipped");
}

/// A blue Poison scans every 5 ticks and its buff first pulses 20 ticks after it lands: over five put-down ticks a Knight is
/// first pulsed on its frame 20 to 24, an Ice Wizard, whom his card's deploy area makes during the tick, on 21 to 25. Plant:
/// impact_takes_newborn.
#[test]
fn a_wizard_played_in_a_poison_is_first_pulsed_a_scan_later() {
    let first = |arm: AreaNewborn, card: &str| {
        let mut out: Vec<usize> = (0..5)
            .map(|off| {
                let mut s = battle(arm);
                let at = n(9000, 20000);
                s.spawn_unit(Team::Blue, "Poison", at, None).expect("the Poison");
                for _ in 0..30 + off {
                    s.tick();
                }
                losses(&mut s, card, at, 40).first().expect("a pulse").0
            })
            .collect();
        out.sort_unstable();
        out
    };
    assert_eq!(first(NEW, "Knight"), [20, 21, 22, 23, 24], "a Knight");
    assert_eq!(first(NEW, "IceWizard"), [21, 22, 23, 24, 25], "an Ice Wizard");
    assert_eq!(first(OLD, "IceWizard"), [20, 21, 22, 23, 24], "an Ice Wizard under the old arm");
}

/// A blue Fireball that lands on the tick an Ice Wizard is played there does him nothing, and takes a Knight so played. Plant:
/// impact_takes_newborn.
#[test]
fn a_fireball_passes_a_wizard_on_the_tick_of_its_play() {
    let at = n(9000, 20000);
    // The ticks from the cast to the landing, on a Knight that stands there.
    let mut s = battle(NEW);
    let k = s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("the Knight");
    s.spawn_unit(Team::Blue, "Fireball", at, None).expect("the Fireball");
    let mut flight = 0;
    while s.entity(k).is_some_and(|e| e.hp == e.max_hp) {
        assert!(s.debug_set_pos(k, at) && flight < 200, "the Fireball never landed");
        s.tick();
        flight += 1;
    }
    let on_play = |arm: AreaNewborn, card: &str| {
        let mut s = battle(arm);
        s.spawn_unit(Team::Blue, "Fireball", at, None).expect("the Fireball");
        for _ in 0..flight - 1 {
            s.tick();
        }
        losses(&mut s, card, at, 5).first().copied()
    };
    assert_eq!(on_play(NEW, "Knight").map(|l| l.0), Some(0), "the scene: a Knight is there as it lands");
    assert_eq!(on_play(OLD, "IceWizard").map(|l| l.0), Some(0), "the old arm takes the Wizard");
    assert_eq!(on_play(NEW, "IceWizard"), None, "the new arm does not");
}

/// The Goblins' members wait 0, 4 and 8 ticks in turn: under the new arm a Zap reaches each waiting one from the tick its wait
/// ends, one tick sooner than under the old arm. Plant: last_wait_tick_unhit.
#[test]
fn a_member_is_hit_on_the_tick_its_wait_ends() {
    let (at, kat) = (n(9000, 20000), n(10500, 20000));
    // For each member, in the order they were made, the first frame (0: the card's first) a Zap that strikes on it takes
    // hitpoints off it. A red Knight beside them tells the tick it strikes.
    let first_struck = |arm: AreaNewborn| -> Vec<usize> {
        let mut out: Vec<Option<usize>> = vec![None; 3];
        for cast in 0..14usize {
            let mut s = battle(arm);
            let k = s.scenario_spawn_now(Team::Red, "Knight", kat, None).expect("the Knight");
            s.spawn_unit(Team::Red, "Goblins", at, None).expect("the Goblins");
            s.tick();
            let ids: Vec<_> = s.entities().filter(|e| e.team == Team::Red && e.id != k && e.kind == royalesim::entity::EntityKind::Troop).map(|e| e.id).collect();
            assert_eq!(ids.len(), 3, "the Goblins stand from the first frame");
            for f in 1..30usize {
                if f == cast + 1 {
                    s.spawn_unit(Team::Blue, "Zap", at, None).expect("the Zap");
                }
                assert!(s.debug_set_pos(k, kat));
                let hp = |s: &BattleState, id| s.entity(id).map_or(0, |e| e.hp);
                let before: Vec<i32> = ids.iter().map(|&id| hp(&s, id)).collect();
                let khp = hp(&s, k);
                s.tick();
                if hp(&s, k) < khp {
                    for (m, &id) in ids.iter().enumerate() {
                        if hp(&s, id) < before[m] && out[m].map_or(true, |o| f < o) {
                            out[m] = Some(f);
                        }
                    }
                    break;
                }
            }
        }
        out.into_iter().map(|o| o.expect("each member is struck by some Zap")).collect()
    };
    let (new, old) = (first_struck(NEW), first_struck(OLD));
    assert_eq!(new[0], old[0], "the first member does not wait");
    assert_eq!([new[1] + 1, new[2] + 1], [old[1], old[2]], "new {new:?}, old {old:?}");
    assert_eq!(new[2] - new[1], 4, "200 ms apart");
}
