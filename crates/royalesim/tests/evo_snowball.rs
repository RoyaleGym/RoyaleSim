//! THE EVO GIANT SNOWBALL (card.rs `SpellShape::CaptureRoll`, `CaptureRollDef`; spell.rs `capture_roll`), against
//! client 15.535.29 at level 11.
//!
//! THE MEASUREMENTS (sp-form-Snowball-evo-s0; Oracle's sp-snow-* lone-unit scenes, the ball landing at (9500, 18500) on
//! red's half; R the tick the ball stands on the tap, its flight's arrival):
//!   - the ball rolls 300 a tick along the caster's forward, 4000 in all (its end point on R + 14);
//!   - on R + 2 it strikes every enemy within reach, 179 (70 at level 1), and takes every troop it struck;
//!   - on R + 3 .. R + 7 a captive steps straight at the ball's point by its distance to the ball at the capture times
//!     .0367, .0735, .107, .130, .146 (a Knight 1601 away: 59, 118, 172, 209, 234), and from R + 8 it is on the ball's
//!     point every tick;
//!   - on R + 15 a lone captive stands on the ball's end point and a pair 150 either side of it along the roll, the
//!     first made ahead; they walk from R + 16 at 65 % for the release's 3000 ms (-35 %): a Knight (hit on R + 2, so
//!     the hit's own slow was gone by R + 63) walked 39 a tick through R + 75 and 59 from R + 76.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! evo_snowball`):
//!   - capture_snaps_at_once -> `a_captive_is_dragged_at_the_ball_then_rides_it` red;
//!   - capture_never_released -> `a_lone_captive_is_let_go_on_the_end_point_and_walks_slowed` red (its slow past
//!     R + 63). `a_pair_is_let_go_150_either_side_the_first_made_ahead` stays green under it: without the release the
//!     pair also ends 150 either side of the end point on R + 15, so that test cannot see the release;
//!   - rolling_strikes_dropped -> `under_client16402_rolling_strikes_the_ball_strikes_a_unit_it_reaches_after_the_capture` red;
//!   - roll_strikes_at_contact -> `under_client172612006_buffs_then_strikes_the_damage_lands_the_tick_after_the_find` red;
//!   - capture_crown_by_percent -> `the_balls_hit_takes_its_buffs_own_crown_tower_figure_off_a_crown_tower` red (a crown
//!     tower takes 45 at level 11, the roll's 25 %, for the hit buff's 46);
//!   - capture_drag_fitted -> `under_client16635_eased_share_the_drag_leaves_the_hide_distance_out` red;
//!   - release_spread_150 -> `under_client16635_none_a_pair_is_let_go_on_one_point` red;
//!   - capture_second_tick_only -> `under_client16635_every_victim_the_ball_takes_a_unit_it_rolls_onto` red;
//!   - capture_reads_stepped_point -> `on_client_17456_the_carry_reads_the_balls_point_before_its_step` red;
//!   - client17456_measured_arms_dropped (client_arms.rs `client_overrides`: the 17.456 setups run the ledger's
//!     client16635_eased_share) -> `on_client_17456_the_carry_reads_the_balls_point_before_its_step` red.
//!
//! spells.CAPTURE_ROLL_STRIKES = client16402_rolling_strikes (client 16.402, parity r75, live13: 13 of 13 reachable enemies
//! struck after the capture, on the first tick inside, the engine's none): the ball strikes each enemy it reaches once.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::spell::SpellMotion;
use royalesim::state::{BattleConfig, BattleState, CaptureDrag, CaptureDragFacing, CaptureOnStrike, CaptureReleaseSpread, CaptureRollStrikes, CaptureRoute};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const TAP: (i32, i32) = (9500, 18500);

/// A battle whose Blue deck is the Snowball, evolved, and a Knight; both sides at level 11, past the opening lockout.
fn battle() -> BattleState {
    battle_with(|_| {})
}

/// `battle` with `arms` set on its configuration.
fn battle_with(arms: impl Fn(&mut BattleConfig)) -> BattleState {
    let mut cfg: BattleConfig = config();
    arms(&mut cfg);
    cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s
}

/// One frame: each red unit's point and hp (None once gone), and the ball's point and age (None before it lands and
/// after it is gone).
struct Frame {
    units: Vec<Option<(Vec2, i32)>>,
    ball: Option<(Vec2, u32)>,
}

/// Two basic plays far away, red Knights put at `offsets` from the tap (and held there until the ball takes them), the
/// evolved play on the tap, and `frames` frames from the play's tick. Returns the Knights' ids and the frames.
fn scene(offsets: &[(i32, i32)], frames: usize) -> (Vec<EntityId>, Vec<Frame>) {
    scene_in(battle(), offsets, frames)
}

