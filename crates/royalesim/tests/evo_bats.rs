//! THE EVO BATS (tools/extract_cards.py `hit_rage_block`; card.rs `HitRageDef`, `BuffDef::over_heal_pct`; state.rs
//! `evo_after_fire`, `land_buff_heals`), at level 11 (122 max hitpoints: the Bat's 150 %).
//!
//! THE MEASUREMENTS (client 15.535.29, sp-form-Bats-evo-s0): a bat's hit on t879 healed it 38 on t888; a bat's hit on
//! t885 healed it 38 on t894 and 38 on t904, to 198, over its maximum.
//! Read off the table, not measured: the cap at 200 % of the maximum.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_bats`):
//!   - hit_heal_no_pulse, hit_heal_a_period_out, overheal_capped_at_max (138 is over the 122) and hit_heal_pulse_15535 ->
//!     `under_client16402_a_period_out_each_hit_heals_it_ten_and_twenty_ticks_on` red.
//!   - missed_bite_heals -> `a_bite_that_deals_nothing_heals_nothing` red.
//!
//! status.AFTER_HITS_HEAL_PULSE: client 16.402 (parity r75, live13: the heal on the hit + 10 in 294 fires and + 20 in 51,
//! never + 9 or + 19) heals a tick later than the 15.535.29 measurements above, client16402_a_period_out.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::card::CardDb;
use royalesim::entity::AttackPhase;
use royalesim::state::{AfterHitBuffOnMiss, AfterHitsHealPulse, BattleConfig, BattleState, Calib, CardTable};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Under status.AFTER_HITS_HEAL_PULSE = `arm`: one Evo Bat held at (9000, 12500) on a red Knight held 1,200 ahead (topped up),
/// the bat at `hp` until its first hit lands (Blue's princess towers down): (the frame of that hit, the bat's hitpoints by
/// frame).
fn after_a_hit_under(arm: AfterHitsHealPulse, hp: i32) -> (usize, Vec<i32>) {
    let mut cfg: BattleConfig = config();
    cfg.calib.after_hits_heal_pulse = arm;
    cfg.decks = [vec!["Bats".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    // Blue's princess towers down (its king wakes; its reach stops short of y 12000): no crown tower reaches the scene.
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == royalesim::entity::EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.tick();
    let (at, kn_at) = (n(9000, 12500), n(9000, 13700));
    s.spawn_unit(Team::Blue, "Bats_EV1", at, None).expect("the bats");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kn_at, None).expect("a red Knight");
    s.tick();
    let bats: Vec<_> = find_live(&s, Team::Blue, "Bats_EV1").iter().map(|e| e.id).collect();
    let bat = bats[0];
    for b in &bats[1..] {
        assert!(s.debug_set_hp(*b, 0));
    }
    assert_eq!(s.entity(bat).expect("the bat").max_hp, 122, "the Evo Bat's 150 % of 81");
    let (mut first, mut hps) = (None, Vec::new());
    for k in 0..200 {
        assert!(s.debug_set_pos(bat, at));
        assert!(s.debug_set_pos(knight, kn_at));
        let top = s.entity(knight).expect("the Knight").max_hp;
        assert!(s.debug_set_hp(knight, top));
        if first.is_none() {
            assert!(s.debug_set_hp(bat, hp));
        }
        s.tick();
        hps.push(s.entity(bat).expect("the bat").hp);
        if first.is_none() && s.entity(knight).expect("the Knight").hp < top {
            first = Some(k);
        }
        if first.is_some_and(|f| k >= f + 23) {
            break;
        }
    }
    (first.expect("a hit on the Knight"), hps)
}

/// status.AFTER_HITS_HEAL_PULSE = client16402_a_period_out: BatsEV1_Heal's 30 a second, 76 at level 11, half of it every
/// 500 ms: from 100, 138 on the hit + 10 and 176 on the hit + 20, over its 122; from 230, 244 (twice its maximum, the cap)
/// on the hit + 10. Plant: hit_heal_pulse_15535 (healed by the hit + 9).
#[test]
fn under_client16402_a_period_out_each_hit_heals_it_ten_and_twenty_ticks_on() {
    let (h, hps) = after_a_hit_under(AfterHitsHealPulse::Client16402APeriodOut, 100);
    let want = |k: usize| if k < h + 10 { 100 } else if k < h + 20 { 138 } else { 176 };
    for k in h..=h + 23 {
        assert_eq!(hps[k], want(k), "frame {k} (the hit on {h}): {:?}", &hps[h..]);
    }
    let (hc, cap) = after_a_hit_under(AfterHitsHealPulse::Client16402APeriodOut, 230);
    assert_eq!((cap[hc + 9], cap[hc + 10], cap[hc + 23]), (230, 244, 244), "client16402_a_period_out: the cap, the hit on {hc}: {:?}", &cap[hc..]);
}

/// On the 16.635 table under status.AFTER_HIT_BUFF_ON_MISS = `arm`: an Evo Bat at 100 hitpoints in the middle of a bite as its
/// Knight is moved `away` from it: the bat's hitpoints 25 ticks after the bite ended, and whether it dealt anything.
fn after_a_far_bite(arm: AfterHitBuffOnMiss, away: i32) -> (i32, bool) {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table"));
    cfg.calib.after_hit_buff_on_miss = arm;
    cfg.decks = [vec!["Bats".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    for k in [1, 2] {
        s.scenario_set_tower_hp(Team::Blue, k, 0).expect("a princess tower down");
    }
    s.tick();
    let (at, near) = (n(9000, 12500), n(9000, 13700));
    let bat = s.scenario_spawn_now(Team::Blue, "Bats_EV1", at, None).expect("an Evo Bat");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", near, None).expect("a red Knight");
    let top = s.entity(knight).expect("the Knight").max_hp;
    let mut swinging = 0;
    for _ in 0..120 {
        assert!(s.debug_set_pos(bat, at) && s.debug_set_hp(bat, 100) && s.debug_set_hp(knight, top));
        assert!(s.debug_set_pos(knight, if swinging >= 4 { n(9000, 12500 + away) } else { near }));
        s.tick();
        match s.entity(bat).expect("the bat").attack_phase {
            AttackPhase::Windup => swinging += 1,
            AttackPhase::Cooldown => {
                assert!(swinging >= 4, "the scene drifted: it bit before the Knight was moved");
                let dealt = s.entity(knight).expect("the Knight").hp < top;
                for _ in 0..25 {
                    assert!(s.debug_set_pos(knight, n(1000, 30000)));
                    s.tick();
                }
                return (s.entity(bat).expect("the bat").hp, dealt);
            }
            AttackPhase::Idle => assert_eq!(swinging, 0, "the scene drifted: the bite was dropped"),
        }
    }
    panic!("the scene drifted: the bat never bit");
}

/// Plant: missed_bite_heals.
#[test]
fn a_bite_that_deals_nothing_heals_nothing() {
    let (new, old) = (AfterHitBuffOnMiss::Client16635None, AfterHitBuffOnMiss::Counts);
    // 1,200 + both radii (500 each) is its reach: 1,300 past it the bite lands, 1,700 past it nothing does.
    let (healed, dealt) = after_a_far_bite(new, 3500);
    assert!(dealt && healed > 100, "a bite that lands heals: {healed}");
    assert_eq!(after_a_far_bite(new, 3900), (100, false), "client16635_none");
    assert_eq!(after_a_far_bite(old, 3900), (healed, false), "counts");
    assert_eq!(Calib::shipped().after_hit_buff_on_miss, new);
}
