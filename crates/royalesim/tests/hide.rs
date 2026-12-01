//! HIDE (Tesla): buildings whose card `hides_when_not_attacking`.
//!
//! WHAT IS PINNED, all from the loaded CardDb and `Calib::shipped()`:
//!   1. a Tesla fully under is never targeted by a building-targeter that can see it
//!      but that it cannot see, and stays under (going under, it is seen:
//!      tests/hide_seen_going_under.rs);
//!   2. an enemy walking INTO its sight starts the rise on the next tick, it is up
//!      exactly ceil(UpTimeMs / TICK_MS) ticks later, and its first shot lands on
//!      the first tick the attack pipeline allows after that;
//!   3. its target dying sends it under exactly ceil(HideTimeMs / TICK_MS) ticks
//!      after the first Target phase with no live target (under the shipped rise law: up on
//!      the kill's tick and the 5 after it, under on the 6th, or on it taking an enemy in its
//!      reach without going under);
//!   4. a Fireball on a hidden Tesla changes nothing; the same Fireball on an up
//!      Tesla deals the data's damage;
//!   5. a hidden Tesla still dies at its lifetime expiry;
//!   6. a Knight mid-swing on a deploying Tesla drops it the tick it goes under and
//!      re-acquires it when it is up again (the rising-phase arm; under the shipped rise
//!      law the Tesla surfaces short of fully under, and the Knight keeps it);
//!   7. mirror symmetry of a two-seat hide scene, every tick;
//!   8. a snapshot taken mid-rise resumes hash-for-hash;
//!   9. every calibration hide.* candidate moves a measurable behaviour.
//!
//! hide.RISE_LAW, BY NAME. Items 2, 3, 6 and 8, the TARGETABLE_WHILE_RISING tests and the
//! HIDE_DELAY_MEANING test were written for the old arm, engine_rising_phase: a Rising phase of
//! UpTimeMs with no target and no attack, then Up with a HideTimeMs countdown. The shipped arm
//! since the 2026-09-26 loader2 flip is client16402_surface_attacking, measured on client
//! 15.535.29 and the 16.402 corpus. The Tesla surfaces straight into its attack on one Rising
//! tick with no timer. No enemy may target it on that tick, it is Up from the next, and it is
//! back under 6 ticks after it loses its target. The old-arm tests run engine_rising_phase by
//! name (`with_rise_law`), and each has an `under_the_shipped_rise_law_*` test beside it that
//! pins the same property on the shipped arm.
//! Under the shipped arm hide.TARGETABLE_WHILE_RISING moves nothing (item 9 holds for it only
//! under engine_rising_phase).
//!
//! TICK ALIGNMENT (state.rs `hide_pass`): timers are decremented in the Target
//! phase, before any entity decides its target. "Post-tick k" below means the
//! state observed after the k-th `tick()` call of the scene, i.e. `tick_count() == k`.
//!
//! PLANTS: tesla_always_up (the earlier engine; (1) and (4) go red),
//! hidden_targetable, hidden_takes_damage, expiry_respects_hide. Aimed at the
//! `under_the_shipped_rise_law_*` tests, not yet proven on a plant build: tesla_rise_kept,
//! tesla_surface_tick_targetable, tesla_hide_wait_hidetime. hide_kill_tick_uncounted ->
//! `under_the_shipped_rise_law_losing_its_target_sends_the_tesla_under_six_ticks_later` red;
//! hide_despite_enemy_in_reach ->
//! `under_the_shipped_rise_law_an_enemy_in_reach_at_the_waits_end_is_taken_without_going_under` red;
//! held_tesla_dropped -> `under_the_rising_phase_arm_client16402_kept_a_giant_keeps_a_tesla_rising_from_part_way_down` red.
//! bonly_shooter_drops_hidden_tesla ->
//! `under_the_rising_phase_arm_client16635_buildings_only_kept_a_royal_giant_keeps_a_tesla_rising_from_part_way_down` red.
//! going_under_unseen -> `under_every_held_through_hide_arm_a_holder_keeps_a_tesla_going_under` and
//! `under_the_shipped_rise_law_a_knight_mid_swing_on_a_deploying_tesla_keeps_it_through_its_surfacing_tick` red (and
//! tests/hide_seen_going_under.rs).

mod common;

use common::*;
use royalesim::arena::Lane;
use royalesim::card::{CardDb, CardSource};
use royalesim::entity::{AttackPhase, EntityKind, HideState};
use royalesim::fixed::{Vec2, SUBTILE};
use royalesim::state::{BattleConfig, BattleState, Calib, DeployError, HeldThroughHide, HideDelayMeaning, HidingDamageWindow, RiseLaw, RiseTrigger, TapSnap};

/// The Hidden timer a Tesla holds on the tick it goes under: hide.HIDING_DAMAGE_WINDOW = client16402_hide_time's window
/// (HideTimeMs + a tick, run down to 0 while it stays under), 0 under shut_at_hide.
fn going_under_ms(s: &BattleState) -> i32 {
    if s.config().calib.hide_hiding_damage_window == HidingDamageWindow::Client16402HideTime {
        tesla_hide(s).hide_time_ms + dt()
    } else {
        0
    }
}
use royalesim::{EntityId, Team};

// ---------------------------------------------------------------------------
// data, read not typed

fn calib() -> Calib {
    Calib::shipped()
}

fn dt() -> i32 {
    calib().tick_ms
}

/// ceil(ms / TICK_MS): the number of Target-phase decrements that run a ms timer out.
fn ticks_of(ms: i32) -> u32 {
    ((ms + dt() - 1) / dt()) as u32
}

fn tesla_hide(s: &BattleState) -> royalesim::card::HideDef {
    card_stat(s, "Tesla").hide.expect("cards.json Tesla hides_when_not_attacking with both timers")
}

/// The engine's own edge-to-edge sight test, written out here from the data so the
/// test does not share code with the thing it measures: `from` sees `to` when
/// centre distance <= from.sight + to.radius (targeting.ADD_CHARACTER_RANGE_TO_RADIUS).
fn sees(s: &BattleState, from: EntityId, to: EntityId) -> bool {
    // SightRange + the seer's own radius + the candidate's (targeting.ATTACK_RANGE_RULE
    // = range_plus_both_radii) + the building extra.
    let (f, t) = (s.entity(from).unwrap(), s.entity(to).unwrap());
    let sight = card_stat(s, f.card).sight_range + if t.kind == EntityKind::Building { calib().extra_sight_range_to_building } else { 0 };
    let r = (sight + f.radius + t.radius) as i64;
    f.pos.dist2(t.pos) <= r * r
}

fn hide_of(s: &BattleState, id: EntityId) -> (HideState, i32) {
    let e = s.entity(id).unwrap_or_else(|| panic!("{id:?} is dead"));
    (e.hide_state, e.hide_ms)
}

fn bare(cfg: BattleConfig) -> BattleState {
    BattleState::new(7, cfg)
}

fn with_calib(f: impl FnOnce(&mut Calib)) -> BattleConfig {
    let mut cfg = config();
    f(&mut cfg.calib);
    cfg
}

/// hide.RISE_LAW BY NAME: `cfg` with the rise law set. A test written for the old arm,
/// engine_rising_phase, passes it here so it keeps testing the machine it was written for.
fn with_rise_law(law: RiseLaw, mut cfg: BattleConfig) -> BattleConfig {
    cfg.calib.hide_rise_law = law;
    cfg
}

/// The shipped rise law, asserted where a test says it pins it.
fn shipped_rise_law() -> BattleConfig {
    let cfg = config();
    assert_eq!(cfg.calib.hide_rise_law, RiseLaw::Client16402SurfaceAttacking, "the shipped hide.RISE_LAW this test pins");
    cfg
}

/// Tick calls from the wake to Up: ceil(UpTimeMs / TICK_MS) under engine_rising_phase, the one
/// surfacing tick under client16402_surface_attacking.
fn rise_ticks(s: &BattleState) -> u32 {
    match s.config().calib.hide_rise_law {
        RiseLaw::EngineRisingPhase => ticks_of(tesla_hide(s).up_time_ms),
        RiseLaw::Client16402SurfaceAttacking => 1,
    }
}

/// The countdown an Up Tesla holds while it has a live target, and so how long it stays up once
/// it has none (hide.HIDE_DELAY_MEANING = idle_time_without_target). HideTimeMs under
/// engine_rising_phase. Under client16402_surface_attacking it is the attack-finish wait,
/// combat.POST_KILL_RETARGET_WAIT value.ticks x TICK_MS; on the 16.402 corpus the Tesla is back
/// under 6 ticks after its loss.
fn up_wait_ms(s: &BattleState) -> i32 {
    match s.config().calib.hide_rise_law {
        RiseLaw::EngineRisingPhase => tesla_hide(s).hide_time_ms,
        RiseLaw::Client16402SurfaceAttacking => {
            let wait = s.config().calib.post_kill_wait_ticks * dt();
            assert_eq!(ticks_of(wait), 6, "measured on the 16.402 corpus: the Tesla is back under 6 ticks after its loss");
            wait
        }
    }
}

/// The windup a card's first shot waits for (combat.rs attack_step): HitSpeed - LoadTime under
/// the shipped cycle (combat.ATTACK_CYCLE = progress_credit), LoadTime under the old one.
fn windup_ms(s: &BattleState, card: &str) -> i32 {
    let c = card_stat(s, card);
    match s.config().calib.attack_cycle {
        royalesim::state::AttackCycle::ProgressCredit => c.hit_speed_ms - c.load_time_ms,
        royalesim::state::AttackCycle::WindupLoadTime => c.load_time_ms,
    }
}

// ---------------------------------------------------------------------------
// scenes