/// `scene` in the battle `s`.
fn scene_in(mut s: BattleState, offsets: &[(i32, i32)], frames: usize) -> (Vec<EntityId>, Vec<Frame>) {
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("a basic play");
        for _ in 0..30 {
            s.tick();
        }
    }
    let homes: Vec<Vec2> = offsets.iter().map(|o| n(TAP.0 + o.0, TAP.1 + o.1)).collect();
    let ids: Vec<EntityId> = homes.iter().map(|p| s.scenario_spawn_now(Team::Red, "Knight", *p, None).expect("a red Knight")).collect();
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Snowball", n(TAP.0, TAP.1)).expect("the evolved play");
    let mut out = Vec::new();
    let mut taken = false;
    for _ in 0..frames {
        if !taken {
            for (id, p) in ids.iter().zip(&homes) {
                assert!(s.debug_set_pos(*id, *p));
            }
        }
        s.tick();
        let ball = s.spells().iter().find_map(|sp| match &sp.motion {
            SpellMotion::CaptureRoll { pos, age, .. } => Some((*pos, *age)),
            _ => None,
        });
        taken |= ball.is_some_and(|b| b.1 >= 1);
        out.push(Frame { units: ids.iter().map(|id| s.entity(*id).map(|e| (e.pos, e.hp))).collect(), ball });
    }
    (ids, out)
}

/// The frame of the ball's first point (R).
fn landing(f: &[Frame]) -> usize {
    f.iter().position(|x| x.ball.is_some_and(|b| b.1 == 0)).expect("the ball lands")
}

#[test]
fn the_third_play_is_the_evolved_snowball() {
    let mut s = battle();
    assert_eq!(s.evo_counters(Team::Blue)[0].cycles, 2, "the form's DarkElixirCost");
    let next = |s: &BattleState| -> String {
        let slot = s.hand(Team::Blue).iter().position(|c| *c == "Snowball").expect("the Snowball in hand");
        let p = s.resolve_play(Team::Blue, slot).expect("a play resolves");
        s.cards().get(p.card).name.clone()
    };
    for _ in 0..2 {
        assert_eq!(next(&s), "Snowball", "a basic play");
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("the play");
        for _ in 0..30 {
            s.tick();
        }
    }
    assert_eq!(next(&s), "Snowball_EV1", "the third play is the form");
}

#[test]
fn the_ball_rolls_300_a_tick_and_strikes_and_takes_on_its_third_tick() {
    let (_, f) = scene(&[(0, -1000)], 60);
    let r = landing(&f);
    assert_eq!(f[r].ball.unwrap().0, n(TAP.0, TAP.1), "its first point is the tap");
    for k in 1..=14 {
        assert_eq!(f[r + k].ball.unwrap().0, n(TAP.0, TAP.1 + (300 * k as i32).min(4000)), "300 a tick to 4000, R + {k}");
    }
    let hp = |k: usize| f[k].units[0].unwrap().1;
    assert_eq!(hp(r + 1), hp(r - 1), "nothing before R + 2");
    assert_eq!(hp(r + 1) - hp(r + 2), 179, "the hit on R + 2 (70 at level 1)");
    assert!((r + 3..r + 16).all(|k| hp(k) == hp(r + 2)), "no other hit");
}

#[test]
fn a_captive_is_dragged_at_the_ball_then_rides_it() {
    let (_, f) = scene(&[(0, -1000)], 60);
    let r = landing(&f);
    let at = |k: usize| f[k].units[0].unwrap().0;
    let ball = |k: usize| f[k].ball.unwrap().0;
    let d0 = at(r + 2).dist(ball(r + 2)) / K;
    for (k, share) in [367, 735, 1070, 1300, 1460].into_iter().enumerate() {
        let t = r + 3 + k;
        let step = at(t).dist(at(t - 1)) / K;
        let want = d0 * share / 10_000;
        assert!((step - want).abs() <= 2, "R + {}: a step of {step} for {want} ({d0} away at the capture)", 3 + k);
        // straight at the ball's point this tick
        let (to, was) = (ball(t), at(t - 1));
        let cross = ((at(t).x - was.x) / K) as i64 * ((to.y - was.y) / K) as i64 - ((at(t).y - was.y) / K) as i64 * ((to.x - was.x) / K) as i64;
        assert!(cross.abs() <= (step as i64 + 1) * (to.dist(was) / K) as i64 / 50, "R + {}: straight at the ball", 3 + k);
    }
    for k in 8..=14 {
        assert_eq!(at(r + k), ball(r + k), "on the ball's point, R + {k}");
    }
}

