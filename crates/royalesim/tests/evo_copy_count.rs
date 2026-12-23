//! WHEN AN EVO SKELETONS GROUP'S ROOM FOR A COPY IS READ -- calibration spawner.EVO_COPY_COUNT, state.rs `evo_after_fire`,
//! `evo_copies`.
//!
//! THE READING (client 15.535.29): every hit of a group's member earns a copy while the group holds fewer than
//! GroupMaxSize (8). On the six ticks a group of 8 took a hit while one of its members died on the same tick, no copy came
//! (sp-esk-bank-5500-s0 t937, the scene's first divergence: the engine's copy that tick, the client's two ticks later on
//! the group's next hit; sp-il-8b9b t1521, t1615, t1661; sp-m4-towerhit-s0 t1330, t1390): the room is read at the hit,
//! where the dying member still counts, not after the tick's deaths.
//!
//! The scene is tests/evolution.rs's: blue Evo Skeletons on a red Giant (made too strong to die). Each time the group holds
//! 8 with no copy due (spawner.EVO_COPY_TICK = client16402_next_tick: no member hit on the tick before), a member is put to 0
//! hp before the tick, so it is reaped at the tick's end; on such a tick that brings a hit, the copies those hits make on the
//! next tick are counted.
//!
//! THE READING ON CLIENT 17.456 (recorded battles, RoyaleSim 0.1.74; spawner.EVO_COPY_COUNT = client172612006_after_hit_tick,
//! run by both 17.456 setups): the room is read again at the end of the hit's tick, after its Reap. A member that died on
//! the hit's tick no longer counts (7 of 7 such hits on a group of 8 made a copy on the hit + 1), and one that dies on the
//! copy's tick still does (3 of 3 hits on a group of 8 whose member died on the hit + 1 made none).
//!
//! PLANTS (regression):
//!   - evo_copy_counted_after_reap -> `a_hit_on_a_full_group_with_a_member_dying_makes_no_copy` red.
//!     RUSTFLAGS='--cfg clash_plant="evo_copy_counted_after_reap"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test evo_copy_count
//!   - evo_copy_room_at_hit_on_17456 -> `on_the_17456_tables_the_room_is_read_after_the_hits_tick` red (client 17.456,
//!     RoyaleSim 0.1.74).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, EvoCopyCount};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The copies made for each tick that a group of 8 took a hit while a member (put to 0 hp before it) died, up to three.
fn trials(arm: EvoCopyCount) -> Vec<usize> {
    let mut cfg = config();
    cfg.calib.evo_copy_count = arm;
    // the shipped copy tick (spawner.EVO_COPY_TICK = client16402_next_tick): a hit's copy appears in the next tick's Reap
    cfg.calib.evo_copy_tick = royalesim::state::EvoCopyTick::Client16402NextTick;
    trials_under(cfg, false)
}

