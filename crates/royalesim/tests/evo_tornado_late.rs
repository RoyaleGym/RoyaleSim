//! status.ATTRACT_ONSET = client16402_area_plus_1 on the Evo Valkyrie's tornado (spell.rs `attached_area`, `riding_late`;
//! state.rs `attack_areas` and the attract pre-pass): an attack's riding area whose buff pulls runs its whole clock a tick
//! later, as a cast pulling area does under the same arm.
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles and the oracle's il-mg-16635 set): her hit on H;
//! the enemies around her are pulled from H + 3 through H + 12 (the engine before: H + 2 through H + 11), and the tornado's
//! buff pulse lands on H + 10 (before: H + 9). Live's 20261103-171726-A t3093: a Skeleton first pulled on H + 3. The
//! il-mg-16635 set, with her and the victim in step: 6 of 6 first pulls on H + 3, 7 of 7 pulses on H + 10, one victim's 10
//! pulls on H + 3..H + 12; none on the engine's tick. Her row (Valkyrie_MiniTornado_EV1) carries a HitSpeedOffset of a tick
//! on 16.402 and 16.635 and none on 15.535.29, whose capture pulled from H + 2 (tests/evo_valkyrie.rs, under
//! client_next_tick, unchanged).
//!
//! THE SCENE (client 16.635's table, the shipped calibration; tests/evo_valkyrie.rs's): the Valkyrie or her form held at
//! (9000, 13500) hitting a red Knight held 900 above her; a red Giant held at (6000, 14500), 3162 from her. WHAT IS PINNED:
//! the Giant is pulled toward her on H + 3 through H + 12 and on no other frame from H - 5 to H + 25; the pulse lands once,
//! on H + 10.
//!
//! PLANTS:
//!   * `riding_pull_area_on_time` -- the tornado keeps the clock it is made with: the pull runs H + 2..H + 11 and the pulse
//!     lands on H + 9, so `each_hit_pulls_the_enemies_around_her_from_the_third_tick_for_ten` and
//!     `the_tornado_pulses_once_on_the_tenth_tick` go red.
//!     RUSTFLAGS='--cfg clash_plant="riding_pull_area_on_time"' CARGO_TARGET_DIR=target/plant cargo test --profile gate
//!     --test evo_tornado_late
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{AttractOnset, BattleConfig, BattleState, Calib, CardTable};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// 16.635's table and the shipped calibration, levels 11, past the deploy lockout.
fn battle() -> BattleState {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the 16.635 table"));
    cfg.calib.card_table = table;
    cfg.decks = [vec!["Valkyrie".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// `card` (the Valkyrie or her form) held at (9000, 13500) hitting a red Knight held 900 above her; a red Giant held at
/// (6000, 14500), 3162 from her and out of every crown tower's reach. Both red units topped up every tick. Per frame:
/// what the Knight lost, and the Giant's move off its point and its loss.
fn scene(card: &str) -> (Vec<i32>, Vec<(Vec2, i32)>) {
    let mut s = battle();
    let (at, kn_at, gi_at) = (n(9000, 13500), n(9000, 14400), n(6000, 14500));
    s.spawn_unit(Team::Blue, card, at, None).expect("the Valkyrie");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", kn_at, None).expect("a red Knight");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", gi_at, None).expect("a red Giant");
    s.tick();
    let valk = find_live(&s, Team::Blue, card).first().expect("the Valkyrie").id;
    let (mut knight_lost, mut giant_seen) = (Vec::new(), Vec::new());
    for _ in 0..160 {
        assert!(s.debug_set_pos(valk, at));
        assert!(s.debug_set_pos(knight, kn_at));
        assert!(s.debug_set_pos(giant, gi_at));
        let (kt, gt) = (s.entity(knight).expect("the Knight").max_hp, s.entity(giant).expect("the Giant").max_hp);
        assert!(s.debug_set_hp(knight, kt));
        assert!(s.debug_set_hp(giant, gt));
        s.tick();
        knight_lost.push(kt - s.entity(knight).expect("the Knight").hp);
        let g = s.entity(giant).expect("the Giant");
        giant_seen.push((g.pos.sub(gi_at), gt - g.hp));
    }
    (knight_lost, giant_seen)
}

/// The first frame the Knight lost hp: her first hit.
fn first_hit(lost: &[i32]) -> usize {
    lost.iter().position(|l| *l > 0).expect("she hits the Knight")
}

/// Plant: riding_pull_area_on_time.
#[test]
fn each_hit_pulls_the_enemies_around_her_from_the_third_tick_for_ten() {
    let (evo_kn, evo_gi) = scene("Valkyrie_EV1");
    let (base_kn, base_gi) = scene("Valkyrie");
    let h = first_hit(&evo_kn);
    assert_eq!(first_hit(&base_kn), h, "the form hits when the Valkyrie does");
    // The pull: the Giant's move beyond the plain run's (its walk from the same point), toward her.
    let pull: Vec<Vec2> = evo_gi.iter().zip(&base_gi).map(|(e, b)| e.0.sub(b.0)).collect();
    let toward = n(9000, 13500).sub(n(6000, 14500));
    for (k, p) in pull.iter().enumerate().take(h + 26).skip(h.saturating_sub(5)) {
        let pulled = *p != Vec2::default();
        assert_eq!(pulled, (h + 3..=h + 12).contains(&k), "frame H{:+}: pull {p:?}", k as i64 - h as i64);
        if pulled {
            let dot = i64::from(p.x) * i64::from(toward.x) + i64::from(p.y) * i64::from(toward.y);
            let cross = (i64::from(p.x) * i64::from(toward.y) - i64::from(p.y) * i64::from(toward.x)).abs();
            assert!(dot > 0 && cross * 10 <= dot, "frame H{:+}: toward her: {p:?}", k as i64 - h as i64);
        }
    }
}

/// Plant: riding_pull_area_on_time.
#[test]
fn the_tornado_pulses_once_on_the_tenth_tick() {
    let (evo_kn, evo_gi) = scene("Valkyrie_EV1");
    let (_, base_gi) = scene("Valkyrie");
    let h = first_hit(&evo_kn);
    let extra: Vec<i32> = evo_gi.iter().zip(&base_gi).map(|(e, b)| e.1 - b.1).collect();
    assert!(extra[h + 10] > 0, "the buff's pulse on H+10: {:?}", &extra[h..h + 12]);
    for k in (h..h + 26).filter(|k| *k != h + 10) {
        assert_eq!(extra[k], 0, "no other pulse from that area: H{:+}", k as i64 - h as i64);
    }
}

#[test]
fn the_shipped_arm_is_client16402_area_plus_1() {
    assert_eq!(Calib::shipped().attract_onset, AttractOnset::Client16402AreaPlus1);
}
