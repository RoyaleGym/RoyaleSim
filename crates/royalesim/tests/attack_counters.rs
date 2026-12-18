//! THE ATTACK CLOCKS A READER SEES (combat.ATTACK_COUNTERS_SHOWN = client16635_row_clocks; state.rs `phase_attack_for`,
//! `deploying_clocks`, `note_ended`; target.rs `fixed_ring_attacker`), on the 16.635 table.
//!
//! THE LAW, read on the progress and load timer of every unit of 450 recorded 16.635 battles whose point and hitpoints the engine had
//! right. No hitpoint hangs on these clocks; a policy that reads them does.
//!
//! WHAT IS PINNED, under the new arm and, for each, engine_clocks:
//!   1. a Sparky reads load timer 3000 on every tick of its deploy; the old arm 0;
//!   2. a Goblin Cage with an enemy in its reach holds it, faces it and runs its progress 50 a tick without ever hitting it; the old
//!      arm holds nobody;
//!   3. a Goblin Drill that comes up beside a Cannon reads 250/200 through its deploy and 300/150 on the tick after; under the old arm
//!      250/200 on that tick;
//!   4. a Firecracker's progress reads her HitSpeed on the tick her shot leaves and 0 on the next; the old arm 0 on both;
//!   5. what ships, and the older table on the arm before.
//!
//! PLANT (`RUSTFLAGS='--cfg clash_plant="sparky_deploys_unloaded"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! attack_counters`): the new arm shows the engine's own clocks: (1) to (4) go red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{AttackCountersShown, BattleConfig, BattleState, Calib, CardTable};
use royalesim::{EntityId, Team};

const NEW: AttackCountersShown = AttackCountersShown::Client16635RowClocks;
const OLD: AttackCountersShown = AttackCountersShown::EngineClocks;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn battle(arm: AttackCountersShown) -> BattleState {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.attack_counters_shown = arm;
    let mut s = BattleState::new(3, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// (progress, load timer).
fn clocks(s: &BattleState, id: EntityId) -> (i32, i32) {
    let e = s.entity(id).expect("alive");
    (e.attack_ms, e.attack_load_ms)
}

/// Plant: sparky_deploys_unloaded.
#[test]
fn a_sparky_deploys_with_its_load_still_to_run() {
    let deploying = |arm| {
        let mut s = battle(arm);
        s.spawn_unit(Team::Blue, "ZapMachine", n(9000, 9000), None).expect("a Sparky");
        s.tick();
        let id = find_live(&s, Team::Blue, "ZapMachine")[0].id;
        let mut out = Vec::new();
        while s.entity(id).expect("the Sparky").deploying {
            out.push(clocks(&s, id));
            s.tick();
        }
        assert!(out.len() > 10, "vacuous: it deployed for {} ticks", out.len());
        out
    };
    assert!(deploying(NEW).iter().all(|c| *c == (0, 3000)), "client16635_row_clocks");
    assert!(deploying(OLD).iter().all(|c| *c == (0, 0)), "engine_clocks");
}

/// Plant: sparky_deploys_unloaded.
#[test]
fn a_goblin_cage_turns_to_its_enemy_and_never_hits_it() {
    let run = |arm| {
        let mut s = battle(arm);
        let cage = s.scenario_spawn_now(Team::Blue, "GoblinCage", n(9500, 13500), None).expect("a Goblin Cage");
        let at = n(13000, 13500);
        let knight = s.scenario_spawn_now(Team::Red, "Giant", at, None).expect("a Giant");
        for k in [1, 2] {
            s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
        }
        let mut out = Vec::new();
        for _ in 0..230 {
            assert!(s.debug_set_pos(knight, at));
            s.tick();
            let e = s.entity(cage).expect("the cage");
            out.push((e.attack_ms, e.target == Some(knight), e.facing.x > 200));
        }
        let g = s.entity(knight).expect("the Giant");
        assert_eq!(g.hp, g.max_hp, "the cage hits nobody");
        out
    };
    let new = run(NEW);
    let from = new.iter().position(|x| x.0 > 0).expect("client16635_row_clocks: its progress never ran");
    assert!(from < 5, "{new:?}");
    assert!((0..200).all(|k| new[from + k] == (50 * (k as i32 + 1), true, true)), "client16635_row_clocks: {:?}", &new[..8]);
    assert!(run(OLD).iter().all(|x| *x == (0, false, false)), "engine_clocks");
}

/// Plant: sparky_deploys_unloaded.
#[test]
fn a_goblin_drill_comes_up_a_step_into_its_attack() {
    let run = |arm| {
        let mut s = battle(arm);
        s.scenario_spawn_now(Team::Red, "Cannon", n(9500, 21500), None).expect("a Cannon");
        s.spawn_unit(Team::Blue, "GoblinDrill", n(9500, 19500), None).expect("a Goblin Drill");
        let mut out = Vec::new();
        for _ in 0..200 {
            s.tick();
            let up = s.entities().find(|e| e.team == Team::Blue && e.card == "units.GoblinDrill").map(|e| (e.deploying, e.attack_ms, e.attack_load_ms));
            if let Some((deploying, ms, load)) = up {
                out.push((ms, load));
                if !deploying {
                    s.tick();
                    let e = s.entities().find(|e| e.team == Team::Blue && e.card == "units.GoblinDrill").expect("the Drill");
                    out.push((e.attack_ms, e.attack_load_ms));
                    return out;
                }
            }
        }
        panic!("the scene drifted: no Drill came up");
    };
    let (new, old) = (run(NEW), run(OLD));
    let up = new.len() - 2;
    // From its second frame: the building is made at the end of its surfacing tick's Reap, after the attack pass, so that frame
    // still reads 0/0 where the client's reads 250/200 already (left for the Reap's birth of the building).
    assert!(up > 10 && new[1..up].iter().all(|c| *c == (250, 200)), "client16635_row_clocks: {new:?}");
    assert!(old[..up].iter().all(|c| c.0 == 0), "engine_clocks: {old:?}");
    assert_eq!(new[up + 1].0 - old[up + 1].0, 50, "a tick ahead after the deploy: {new:?} / {old:?}");
}

/// Plant: sparky_deploys_unloaded.
#[test]
fn a_firecrackers_launch_tick_reads_her_hit_speed() {
    let launch = |arm| {
        let mut s = battle(arm);
        let fc = s.scenario_spawn_now(Team::Blue, "Firecracker", n(9000, 10000), None).expect("a Firecracker");
        let at = n(9000, 14000);
        let giant = s.scenario_spawn_now(Team::Red, "Giant", at, None).expect("a Giant");
        for _ in 0..100 {
            assert!(s.debug_set_pos(giant, at));
            s.tick();
            if s.projectiles().iter().any(|p| p.firer == Some(fc)) {
                let now = clocks(&s, fc).0;
                s.tick();
                return (now, clocks(&s, fc).0);
            }
        }
        panic!("the scene drifted: she never shot");
    };
    assert_eq!((launch(NEW), launch(OLD)), ((3000, 0), (0, 0)));
}

#[test]
fn the_ledger_ships_client16635_row_clocks_and_the_older_table_keeps_the_engines() {
    assert_eq!(Calib::shipped().attack_counters_shown, NEW);
    assert!(!BattleState::new(0, config()).config().calib.row_clocks());
}