/// THE APPROACH SCENE: a Blue Tesla beside the engine-left lane and a Red Knight on
/// the left bridge's approach, just OUTSIDE the Tesla's sight, walking down the
/// bridge toward Blue's engine-left princess tower and into the Tesla's sight.
/// Far from every crown tower's reach until well after the first shot.
/// THE FOIL ARM OF hide.TARGETABLE_WHILE_RISING, by name. The shipped value is `true` since
/// 2026-09-24 (measured on client 15.535.29: a Knight locks on a Tesla while it rises). The
/// tests that take this config are about the hide STATE MACHINE -- when the Tesla goes under,
/// when it rises, when a swing is cancelled -- and they were written when a rising Tesla could
/// not be targeted; under the shipped arm "going under" includes no untargetable rise, so they
/// would be asserting a different property. They keep testing the machine on the arm they were
/// written for, and `under_the_rising_phase_arm_a_knight_targets_a_rising_tesla_before_it_is_up`
/// pins what the measurement settled. The key acts only under hide.RISE_LAW = engine_rising_phase,
/// so the tests that take this config also name that rise law (`with_rise_law`).
fn rising_untargetable() -> BattleConfig {
    let mut c = config();
    c.calib.hide_targetable_while_rising = false;
    // The Knight's LOCK on the deploying Tesla is this file's premise, and under the shipped
    // targeting.LOGIC_PRESERVE_TARGET_IF_HIT_STARTED = "projectile_attackers_only" a melee swing does
    // not lock (tests/reach_loss_switch.rs pins that): these scenes run every attacker's lock.
    c.calib.preserve_target_scope = royalesim::state::PreserveTargetScope::AllAttackers;
    c
}

fn approach(cfg: BattleConfig) -> (BattleState, EntityId, EntityId) {
    let mut s = bare(cfg);
    let bridge_x = s.arena().princess_tower_pos(Team::Blue, Lane::Left).x;
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", Vec2::new(bridge_x - 3 * SUBTILE / 2, 25 * SUBTILE / 2), None).unwrap();
    // Some 1.3 tiles up the lane from the Tesla's sight: the Tesla, going under from its first tick, is fully under (its
    // hide count at its HideTimeMs, 16 ticks on) when the Knight walks in, as in the measured scenes; going under, every
    // enemy sees it (tests/hide_seen_going_under.rs).
    let knight = s.scenario_spawn_now(Team::Red, "Knight", Vec2::new(bridge_x, 201 * SUBTILE / 10), None).unwrap();
    assert!(!sees(&s, tesla, knight), "scene: the Knight must start outside the Tesla's sight");
    assert!(!sees(&s, knight, tesla), "scene: the Knight must start outside its own sight of the Tesla");
    (s, tesla, knight)
}

/// Run `approach` until the Tesla is UP (post-tick U + 1) and has fired once.
/// Returns (state, tesla, knight, N) where N is the post-tick index at which the
/// Knight was first inside the Tesla's sight.
fn approach_until_first_shot(cfg: BattleConfig) -> (BattleState, EntityId, EntityId, u32) {
    let (mut s, tesla, knight) = approach(cfg);
    let full = s.entity(knight).unwrap().hp;
    let n = run_until(&mut s, 400, |s| sees(s, tesla, knight));
    assert!(n < 400, "the Knight never walked into sight");
    let fired = run_until(&mut s, 200, |s| s.entity(knight).unwrap().hp < full);
    assert!(fired < 200, "the Tesla never fired");
    assert_eq!(hide_of(&s, tesla).0, HideState::Up);
    (s, tesla, knight, n)
}

// ---------------------------------------------------------------------------
// (1) hidden means untargetable

#[test]
fn a_hidden_tesla_is_not_targeted_by_a_giant_that_sees_it_but_that_it_cannot_see() {
    // A Blue Tesla 7 tiles left of a Red Giant: inside the Giant's sight of a
    // building (7.5 edge-to-edge), outside the Tesla's 5.5. Blue's engine-right
    // princess tower is the Giant's next-nearest building and it walks there,
    // moving AWAY from the Tesla, which therefore stays under for the whole run.
    // Plant tesla_always_up: the Giant locks on the nearer Tesla at tick 0.
    let mut s = bare(config());
    let giant_at = t(1000, 1350);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", Vec2::new(giant_at.x - 7 * SUBTILE, giant_at.y), None).unwrap();
    // Left alone until it is fully under (its hide count at its HideTimeMs, target.rs `fully_under`): going under, the
    // Giant would see it and take it (tests/hide_seen_going_under.rs).
    for _ in 0..ticks_of(tesla_hide(&s).hide_time_ms) + 4 {
        s.tick();
    }
    let giant = s.scenario_spawn_now(Team::Red, "Giant", giant_at, None).unwrap();
    assert!(card_stat(&s, "Giant").target_only_buildings, "the Giant must be a building-targeter for this scene to bite");
    assert!(sees(&s, giant, tesla), "scene: the Giant must see the Tesla");
    assert!(!sees(&s, tesla, giant), "scene: the Tesla must not see the Giant");
    let right = s.tower_ids(Team::Blue)[2].unwrap();
    let mut targeted_tower = false;
    for k in 0..300 {
        s.tick();
        let g = s.entity(giant).unwrap_or_else(|| panic!("the Giant died at tick {k}"));
        // The behavioural claim first, so the plant is caught by it and not by the
        // state read below.
        assert_ne!(g.target, Some(tesla), "tick {k}: the Giant targeted a hidden Tesla");
        assert_eq!(hide_of(&s, tesla), (HideState::Hidden, 0), "tick {k}: the Tesla left the Hidden state with nothing in its sight");
        targeted_tower |= g.target == Some(right);
    }
    assert!(targeted_tower, "the Giant never went for the princess tower: the scene did not exercise targeting");
    let g = s.entity(giant).unwrap();
    assert!(g.pos.dist2(s.entity(tesla).unwrap().pos) > giant_at.dist2(s.entity(tesla).unwrap().pos), "the Giant walked toward the Tesla");
}

// ---------------------------------------------------------------------------
// (2) rise timing and the first shot

#[test]
fn a_knight_entering_sight_starts_the_rise_next_tick_up_after_up_time_and_the_first_shot_follows() {
    // The rising phase this test times is hide.RISE_LAW = engine_rising_phase, run by name.
    let (mut s, tesla, knight) = approach(with_rise_law(RiseLaw::EngineRisingPhase, rising_untargetable()));
    let h = tesla_hide(&s);
    let (load, base) = (card_stat(&s, "Tesla").load_time_ms, card_stat(&s, "Tesla").damage);
    let hit_speed = card_stat(&s, "Tesla").hit_speed_ms;
    let full = s.entity(knight).unwrap().hp;
    let level = s.config().card_level[Team::Blue as usize];
    let db = s.cards();
    let shot = db.scaled(db.index("Tesla").unwrap(), level, base).unwrap();
    // N: the first post-tick observation with the Knight inside the Tesla's sight.
    // The hide pass of tick N-1 ran on the Knight's position BEFORE that tick's
    // move, so at post-tick N the Tesla is still under.
    let n = run_until(&mut s, 400, |s| sees(s, tesla, knight));
    assert!((1..400).contains(&n), "the Knight never walked into sight (n = {n})");
    assert_eq!(hide_of(&s, tesla), (HideState::Hidden, 0), "post-tick {n}: the rise started before the Knight was seen");
    assert_ne!(s.entity(knight).unwrap().target, Some(tesla));
    // Tick N's hide pass sees the Knight: Rising, timer = UpTimeMs, no decrement yet.
    s.tick();
    assert_eq!(hide_of(&s, tesla), (HideState::Rising, h.up_time_ms), "post-tick {}: the rise did not start", n + 1);
    // Rising for ceil(UpTimeMs / TICK_MS) ticks; up with a full hide countdown; never
    // targeted by the Knight and never firing meanwhile (hide.TARGETABLE_WHILE_RISING).
    let rise = ticks_of(h.up_time_ms);
    for k in 1..rise {
        s.tick();
        assert_eq!(hide_of(&s, tesla), (HideState::Rising, h.up_time_ms - (k as i32) * dt()), "post-tick {}", n + 1 + k);
        assert_ne!(s.entity(knight).unwrap().target, Some(tesla), "post-tick {}: a rising Tesla was targeted", n + 1 + k);
        assert_eq!(s.entity(knight).unwrap().hp, full, "post-tick {}: a rising Tesla fired", n + 1 + k);
    }
    s.tick();
    let up = n + 1 + rise; // post-tick index at which it is Up; the up tick index is up - 1
    assert_eq!(hide_of(&s, tesla), (HideState::Up, h.hide_time_ms), "post-tick {up}: not up exactly UpTimeMs after the rise began");
    // The same Target phase let it target, and let the Knight target it back.
    assert_eq!(s.entity(tesla).unwrap().target, Some(knight), "post-tick {up}: the up Tesla did not target the Knight");
    assert_eq!(s.entity(knight).unwrap().target, Some(tesla), "post-tick {up}: the Knight did not re-acquire the up Tesla");
    assert_eq!(s.entity(knight).unwrap().hp, full, "post-tick {up}: a shot landed on the up tick, before any windup");
    // First shot: the cycle started in the up tick's Attack phase with TICK_MS
    // already on the clock and lands when the clock reaches the windup (combat.rs
    // attack_step: HitSpeed - LoadTime under the shipped cycle, combat.ATTACK_CYCLE =
    // progress_credit; LoadTime under the old one): tick index
    // (up - 1) + ceil(windup / TICK_MS) - 1, observed one post-tick later.
    let windup_ms = match s.config().calib.attack_cycle {
        royalesim::state::AttackCycle::ProgressCredit => hit_speed - load,
        royalesim::state::AttackCycle::WindupLoadTime => load,
    };
    let windup = ticks_of(windup_ms).max(1);
    let fire_post = up + windup - 1;
    while s.tick_count() < fire_post - 1 {
        s.tick();
        assert_eq!(s.entity(knight).unwrap().hp, full, "post-tick {}: fired early", s.tick_count());
    }
    s.tick();
    assert_eq!(s.tick_count(), fire_post);
    assert_eq!(s.entity(knight).unwrap().hp, full - shot, "post-tick {fire_post}: the first shot did not land with the data's damage");
}