#[test]
fn a_lone_captive_is_let_go_on_the_end_point_and_walks_slowed() {
    let (_, f) = scene(&[(0, -1000)], 120);
    let r = landing(&f);
    let at = |k: usize| f[k].units[0].unwrap().0;
    let end = n(TAP.0, TAP.1 + 4000);
    assert!(f[r + 15].ball.is_none(), "the ball gone on R + 15");
    assert_eq!(at(r + 15), end, "on the ball's end point on R + 15");
    let step = |k: usize| at(r + k).dist(at(r + k - 1)) / K;
    for k in (17..=22).chain(70..=75) {
        assert!((37..=40).contains(&step(k)), "walking at 65 % of 60 on R + {k} (the release's buff): {}", step(k));
    }
    for k in 77..=80 {
        assert!((55..=62).contains(&step(k)), "back to its own speed on R + {k}: {}", step(k));
    }
}

#[test]
fn a_pair_is_let_go_150_either_side_the_first_made_ahead() {
    let (_, f) = scene(&[(0, -1000), (1000, 0)], 40);
    let r = landing(&f);
    let end = n(TAP.0, TAP.1 + 4000);
    assert_eq!(f[r + 15].units[0].unwrap().0, end.add(n(0, 150)), "the first made ahead");
    assert_eq!(f[r + 15].units[1].unwrap().0, end.add(n(0, -150)), "the second behind");
}

/// movement.CAPTURE_DRAG_FACING (client 15.535.29: 52 of 52 drag frames of 9 captives face the ball, the walk facing 7):
/// a red Knight held 1,600 to the side of the ball's path until it is taken; per drag tick (R + 3 .. R + 7), its facing
/// and the unit vector, 256 long, from its point to the ball's.
fn drag_facings(arm: CaptureDragFacing) -> Vec<(Vec2, (i32, i32))> {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.capture_drag_facing = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("a basic play");
        for _ in 0..30 {
            s.tick();
        }
    }
    let home = n(TAP.0 + 1600, TAP.1 + 600);
    let k = s.scenario_spawn_now(Team::Red, "Knight", home, None).expect("a red Knight");
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Snowball", n(TAP.0, TAP.1)).expect("the evolved play");
    let (mut out, mut taken) = (Vec::new(), false);
    for _ in 0..40 {
        if !taken {
            assert!(s.debug_set_pos(k, home));
        }
        s.tick();
        let ball = s.spells().iter().find_map(|sp| match &sp.motion {
            SpellMotion::CaptureRoll { pos, age, .. } => Some((*pos, *age)),
            _ => None,
        });
        taken |= ball.is_some_and(|b| b.1 >= 1);
        if let Some((bp, _)) = ball.filter(|b| (3..=7).contains(&b.1)) {
            let e = s.entity(k).expect("the Knight");
            out.push((e.facing, ((bp.x - e.pos.x) / K, (bp.y - e.pos.y) / K)));
        }
    }
    assert_eq!(out.len(), 5, "the scene drifted: not five drag ticks ({})", out.len());
    out
}

/// Whether facing `f` (256 long) points along (dx, dy) within 3 per 256 on each axis.
fn faces(f: Vec2, d: (i32, i32)) -> bool {
    let n = royalesim::fixed::isqrt(i64::from(d.0) * i64::from(d.0) + i64::from(d.1) * i64::from(d.1)).max(1);
    let (ux, uy) = (i64::from(d.0) * 256 / n, i64::from(d.1) * 256 / n);
    (i64::from(f.x) - ux).abs() <= 3 && (i64::from(f.y) - uy).abs() <= 3
}

/// Plant: drag_keeps_walk_facing.
#[test]
fn a_dragged_captive_faces_the_ball_under_client15535_faces_ball() {
    let new = drag_facings(CaptureDragFacing::Client15535FacesBall);
    assert!(new.iter().all(|&(f, d)| faces(f, d)), "client15535_faces_ball: a drag tick's facing is not toward the ball: {new:?}");
    // NOT VACUOUS: walk_facing keeps a facing that is not toward the ball.
    let old = drag_facings(CaptureDragFacing::WalkFacing);
    assert!(old.iter().any(|&(f, d)| !faces(f, d)), "walk_facing: the facing pointed at the ball anyway: {old:?}");
}

