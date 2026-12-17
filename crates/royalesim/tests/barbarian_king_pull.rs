//! THE BARBARIAN KING'S PULL AS CLIENT 17.456 RUNS IT (calibration status.ARC_PULL_CLOCK =
//! client172612006_first_step_on_start, status.ARC_PULL_LANDING = client172612006_even_ring_by_claim,
//! collision.ARC_PULL_CONTACT = client172612006_out_through_landing_plus_1; state.rs `pull_times`, `pull_heads`,
//! `pull_victims`, `pull_ring_point`, `pulled_slots`, `pull_pass`; arena.rs `nearest_dry_centre`), at level 11. The older
//! readings, the ledger's shipped values, are tests/barbarian_king.rs's.
//!
//! THE LAW, measured on recordings of client 17.456 (21 pulls, 41 carried units, 565 steps, every one to the unit). P is the
//! tick the press is issued on, the trigger P + 6, the areas' point 2000 ahead of the King:
//!   - the claim, on P + 7, reads the points the units ended P + 6 on; the arc starts from the point each ended P + 7 on, and
//!     step k of 14 falls on P + 7 + k: from + (to - from) k / 14, truncated on each axis, so the landing is on P + 21;
//!   - the claimed enemies stand evenly on the ring of 800 about the point in the order of their distance, the i-th of n at
//!     360 i / n degrees, 0 at +x and turning toward +y for both sides; a lone one stands on the point. A building or a crown
//!     tower in reach is claimed, counts in n, and does not move;
//!   - a ring point in the river goes to the centre of the nearest dry cell, a flier's as a ground unit's;
//!   - a carried unit meets nobody through P + 22, and contact moves it from P + 23.
//!
//! THE SCENES are recorded pulls laid again: each unit is put on its recorded point at the end of P + 6 and of P + 7, then let
//! go, and its points after are the recording's.
//!
//! WHAT IS PINNED:
//!   1. five Barbarians across the river: their places at 0, 72, 144, 216 and 288 degrees, two of them moved off the river,
//!      every step, the stand on P + 22 and the first contact step on P + 23 (five pairs of numbers);
//!   2. two Archers with an X-Bow in reach: n is 3, and the X-Bow stands where it stood; a lone Mini P.E.K.K.A. with the
//!      enemy king tower in reach: n is 2; a Knight alone lands on the point;
//!   3. the claim's order is the one the units ended P + 6 in, though two of them change places on P + 7;
//!   4. the air stun on P + 8 and the landing stun on P + 21, and the path each held emptied there;
//!   5. a battle saved in the arc and on its landing plays on as the original;
//!   6. the arms read by their ledger names and ship at the older readings;
//!   7. a Mega Minion and a Baby Dragon whose points lie over the river are set down on its banks, beside a Knight's on land;
//!   8. seven enemies stand at 360 i / 7 in whole degrees.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test barbarian_king_pull`):
//!   * `arc_pull_first_step_late` -- the older clock: (1) to (4) go red.
//!   * `arc_pull_ring_toward_start` -- each lands on its own side of the ring: (1), (2) and (3) go red.
//!   * `arc_pull_buildings_uncounted` -- the X-Bow and the tower take no place: (2) goes red.
//!   * `arc_pull_river_keeps_offset` -- the river's two points keep their own offset in the cell: (1) goes red.
//!   * `arc_pull_flier_over_water` -- a flier's point is left over the river: (7) goes red.
//!   * `arc_pull_route_kept` -- a landed unit walks on along the path it had before the pull: (4b) goes red.
//!   * `arc_pull_carry_unturned` -- a carried unit keeps the facing it had before the pull: (1) goes red on P + 27.
//!   * `arc_pull_contact_on_landing` -- contact moves the carried on P + 22: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{ArcPullClock, ArcPullContact, ArcPullLanding, BattleConfig, BattleState, Calib, CardTable};
use royalesim::{card::CardDb, EntityId, Team};

type P = (i32, i32);
const KING: &str = "BarbarianKing";

fn n(p: P) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

fn at(s: &BattleState, id: EntityId) -> P {
    let p = s.entity(id).expect("alive").pos;
    (p.x / K, p.y / K)
}