#[test]
fn under_the_shipped_rise_law_a_knight_entering_sight_surfaces_the_tesla_attacking_and_its_first_shot_lands_seven_ticks_later() {
    // hide.RISE_LAW = client16402_surface_attacking. Measured on client 15.535.29 (tesla-vs-knight:
    // surfaces 240, the Knight locks on 241, first hit 247) and on the 16.402 corpus (674, 675 and
    // 681; 1980, 1981 and 1987). tests/test_tesla_surface.py pins those numbers on that scenario.
    let (mut s, tesla, knight) = approach(shipped_rise_law());
    let base = card_stat(&s, "Tesla").damage;
    let full = s.entity(knight).unwrap().hp;
    let level = s.config().card_level[Team::Blue as usize];
    let db = s.cards();
    let shot = db.scaled(db.index("Tesla").unwrap(), level, base).unwrap();
    let n = run_until(&mut s, 400, |s| sees(s, tesla, knight));
    assert!((1..400).contains(&n), "the Knight never walked into sight (n = {n})");
    assert_eq!(hide_of(&s, tesla), (HideState::Hidden, 0), "post-tick {n}: the Tesla surfaced before the Knight was seen");
    // Tick N's hide pass sees the Knight. This is the SURFACING tick: Rising with no timer. The
    // Tesla takes the Knight and starts its attack cycle; the Knight may not target it yet.
    s.tick();
    let surf = n + 1;
    assert_eq!(hide_of(&s, tesla), (HideState::Rising, 0), "post-tick {surf}: the Tesla did not surface");
    let e = s.entity(tesla).unwrap();
    assert_eq!((e.target, e.attack_phase), (Some(knight), AttackPhase::Windup), "post-tick {surf}: the surfacing Tesla is not attacking the Knight");
    assert_ne!(s.entity(knight).unwrap().target, Some(tesla), "post-tick {surf}: the Knight targeted the Tesla on its surfacing tick");
    // Up from the next tick, with the attack-finish wait as its countdown, and the Knight locks on.
    s.tick();
    assert_eq!(hide_of(&s, tesla), (HideState::Up, up_wait_ms(&s)), "post-tick {}: not up the tick after it surfaced", surf + 1);
    assert_eq!(s.entity(knight).unwrap().target, Some(tesla), "post-tick {}: the Knight did not lock on the tick after the Tesla surfaced", surf + 1);
    // First shot: the cycle started on the surfacing tick, so the rising-phase test's formula
    // holds with the surfacing tick in place of the up tick.
    let fire_post = surf + ticks_of(windup_ms(&s, "Tesla")).max(1) - 1;
    assert_eq!(fire_post - surf, 7, "measured on client 15.535.29 and the 16.402 corpus: the first hit lands 7 ticks after the Tesla surfaces");
    while s.tick_count() < fire_post - 1 {
        s.tick();
        assert_eq!(s.entity(knight).unwrap().hp, full, "post-tick {}: fired early", s.tick_count());
    }
    s.tick();
    assert_eq!(s.tick_count(), fire_post);
    assert_eq!(s.entity(knight).unwrap().hp, full - shot, "post-tick {fire_post}: the first shot did not land with the data's damage");
}

// ---------------------------------------------------------------------------
// (3) hiding again

/// Kill the Knight by hp (dies in that tick's Resolve). Under engine_rising_phase the hide pass of
/// the very tick the target is no longer live counts, so the Tesla is under after exactly
/// ceil(wait / TICK_MS) tick calls from the kill, the wait being `up_wait_ms`. Under the shipped
/// rise law the kill's tick counts as one with a target (the Knight is still in the table at 0
/// hitpoints), so the countdown starts on the next tick call and the Tesla is under one later:
/// measured on client 15.535.29 (Oracle's tesla-hide grid), the victim gone on t171 and the Tesla
/// under on t177. Idle ticks before the kill do not count: a live target resets the countdown
/// every Target phase.
fn losing_its_target_sends_it_under_after_its_up_wait(cfg: BattleConfig) {
    let (mut s, tesla, knight, _) = approach_until_first_shot(cfg);
    let wait = up_wait_ms(&s);
    let kill_counts = s.config().calib.hide_rise_law == RiseLaw::Client16402SurfaceAttacking;
    for _ in 0..5 {
        s.tick();
        assert_eq!(hide_of(&s, tesla), (HideState::Up, wait), "a live target must hold the countdown at {wait} ms");
    }
    assert!(s.debug_set_hp(knight, 0));
    let n = ticks_of(wait) + u32::from(kill_counts);
    for k in 1..n {
        s.tick();
        assert!(s.entity(knight).is_none(), "the Knight did not die");
        let left = wait - (k as i32 - i32::from(kill_counts)) * dt();
        assert_eq!(hide_of(&s, tesla), (HideState::Up, left), "tick call {k} after the kill");
        assert_eq!(s.entity(tesla).unwrap().target, None);
    }
    s.tick();
    assert_eq!(hide_of(&s, tesla), (HideState::Hidden, going_under_ms(&s)), "not under after {n} tick calls");
    // And it stays under: nothing else is in its sight (its going-under window runs down to 0).
    for k in 1..=20 {
        s.tick();
        assert_eq!(hide_of(&s, tesla), (HideState::Hidden, (going_under_ms(&s) - k * dt()).max(0)));
    }
}

#[test]
fn losing_its_target_sends_the_tesla_under_exactly_hide_time_later() {
    // HideTimeMs is the up wait of hide.RISE_LAW = engine_rising_phase, run by name.
    losing_its_target_sends_it_under_after_its_up_wait(with_rise_law(RiseLaw::EngineRisingPhase, config()));
}

#[test]
fn under_the_shipped_rise_law_losing_its_target_sends_the_tesla_under_six_ticks_later() {
    // client16402_surface_attacking: the up wait is the attack-finish wait. Measured on the
    // 16.402 corpus: back under 6 ticks after the loss, where HideTimeMs gives 16; on client
    // 15.535.29, up on the loss's tick and the 5 after it, under on the 6th.
    losing_its_target_sends_it_under_after_its_up_wait(shipped_rise_law());
}

/// AN ENEMY IN ITS REACH AT THE WAIT'S END (hide.RISE_LAW = client16402_surface_attacking).
/// Measured on client 15.535.29 (Oracle's tesla-hide grid, seven runs): the Tesla's victim gone
/// on K, a Knight coming into its reach on K + 1, K + 3 or K + 5 was taken on K + 6 and the Tesla
/// never went under; one coming on K + 7 found it under from K + 6. Here the victim dies to the
/// Tesla's own shot, and a second Knight is held on its last point from tick call K + `from`.
#[test]
fn under_the_shipped_rise_law_an_enemy_in_reach_at_the_waits_end_is_taken_without_going_under() {
    for (from, hides) in [(1u32, false), (5, false), (7, true)] {
        let (mut s, tesla, knight, _) = approach_until_first_shot(shipped_rise_law());
        // The Tesla's next shot kills it; tick call K is the first after which it is gone.
        assert!(s.debug_set_hp(knight, 1));
        let mut spot = None;
        for _ in 0..60 {
            spot = Some(s.entity(knight).expect("the Knight").pos);
            s.tick();
            if s.entity(knight).is_none() {
                break;
            }
        }
        assert!(s.entity(knight).is_none(), "from K + {from}: the Tesla never killed the Knight");
        let spot = spot.expect("the Knight's last point");
        let mut states = vec![hide_of(&s, tesla).0];
        let mut targets = vec![s.entity(tesla).expect("the Tesla").target];
        let mut second = None;
        for j in 1..=10u32 {
            if j == from {
                second = Some(s.scenario_spawn_now(Team::Red, "Knight", spot, None).expect("a second Knight"));
            }
            if let Some(id) = second {
                assert!(s.debug_set_pos(id, spot));
            }
            s.tick();
            states.push(hide_of(&s, tesla).0);
            targets.push(s.entity(tesla).expect("the Tesla").target);
        }
        if hides {
            assert!(states[..6].iter().all(|h| *h == HideState::Up), "from K + {from}: up K .. K + 5: {states:?}");
            assert_eq!(states[6], HideState::Hidden, "from K + {from}: under on K + 6: {states:?}");
        } else {
            assert!(states.iter().all(|h| *h == HideState::Up), "from K + {from}: never under: {states:?}");
            // On K the target field still names the victim (cleared on K + 1's Target phase).
            assert_eq!(targets[0], Some(knight), "from K + {from}: the victim still named on K: {targets:?}");
            assert!(targets[1..6].iter().all(|t| t.is_none()), "from K + {from}: nothing taken K + 1 .. K + 5: {targets:?}");
            assert_eq!(targets[6], second, "from K + {from}: the Knight taken on K + 6: {targets:?}");
        }
    }
}

// ---------------------------------------------------------------------------
// (4) immunity

/// Fireball a Tesla at `pos` and step until the spell has landed; returns (battle
/// with the cast, control without it), both stopped at the landing tick.
fn fireball_on(mut s: BattleState, pos: Vec2) -> (BattleState, BattleState, i32) {
    let mut control = s.clone();
    s.spawn_unit(Team::Red, "Fireball", pos, None).unwrap();
    s.tick();
    assert_eq!(s.spells().len(), 1, "the Fireball did not launch");
    let damage = s.spells()[0].damage;
    control.tick();
    let n = run_until(&mut s, 400, |s| s.spells().is_empty());
    assert!(n < 400, "the Fireball never landed");
    for _ in 0..n {
        control.tick();
    }
    (s, control, damage)
}