/// spells.CAPTURE_ROUTE (item 291; client 15.535.29: 0 of 60 ride frames held a route, the 2 captives holding one lost it
/// on the join frame): a red Knight put down 1,600 beside the ball's path 60 ticks before the play (walking, with a route)
/// and held there until it is taken; its route's length on the ball's age 1 (before the capture) and on its ride (ages 8 to
/// 14).
fn ride_routes(arm: CaptureRoute) -> (usize, Vec<usize>) {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.capture_route = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let home = n(TAP.0 + 1600, TAP.1 + 600);
    let k = s.scenario_spawn_now(Team::Red, "Knight", home, None).expect("a red Knight");
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("a basic play");
        for _ in 0..30 {
            assert!(s.debug_set_pos(k, home));
            s.tick();
        }
    }
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Snowball", n(TAP.0, TAP.1)).expect("the evolved play");
    let (mut before, mut ride, mut taken) = (None, Vec::new(), false);
    for _ in 0..40 {
        if !taken {
            assert!(s.debug_set_pos(k, home));
        }
        s.tick();
        let age = s.spells().iter().find_map(|sp| match &sp.motion {
            SpellMotion::CaptureRoll { age, .. } => Some(*age),
            _ => None,
        });
        taken |= age.is_some_and(|a| a >= 1);
        let len = s.entity(k).expect("the Knight").route.len();
        match age {
            Some(1) => before = Some(len),
            Some(a) if (8..=14).contains(&a) => ride.push(len),
            _ => {}
        }
    }
    (before.expect("the scene drifted: the ball never reached age 1"), ride)
}

/// Plant: capture_route_kept.
#[test]
fn a_captive_drops_its_route_when_it_joins_the_ball_under_client15535_dropped_at_join() {
    let (before, ride) = ride_routes(CaptureRoute::Client15535DroppedAtJoin);
    // NOT VACUOUS: the Knight walked a route before the capture.
    assert!(before > 0, "the scene drifted: the Knight held no route before the capture");
    assert!(ride.len() == 7 && ride.iter().all(|l| *l == 0), "client15535_dropped_at_join: a route on the ride: {ride:?}");
    let (_, ride) = ride_routes(CaptureRoute::Kept);
    assert!(ride.iter().any(|l| *l > 0), "kept: no route on the ride: {ride:?}");
}

/// Under spells.CAPTURE_ROLL_STRIKES = `arm`: two basic plays far away, a red Knight held at `offset` from the tap, the evolved
/// play on the tap. Returns the battle, the Knight and his point. On the 16.635 table, which client172612006_buffs_then_strikes
/// acts on; client16402_rolling_strikes is client 16.402's arm and runs with that client's capture (spells.CAPTURE_ON_STRIKE =
/// second_tick_alone: the capture strikes on R + 2, the rolling strikes follow), as the older tables give it.
fn evolved_play(arm: CaptureRollStrikes, offset: (i32, i32)) -> (BattleState, EntityId, Vec2) {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    under_16635(&mut cfg);
    cfg.calib.capture_roll_strikes = arm;
    if arm == CaptureRollStrikes::Client16402RollingStrikes {
        cfg.calib.capture_on_strike = CaptureOnStrike::SecondTickAlone;
    }
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("a basic play");
        for _ in 0..30 {
            s.tick();
        }
    }
    let home = n(TAP.0 + offset.0, TAP.1 + offset.1);
    let kn = s.scenario_spawn_now(Team::Red, "Knight", home, None).expect("a red Knight");
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Snowball", n(TAP.0, TAP.1)).expect("the evolved play");
    (s, kn, home)
}

/// `evolved_play`'s Knight, held until the ball rolls: his hitpoint drops over 60 frames from the play.
fn knight_drops(arm: CaptureRollStrikes, offset: (i32, i32)) -> Vec<i32> {
    let (mut s, kn, home) = evolved_play(arm, offset);
    let (mut drops, mut taken) = (Vec::new(), false);
    for _ in 0..60 {
        let Some(before) = s.entity(kn).map(|e| e.hp) else { break };
        if !taken {
            assert!(s.debug_set_pos(kn, home));
        }
        s.tick();
        taken |= s.spells().iter().any(|sp| matches!(&sp.motion, SpellMotion::CaptureRoll { age, .. } if *age >= 1));
        let after = s.entity(kn).map_or(0, |e| e.hp);
        if after < before {
            drops.push(before - after);
        }
    }
    drops
}

/// spells.CAPTURE_ROLL_STRIKES = client16402_rolling_strikes: a Knight held 4000 up the roll (outside the capture's reach on
/// R + 2, inside the ball's later on) takes the ball's hit once, 179 at level 11; a Knight struck on R + 2 takes it once.
/// Plant: rolling_strikes_dropped (the far Knight is not struck).
#[test]
fn under_client16402_rolling_strikes_the_ball_strikes_a_unit_it_reaches_after_the_capture() {
    assert_eq!(knight_drops(CaptureRollStrikes::Client16402RollingStrikes, (0, 4000)), vec![179], "client16402_rolling_strikes: the far Knight's hits");
    assert_eq!(knight_drops(CaptureRollStrikes::Client16402RollingStrikes, (0, -1000)), vec![179], "the Knight struck on R + 2 is struck once");
}

