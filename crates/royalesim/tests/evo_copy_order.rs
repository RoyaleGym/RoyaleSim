//! THE ORDER OF A TICK'S EVO SKELETONS COPIES -- state.rs `evo_copies`, `order_evo_copies`.
//!
//! THE READING (recorded battles of client 16.635 and 17.456): two Evo Skeletons of one group hit on one tick with room for
//! one copy, and the copy is the OLDER hitter's (2 of 2: the attack pass of the client lands a tick's attacks in their
//! attackers' creation order); with room for both, the older one's copy is made first. The engine's attack pass runs by
//! slot, and a copy made after a member died takes that member's slot, so slot and creation order part.
//!
//! The scene is tests/evolution.rs's: blue Evo Skeletons on a red Giant made too strong to die, no first step (a copy stands
//! 1000 ahead of its hitter where the move pass left it), the copy made on the tick after the hit. Whenever the group holds
//! 8, its OLDEST member is put to 0 hp, so the next copy takes the oldest slot. On every tick two members hit with room for
//! one copy, the copy must stand ahead of the hitter created first.
//!
//! PLANT (regression): copies_by_slot -> `two_hits_with_room_for_one_copy_make_the_older_hitters` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::AttackPhase;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, EvoCopyTick, SpawnedFirstStep};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// (older hitter's copy made, ticks read) over the scene's ticks where two members hit with room for one copy.
fn ticks_with_room_for_one() -> (Vec<bool>, usize) {
    let mut cfg = config_pre_flip();
    cfg.calib.spawned_first_step = SpawnedFirstStep::None;
    cfg.calib.evo_copy_tick = EvoCopyTick::Client16402NextTick;
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let form = s.cards().index("Skeletons_EV1").expect("the Evo Skeletons load");
    s.spawn_unit(Team::Red, "Giant", n(9000, 13500), None).unwrap();
    s.spawn_unit(Team::Blue, "Skeletons_EV1", n(9000, 12000), None).unwrap();
    s.tick();
    let giant = find_live(&s, Team::Red, "Giant")[0].id;
    type Member = (EntityId, u32, AttackPhase);
    let members = |s: &BattleState| -> Vec<Member> { s.entities().filter(|e| e.team == Team::Blue && e.card_idx == form).map(|e| (e.id, e.team_seq, e.attack_phase)).collect() };
    let mut out = Vec::new();
    let mut parted = 0;
    let mut hitters_before: Vec<EntityId> = Vec::new();
    for _ in 0..3000 {
        assert!(s.debug_set_hp(giant, 1_000_000));
        let mut before = members(&s);
        if before.len() == 8 && hitters_before.is_empty() {
            // the oldest member dies on this tick and frees the lowest-created slot for the next copy
            let oldest = before.iter().min_by_key(|m| m.1).map(|m| m.0).unwrap();
            assert!(s.debug_set_hp(oldest, 0));
            s.tick();
            hitters_before.clear();
            continue;
        }
        s.tick();
        let after = members(&s);
        // a fresh hit: Cooldown now, not before
        let hitters: Vec<Member> = after.iter().filter(|m| m.2 == AttackPhase::Cooldown && before.iter().any(|b| b.0 == m.0 && b.2 != AttackPhase::Cooldown)).copied().collect();
        let room_for_one = before.len() == 7 && hitters_before.is_empty();
        hitters_before = hitters.iter().map(|m| m.0).collect();
        before = after;
        if hitters.len() != 2 || !room_for_one {
            continue;
        }
        // the copy comes on the next tick, 1000 ahead of its hitter where it stands then
        assert!(s.debug_set_hp(giant, 1_000_000));
        s.tick();
        let next = members(&s);
        let copies: Vec<Vec2> = s.entities().filter(|e| e.card_idx == form && !before.iter().any(|b| b.0 == e.id)).map(|e| e.pos).collect();
        assert_eq!(copies.len(), 1, "room for one copy");
        let ahead = |id: EntityId| s.entity(id).map(|h| Vec2::new(h.pos.x, h.pos.y + 1000 * K));
        let (older, newer) = if hitters[0].1 < hitters[1].1 { (hitters[0], hitters[1]) } else { (hitters[1], hitters[0]) };
        if older.0.index > newer.0.index {
            parted += 1;
        }
        let of_older = ahead(older.0) == Some(copies[0]);
        assert!(of_older || ahead(newer.0) == Some(copies[0]), "the copy at {:?} stands ahead of neither hitter", copies[0]);
        out.push(of_older);
        hitters_before = next.iter().filter(|m| m.2 == AttackPhase::Cooldown && before.iter().any(|b| b.0 == m.0 && b.2 != AttackPhase::Cooldown)).map(|m| m.0).collect();
        if parted >= 2 && out.len() >= 4 {
            break;
        }
    }
    (out, parted)
}

/// Plant: copies_by_slot.
#[test]
fn two_hits_with_room_for_one_copy_make_the_older_hitters() {
    let (out, parted) = ticks_with_room_for_one();
    assert!(parted >= 1, "the scene drifted: no tick whose older hitter has the higher slot ({} ticks read)", out.len());
    assert!(out.iter().all(|&o| o), "a newer hitter's copy made: {out:?}");
}