#[test]
fn a_fireball_on_a_hidden_tesla_changes_nothing_and_on_an_up_tesla_deals_the_data_damage() {
    // HIDDEN: a Tesla alone. Nothing in its sight, so it is under when the spell
    // lands; hp equal to the control's, still under, and the spell is gone.
    // Plants tesla_always_up / hidden_takes_damage: the hit lands.
    let mut s = bare(config());
    let at = t(900, 1200);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).unwrap();
    let (s, control, damage) = fireball_on(s, at);
    assert!(damage > 0);
    assert_eq!(s.entity(tesla).unwrap().hp, control.entity(tesla).unwrap().hp, "a hidden Tesla took Fireball damage");
    // Not full hp: a hidden Tesla still bleeds its LifeTime away (lifetime.HP_DECAY),
    // which is why the control is what the hidden one is compared against.
    let drop = s.entity(tesla).unwrap().max_hp - s.entity(tesla).unwrap().hp;
    assert!(drop < damage, "the hidden Tesla lost more than its lifetime drain ({drop} of a {damage} Fireball)");
    assert_eq!(hide_of(&s, tesla).0, HideState::Hidden);
    // UP: a Red Knight in its sight but far from melee keeps it up for the flight;
    // the Fireball then takes exactly the level-scaled damage the spell carries.
    let mut s = bare(config());
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).unwrap();
    let knight = s.scenario_spawn_now(Team::Red, "Knight", Vec2::new(at.x - 54 * SUBTILE / 10, at.y), None).unwrap();
    assert!(sees(&s, tesla, knight));
    let n = run_until(&mut s, 100, |s| hide_of(s, tesla).0 == HideState::Up);
    assert!(n < 100);
    let (s, control, damage) = fireball_on(s, at);
    assert_eq!(hide_of(&s, tesla).0, HideState::Up, "the Knight did not hold the Tesla up through the flight");
    assert_eq!(control.entity(tesla).unwrap().hp - s.entity(tesla).unwrap().hp, damage, "an up Tesla did not take the Fireball's damage");
}

#[test]
fn a_hidden_tesla_ignores_zap_stun() {
    // A Zap on a hidden Tesla: no stun timer, no damage. Then the Knight walks in,
    // the Tesla rises and is up on the same schedule as without the Zap -- measured
    // against an unzapped copy of the same scene, to the first shot.
    let (mut s, tesla, knight) = approach(config());
    let mut control = s.clone();
    let at = s.entity(tesla).unwrap().pos;
    s.spawn_unit(Team::Red, "Zap", at, None).unwrap();
    let n = run_until(&mut s, 200, |s| s.spells().is_empty() && s.tick_count() > 0);
    assert!(n < 200);
    for _ in 0..n {
        control.tick();
    }
    let e = s.entity(tesla).unwrap();
    let c = control.entity(tesla).unwrap();
    // hp against the CONTROL, not against max_hp: the lifetime drain runs under ground
    // too (lifetime.HP_DECAY), and it ran in both copies.
    assert_eq!((e.stun_ms, e.hp, e.hide_state), (0, c.hp, HideState::Hidden), "a hidden Tesla was stunned or damaged by Zap");
    let full = s.entity(knight).unwrap().hp;
    let first_shot = |s: &mut BattleState| -> (u32, Vec<(u32, HideState, i32)>) {
        let mut states = Vec::new();
        let fired = run_until(s, 400, |s| {
            let (st, ms) = hide_of(s, tesla);
            states.push((s.tick_count(), st, ms));
            s.entity(knight).unwrap().hp < full
        });
        assert!(fired < 400, "the Tesla never fired");
        (s.tick_count(), states)
    };
    let (zapped_at, zapped) = first_shot(&mut s);
    let (control_at, unzapped) = first_shot(&mut control);
    assert_eq!(zapped_at, control_at, "the Zap changed the first-shot tick");
    assert_eq!(zapped, unzapped, "the Zap changed the rise schedule");
    assert!(zapped.iter().any(|(_, st, _)| *st == HideState::Rising), "vacuous: no rise observed");
}

// ---------------------------------------------------------------------------
// (5) lifetime

#[test]
fn a_hidden_tesla_still_dies_at_lifetime_expiry() {
    // Plant expiry_respects_hide: it lives for ever.
    let mut s = bare(config());
    let life = card_stat(&s, "Tesla").lifetime_ms.expect("Tesla has a lifetime");
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", t(900, 1200), None).unwrap();
    // The lifetime empties the hp pool rather than firing at LifeTime exactly
    // (lifetime.HP_DECAY = linear_drain), so the tick it dies on comes from the drain:
    // ceil(max_hp x 100 / drain), one or two ticks past ticks_of(LifeTime). Under
    // expiry_hit the drain is 0 and the old count stands.
    let drain = s.lifetime_drain(tesla);
    let n = if drain > 0 { ((s.entity(tesla).unwrap().max_hp * 100 + drain - 1) / drain) as u32 } else { ticks_of(life) };
    assert!(n >= ticks_of(life), "the drain cannot kill the Tesla before its own LifeTime");
    for k in 1..n {
        s.tick();
        assert_eq!(hide_of(&s, tesla), (HideState::Hidden, 0), "tick call {k}: the Tesla surfaced with nothing near it");
    }
    assert!(s.entity(tesla).is_some(), "died before its lifetime");
    s.tick();
    assert!(s.entity(tesla).is_none(), "a hidden Tesla outlived its LifeTime ({life} ms = {n} tick calls)");
}

// ---------------------------------------------------------------------------
// (6) a locked attacker drops the building the tick it goes under

#[test]
fn a_knight_mid_swing_on_a_deploying_tesla_drops_it_when_it_goes_under_and_reacquires_it_when_up() {
    // The rise the Knight waits out is hide.RISE_LAW = engine_rising_phase's, run by name.
    knight_mid_swing_on_a_deploying_tesla(RiseLaw::EngineRisingPhase);
}

#[test]
fn under_the_shipped_rise_law_a_knight_mid_swing_on_a_deploying_tesla_keeps_it_through_its_surfacing_tick() {
    // client16402_surface_attacking and the hide count (target.rs `seen_going_under`): the Tesla goes under at its deploy's
    // end and surfaces on the same tick, its count short of its HideTimeMs, so every enemy sees it there. The Knight keeps
    // it on its surfacing tick and the tick after, and lands its hits. Before parity r103 the Knight dropped it on the
    // surfacing tick and locked on again the tick after.
    assert_eq!(config().calib.hide_rise_law, RiseLaw::Client16402SurfaceAttacking, "the shipped hide.RISE_LAW this test pins");
    let (mut s, tesla, knight) = knight_windup_on_a_deploying_tesla(RiseLaw::Client16402SurfaceAttacking);
    let hp_before = s.entity(tesla).unwrap().hp;
    s.tick();
    let e = s.entity(tesla).unwrap();
    assert!(!e.deploying, "post-tick {}: the deploy timer should have ended", s.tick_count());
    assert_eq!(e.hide_state, HideState::Rising, "under at deploy end and, with the Knight in sight, surfacing in the same Target phase");
    assert_eq!(s.entity(knight).unwrap().target, Some(tesla), "the Knight let go of the Tesla surfacing short of fully under");
    let drain = s.lifetime_drain(tesla);
    s.tick();
    assert_eq!(hide_of(&s, tesla).0, HideState::Up, "not up the tick after its surfacing");
    assert_eq!(s.entity(knight).unwrap().target, Some(tesla), "the Knight does not hold the Tesla the tick after its surfacing");
    // Past the drain: a Knight's hit, not 62 more ticks of LifeTime.
    let hit = run_until(&mut s, 60, |s| hp_before - s.entity(tesla).unwrap().hp > 62 * (drain + 99) / 100);
    assert!(hit < 60, "the Knight never landed a hit on the Tesla");
}

/// The mid-swing scene up to the deploy's end: the Tesla deploying, the Knight beside it in a locked windup on it that
/// spans the deploy's end. (state, Tesla, Knight).
fn knight_windup_on_a_deploying_tesla(law: RiseLaw) -> (BattleState, EntityId, EntityId) {
    // hide.HELD_THROUGH_HIDE = dropped, the arm this scene was written on: the shipped client16402_kept has the Knight keep
    // the Tesla that goes under (tests below), where this scene measures the drop, the cancelled windup and the reacquire.
    // The Tesla is deployed WITH its deploy time (spawn_unit), and is Up -- targetable
    // -- while deploying, like any deploying building. The adjacent Knight locks on and
    // starts swinging. On the tick the deploy timer ends the Tesla goes under
    // (hide.STARTS_HIDDEN); the Knight's windup is cancelled and it rescans in the same
    // Target phase. The Knight is in the Tesla's sight, so the rise starts on that same
    // tick and the Knight re-acquires it when it is up (`rise_ticks` later).
    //
    // TIMING: the Knight is placed LATE enough that its windup
    // (LoadTime) spans the deploy end -- placed at tick 0 it fires at tick 13 and is
    // in COOLDOWN at deploy end, and the lock-drop path (target.rs decide's
    // `target_locked` cancel; phase_target's cancel of a hidden target) is never
    // exercised. ~~`if in_windup { .. }`~~: the windup is asserted, not tested for.
    let mut cfg = with_rise_law(law, rising_untargetable());
    cfg.calib.hide_held_through = HeldThroughHide::Dropped;
    // combat.BUILDING_DEPLOY_LAST_TICK = after_countdown: under the shipped arm the Tesla takes the Knight on its deploy's
    // last tick and stays up (tests/building_deploy_last_tick.rs), where this scene measures it going under.
    cfg.calib.building_deploy_last_tick = royalesim::state::BuildingDeployLastTick::AfterCountdown;
    let mut s = bare(cfg);
    let tesla_at = t(900, 1400);
    let knight_at = Vec2::new(tesla_at.x, tesla_at.y - 3 * SUBTILE / 2);
    s.spawn_unit(Team::Blue, "Tesla", tesla_at, None).unwrap();
    s.tick(); // Spawn phase: the Tesla materialises, deploying and Up.
    let tesla = find_live(&s, Team::Blue, "Tesla")[0].id;
    let deploy = card_stat(&s, "Tesla").deploy_time_ms;
    let load = card_stat(&s, "Knight").load_time_ms;
    let hit_speed = card_stat(&s, "Knight").hit_speed_ms;
    assert!(deploy > 0 && s.entity(tesla).unwrap().deploying);
    assert_eq!(hide_of(&s, tesla).0, HideState::Up, "a deploying Tesla is Up (targetable) until its deploy time ends");
    // Deploy ends in the Upkeep of tick index ceil(DeployTime / TICK_MS) (the spawn
    // tick's Upkeep ran before the Spawn phase). A windup started in tick index W
    // fires in tick index W + ceil(windup / TICK_MS) - 1 -- the windup being HitSpeed -
    // LoadTime under the shipped cycle (combat.ATTACK_CYCLE = progress_credit) and
    // LoadTime under the old one -- so a Knight placed at tick index
    // `end - ticks_of(windup) + 1` (>= 1: the data guard) is still winding up when
    // the deploy ends.
    let end = ticks_of(deploy);
    let windup = match s.config().calib.attack_cycle {
        royalesim::state::AttackCycle::ProgressCredit => hit_speed - load,
        royalesim::state::AttackCycle::WindupLoadTime => load,
    };
    let windup_ticks = ticks_of(windup);
    assert!(windup > 0 && windup_ticks >= 2 && end > windup_ticks, "data: windup {windup} / DeployTime {deploy} cannot stage a windup across the deploy end");
    let place = end - windup_ticks + 1;
    while s.tick_count() < place {
        s.tick();
    }
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).unwrap();
    for _ in place..end {
        s.tick();
        let k = s.entity(knight).unwrap();
        assert_eq!(k.target, Some(tesla), "the Knight did not lock on the deploying Tesla");
        assert_eq!(k.attack_phase, AttackPhase::Windup, "post-tick {}: the Knight is not winding up on the deploying Tesla", s.tick_count());
    }
    let k = s.entity(knight).unwrap();
    assert!(k.target_locked && k.attack_phase == AttackPhase::Windup, "vacuous: no locked windup at deploy end ({:?}, locked {})", k.attack_phase, k.target_locked);
    (s, tesla, knight)
}