/// The age of the ball on which a red Knight held `up` up the roll from the tap loses hp, under `arm`, and the age his law
/// gives: the first tick whose ball, BEFORE its step, has him within 2500 + his radius 500, plus one. The ball's point before
/// the step on age a is the tap + 300 (a - 1).
fn strike_age(arm: CaptureRollStrikes, up: i32) -> (Vec<u32>, u32) {
    let (mut s, kn, home) = evolved_play(arm, (0, up));
    let (mut ages, mut age) = (Vec::new(), 0u32);
    for _ in 0..80 {
        assert!(s.debug_set_pos(kn, home));
        let before = s.entity(kn).expect("the Knight").hp;
        s.tick();
        let now = s.spells().iter().find_map(|sp| match &sp.motion {
            SpellMotion::CaptureRoll { age, .. } => Some(*age),
            _ => None,
        });
        // the ball is gone on its release's tick: one past its last age
        age = now.unwrap_or(if age > 0 { age + 1 } else { 0 });
        if s.entity(kn).expect("the Knight").hp < before {
            ages.push(age);
        }
    }
    let due = (1..=14).find(|a| up - 300 * (a - 1) <= 3000).expect("in the ball's reach") as u32 + 1;
    (ages, due)
}

/// spells.CAPTURE_ROLL_STRIKES = client172612006_buffs_then_strikes: the damage lands the tick after the ball finds him from
/// its point before the step, on the release's tick for one it finds on its last step; client16402_rolling_strikes is two
/// ticks earlier. Plant: roll_strikes_at_contact.
#[test]
fn under_client172612006_buffs_then_strikes_the_damage_lands_the_tick_after_the_find() {
    for (up, want) in [(1000, 2), (4100, 6), (5500, 11), (6800, 15)] {
        let (ages, due) = strike_age(CaptureRollStrikes::Client172612006BuffsThenStrikes, up);
        assert_eq!((ages, due), (vec![want], want), "a Knight {up} up the roll");
    }
    for (up, want) in [(1000, 2), (4100, 4), (5500, 9), (6800, 13)] {
        assert_eq!(strike_age(CaptureRollStrikes::Client16402RollingStrikes, up).0, vec![want], "the old arm, {up} up the roll");
    }
}

/// On `table` under its own client's calibration, both sides at `level`: two basic plays in the middle of red's half,
/// a red Knight held 1000 beside the tap (3500, 22000) until the ball takes it, and the evolved play on the tap, whose
/// ball rolls 4000 up over red's left princess tower (3500, 25500). Over 80 ticks from the play: the tower's hitpoint
/// drops, the Knight's, and whether a ball rolled.
fn tower_and_knight_drops(table: royalesim::state::CardTable, level: i32) -> (Vec<i32>, Vec<i32>, bool) {
    use royalesim::card::CardDb;
    use royalesim::entity::EntityKind;
    let db = CardDb::load_table(table).expect("the table");
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.calib = calib_for_table(&db);
    cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [level, level];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("{table:?}: the deck does not load: {e}"));
    past_deploy_lockout(&mut s);
    for _ in 0..2 {
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(9000, 21000)).expect("a basic play");
        for _ in 0..30 {
            s.tick();
        }
    }
    let tower = s
        .entities()
        .find(|e| e.team == Team::Red && e.kind == EntityKind::PrincessTower && e.pos.x < n(9000, 0).x)
        .map(|e| (e.id, e.pos))
        .expect("red's left princess tower");
    assert_eq!(tower.1, n(3500, 25500), "{table:?}: the scene drifted");
    let home = n(4500, 22000);
    let kn = s.scenario_spawn_now(Team::Red, "Knight", home, None).expect("a red Knight");
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    s.deploy(Team::Blue, "Snowball", n(3500, 22000)).expect("the evolved play");
    let (mut towers, mut knights, mut rolled, mut taken) = (Vec::new(), Vec::new(), false, false);
    for _ in 0..80 {
        let (t0, k0) = (s.entity(tower.0).expect("the tower").hp, s.entity(kn).map_or(0, |e| e.hp));
        if !taken {
            assert!(s.debug_set_pos(kn, home));
        }
        s.tick();
        let age = s.spells().iter().find_map(|sp| match &sp.motion {
            SpellMotion::CaptureRoll { age, .. } => Some(*age),
            _ => None,
        });
        rolled |= age.is_some();
        taken |= age.is_some_and(|a| a >= 1);
        let (t1, k1) = (s.entity(tower.0).expect("the tower").hp, s.entity(kn).map_or(0, |e| e.hp));
        if t1 < t0 {
            towers.push(t0 - t1);
        }
        if k1 < k0 {
            knights.push(k0 - k1);
        }
    }
    (towers, knights, rolled)
}