/// One of the King's enemies: its card, its point at the end of P + 6 and at the end of P + 7.
type Enemy = (&'static str, P, P);

/// A pull under way: the battle, the King, the enemies and the press's tick.
struct Pull {
    s: BattleState,
    king: EntityId,
    ids: Vec<EntityId>,
    press: u32,
}

impl Pull {
    /// The battle's next tick, the King's enemies' hitpoints topped up before it, past their maximum: his slash, which he
    /// lands on the unit he holds once the arc brings it into his reach, kills none.
    fn step(&mut self) {
        for id in &self.ids {
            if self.s.entity(*id).is_some() {
                assert!(self.s.debug_set_hp(*id, 5000));
            }
        }
        self.s.tick();
    }

    /// Run to the end of P + `k`.
    fn to(&mut self, k: u32) {
        while self.s.tick_count() <= self.press + k {
            self.step();
        }
    }

    fn points(&self) -> Vec<P> {
        self.ids.iter().map(|id| at(&self.s, *id)).collect()
    }
}

/// `side`'s King on `king`, his `enemies` put down in order and held on their first points, every princess tower down, and
/// his button pressed: run to the end of P + 7, each enemy on its recorded points at the end of P + 6 and of P + 7.
fn pull(side: Team, king: P, enemies: &[Enemy]) -> Pull {
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
    cfg.calib = calib_17456();
    let deck: Vec<String> = [KING, "Knight", "Archer", "Barbarians", "MiniPekka", "Xbow", "Fireball", "Zap"].iter().map(|c| c.to_string()).collect();
    cfg.decks = [deck.clone(), deck];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the decks do not load: {e}"));
    let towers: Vec<_> = s.entities().filter(|e| e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    past_deploy_lockout(&mut s);
    let other = if side == Team::Blue { Team::Red } else { Team::Blue };
    let king_id = s.scenario_spawn_now(side, KING, n(king), None).expect("the King");
    let ids: Vec<EntityId> = enemies.iter().map(|(card, p, _)| s.scenario_spawn_now(other, card, n(*p), None).unwrap_or_else(|e| panic!("{card}: {e:?}"))).collect();
    let mut p = Pull { s, king: king_id, ids, press: u32::MAX };
    let hold = |p: &mut Pull, second: bool| {
        assert!(p.s.debug_set_pos(king_id, n(king)));
        for (id, (_, first, then)) in p.ids.iter().zip(enemies) {
            assert!(p.s.debug_set_pos(*id, n(if second { *then } else { *first })));
        }
    };
    for _ in 0..40 {
        hold(&mut p, false);
        p.step();
    }
    hold(&mut p, false);
    p.s.scenario_set_elixir_milli(side, 10_000);
    p.press = p.s.tick_count() - 1;
    p.s.press_ability_button(side, 0).expect("the press");
    for _ in 0..6 {
        hold(&mut p, false);
        p.step();
    }
    hold(&mut p, false);
    p.step();
    hold(&mut p, true);
    assert_eq!(p.s.tick_count() - 1, p.press + 7);
    p
}

/// The recorded pull of (1): the King on (9668, 12668), five Barbarians across the river.
const RIVER_KING: P = (9668, 12668);
const RIVER: [Enemy; 5] = [
    ("Barbarians", (8034, 17416), (7975, 17409)),
    ("Barbarians", (10092, 17428), (10151, 17420)),
    ("Barbarians", (9454, 18413), (9499, 18375)),
    ("Barbarians", (7634, 18489), (7589, 18451)),
    ("Barbarians", (7038, 17515), (6934, 17558)),
];

/// (1) Plants: arc_pull_first_step_late, arc_pull_ring_toward_start, arc_pull_river_keeps_offset,
/// arc_pull_contact_on_landing.
#[test]
fn five_barbarians_are_set_down_round_the_point_off_the_river_and_meet_from_two_ticks_after_the_landing() {
    let mut p = pull(Team::Blue, RIVER_KING, &RIVER);
    // P + 8, P + 9, P + 14, P + 20: steps 1, 2, 7 and 13.
    for (k, want) in [
        (8, [(8101, 17220), (10173, 17224), (9482, 18117), (7755, 18127), (7083, 17318)]),
        (9, [(8228, 17030), (10196, 17027), (9464, 17858), (7921, 17802), (7232, 17078)]),
        (14, [(8862, 16080), (10309, 16044), (9375, 16563), (8751, 16180), (7978, 15878)]),
        (20, [(9623, 14940), (10445, 14865), (9268, 15009), (9747, 14233), (8872, 14438)]),
    ] {
        p.to(k);
        assert_eq!(p.points(), want, "P + {k}");
    }
    // The landing: the closest (the second put down) at 0 degrees, the rest at 72, 144, 216 and 288 in their distances'
    // order; the points at 72 and 144, (9914, 15428) and (9022, 15138), lie in the river.
    let landed = [(9750, 14750), (10468, 14668), (9250, 14750), (9914, 13908), (9022, 14198)];
    p.to(21);
    assert_eq!(p.points(), landed, "P + 21: the landing");
    p.to(22);
    assert_eq!(p.points(), landed, "P + 22: no contact yet, two of them 500 apart");
    p.to(23);
    assert_eq!(p.points(), [(9766, 14806), (10618, 14666), (9160, 14870), (9951, 13854), (8989, 14093)], "P + 23: the first contact step");
    assert_eq!(at(&p.s, p.king), RIVER_KING, "the King stands through his cast");
    // Carried, each has kept turning toward the next node of its path, and whom it steers round from P + 23 on follows from
    // where it faces: the pushes of the stun's last ticks and the first free step.
    p.to(26);
    assert_eq!(p.points(), [(9910, 14825), (10889, 14616), (8928, 15022), (9981, 13878), (8984, 14013)], "P + 26: the stun's last tick");
    p.to(27);
    assert_eq!(p.points(), [(9852, 14855), (10837, 14587), (8806, 15029), (9983, 13863), (8984, 14013)], "P + 27: the first free one");
}

/// (2) Plants: arc_pull_buildings_uncounted, arc_pull_ring_toward_start, arc_pull_first_step_late.
#[test]
fn a_building_and_a_crown_tower_in_reach_take_a_place_on_the_ring_and_stay_where_they_are() {
    // Side 1's King, his point (13063, 11730): two Archers at 3,789 and 4,636, an X-Bow at 5,568.
    let archers: [Enemy; 3] = [("Archer", (8999, 9500), (8999, 9500)), ("Archer", (10000, 9500), (10000, 9500)), ("Xbow", (7500, 11500), (7500, 11500))];
    let mut p = pull(Team::Red, (13063, 13730), &archers);
    for (k, want) in [(8, [(9260, 9708), (10275, 9659)]), (9, [(9522, 9917), (10551, 9818)]), (14, [(10831, 10961), (11931, 10615)])] {
        p.to(k);
        assert_eq!(p.points()[..2], want, "P + {k}");
    }
    p.to(21);
    assert_eq!(p.points(), [(12663, 12422), (13863, 11730), (7500, 11500)], "the closer Archer at 0 degrees, the other at 120, the X-Bow where it stood");
    // Side 0's King over the river, his point (14408, 24807): a Mini P.E.K.K.A. at 3,988 and the enemy king tower at 6,843,
    // inside 5500 and its radius of 1400.
    let mut p = pull(Team::Blue, (14408, 22807), &[("MiniPekka", (14612, 20824), (14612, 20824))]);
    for (k, want) in [(8, (14654, 21108)), (9, (14697, 21393)), (14, (14910, 22815)), (20, (15165, 24522)), (21, (15208, 24807))] {
        p.to(k);
        assert_eq!(p.points(), [want], "P + {k}: at 0 degrees of two");
    }
    // Side 1's King, nobody but a Knight in reach: on the point itself.
    let mut p = pull(Team::Red, (14354, 18161), &[("Knight", (15500, 14500), (15500, 14500))]);
    for (k, want) in [(8, (15419, 14618)), (9, (15337, 14737)), (14, (14927, 15330)), (20, (14436, 16042)), (21, (14354, 16161))] {
        p.to(k);
        assert_eq!(p.points(), [want], "P + {k}: a lone one on the point");
    }
}

/// (3) Plants: arc_pull_first_step_late, arc_pull_ring_toward_start. From the point (3255, 16674) the first stands at 1,146
/// then 1,213, the last at 1,198 on both ticks: the first keeps 0 degrees.
#[test]
fn the_claim_orders_its_units_by_the_points_they_ended_the_trigger_tick_on() {
    let units: [Enemy; 3] = [("Knight", (4069, 15867), (4014, 15728)), ("Knight", (5343, 19566), (5343, 19566)), ("Knight", (4445, 16810), (4445, 16810))];
    let mut p = pull(Team::Blue, (3255, 14674), &units);
    for (k, want) in [
        (8, [(4016, 15795), (5166, 19310), (4332, 16849)]),
        (14, [(4034, 16201), (4099, 17774), (3650, 17088)]),
        (21, [(4055, 16674), (2855, 15982), (2855, 17366)]),
    ] {
        p.to(k);
        assert_eq!(p.points(), want, "P + {k}");
    }
}

/// (4) Plant: arc_pull_first_step_late.
#[test]
fn the_air_stun_lands_on_the_first_steps_tick_and_the_landing_stun_on_the_landings() {
    let mut p = pull(Team::Blue, RIVER_KING, &RIVER);
    let stuns = |p: &Pull| p.ids.iter().map(|id| p.s.entity(*id).expect("alive").stun_ms).collect::<Vec<_>>();
    assert_eq!(stuns(&p), [0; 5], "P + 7: free");
    p.to(8);
    assert_eq!(stuns(&p), [700; 5], "P + 8: the air stun");
    p.to(20);
    assert_eq!(stuns(&p), [100; 5], "P + 20: it runs out");
    p.to(21);
    assert_eq!(stuns(&p), [250; 5], "P + 21: the landing stun");
    p.to(26);
    assert_eq!(stuns(&p), [0; 5], "free to act on P + 27");
}

/// (4b) Plant: arc_pull_route_kept. A recorded pull of a Giant and a Berserker that were walking on paths of their own: the
/// Berserker's first steps after it go straight for the King (its old path led round over the bridge).
#[test]
fn a_carried_unit_plans_a_new_path_from_where_it_lands() {
    let units: [Enemy; 2] = [("Giant", (6400, 17474), (6350, 17465)), ("Berserker", (11585, 17471), (11673, 17455))];
    let mut p = pull(Team::Blue, (9668, 11668), &units);
    for (k, want) in [(8, (11587, 17185)), (14, (11071, 15562)), (20, (10555, 13939)), (21, (10468, 13668)), (26, (10468, 13668)), (27, (10427, 13589)), (28, (10409, 13502))] {
        p.to(k);
        assert_eq!(p.points()[1], want, "P + {k}");
    }
}

/// (5)
#[test]
fn a_battle_saved_in_the_arc_and_on_its_landing_plays_on_as_the_original() {
    for k in [7, 12, 21, 22] {
        let mut p = pull(Team::Blue, RIVER_KING, &RIVER);
        p.to(k);
        let mut back = BattleState::load(&p.s.save()).unwrap_or_else(|e| panic!("P + {k}: {e}"));
        assert_eq!(back.state_hash(), p.s.state_hash(), "P + {k}: the restored battle hashes as the saved one");
        for _ in 0..40 {
            p.s.tick();
            back.tick();
            assert_eq!(back.state_hash(), p.s.state_hash(), "saved on P + {k}, parted on tick {}", p.s.tick_count());
        }
    }
}

/// (6)
#[test]
fn the_arms_read_by_their_ledger_names_and_ship_at_the_older_readings() {
    assert_eq!(ArcPullClock::from_calibration_name("client172612006_first_step_on_start"), Some(ArcPullClock::Client172612006FirstStepOnStart));
    assert_eq!(ArcPullLanding::from_calibration_name("client172612006_even_ring_by_claim"), Some(ArcPullLanding::Client172612006EvenRingByClaim));
    assert_eq!(ArcPullContact::from_calibration_name("client172612006_out_through_landing_plus_1"), Some(ArcPullContact::Client172612006OutThroughLandingPlus1));
    let c = Calib::shipped();
    assert_eq!(
        (c.arc_pull_clock, c.arc_pull_landing, c.arc_pull_contact),
        (ArcPullClock::ClaimFirstUpdateFirstStepAfterStart, ArcPullLanding::RingTowardStart, ArcPullContact::AsStunned)
    );
}

/// (7) Plants: arc_pull_flier_over_water, arc_pull_river_keeps_offset, arc_pull_ring_toward_start. A recorded pull on the point
/// (9730, 15551): the points at 0 and 120 degrees, (10530, 15551) and (9330, 16243), are over the river, the one at 240 on land.
#[test]
fn a_fliers_point_over_the_river_moves_to_its_bank_as_a_ground_units_does() {
    let units: [Enemy; 3] = [("MegaMinion", (8602, 17356), (8636, 17308)), ("BabyDragon", (11466, 18324), (11449, 18236)), ("Knight", (6443, 17481), (6385, 17470))];
    let mut p = pull(Team::Blue, (9730, 13551), &units);
    p.to(8);
    assert_eq!(p.points(), [(8787, 17126), (11292, 18166), (6595, 17284)], "P + 8: the first step");
    p.to(21);
    assert_eq!(p.points(), [(10750, 14750), (9250, 17250), (9330, 14859)], "P + 21: the landing");
}

/// (8) Plant: arc_pull_ring_toward_start. A recorded pull of seven on the point (9668, 13668), put down in the recording's order.
#[test]
fn seven_stand_at_whole_degrees() {
    let units: [Enemy; 7] = [
        ("Barbarians", (10965, 17416), (11024, 17409)),
        ("Barbarians", (9599, 17421), (9658, 17413)),
        ("Barbarians", (9919, 18418), (9965, 18381)),
        ("Barbarians", (11365, 18489), (11410, 18451)),
        ("Barbarians", (11961, 17515), (12063, 17481)),
        ("Berserker", (7373, 18373), (7310, 18310)),
        ("Knight", (8457, 18457), (8415, 18415)),
    ];
    let mut p = pull(Team::Blue, (9668, 11668), &units);
    p.to(21);
    // 51, 0, 154, 257, 102, 308 and 205 degrees: the claim's order is the distances', the closest (the second) first.
    let want = [(10171, 14289), (10468, 13668), (8950, 14018), (9489, 12889), (9502, 14450), (10160, 13038), (8943, 13330)];
    assert_eq!(p.points(), want, "P + 21: the landing");
}

/// (10) Plant: arc_pull_height_flat (state/extras/heights.rs). How high a pulled unit stands, for a reader: what the client's own
/// units read in a recorded pull, 0 on the first step's tick, half a sine after it, a flier's held to the row's cap.
#[test]
fn a_pulled_unit_stands_as_high_as_the_recorded_ones() {
    let units: [Enemy; 3] = [("MegaMinion", (8602, 17356), (8636, 17308)), ("BabyDragon", (11466, 18324), (11449, 18236)), ("Knight", (6443, 17481), (6385, 17470))];
    let mut p = pull(Team::Blue, (9730, 13551), &units);
    let hash = p.s.state_hash();
    let (mut flier, mut knight) = (Vec::new(), Vec::new());
    for k in 8..=22 {
        p.to(k);
        let z = |id: EntityId| p.s.unit_extras(id).expect("it lives").z;
        flier.push(z(p.ids[0]));
        knight.push(z(p.ids[2]));
    }
    assert_ne!(p.s.state_hash(), hash, "the pull played on");
    assert_eq!(knight, [0, 1040, 2114, 3076, 3886, 4492, 4873, 5000, 4892, 4531, 3940, 3144, 2192, 1123, 0]);
    assert_eq!(flier, [1500, 2540, 3614, 4576, 5386, 5992, 6000, 6000, 6000, 6000, 5440, 4644, 3692, 2623, 1500]);
}