/// The rising-phase arm's mid-swing scene: the Knight drops the Tesla the tick it goes under and takes it again when it is
/// up.
fn knight_mid_swing_on_a_deploying_tesla(law: RiseLaw) {
    let (mut s, tesla, knight) = knight_windup_on_a_deploying_tesla(law);
    let hp_before = s.entity(tesla).unwrap().hp;
    s.tick();
    let e = s.entity(tesla).unwrap();
    assert!(!e.deploying, "post-tick {}: the deploy timer should have ended", s.tick_count());
    assert_eq!(e.hide_state, HideState::Rising, "under at deploy end and, with the Knight in sight, rising in the same Target phase");
    let k = s.entity(knight).unwrap();
    assert_ne!(k.target, Some(tesla), "the Knight kept a building that went under");
    assert_eq!(k.attack_phase, AttackPhase::Idle, "the cancelled windup should be Idle");
    assert!(!k.target_locked, "the lock survived the building going under");
    // Not equal: the Tesla's deploy ended last tick, so the lifetime drain has started
    // (lifetime.HP_DECAY). One tick of drain, never a Knight's hit.
    let drain = s.lifetime_drain(tesla);
    assert!(hp_before - e.hp <= (drain + 99) / 100, "the cancelled swing landed ({} lost)", hp_before - e.hp);
    let hp_before = e.hp;
    // Rising: not targetable; up after the rise (UpTimeMs under engine_rising_phase, the one
    // surfacing tick under client16402_surface_attacking); then the Knight has it again and
    // lands hits on it -- the building takes damage when it is up.
    let rise = rise_ticks(&s);
    for _ in 1..rise {
        s.tick();
        assert_ne!(s.entity(knight).unwrap().target, Some(tesla));
    }
    s.tick();
    assert_eq!(hide_of(&s, tesla).0, HideState::Up);
    assert_eq!(s.entity(knight).unwrap().target, Some(tesla), "the Knight did not re-acquire the Tesla when it came up");
    // Past the drain: a Knight's hit, not one more tick of LifeTime.
    let hit = run_until(&mut s, 60, |s| hp_before - s.entity(tesla).unwrap().hp > 60 * (drain + 99) / 100);
    assert!(hit < 60, "the Knight never landed a hit on the up Tesla");
}

// ---------------------------------------------------------------------------
// (7) mirror

#[test]
fn a_two_seat_hide_scene_is_its_own_mirror_every_tick() {
    // Each seat: a Tesla beside its own-left lane and an enemy Knight coming down
    // that lane's bridge, exactly the approach scene rotated 180 degrees for Red.
    // Under `symmetric_config` (the trace-fitted search): the shipped search is the
    // game's absolute-grid one and is not seat-symmetric (tests/common
    // `symmetric_config`; mirror.rs `the_shipped_search_is_absolute_grid_not_seat_symmetric`),
    // so every seat-symmetry gate measures the OTHER systems under this config.
    let mut s = bare(symmetric_config());
    let bridge_x = s.arena().princess_tower_pos(Team::Blue, Lane::Left).x;
    let tesla_b = Vec2::new(bridge_x + 3 * SUBTILE / 2, 12 * SUBTILE);
    let knight_r = Vec2::new(bridge_x, 189 * SUBTILE / 10);
    let (tesla_r, knight_b) = (mirror(&s, tesla_b), mirror(&s, knight_r));
    let ids = s
        .scenario_spawn_batch(&[(Team::Blue, "Tesla", tesla_b, None), (Team::Red, "Knight", knight_r, None), (Team::Red, "Tesla", tesla_r, None), (Team::Blue, "Knight", knight_b, None)])
        .unwrap();
    check_mirror(&s).unwrap();
    let mut seen = [false; 3];
    let mut damaged = false;
    for _ in 0..400 {
        s.tick();
        check_mirror(&s).unwrap_or_else(|e| panic!("{e}\ncensus: {:?}", census(&s)));
        if let Some(e) = s.entity(ids[0]) {
            seen[e.hide_state as usize] = true;
            damaged |= e.hp < e.max_hp;
        }
    }
    assert_eq!(seen, [true, true, true], "the scene must pass through Up, Hidden and Rising (saw [up, hidden, rising] = {seen:?})");
    assert!(damaged, "the Knights never hit the Teslas: the scene is too quiet to certify");
}

// ---------------------------------------------------------------------------
// (8) snapshot mid-rise

#[test]
fn a_snapshot_taken_mid_rise_resumes_hash_for_hash() {
    // A rise timer to be caught mid-way exists under hide.RISE_LAW = engine_rising_phase, run
    // by name. `under_the_shipped_rise_law_a_snapshot_taken_on_the_surfacing_tick_resumes_hash_for_hash`
    // is the shipped arm's case.
    let (mut s, tesla, knight) = approach(with_rise_law(RiseLaw::EngineRisingPhase, config()));
    let h = tesla_hide(&s);
    let full = s.entity(knight).unwrap().hp;
    let n = run_until(&mut s, 400, |s| hide_of(s, tesla).0 == HideState::Rising);
    assert!(n < 400);
    for _ in 0..3 {
        s.tick();
    }
    let (st, ms) = hide_of(&s, tesla);
    assert_eq!(st, HideState::Rising);
    assert!(ms > 0 && ms < h.up_time_ms, "the snapshot must be taken with the rise timer mid-way ({ms})");
    let blob = s.save();
    // The rise timer is in the snapshot (a plant that drops it cannot self-check).
    assert!(String::from_utf8_lossy(&blob).contains("\"hide_ms\""));
    let mut l = BattleState::load(&blob).unwrap_or_else(|e| panic!("load: {e}"));
    assert_eq!(l.state_hash(), s.state_hash());
    assert_eq!(hide_of(&l, tesla), (st, ms));
    for k in 0..150 {
        s.tick();
        l.tick();
        assert_eq!(l.state_hash(), s.state_hash(), "diverged {k} ticks after the load");
    }
    // Vacuity: the resumed battle went on to fire at the Knight.
    assert!(s.entity(knight).map_or(true, |k| k.hp < full), "the Knight was never hit");
}

#[test]
fn under_the_shipped_rise_law_a_snapshot_taken_on_the_surfacing_tick_resumes_hash_for_hash() {
    // client16402_surface_attacking has no rise timer. Its one Rising tick is the surfacing
    // tick, on which the Tesla already holds its target and a running attack cycle, and the
    // next tick must read the rise law from the snapshot to come up with the attack-finish wait.
    let (mut s, tesla, knight) = approach(shipped_rise_law());
    let full = s.entity(knight).unwrap().hp;
    let n = run_until(&mut s, 400, |s| hide_of(s, tesla).0 == HideState::Rising);
    assert!(n < 400);
    assert_eq!(hide_of(&s, tesla), (HideState::Rising, 0), "the surfacing tick has no rise timer");
    let e = s.entity(tesla).unwrap();
    assert_eq!((e.target, e.attack_phase), (Some(knight), AttackPhase::Windup), "vacuous: the snapshot must hold a surfacing Tesla mid-attack");
    let blob = s.save();
    let mut l = BattleState::load(&blob).unwrap_or_else(|e| panic!("load: {e}"));
    assert_eq!(l.config().calib.hide_rise_law, RiseLaw::Client16402SurfaceAttacking, "the snapshot did not carry hide.RISE_LAW");
    assert_eq!(l.state_hash(), s.state_hash());
    assert_eq!(hide_of(&l, tesla), (HideState::Rising, 0));
    for k in 0..150 {
        s.tick();
        l.tick();
        assert_eq!(l.state_hash(), s.state_hash(), "diverged {k} ticks after the load");
    }
    assert!(s.entity(knight).map_or(true, |k| k.hp < full), "the Knight was never hit");
}

// ---------------------------------------------------------------------------
// (9) every candidate moves something