/// THE BALL'S HIT ON A CROWN TOWER IS ITS HIT BUFF'S OWN FIGURE (tools/extract_cards.py `capture_block`, card.rs
/// `capture_of`). The roll hangs snowball_spell_ev1_hit, one hit (HitFrequency -1) of 70 at level 1 that sets
/// CrownTowerDamagePerHit 18 (16.635; on 17.456 its Damage block's TowerDamage 18, the figure the card's stats show as
/// its tower damage). A crown tower takes that 18, level-scaled as the Zap's own tower figure is (spell.rs `impact`,
/// `SpellHit::tower_damage`): 46 at level 11, floor(18 x 256 / 100), and 73 at level 16, where the rolling projectile's
/// CrownTowerDamagePercent -75 (inherited from SnowballSpell) gave 45 and 72. 46 is the figure client 16.402 showed
/// (spells.CAPTURE_ROLL_STRIKES's provenance: crown towers took 34 or 46 from the ball; no level's 25 % gives 46). Troops
/// still take the 70 (179 at level 11, 286 at level 16). Read off the 16.635 and 17.456 tables, each under its own
/// client's calibration; the 15.535.29 table this file's measurements ran, and the 16.402 one, are not regenerated and
/// keep the percent (their clients' rows carry the same 18: a known gap until they are). The figure always scales by
/// level, whatever status.CROWN_TOWER_DAMAGE_PER_HIT_SCALING says (that arm governs a hanging buff's pulses only).
/// Plant: capture_crown_by_percent (the hit's own figure unread: 45 and 72).
#[test]
fn the_balls_hit_takes_its_buffs_own_crown_tower_figure_off_a_crown_tower() {
    use royalesim::card::{CardDb, SpellShape};
    use royalesim::state::CardTable;
    for table in [CardTable::Client160635007Nov03, CardTable::Client172612006] {
        let db = CardDb::load_table(table).expect("the table");
        let evo = db.index("Snowball_EV1").expect("the evolved Snowball");
        let Some(SpellShape::CaptureRoll(d)) = db.get(evo).spell.as_ref().map(|sp| &sp.shape) else {
            panic!("{table:?}: the evolved Snowball is not a capture roll");
        };
        assert_eq!((d.hit.damage, d.hit.crown_pct, d.hit.tower_damage), (70, 25, Some(18)), "{table:?}: the ball's hit");
        // Troops: 70 x 256 % = 179 at level 11, 70 x 409 % = 286 at level 16 (the Common ladder).
        for (level, crown, troop) in [(11, 46, 179), (16, 73, 286)] {
            assert_eq!(db.scaled(evo, level, 18).unwrap(), crown, "{table:?}: 18 at level {level}");
            let (towers, knights, rolled) = tower_and_knight_drops(table, level);
            assert!(rolled, "{table:?} level {level}: vacuous, no ball rolled");
            assert_eq!(towers, vec![crown], "{table:?} level {level}: the tower's drops");
            assert_eq!(knights, vec![troop], "{table:?} level {level}: the Knight's drops");
        }
    }
}