/// The scene on `table` under that table's client's calibration (`calib_for_table`: the 17.456 tables take their client's
/// overrides).
fn config_on(table: CardTable) -> BattleConfig {
    let db = royalesim::card::CardDb::load_table(table).unwrap_or_else(|e| panic!("{table:?}: {e}"));
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

/// The copies made on the tick after each hit on a group of 8 (with no copy due), up to three. The member is put to 0 hp
/// before the hit's tick, or, when `late`, a member that did not hit is put to 0 hp before the copy's tick (the hit + 1).
fn trials_under(mut cfg: BattleConfig, late: bool) -> Vec<usize> {
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let form = s.cards().index("Skeletons_EV1").expect("the Evo Skeletons load");
    s.spawn_unit(Team::Red, "Giant", n(9000, 13500), None).unwrap();
    s.spawn_unit(Team::Blue, "Skeletons_EV1", n(9000, 12000), None).unwrap();
    s.tick();
    let giant = find_live(&s, Team::Red, "Giant")[0].id;
    let members = |s: &BattleState| -> Vec<(EntityId, AttackPhase)> { s.entities().filter(|e| e.team == Team::Blue && e.card_idx == form).map(|e| (e.id, e.attack_phase)).collect() };
    let mut out = Vec::new();
    for _ in 0..1200 {
        assert!(s.debug_set_hp(giant, 1_000_000));
        let before = members(&s);
        // a full group with no copy due this tick (no member hit on the tick before)
        let full = before.len() == 8 && !before.iter().any(|(_, p)| *p == AttackPhase::Cooldown);
        let victim = if full && !late { before.first().map(|(id, _)| *id) } else { None };
        if let Some(v) = victim {
            assert!(s.debug_set_hp(v, 0));
        }
        s.tick();
        let after = members(&s);
        let hitters: Vec<EntityId> = after.iter().filter(|(_, p)| *p == AttackPhase::Cooldown).map(|(id, _)| *id).collect();
        if let Some(v) = victim {
            assert!(s.entity(v).is_none(), "the member put to 0 hp was not reaped on its tick");
        }
        if !full || hitters.is_empty() {
            continue;
        }
        let late_victim = if late { after.iter().map(|(id, _)| *id).find(|id| !hitters.contains(id)) } else { None };
        if late && late_victim.is_none() {
            continue;
        }
        if let Some(v) = late_victim {
            assert!(s.debug_set_hp(v, 0));
        }
        // spawner.EVO_COPY_TICK = client16402_next_tick: this tick's hits make their copies in the next tick's Reap
        assert!(s.debug_set_hp(giant, 1_000_000));
        s.tick();
        let next = members(&s);
        if let Some(v) = late_victim {
            assert!(s.entity(v).is_none(), "the member put to 0 hp on the copy's tick was not reaped on it");
        }
        out.push(next.iter().filter(|(id, _)| !after.iter().any(|(a, _)| a == id)).count());
        if out.len() == 3 {
            break;
        }
    }
    assert!(!out.is_empty(), "the scene drifted: no hit on a full group (late {late})");
    out
}

/// Plant: evo_copy_counted_after_reap.
#[test]
fn a_hit_on_a_full_group_with_a_member_dying_makes_no_copy() {
    let out = trials(EvoCopyCount::Client15535AtHit);
    assert!(out.iter().all(|&c| c == 0), "copies made on a full group's dying tick: {out:?}");
}

#[test]
fn the_old_arm_counts_the_group_after_the_ticks_deaths() {
    assert_eq!(Calib::shipped().evo_copy_count, EvoCopyCount::Client15535AtHit);
    let out = trials(EvoCopyCount::AfterReap);
    assert!(out.iter().all(|&c| c >= 1), "after_reap (the arm before the c4 flip) made no copy on a full group's dying tick: {out:?}");
}

/// spawner.EVO_COPY_COUNT = client172612006_after_hit_tick (RoyaleSim 0.1.74), run by both 17.456 setups: on either 17.456
/// table a hit on a group of 8 on the tick one of its members dies makes a copy on the next tick, and a hit on a group of 8
/// whose member dies on the copy's tick makes none. The other two arms each fail one of the two. Plant:
/// evo_copy_room_at_hit_on_17456.
#[test]
fn on_the_17456_tables_the_room_is_read_after_the_hits_tick() {
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let cfg = config_on(table);
        assert_eq!(cfg.calib.card_table, table);
        assert_eq!(cfg.calib.evo_copy_count, EvoCopyCount::Client172612006AfterHitTick, "{table:?}: the arm its setup runs");
        let dying = trials_under(cfg.clone(), false);
        assert!(dying.iter().all(|&c| c >= 1), "{table:?}: no copy after a hit on the tick a member died: {dying:?}");
        let late = trials_under(cfg.clone(), true);
        assert!(late.iter().all(|&c| c == 0), "{table:?}: a copy after a member died on the copy's tick: {late:?}");
        let mut at_hit = cfg.clone();
        at_hit.calib.evo_copy_count = EvoCopyCount::Client15535AtHit;
        let out = trials_under(at_hit, false);
        assert!(out.iter().all(|&c| c == 0), "{table:?}: client15535_at_hit made a copy on a full group's dying tick: {out:?}");
        let mut after_reap = cfg;
        after_reap.calib.evo_copy_count = EvoCopyCount::AfterReap;
        let out = trials_under(after_reap, true);
        assert!(out.iter().all(|&c| c >= 1), "{table:?}: after_reap made no copy when a member died on the copy's tick: {out:?}");
    }
    for c in [calib_17456(), calib_17456_20261207()] {
        assert_eq!(c.evo_copy_count, EvoCopyCount::Client172612006AfterHitTick, "{:?}", c.card_table);
    }
    assert_eq!(Calib::shipped().evo_copy_count, EvoCopyCount::Client15535AtHit, "the ledger keeps client15535_at_hit");
}