#[test]
fn starts_hidden_false_stands_the_tesla_up_at_deploy_end_and_it_goes_under_after_hide_time() {
    let cfg = with_calib(|c| c.hide_starts_hidden = false);
    let mut s = bare(cfg);
    let h = tesla_hide(&s);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", t(900, 1200), None).unwrap();
    assert_eq!(hide_of(&s, tesla), (HideState::Up, h.hide_time_ms), "false: a setup-spawned Tesla stands up with a full countdown");
    let n = ticks_of(h.hide_time_ms);
    for k in 1..n {
        s.tick();
        assert_eq!(hide_of(&s, tesla), (HideState::Up, h.hide_time_ms - (k as i32) * dt()));
    }
    s.tick();
    assert_eq!(hide_of(&s, tesla), (HideState::Hidden, going_under_ms(&s)), "false: under after ceil(HideTimeMs / TICK_MS) idle ticks");
    // true (shipped): under from the start.
    let mut s = bare(config());
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", t(900, 1200), None).unwrap();
    assert_eq!(hide_of(&s, tesla), (HideState::Hidden, 0));
}

#[test]
fn rise_trigger_separates_sight_from_attack_range_on_a_card_whose_sight_exceeds_its_range() {
    // The shipped Tesla has SightRange == Range, so the two arms agree on it; this
    // probe widens the Tesla's sight IN THE DATA (the loader, not a typed number,
    // turns it into the engine's value) and stands a Knight between the two radii.
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/derived/cards.json")).unwrap();
    let mut doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let tesla = doc["cards"].as_array_mut().unwrap().iter_mut().find(|c| c["name"] == "Tesla").unwrap();
    let range = tesla["range_milli"].as_i64().unwrap();
    tesla["sight_range_milli"] = serde_json::Value::from(range + 2000);
    let db = CardDb::from_json_str(&doc.to_string(), CardSource::DerivedJson).unwrap();
    for (trigger, wakes) in [(RiseTrigger::EnemyInSightRange, true), (RiseTrigger::EnemyInAttackRange, false)] {
        let mut cfg = BattleConfig::with_cards(db.clone());
        cfg.calib.hide_rise_trigger = trigger;
        let mut s = bare(cfg);
        let (sight, reach) = (card_stat(&s, "Tesla").sight_range, card_stat(&s, "Tesla").range);
        assert!(sight > reach);
        let at = t(900, 1200);
        let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).unwrap();
        // Centre distance = range + radius + one tile: outside attack range, inside sight.
        let kr = card_stat(&s, "Knight").collision_radius;
        let knight = s.scenario_spawn_now(Team::Red, "Knight", Vec2::new(at.x - (reach + kr + SUBTILE), at.y), None).unwrap();
        assert!(sees(&s, tesla, knight));
        assert!(s.entity(tesla).unwrap().pos.dist2(s.entity(knight).unwrap().pos) > ((reach + kr) as i64) * ((reach + kr) as i64));
        s.tick();
        let woke = hide_of(&s, tesla).0 == HideState::Rising;
        assert_eq!(woke, wakes, "{trigger:?}: woke = {woke}");
    }
}

#[test]
fn targetable_while_rising_lets_the_knight_lock_on_the_tick_the_rise_begins() {
    // The key acts under hide.RISE_LAW = engine_rising_phase only, run by name.
    for (flag, on_rise_tick) in [(false, false), (true, true)] {
        let cfg = with_rise_law(RiseLaw::EngineRisingPhase, with_calib(|c| c.hide_targetable_while_rising = flag));
        let (mut s, tesla, knight) = approach(cfg);
        let n = run_until(&mut s, 400, |s| hide_of(s, tesla).0 == HideState::Rising);
        assert!(n < 400);
        assert_eq!(s.entity(knight).unwrap().target == Some(tesla), on_rise_tick, "TARGETABLE_WHILE_RISING = {flag}");
    }
}

#[test]
fn under_the_shipped_rise_law_targetable_while_rising_moves_nothing_and_the_knight_locks_on_the_tick_after_the_surfacing() {
    // client16402_surface_attacking: no enemy may target the Tesla on its surfacing tick,
    // whatever hide.TARGETABLE_WHILE_RISING says (target.rs `hidden_from_targeting`), and it is
    // Up the tick after. Measured on client 15.535.29 (surfaces 240, the Knight locks on 241)
    // and on the 16.402 corpus (674 then 675, 1980 then 1981). So both values of the key run
    // the same battle under the shipped rise law.
    let mut runs = Vec::new();
    for flag in [false, true] {
        let mut cfg = shipped_rise_law();
        cfg.calib.hide_targetable_while_rising = flag;
        let (mut s, tesla, knight) = approach(cfg);
        let n = run_until(&mut s, 400, |s| hide_of(s, tesla).0 == HideState::Rising);
        assert!(n < 400);
        assert_ne!(s.entity(knight).unwrap().target, Some(tesla), "TARGETABLE_WHILE_RISING = {flag}: the Knight locked on the surfacing tick");
        s.tick();
        assert_eq!(hide_of(&s, tesla).0, HideState::Up, "TARGETABLE_WHILE_RISING = {flag}: not up the tick after the surfacing");
        assert_eq!(s.entity(knight).unwrap().target, Some(tesla), "TARGETABLE_WHILE_RISING = {flag}: the Knight did not lock on the tick after the surfacing");
        let mut hashes = vec![s.state_hash()];
        for _ in 0..100 {
            s.tick();
            hashes.push(s.state_hash());
        }
        runs.push(hashes);
    }
    assert_eq!(runs[0], runs[1], "hide.TARGETABLE_WHILE_RISING moved the battle under the shipped rise law");
}

#[test]
fn hidden_immune_false_lets_a_fireball_hit_a_hidden_tesla() {
    let cfg = with_calib(|c| c.hide_hidden_immune = false);
    let mut s = bare(cfg);
    let at = t(900, 1200);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).unwrap();
    let (s, control, damage) = fireball_on(s, at);
    assert_eq!(hide_of(&s, tesla).0, HideState::Hidden, "the false arm changes damage, not targeting");
    assert_eq!(control.entity(tesla).unwrap().hp - s.entity(tesla).unwrap().hp, damage, "HIDDEN_IMMUNE_TO_DAMAGE = false: the hit must land");
}

#[test]
fn hide_delay_time_since_last_shot_counts_from_the_shot_not_from_the_kill() {
    // Same scene, same kill 5 ticks after the first shot lands. idle_time_without_target:
    // under ceil(HideTimeMs / TICK_MS) tick calls after the kill. time_since_last_shot:
    // under on the first Target phase MORE than HideTimeMs after the shot, which is
    // earlier by the 5 ticks the Knight outlived the shot. HideTimeMs is the idle wait of
    // hide.RISE_LAW = engine_rising_phase, run by name.
    hide_delay_meanings_after_a_kill(RiseLaw::EngineRisingPhase);
}

#[test]
fn under_the_shipped_rise_law_hide_delay_time_since_last_shot_still_counts_hide_time_from_the_shot() {
    // client16402_surface_attacking: the idle arm waits the attack-finish wait (6 ticks, as
    // measured on the 16.402 corpus), while time_since_last_shot still counts HideTimeMs from
    // the shot (state.rs `hide_wait_ms`: only the idle meaning is measured). So under the
    // shipped rise law the time_since_last_shot arm goes under LATER than the idle arm.
    assert_eq!(config().calib.hide_rise_law, RiseLaw::Client16402SurfaceAttacking, "the shipped hide.RISE_LAW this test pins");
    hide_delay_meanings_after_a_kill(RiseLaw::Client16402SurfaceAttacking);
}

/// Both hide.HIDE_DELAY_MEANING arms under one rise law: the kill 5 ticks after the first shot,
/// then the tick calls to Hidden. idle_time_without_target: the up wait (`up_wait_ms`).
/// time_since_last_shot: HideTimeMs after the shot, strict, under either rise law.
///
/// WHILE THE KNIGHT LIVES the two arms part on the data alone (the ledger's "LIMITS
/// OF THE time_since_last_shot ARM"): a Tesla whose HitSpeed <= HideTimeMs (2018:
/// 800 / 800) keeps firing every HitSpeed under both; one whose HitSpeed exceeds it
/// (15.535: 1100 / 800) goes under between two shots with its target in range under
/// time_since_last_shot -- the arm cannot be the live rule as written on that row,
/// and this test pins that it does exactly what the ledger says rather than hiding
/// the difference. Plants: none (a ledger-limit record).
fn hide_delay_meanings_after_a_kill(law: RiseLaw) {
    let mut got = Vec::new();
    let (hit_speed, hide_ms) = { let s = bare(config()); (card_stat(&s, "Tesla").hit_speed_ms, tesla_hide(&s).hide_time_ms) };
    for meaning in [HideDelayMeaning::IdleTimeWithoutTarget, HideDelayMeaning::TimeSinceLastShot] {
        let cfg = with_rise_law(law, with_calib(|c| c.hide_delay_meaning = meaning));
        let (mut s, tesla, knight, _) = approach_until_first_shot(cfg);
        // What the Tesla does between two shots with the Knight alive.
        let mut probe = s.clone();
        let hp1 = probe.entity(knight).unwrap().hp;
        let mut went_under = false;
        let second = run_until(&mut probe, 100, |s| {
            went_under |= hide_of(s, tesla).0 != HideState::Up;
            s.entity(knight).unwrap().hp < hp1
        });
        if meaning == HideDelayMeaning::IdleTimeWithoutTarget || hit_speed <= hide_ms {
            assert_eq!(second, ticks_of(hit_speed), "{meaning:?}: the second shot is one HitSpeed after the first");
            assert!(!went_under, "{meaning:?}: the Tesla went under with its target in range");
        } else {
            assert!(went_under && second > ticks_of(hit_speed), "{meaning:?} on a HitSpeed {hit_speed} > HideTimeMs {hide_ms} row: the ledger's limit (under between shots) did not show ({second} ticks, under {went_under})");
        }
        // The kill, 5 ticks after the first shot, the Tesla still Up under both arms.
        for _ in 0..5 {
            s.tick();
        }
        assert_eq!(hide_of(&s, tesla).0, HideState::Up, "{meaning:?}: 5 ticks after its shot the Tesla is up");
        assert!(s.debug_set_hp(knight, 0));
        let k = run_until(&mut s, 100, |s| hide_of(s, tesla).0 == HideState::Hidden);
        got.push((meaning, k));
    }
    let n = ticks_of(hide_ms) as i64;
    assert!(n > 5, "scene: HideTimeMs must exceed the 5 ticks the Knight outlives the shot");
    // Under the shipped rise law the kill's tick counts as one with a target: one tick call more
    // (`losing_its_target_sends_it_under_after_its_up_wait`).
    let idle = ticks_of(up_wait_ms(&bare(with_rise_law(law, config())))) as i64 + i64::from(law == RiseLaw::Client16402SurfaceAttacking);
    assert_eq!(got[0].1 as i64, idle, "idle_time_without_target under {law:?}: {idle} tick calls after the kill");
    // time_since_last_shot: HideTimeMs after the shot is n ticks; the strict "more
    // than" adds one; the 5 ticks the Knight outlived the shot come off.
    assert_eq!(got[1].1 as i64, n + 1 - 5, "time_since_last_shot under {law:?}: {:?}", got);
    assert_ne!(got[0].1, got[1].1);
}