/// spells.CAPTURE_DRAG = client16635_eased_share (client 16.635): a Knight L from the ball at the capture steps
/// (L - 100) x sin1024(14, 29, 45, 59, 74 degrees) x 50 / 1048 / 300 on the five ticks after it, near the ball too, and is on
/// its point from the sixth on. The fitted shares drag a near one too far. Plant: capture_drag_fitted.
#[test]
fn under_client16635_eased_share_the_drag_leaves_the_hide_distance_out() {
    let steps = |arm: CaptureDrag, up: i32| -> (i32, Vec<i32>) {
        let s = battle_with(|cfg| {
            under_16635(cfg);
            cfg.calib.capture_drag = arm;
        });
        let (_, f) = scene_in(s, &[(0, up)], 60);
        let r = landing(&f);
        let at = |k: usize| f[r + k].units[0].unwrap().0;
        assert_eq!(at(8), f[r + 8].ball.unwrap().0, "on the ball's point on the sixth tick");
        (at(2).dist(f[r + 2].ball.unwrap().0) / K, (3..=7).map(|k| at(k).dist(at(k - 1)) / K).collect())
    };
    // L is the distance as the capture reads it, on the capture's update; the frame read here is a step of the scene later,
    // and each step's two axes are truncated, so its length may fall a unit short: the law is matched within 1 a step, for
    // an L within 30 of the frame's. The fitted shares are nearly the same curve: only a near captive, where the hide
    // distance left out weighs, tells them apart, and one of the three must.
    let near = |a: &[i32], b: &[i32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1);
    let law = |l: i32| -> Vec<i32> { [248, 496, 724, 878, 984].iter().map(|s| (l - 100) * s * 50 / 1048 / 300).collect() };
    let fitted = |l: i32| -> Vec<i32> { [367, 735, 1070, 1300, 1460].iter().map(|s| l * s / 10_000).collect() };
    let mut apart = 0;
    for up in [-1000, -286, 300] {
        let (l, got) = steps(CaptureDrag::Client16635EasedShare, up);
        assert!((l - 30..=l + 30).any(|c| near(&law(c), &got)), "{l} from the ball two frames after the landing: the steps {got:?} fit no L near it");
        apart += usize::from(!(l - 30..=l + 30).any(|c| near(&fitted(c), &got)));
    }
    assert!(apart >= 1, "every scene's steps are the fitted shares' too: none tells the arms apart");
    let (l, got) = steps(CaptureDrag::FittedShares, 300);
    assert!((l - 30..=l + 30).any(|c| near(&fitted(c), &got)), "the old arm: the steps {got:?} are the fitted shares of no L near {l}");
    assert_eq!(config().calib.capture_drag, CaptureDrag::Client16635EasedShare, "shipped");
}

/// spells.CAPTURE_RELEASE_SPREAD = client16635_none (client 16.635): two Knights are both let go on the ball's end point; the
/// old arm sets them 150 either side of it. Plant: release_spread_150.
#[test]
fn under_client16635_none_a_pair_is_let_go_on_one_point() {
    let let_go = |arm: CaptureReleaseSpread| -> Vec<Vec2> {
        let s = battle_with(|cfg| {
            under_16635(cfg);
            cfg.calib.capture_release_spread = arm;
        });
        let (_, f) = scene_in(s, &[(0, -1000), (1000, 0)], 40);
        let r = landing(&f);
        f[r + 15].units.iter().map(|u| u.unwrap().0).collect()
    };
    let end = n(TAP.0, TAP.1 + 4000);
    assert_eq!(let_go(CaptureReleaseSpread::Client16635None), vec![end, end], "client16635_none");
    assert_eq!(let_go(CaptureReleaseSpread::PairApart150), vec![end.add(n(0, 150)), end.add(n(0, -150))], "the old arm");
    assert_eq!(config().calib.capture_release_spread, CaptureReleaseSpread::PairApart150, "shipped: client16635_none waits for a release on the client's tick");
}

/// spells.CAPTURE_ON_STRIKE = client16635_every_victim (both clients): a Knight held 4100 up the roll, out of the ball's reach
/// on its second tick, is in it after the fourth step (2900 from the ball), taken on the fifth tick, dragged from the sixth and
/// set down on the end point; the old arm strikes him and leaves him. Plant: capture_second_tick_only.
#[test]
fn under_client16635_every_victim_the_ball_takes_a_unit_it_rolls_onto() {
    let taken = |arm: CaptureOnStrike| -> (Option<u32>, Vec2) {
        let mut s = battle_with(|cfg| {
            under_16635(cfg);
            cfg.calib.capture_on_strike = arm;
        });
        for _ in 0..2 {
            s.scenario_set_elixir_milli(Team::Blue, 10_000);
            s.deploy(Team::Blue, "Snowball", n(3000, 28000)).expect("a basic play");
            for _ in 0..30 {
                s.tick();
            }
        }
        let home = n(TAP.0, TAP.1 + 4100);
        let kn = s.scenario_spawn_now(Team::Red, "Knight", home, None).expect("a red Knight");
        s.scenario_set_elixir_milli(Team::Blue, 10_000);
        s.deploy(Team::Blue, "Snowball", n(TAP.0, TAP.1)).expect("the evolved play");
        let (mut at, mut rolled) = (None, false);
        for _ in 0..80 {
            if at.is_none() {
                assert!(s.debug_set_pos(kn, home));
            }
            s.tick();
            let ball = s.spells().iter().find_map(|sp| match &sp.motion {
                SpellMotion::CaptureRoll { age, captives, .. } => Some((*age, captives.iter().any(|c| c.id == kn))),
                _ => None,
            });
            if at.is_none() {
                at = ball.filter(|b| b.1).map(|b| b.0);
            }
            if rolled && ball.is_none() {
                break;
            }
            rolled |= ball.is_some();
        }
        (at, s.entity(kn).expect("the Knight").pos)
    };
    assert_eq!(taken(CaptureOnStrike::Client16635EveryVictim), (Some(5), n(TAP.0, TAP.1 + 4000)), "client16635_every_victim");
    assert_eq!(taken(CaptureOnStrike::SecondTickAlone).0, None, "the old arm");
    assert_eq!(config().calib.capture_on_strike, CaptureOnStrike::Client16635EveryVictim, "shipped");
}