#[test]
fn hidden_occludes_path_false_is_refused_at_load() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/calibration.json")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["hide"]["HIDDEN_OCCLUDES_PATH"]["value"], serde_json::Value::Bool(true));
    v["hide"]["HIDDEN_OCCLUDES_PATH"]["value"] = serde_json::Value::Bool(false);
    let err = Calib::from_json(&v.to_string()).expect_err("the unimplemented arm loaded");
    assert!(err.contains("HIDDEN_OCCLUDES_PATH"), "{err}");
    // And an unknown name for an enum key is refused, never mapped to another arm.
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["hide"]["RISE_TRIGGER"]["value"] = serde_json::Value::from("enemy_anywhere");
    assert!(Calib::from_json(&v.to_string()).is_err());
}

#[test]
fn a_hidden_footprint_still_refuses_a_deploy_on_it() {
    // hide.HIDDEN_OCCLUDES_PATH = true: the footprint of a hidden Tesla is a
    // building footprint like any other for deploys (the path grid shares the rule).
    // The tap is the Tesla's exact centre, a tile corner: placement.TAP_SNAP's old arm, none (the shipped tile-centre
    // snap takes it to a tile centre 707 off the Tesla's centre, outside its footprint).
    let mut cfg = scripted_config(); // decks dealt, so Blue has a hand
    cfg.calib.placement_tap_snap = TapSnap::None;
    // An own building's footprint REFUSES the tap under placement.TROOP_BUILDING_TAPS's old arm, not_relocated, by name:
    // the shipped as_tower_tap moves a tap on an own building's box off it (measured; tests/own_building_taps.rs), so
    // no footprint refusal would be reachable here.
    cfg.calib.placement_troop_building_taps = royalesim::state::TroopBuildingTaps::NotRelocated;
    let mut s = bare(cfg);
    past_deploy_lockout(&mut s); // or every check_deploy below answers TooEarly
    let at = t(900, 1200);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).unwrap();
    assert_eq!(hide_of(&s, tesla).0, HideState::Hidden);
    let hand: Vec<String> = s.hand(Team::Blue).iter().map(|c| c.to_string()).collect();
    let troop = hand.iter().find(|c| card_stat(&s, c).kind == royalesim::card::CardKind::Troop).expect("a troop in Blue's opening hand");
    assert!(matches!(s.check_deploy(Team::Blue, troop, at), Err(DeployError::Occupied)), "{troop}: {:?}", s.check_deploy(Team::Blue, troop, at));
    let beside = Vec2::new(at.x - 3 * SUBTILE, at.y);
    assert!(s.check_deploy(Team::Blue, troop, beside).is_ok(), "{troop} beside the Tesla: {:?}", s.check_deploy(Team::Blue, troop, beside));
}

// ---------------------------------------------------------------------------
// data gate

#[test]
fn the_loader_refuses_a_partial_hide_block_and_reads_teslas_whole() {
    let s = bare(config());
    let h = tesla_hide(&s);
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/derived/cards.json")).unwrap();
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let raw = doc["cards"].as_array().unwrap().iter().find(|c| c["name"] == "Tesla").unwrap();
    assert_eq!(raw["hides_when_not_attacking"], serde_json::Value::Bool(true));
    assert_eq!(h.hide_time_ms as i64, raw["hide_time_ms"].as_i64().unwrap());
    assert_eq!(h.up_time_ms as i64, raw["up_time_ms"].as_i64().unwrap());
    assert!(
        s.cards().cards.iter().filter(|c| c.hide.is_some()).all(|c| c.name == "Tesla" || c.name == "Tesla_EV1"),
        "only Tesla and its evolved form hide in the 2018 data"
    );
    // A broken block REJECTS the card with a reason (CardDb::rejected, the loader's
    // per-card refusal path); it never loads as a plain building.
    for (field, value) in [("hide_time_ms", serde_json::Value::Null), ("up_time_ms", serde_json::Value::Null), ("hides_when_not_attacking", serde_json::Value::Bool(false))] {
        let mut d = doc.clone();
        d["cards"].as_array_mut().unwrap().iter_mut().find(|c| c["name"] == "Tesla").unwrap()[field] = value;
        let db = CardDb::from_json_str(&d.to_string(), CardSource::DerivedJson).unwrap();
        assert!(db.index("Tesla").is_none(), "{field}: Tesla with a partial hide block loaded as a card");
        let (_, why) = db.rejected.iter().find(|(n, _)| n == "Tesla").unwrap_or_else(|| panic!("{field}: Tesla neither loaded nor rejected"));
        assert!(why.contains("hide"), "{field}: rejected for the wrong reason: {why}");
    }
}

#[test]
fn under_the_rising_phase_arm_a_knight_targets_a_rising_tesla_before_it_is_up() {
    // hide.TARGETABLE_WHILE_RISING = true, MEASURED on client 15.535.29: the Tesla surfaces
    // on 240 and the Knight locks on at 241. Under hide.RISE_LAW = engine_rising_phase, run
    // here by name, that lock falls inside the engine's UpTimeMs rise, and the engine locks on
    // the rise tick itself, one tick earlier (the key's `open` field). So this asserts only
    // that the lock lands WHILE the Tesla is rising, and not the tick. The shipped rise law has
    // no such rise and settles the tick: see
    // `under_the_shipped_rise_law_targetable_while_rising_moves_nothing_and_the_knight_locks_on_the_tick_after_the_surfacing`.
    let cfg = with_rise_law(RiseLaw::EngineRisingPhase, config());
    assert!(cfg.calib.hide_targetable_while_rising, "the shipped TARGETABLE_WHILE_RISING this test pins");
    let (mut s, tesla, knight) = approach(cfg);
    for _ in 0..400 {
        s.tick();
        let state = s.entity(tesla).expect("the Tesla lives through the scene").hide_state;
        if s.entity(knight).and_then(|k| k.target) == Some(tesla) {
            assert_eq!(state, HideState::Rising, "the Knight first targeted the Tesla only once it was {state:?}; the measured law has it locked on during the rise");
            return;
        }
    }
    panic!("the Knight never targeted the Tesla in 400 ticks; the scene measures nothing");
}

/// A Blue Tesla up on a Red Knight beside it, the red holder `card` held 7000 below it (it takes the Tesla, its nearest
/// building, and is out of the Tesla's wake reach), the Knight killed, under hide.HELD_THROUGH_HIDE = `arm`: per tick after
/// the kill, (the Tesla under, the holder's target is the Tesla).
fn holder_on_a_hiding_tesla(arm: HeldThroughHide, card: &str) -> Vec<(bool, bool)> {
    let mut s = bare(with_calib(|c| c.hide_held_through = arm));
    let at = Vec2::new(9 * SUBTILE, 12 * SUBTILE);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).expect("the Tesla");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", Vec2::new(9 * SUBTILE, 14 * SUBTILE), None).expect("the Knight");
    let giant_at = Vec2::new(9 * SUBTILE, 19 * SUBTILE);
    let giant = s.scenario_spawn_now(Team::Red, card, giant_at, None).expect("the holder");
    for _ in 0..40 {
        assert!(s.debug_set_pos(giant, giant_at));
        s.tick();
    }
    assert_eq!(hide_of(&s, tesla).0, HideState::Up, "precondition: the Tesla is up on the Knight");
    assert_eq!(s.entity(giant).expect("the Giant").target, Some(tesla), "precondition: the Giant holds the Tesla");
    assert!(s.debug_set_hp(knight, 0));
    (0..30)
        .map(|_| {
            assert!(s.debug_set_pos(giant, giant_at));
            s.tick();
            (hide_of(&s, tesla).0 == HideState::Hidden, s.entity(giant).expect("the Giant").target == Some(tesla))
        })
        .collect()
}

/// A Tesla going under is seen (target.rs `seen_going_under`; tests/hide_seen_going_under.rs): under every
/// hide.HELD_THROUGH_HIDE arm the Giant (a melee walker) and the Royal Giant held 7000 below it (its keep reach 5000 + 25 +
/// its radius and the Tesla's, 6275, short of it) keep it on every tick it goes under (its first 16 ticks under; fully
/// under, no holder keeps it: tests/hide_counter.rs). Before parity r103 the key decided it: under dropped the Giant let it
/// go on its first tick under, under client16402_kept the Royal Giant. Plant: going_under_unseen.
#[test]
fn under_every_held_through_hide_arm_a_holder_keeps_a_tesla_going_under() {
    for arm in [HeldThroughHide::Dropped, HeldThroughHide::Client16402Kept, HeldThroughHide::Client16635BuildingsOnlyKept] {
        for card in ["Giant", "RoyalGiant"] {
            let rows = holder_on_a_hiding_tesla(arm, card);
            assert!(rows.iter().any(|r| r.0), "{arm:?}, {card}: precondition: the Tesla went under: {rows:?}");
            assert!(rows.iter().filter(|r| r.0).take(16).all(|r| r.1), "{arm:?}: the {card} let the Tesla go while it went under: {rows:?}");
        }
    }
}

/// `holder_on_a_hiding_tesla`'s scene under hide.RISE_LAW = engine_rising_phase and hide.TARGETABLE_WHILE_RISING = false,
/// by name: the rise hide.HELD_THROUGH_HIDE = `arm` is still read on (under the shipped rise law a Tesla is hidden only
/// fully under, which no holder keeps). The Knight killed, the Tesla left under for 5 ticks, a second red Knight then put
/// down beside it: per tick from that Knight's put-down, (the Tesla rising, the holder's target is the Tesla).
fn holder_on_a_rising_tesla(arm: HeldThroughHide, card: &str) -> Vec<(bool, bool)> {
    let mut cfg = with_rise_law(RiseLaw::EngineRisingPhase, with_calib(|c| c.hide_held_through = arm));
    cfg.calib.hide_targetable_while_rising = false;
    let mut s = bare(cfg);
    let at = Vec2::new(9 * SUBTILE, 12 * SUBTILE);
    let knight_at = Vec2::new(9 * SUBTILE, 14 * SUBTILE);
    let tesla = s.scenario_spawn_now(Team::Blue, "Tesla", at, None).expect("the Tesla");
    let knight = s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("the Knight");
    // The holder is put down once the Tesla is up (its rise is UpTimeMs long), and takes it at once.
    for _ in 0..ticks_of(tesla_hide(&s).up_time_ms) + 8 {
        s.tick();
    }
    let holder_at = Vec2::new(9 * SUBTILE, 19 * SUBTILE);
    let holder = s.scenario_spawn_now(Team::Red, card, holder_at, None).expect("the holder");
    for _ in 0..15 {
        assert!(s.debug_set_pos(holder, holder_at));
        s.tick();
    }
    assert_eq!(hide_of(&s, tesla).0, HideState::Up, "precondition: the Tesla is up on the Knight");
    assert_eq!(s.entity(holder).expect("the holder").target, Some(tesla), "precondition: the holder holds the Tesla");
    assert!(s.debug_set_hp(knight, 0));
    let mut under = 0;
    for _ in 0..60 {
        assert!(s.debug_set_pos(holder, holder_at));
        s.tick();
        if hide_of(&s, tesla).0 == HideState::Hidden {
            under += 1;
            if under == 5 {
                break;
            }
        }
    }
    assert_eq!(under, 5, "the scene drifted: the Tesla was not under for 5 ticks");
    s.scenario_spawn_now(Team::Red, "Knight", knight_at, None).expect("the second Knight");
    (0..30)
        .map(|_| {
            assert!(s.debug_set_pos(holder, holder_at));
            s.tick();
            (hide_of(&s, tesla).0 == HideState::Rising, s.entity(holder).expect("the holder").target == Some(tesla))
        })
        .collect()
}

/// hide.HELD_THROUGH_HIDE = client16402_kept (client 16.402, parity's r67 census of the ob6 live set: 16 of 21 holders kept
/// it, buildings-only walkers 7 of 9), on the rising-phase arm's rise: the Giant keeps a Tesla rising from part-way down on
/// every tick of its rise; under dropped (the vacuity check) it lets it go. Plant: held_tesla_dropped.
#[test]
fn under_the_rising_phase_arm_client16402_kept_a_giant_keeps_a_tesla_rising_from_part_way_down() {
    let kept = holder_on_a_rising_tesla(HeldThroughHide::Client16402Kept, "Giant");
    assert!(kept.iter().any(|r| r.0), "precondition: the Tesla rose: {kept:?}");
    assert!(kept.iter().filter(|r| r.0).all(|r| r.1), "client16402_kept: the Giant let the rising Tesla go: {kept:?}");
    let dropped = holder_on_a_rising_tesla(HeldThroughHide::Dropped, "Giant");
    assert!(dropped.iter().any(|r| r.0 && !r.1), "dropped (the vacuity check): the Giant kept it: {dropped:?}");
}

/// hide.HELD_THROUGH_HIDE = client16635_buildings_only_kept (client 16.635, parity r98, the oracle's il-mg-16635 set: 95de05e8
/// t500, a Minion Giant 7673 off kept a Tesla all 15 hidden frames), on the rising-phase arm's rise: the Royal Giant held
/// 7000 below the Tesla (past its keep reach, 6275) keeps it on every tick of its rise from part-way down; under
/// client16402_kept (the vacuity check) it lets it go; the Giant keeps it under both. Plant:
/// bonly_shooter_drops_hidden_tesla.
#[test]
fn under_the_rising_phase_arm_client16635_buildings_only_kept_a_royal_giant_keeps_a_tesla_rising_from_part_way_down() {
    let new = holder_on_a_rising_tesla(HeldThroughHide::Client16635BuildingsOnlyKept, "RoyalGiant");
    assert!(new.iter().any(|r| r.0), "precondition: the Tesla rose: {new:?}");
    assert!(new.iter().filter(|r| r.0).all(|r| r.1), "client16635_buildings_only_kept: the Royal Giant let the rising Tesla go: {new:?}");
    let old = holder_on_a_rising_tesla(HeldThroughHide::Client16402Kept, "RoyalGiant");
    assert!(old.iter().any(|r| r.0 && !r.1), "client16402_kept (the vacuity check): the Royal Giant kept it: {old:?}");
    for arm in [HeldThroughHide::Client16402Kept, HeldThroughHide::Client16635BuildingsOnlyKept] {
        let g = holder_on_a_rising_tesla(arm, "Giant");
        assert!(g.iter().filter(|r| r.0).all(|r| r.1), "{arm:?}: the Giant keeps it: {g:?}");
    }
}

/// The ticks from a Red Zap's cast on `tesla` (up) to its damage: the first post-tick on which a zapped copy's hitpoints part
/// from the control's.
fn zap_delay(s: &BattleState, tesla: EntityId) -> u32 {
    let (mut z, mut c) = (s.clone(), s.clone());
    let at = z.entity(tesla).expect("the Tesla").pos;
    z.spawn_unit(Team::Red, "Zap", at, None).expect("the Zap");
    for d in 1..=20 {
        z.tick();
        c.tick();
        if z.entity(tesla).expect("the Tesla").hp != c.entity(tesla).expect("the Tesla").hp {
            return d;
        }
    }
    panic!("the scene drifted: the Zap never hurt the up Tesla");
}

/// Under hide.HIDING_DAMAGE_WINDOW = `arm` (the shipped rise law): the approach scene to its first shot, the Knight killed,
/// run to the post-tick H on which the Tesla is first Hidden; then for each `j`, a Red Zap cast on the Tesla j ticks on (its
/// damage on post-tick H + j + d, d the Zap's delay measured on the up Tesla): whether it took the Zap against a control.
fn zapped_going_under(arm: HidingDamageWindow, js: &[u32]) -> (u32, Vec<bool>) {
    let mut cfg = shipped_rise_law();
    cfg.calib.hide_hiding_damage_window = arm;
    let (mut s, tesla, knight, _) = approach_until_first_shot(cfg);
    let d = zap_delay(&s, tesla);
    assert!(s.debug_set_hp(knight, 0));
    let n = run_until(&mut s, 60, |s| hide_of(s, tesla).0 == HideState::Hidden);
    assert!(n < 60, "the scene drifted: the Tesla never went under");
    let took = js
        .iter()
        .map(|&j| {
            let mut z = s.clone();
            for _ in 0..j {
                z.tick();
            }
            let mut c = z.clone();
            let at = z.entity(tesla).expect("the Tesla").pos;
            z.spawn_unit(Team::Red, "Zap", at, None).expect("the Zap");
            for _ in 0..d + 2 {
                z.tick();
                c.tick();
            }
            z.entity(tesla).expect("the Tesla").hp < c.entity(tesla).expect("the Tesla").hp
        })
        .collect();
    (d, took)
}

/// hide.HIDING_DAMAGE_WINDOW = client16402_hide_time (client 16.402, parity r75, live13: 31 of 31 hits on a hiding Tesla at
/// H .. H + 16, none later; the engine dropped 4 of 4): a Zap landing on H + 16 or earlier is taken, one on H + 17 is not;
/// under shut_at_hide (the vacuity check) none is. Plant: hiding_window_shut.
#[test]
fn under_client16402_hide_time_a_tesla_going_under_takes_hits_through_hide_plus_16() {
    let js: Vec<u32> = (0..=17).collect();
    let (d, new) = zapped_going_under(HidingDamageWindow::Client16402HideTime, &js);
    assert!(d <= 16, "the scene drifted: the Zap's delay {d}");
    for (&j, &took) in js.iter().zip(&new) {
        assert_eq!(took, j + d <= 16, "client16402_hide_time: a Zap landing on H + {} (taken {took})", j + d);
    }
    let (_, old) = zapped_going_under(HidingDamageWindow::ShutAtHide, &js);
    assert!(old.iter().all(|t| !t), "shut_at_hide: a Zap on the hidden Tesla was taken {old:?}");
}

/// Since parity r98 for clients 16.402 and 16.635 (client16402_kept before it; client 15.535.29 keeps dropped).
#[test]
fn the_shipped_arm_is_client16635_buildings_only_kept() {
    assert_eq!(
        royalesim::state::Calib::shipped().hide_held_through,
        royalesim::state::HeldThroughHide::Client16635BuildingsOnlyKept
    );
    assert_eq!(config().calib.hide_held_through, royalesim::state::HeldThroughHide::Client16635BuildingsOnlyKept);
}