/// spells.CAPTURE_DRAG = client172612006_eased_from_last_point, run by both 17.456 setups (RoyaleSim 0.1.74, recorded 17.456
/// battles: 25 captives in 6 rolls rode 300 behind the ball and were let go about a point 3,900 from the landing): on the 17.456
/// table under its own setup, a red Knight held 1000 behind the tap until the ball takes him. His drag fits the eased share of
/// his distance to the ball's point before its step at the capture (about 1300), not after it (about 1600); from the sixth drag
/// tick he stands on the point the ball held a tick before; on R + 15 he is let go on the last of them, 3,900 from the tap.
/// Under client16635_eased_share the same roll drags him by the distance after the step, carries him on the ball's own point
/// and lets him go on its end point, 4,000 from the tap. Plants: capture_reads_stepped_point, client17456_measured_arms_dropped.
#[test]
fn on_client_17456_the_carry_reads_the_balls_point_before_its_step() {
    use royalesim::card::CardDb;
    use royalesim::state::CardTable;
    assert_eq!(calib_17456().capture_drag, CaptureDrag::Client172612006EasedFromLastPoint, "17.456");
    assert_eq!(calib_17456_20261207().capture_drag, CaptureDrag::Client172612006EasedFromLastPoint, "17.456-20261207");
    let run = |arm: Option<CaptureDrag>| -> (Vec<Vec2>, Vec<Vec2>) {
        let mut cfg = BattleConfig::with_cards(CardDb::load_table(CardTable::Client172612006).expect("the 17.456 table"));
        cfg.set_calib(calib_17456());
        if let Some(a) = arm {
            cfg.calib.capture_drag = a;
        }
        cfg.decks = [vec!["Snowball".into(), "Knight".into()], vec!["Knight".into()]];
        cfg.forms = [vec![1, 0], Vec::new()];
        cfg.card_level = [11, 11];
        cfg.tower_level = [11, 11];
        let mut s = BattleState::try_new(7, cfg).unwrap_or_else(|e| panic!("the deck does not load: {e}"));
        past_deploy_lockout(&mut s);
        let (_, f) = scene_in(s, &[(0, -1000)], 40);
        let r = landing(&f);
        let at: Vec<Vec2> = (0..=15).map(|k| f[r + k].units[0].expect("the Knight").0).collect();
        let ball: Vec<Vec2> = (0..=14).map(|k| f[r + k].ball.expect("the ball").0).collect();
        (at, ball)
    };
    // As in `under_client16635_eased_share_the_drag_leaves_the_hide_distance_out`: within 1 a step, for an L within 30 of the
    // frame's.
    let near = |a: &[i32], b: &[i32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1);
    let law = |l: i32| -> Vec<i32> { [248, 496, 724, 878, 984].iter().map(|s| (l - 100) * s * 50 / 1048 / 300).collect() };
    let steps = |at: &[Vec2]| -> Vec<i32> { (3..=7).map(|k| at[k].dist(at[k - 1]) / K).collect() };
    let (new, ball) = run(None);
    let (old, ball_old) = run(Some(CaptureDrag::Client16635EasedShare));
    assert_eq!(ball, ball_old, "the same roll under both arms");
    let (l_before, l_after) = (new[2].dist(ball[1]) / K, new[2].dist(ball[2]) / K);
    assert!(l_after - l_before > 200, "the scene drifted: the two readings are {l_before} and {l_after}");
    let got = steps(&new);
    assert!((l_before - 30..=l_before + 30).any(|c| near(&law(c), &got)), "client172612006_eased_from_last_point: the steps {got:?} fit no L near {l_before}");
    for k in 8..=14 {
        assert_eq!(new[k], ball[k - 1], "client172612006_eased_from_last_point: on the ball's point before its step, R + {k}");
    }
    assert_eq!(new[15], n(TAP.0, TAP.1 + 3900), "client172612006_eased_from_last_point: let go on the last ride point");
    let got = steps(&old);
    assert!((l_after - 30..=l_after + 30).any(|c| near(&law(c), &got)), "client16635_eased_share: the steps {got:?} fit no L near {l_after}");
    for k in 8..=14 {
        assert_eq!(old[k], ball[k], "client16635_eased_share: on the ball's point, R + {k}");
    }
    assert_eq!(old[15], n(TAP.0, TAP.1 + 4000), "client16635_eased_share: let go on the end point");
}
