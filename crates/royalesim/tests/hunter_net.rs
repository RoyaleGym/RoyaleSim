//! THE EVO HUNTER'S NET PUTS A FLYER ON THE GROUND (tools/extract_cards.py `net_block`; card.rs `NetDef::ground`,
//! `GroundDef::window_ms`; combat.rs `step_projectiles` and `Projectile::ground_ms`; entity.rs `grounded_ms`, `in_air`),
//! at level 11, on the 16.635 table and both 17.456 tables.
//!
//! THE CLIENT'S ROWS, on all three (characters/hunter_ev1.toml): the net's hit runs `[ACTION.Hunter_EV1_air_to_ground]`, an
//! ActionAirToGround with TotalDuration 3000 and TransitionDuration 200, so a netted flyer is a ground unit for
//! spells.AIR_TO_GROUND_WINDOW's reading of those two columns, the one a Vines catch's window is read by. The ticks
//! below are measured on client 17.456 (2026-12-16, a net on a Lava Hound that lives through it).
//!
//! WHEN THE WINDOW ENDS (spells.AIR_TO_GROUND_WINDOW = total_less_transition_plus_run, shipped since RoyaleSim 0.1.72;
//! state.rs `GROUND_RUN_END_UPDATES`): the action climbs back for its TransitionDuration inside its TotalDuration, so the
//! hold is over TotalDuration less one transition after it began, and the run's three updates later the flier is in the air
//! again: 3000 - 200 + 3 x 50 = 2950 ms, 59 ticks. The client (17.456) and the reference engine's run on the 16.635 tables, on a flier
//! that lives through it: the Knight, which attacks ground only, keeps it to L + 59 and lets it go on L + 60, and its height
//! is 0 to L + 59 and the first step of the climb on L + 60. The older reading, total_plus_both_transitions (3000 + 2 x 200
//! = 3400 ms, RoyaleSim 0.1.69 to 0.1.71), let it go on L + 69, nine ticks late, past the snare's own 3000 ms. The two
//! readings give a Vines catch the same 2100 ms, which is the one end measured on the client (tests/vines.rs (6)).
//!
//! WHEN THE WINDOW TAKES HOLD (combat.NET_GROUND_ONSET = client16635_after_transition, shipped since RoyaleSim 0.1.72;
//! state.rs `net_ground_onset_ms`, entity.rs `ground_onset_ms`, `body_in_air`): the TransitionDuration is the flier's
//! descent, so it is no ground unit on the landing tick L. The descent runs out on L + 4; the run turns to its hold on
//! L + 5; its first held update, on L + 6, stands the flier at height 0, where the ground bodies meet it, and raises its
//! ground tag, which targeting reads from L + 7. The client's ticks (17.456) and the reference engine's; a
//! Vines catch, the same action with a 50 ms transition, meets ground bodies on the catch + 3 in it and in both recorded
//! 16.635 battles that show one. The recorded 16.635 battle with a net on a flier: a Minion Giant netted 349 from the Evo
//! Hunter was pushed by no one and kept by no ground-only attacker on the landing tick and the next (it died on the one
//! after). The window's end is not this key's.
//!
//! THE GUARD ON ITS HIT (calibration combat.NET_HIT_DODGING, a hypothesis: no capture shows it). The 17.456 rows put
//! `ExecuteIfTrue = '!is_dodging_damage'` on the hit's group, on the ActionSelect that picks the snare, on each of the
//! three snare spawns and on the ActionAirToGround itself; 16.635 and 16.402 guard the group alone with the same string;
//! 15.535.29 guards it with `!DASHING`, which the engine has never read and which its extractor writes no key for. So a
//! unit in a dash's flight takes neither the snare nor the window on the three tables that carry the gate, and the
//! 15.535.29 net stays unguarded. DASHING is the state parry.STUN_GATE_DASHING reads (`BattleState::is_dodging`): an
//! ordinary dash's Dashing state, or a dash chain's Dash phase.
//!
//! WHAT IS PINNED, each an exact client figure:
//!   1. the tables that follow the data load the window from their rows (TotalDuration 3000, TransitionDuration 200) and
//!      the guard; the frozen 15.535.29 table carries no TransitionDuration, so it reads 0 and its window is 3000 ms, its
//!      own row's TotalDuration alone (50 ms past what its row's own 200 would give: a stated gap, not a silent drop), and
//!      no guard (its rows say `!DASHING`); the frozen 16.402 install table carries the guard its rows name and no
//!      transition;
//!   2. a netted Baby Dragon carries `grounded_ms` 2950 on the landing tick L, for exactly 59 ticks (2950 / 50); its descent
//!      reads 300, 250, 200, 150, 100, 50 and 0 on L and the six ticks after it; status bit 9 is set from L + 6 (what the
//!      next targeting reads) to the window's last tick, L + 58, and on no other tick; its `flying` flag never changes;
//!   3. a blue Knight, which attacks ground only, holds the netted Dragon as his target from L + 7 to L + 59 and on no other
//!      tick; a blue Knight held 300 beside the Dragon moves it on every tick from L + 6 to L + 59 and not on L + 60, where
//!      the snare still holds it;
//!   4. a netted Knight, already on the ground, gets no window at all;
//!   5. the window is state: a save edited only in the netted flier's window fails the load's hash self-check, and an
//!      unedited save resumes the battle hash for hash to the window's end;
//!   6. the older arms of spells.AIR_TO_GROUND_WINDOW, the vacuity check: under total_plus_both_transitions the same net
//!      opens 3400 ms and the Knight keeps the Dragon to L + 68, under total_duration 3000 ms and L + 60; the ledger ships
//!      total_less_transition_plus_run;
//!   7. a net landing on a Golden Knight in its dash chain's flight takes nothing -- no snare on him and no window on the
//!      Dragon behind him -- while the same scene with him standing takes both, and the 15.535.29 net, which carries no
//!      guard, snares him in his flight;
//!   8. under combat.NET_GROUND_ONSET = landing_tick (0.1.69 to 0.1.71, the vacuity check) the same net grounds the Dragon
//!      on L: no descent, bit 9 from L to L + 58, the Knight on it from L + 1, the body beside it moving it on L + 1; the
//!      nets of the two older tables (15.535.29 and the 16.402 install table) carry no TransitionDuration, so under the
//!      shipped arm they ground their flier on L too, for 3000 ms under every arm of the window; the ledger ships
//!      client16635_after_transition.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! hunter_net`):
//!   * `net_ground_window_dropped` (combat.rs `step_projectiles`) -> (2), (3), (5), (6) and (8) red, (1) and (4) green.
//!   * `net_guard_unread` (combat.rs `step_projectiles`) -> (7) red, the rest green.
//!   * `net_grounds_on_landing` (state.rs `net_ground_onset_ms`) -> (2), (3), (5) and (6) red, (8) green.
//!   * `net_onset_bare_transition` (card.rs `GroundDef::onset_ms`) -> (2), (3), (5) and (6) red, (8) green.
//!   * `net_body_waits_for_layer` (entity.rs `body_in_air`) -> (3)'s body red, the rest green.
//!   * `hash_skips_ground_onset` (state.rs `hash_state`) -> (5) red, the rest green.
//!   * `ground_end_both_transitions` (card.rs `GroundDef::window_ms`) -> (2), (3)'s body, (5) and (8) red, (6) green, and
//!     tests/vines.rs green: no Vines catch tells the two readings apart.
//!   * `ground_end_bare_hold` (card.rs `GroundDef::window_ms`) -> (2), (3)'s body, (5) and (8) red, and tests/vines.rs (6)
//!     red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{AirToGroundWindow, BattleConfig, BattleState, CardTable, NetGroundOnset, GROUND_RUN_END_UPDATES, NET_GROUND_RUN_UPDATES};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

const AT: (i32, i32) = (4000, 12500);
/// The net's own two columns, as every table that loads the Hunter names them.
const TOTAL_MS: i32 = 3000;
const TRANSITION_MS: i32 = 200;
/// spells.AIR_TO_GROUND_WINDOW = total_less_transition_plus_run over those two: 3000 - 200 + 3 x 50.
const WINDOW_MS: i32 = 2950;
/// total_plus_both_transitions, the reading before RoyaleSim 0.1.72: 3000 + 2 x 200.
const OLD_WINDOW_MS: i32 = 3400;
const TICK_MS: i32 = 50;
/// The window's ticks (59): the last one with any of it left is the landing + WINDOW_TICKS - 1, and the last one whose
/// Target and Move phases read it is the landing + WINDOW_TICKS.
const WINDOW_TICKS: u32 = (WINDOW_MS / TICK_MS) as u32;
/// The ticks after the landing on which the ground bodies first meet the flier (the transition's 4, the turn to the hold
/// and the first held update), and on which targeting first takes it.
const BODY_AFTER: u32 = 6;
const LAYER_AFTER: u32 = 7;
/// The tables that follow the client's data.
const TABLES: [CardTable; 3] = [CardTable::Client160635007Nov03, CardTable::Client172612006, CardTable::Client172612006Dec07];
/// The two older tables, whose nets carry no TransitionDuration.
const OLDER: [CardTable; 2] = [CardTable::Client15535, CardTable::Client160402017Install];

/// Blue's princess towers down, the form put down on AT and held there for 60 ticks (his net's InitialCooldown run): the
/// battle and him, on `table`.
fn battle(table: CardTable) -> (BattleState, EntityId) {
    battle_with(table, |_| {})
}

/// `battle` with `f` laid over the table's config.
fn battle_with(table: CardTable, f: impl FnOnce(&mut BattleConfig)) -> (BattleState, EntityId) {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.calib = calib_for_table(&db);
    f(&mut cfg);
    cfg.decks = [vec!["Hunter".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.spawn_unit(Team::Blue, "Hunter_EV1", n(AT.0, AT.1), None).expect("the Hunter");
    s.tick();
    let h = find_live(&s, Team::Blue, "Hunter_EV1").first().expect("the Hunter").id;
    for _ in 0..60 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)));
        s.tick();
    }
    (s, h)
}

/// `battle_with` with the Golden Knight on Red's deck, so his button is Red's first (`press_ability_button`): the net
/// scene's own board. Red's champion is the one the net is aimed at, and Blue's bait the one his chain goes for.
fn battle_gk(table: CardTable) -> (BattleState, EntityId) {
    let db = CardDb::load_table(table).expect("the table loads");
    let mut cfg = BattleConfig::with_cards(db.clone());
    cfg.calib = calib_for_table(&db);
    // The net's own guard alone: status.DASH_IMMUNE_BUFFS = client16635_every_dasher_unbuffed would also drop its snare on the
    // ticks of immunity left after a dash (tests/dash_immune_buffs.rs).
    cfg.calib.dash_immune_buffs = royalesim::state::DashImmuneBuffs::Client16402GuardChargeUnslowed;
    cfg.decks = [vec!["Hunter".into(), "Knight".into()], vec!["GoldenKnight".into(), "Knight".into()]];
    cfg.forms = [vec![1, 0], vec![0, 0]];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let towers: Vec<_> = s.entities().filter(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower).map(|e| e.id).collect();
    for t in towers {
        assert!(s.debug_set_hp(t, 0));
    }
    s.tick();
    s.spawn_unit(Team::Blue, "Hunter_EV1", n(AT.0, AT.1), None).expect("the Hunter");
    s.tick();
    let h = find_live(&s, Team::Blue, "Hunter_EV1").first().expect("the Hunter").id;
    for _ in 0..60 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)));
        s.tick();
    }
    (s, h)
}

/// The nets in flight now (a no-damage shot of his carrying a buff).
fn nets(s: &BattleState, h: EntityId) -> usize {
    s.projectiles().iter().filter(|p| p.firer == Some(h) && p.damage == 0 && p.buff.is_some()).count()
}

/// The net's ground window as the loader read it, on the table `table` loads: (TotalDuration, TransitionDuration).
fn loaded_window(table: CardTable) -> (i32, i32) {
    let db = CardDb::load_table(table).expect("the table loads");
    let i = db.index("Hunter_EV1").unwrap_or_else(|| panic!("the Evo Hunter: {:?}", db.rejected));
    let net = db.get(i).evo.as_ref().and_then(|e| e.net).expect("the Evo Hunter's net loads");
    (net.ground.total_ms, net.ground.transition_ms)
}

#[test]
fn the_tables_load_the_nets_own_ground_window() {
    for table in TABLES {
        assert_eq!(loaded_window(table), (TOTAL_MS, TRANSITION_MS), "{table:?}: the net's ActionAirToGround");
    }
    // The 15.535.29 and 16.402 tables are frozen as shipped: each carries the TotalDuration its row names and no TransitionDuration,
    // so its window is TotalDuration alone, 50 ms past what its row's own 200 would give, and its net has no descent.
    // Stated here, not dropped in silence.
    for table in OLDER {
        assert_eq!(loaded_window(table), (TOTAL_MS, 0), "{table:?}: the older table's net");
    }
}

/// One netted scene: the ticks from the net's landing on, the victim's window each tick, whether a blue Knight (which
/// attacks ground only) held it as its target, and the victim's `flying` flag on every tick.
struct Netted {
    /// (tick, the victim's grounded_ms) from the landing on.
    window: Vec<(u32, i32)>,
    /// (tick, the victim's descent, `ground_onset_ms`) from the landing on.
    descent: Vec<(u32, i32)>,
    /// The ticks from the landing on after which the victim reads as a ground unit (status bit 9).
    ground: Vec<u32>,
    /// The ticks on which the blue Knight's target was the victim.
    knight_on: Vec<u32>,
    /// The first tick a net was in flight.
    thrown: Option<u32>,
    /// The tick the net was no longer in flight (its landing).
    landed: Option<u32>,
    /// The victim's `flying` flag every tick.
    flying: Vec<bool>,
}

/// A blue Knight (ground only, so its target is a ground unit or nothing) put down first and held until its deploy is
/// over, then a red `victim` 4500 ahead of the Hunter, topped up, 2550 from the Knight; run on for 90 ticks after the net
/// lands. The Knight is ready all the while, so his first tick on the victim is the first on which he may take it.
fn netted(table: CardTable, victim: &str, f: impl FnOnce(&mut BattleConfig)) -> Netted {
    let (mut s, h) = battle_with(table, f);
    let at = n(AT.0, AT.1 + 4500);
    let by = n(AT.0 - 2500, AT.1 + 5000);
    s.spawn_unit(Team::Blue, "Knight", by, None).expect("a blue Knight");
    // A scenario spawn is placed on the next Spawn phase.
    s.tick();
    let knight = find_live(&s, Team::Blue, "Knight").first().expect("the Knight").id;
    for _ in 0..25 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)) && s.debug_set_pos(knight, by));
        s.tick();
    }
    assert_eq!(s.entity(knight).expect("the Knight").deploy_ms, 0, "the scene drifted: the Knight is still deploying");
    let v = s.scenario_spawn_now(Team::Red, victim, at, None).expect("a red victim");
    s.tick();
    let mut out = Netted { window: Vec::new(), descent: Vec::new(), ground: Vec::new(), knight_on: Vec::new(), thrown: None, landed: None, flying: Vec::new() };
    for k in 0..400u32 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)));
        let top = s.entity(v).expect("the victim").max_hp;
        assert!(s.debug_set_hp(v, top));
        s.tick();
        let e = s.entity(v).expect("the victim lives");
        out.flying.push(e.flying);
        if out.thrown.is_none() && nets(&s, h) > 0 {
            out.thrown = Some(k);
        }
        if out.thrown.is_some() && out.landed.is_none() && nets(&s, h) == 0 {
            out.landed = Some(k);
        }
        if let Some(l) = out.landed {
            out.window.push((k, e.grounded_ms));
            out.descent.push((k, e.ground_onset_ms));
            if e.status_flags & 512 != 0 {
                out.ground.push(k);
            }
            if s.entity(knight).is_some_and(|kn| kn.target == Some(v)) {
                out.knight_on.push(k);
            }
            if k > l + 90 {
                break;
            }
        }
    }
    out
}

/// The ticks from a net's landing to the first tick a ground body beside the netted Dragon moves it: the `netted` scene with
/// a blue Knight held 300 off the Dragon's point (their bodies overlap) in place of the one standing by.
fn first_contact(table: CardTable, f: impl FnOnce(&mut BattleConfig)) -> Option<u32> {
    let (mut s, h) = battle_with(table, f);
    let at = n(AT.0, AT.1 + 4500);
    let beside = n(AT.0 + 300, AT.1 + 4500);
    let v = s.scenario_spawn_now(Team::Red, "BabyDragon", at, None).expect("a red Baby Dragon");
    let kn = s.scenario_spawn_now(Team::Blue, "Knight", beside, None).expect("a blue Knight");
    let (mut thrown, mut landed, mut stood) = (false, None, None);
    for k in 0..200u32 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)) && s.debug_set_pos(kn, beside));
        let top = s.entity(v).expect("the Dragon").max_hp;
        assert!(s.debug_set_hp(v, top));
        s.tick();
        let pos = s.entity(v).expect("the Dragon lives").pos;
        if nets(&s, h) > 0 {
            thrown = true;
        } else if thrown && landed.is_none() {
            (landed, stood) = (Some(k), Some(pos));
        }
        if let (Some(l), Some(p)) = (landed, stood) {
            if pos != p {
                return Some(k - l);
            }
            // The snare holds it for 3000 ms: past it the Dragon flies on by itself.
            if k >= l + 55 {
                return None;
            }
        }
    }
    panic!("the scene drifted: no net landed");
}

/// A net carries its row's descent whatever it is thrown at, and the flier is asked for where it lands, since a Hero Wizard can
/// take off under a net in flight: thrown at a Knight it carries the 300 ms, and the Knight it lands on has neither the window nor
/// the descent.
#[test]
fn a_net_carries_its_descent_and_a_ground_unit_takes_none() {
    for table in TABLES {
        let (mut s, h) = battle_with(table, |_| {});
        let at = n(AT.0, AT.1 + 4500);
        let v = s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("a red Knight");
        let (mut carried, mut landed) = (None, false);
        for _ in 0..200 {
            assert!(s.debug_set_pos(h, n(AT.0, AT.1)) && s.debug_set_pos(v, at));
            let top = s.entity(v).expect("the Knight").max_hp;
            assert!(s.debug_set_hp(v, top));
            s.tick();
            match s.projectiles().iter().find(|p| p.firer == Some(h) && p.damage == 0 && p.buff.is_some()) {
                Some(p) => carried = Some(p.ground_onset_ms),
                None if carried.is_some() => {
                    landed = true;
                    let e = s.entity(v).expect("the Knight lives");
                    assert!(e.stun_ms > 0 || e.buffs.iter().any(|b| b.id > 0), "{table:?}: the scene drifted: the net did not take hold");
                    assert_eq!((e.grounded_ms, e.ground_onset_ms), (0, 0), "{table:?}: a ground unit has no window and no descent");
                    break;
                }
                None => {}
            }
        }
        assert!(landed, "{table:?}: the scene drifted: no net landed");
        assert_eq!(carried, Some(300), "{table:?}: the descent the net carries");
    }
}

/// The ticks after a net's landing, from the landing to the last the snare holds (L + 60), on which a ground body beside the
/// netted Dragon moves it: the `first_contact` scene with the Dragon too put back on its point before every tick, so each
/// tick's move is that tick's contact alone.
fn contact_ticks(table: CardTable, f: impl FnOnce(&mut BattleConfig)) -> Vec<u32> {
    let (mut s, h) = battle_with(table, f);
    let at = n(AT.0, AT.1 + 4500);
    let beside = n(AT.0 + 300, AT.1 + 4500);
    let v = s.scenario_spawn_now(Team::Red, "BabyDragon", at, None).expect("a red Baby Dragon");
    let kn = s.scenario_spawn_now(Team::Blue, "Knight", beside, None).expect("a blue Knight");
    let (mut thrown, mut landed, mut on) = (false, None, Vec::new());
    for k in 0..200u32 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)) && s.debug_set_pos(kn, beside) && s.debug_set_pos(v, at));
        for id in [v, kn] {
            let top = s.entity(id).expect("both live").max_hp;
            assert!(s.debug_set_hp(id, top));
        }
        s.tick();
        if nets(&s, h) > 0 {
            thrown = true;
        } else if thrown && landed.is_none() {
            landed = Some(k);
        }
        if let Some(l) = landed {
            if s.entity(v).expect("the Dragon lives").pos != at {
                on.push(k - l);
            }
            if k == l + (TOTAL_MS / TICK_MS) as u32 {
                return on;
            }
        }
    }
    panic!("the scene drifted: no net landed");
}

/// (2) and (3). Plants: net_ground_window_dropped, net_grounds_on_landing, net_onset_bare_transition,
/// ground_end_both_transitions, ground_end_bare_hold.
#[test]
fn a_netted_dragon_is_a_ground_target_for_its_rows_window() {
    // The two reads of the same run: the constants the engine counts with give the pinned ticks.
    assert_eq!(BODY_AFTER as i32, TRANSITION_MS / TICK_MS + NET_GROUND_RUN_UPDATES);
    assert_eq!(LAYER_AFTER, BODY_AFTER + 1);
    assert_eq!(WINDOW_MS, TOTAL_MS - TRANSITION_MS + GROUND_RUN_END_UPDATES * TICK_MS);
    for table in TABLES {
        let got = netted(table, "BabyDragon", |_| {});
        let landed = got.landed.expect("a net landed");
        assert_eq!(got.window[0], (landed, WINDOW_MS), "{table:?}: the net lands on {landed} and opens 3000 - 200 + 150: {:?}", &got.window[..3]);
        // 2950 ms on a 50 ms tick: positive on the landing tick and the 58 after it, gone on the 59th.
        let held: Vec<u32> = got.window.iter().filter(|(_, ms)| *ms > 0).map(|(k, _)| *k).collect();
        assert_eq!(held.len(), WINDOW_TICKS as usize, "{table:?}: the window's ticks: {held:?}");
        assert_eq!(held.first().copied(), Some(landed));
        assert_eq!(held.last().copied(), Some(landed + WINDOW_TICKS - 1), "{table:?}: one unbroken window: {held:?}");
        // THE DESCENT: the row's 200 ms and the run's two updates, counted out over the six ticks after the landing.
        let descent: Vec<(u32, i32)> = [300, 250, 200, 150, 100, 50, 0, 0].iter().zip(landed..).map(|(&ms, k)| (k, ms)).collect();
        assert_eq!(got.descent[..8].to_vec(), descent, "{table:?}: the descent from the landing");
        // A ground unit (bit 9) from the descent's end to the window's last tick, and on no other tick.
        assert_eq!(got.ground, (landed + LAYER_AFTER - 1..landed + WINDOW_TICKS).collect::<Vec<u32>>(), "{table:?}: the ground ticks");
        // A ground-only attacker first takes it on the Target phase after the descent, keeps it, and lets it go on the
        // landing + 60.
        assert_eq!(got.knight_on, (landed + LAYER_AFTER..=landed + WINDOW_TICKS).collect::<Vec<u32>>(), "{table:?}: the Knight's ticks on it");
        // The net never turns the flight flag off: the ground is `in_air`'s, not the flight's.
        assert!(got.flying.iter().all(|f| *f), "{table:?}: the Dragon stopped flying");
    }
}

/// (3) Plants: net_ground_window_dropped, net_grounds_on_landing, net_onset_bare_transition, net_body_waits_for_layer. The
/// ground body beside the netted Dragon moves it from the landing + 6, the tick its run stands it on the ground, one tick
/// before targeting takes it.
#[test]
fn a_ground_body_meets_the_netted_dragon_once_its_descent_has_run() {
    for table in TABLES {
        assert_eq!(first_contact(table, |_| {}), Some(BODY_AFTER), "{table:?}: the first tick a ground body moves the Dragon");
        // (8) The vacuity check: under the old arm the two part on the landing + 1.
        assert_eq!(first_contact(table, |c| c.calib.net_ground_onset = NetGroundOnset::LandingTick), Some(1), "{table:?}: under landing_tick");
    }
}

/// (3) Plants: net_ground_window_dropped, net_grounds_on_landing, net_onset_bare_transition, net_body_waits_for_layer,
/// ground_end_both_transitions, ground_end_bare_hold. The bodies part when the hold ends: the Knight beside the Dragon moves it
/// on every tick to the landing + 59 and not on the one after, the last the snare holds it. The older reading keeps them
/// in contact there too.
#[test]
fn the_ground_bodies_let_the_netted_dragon_go_when_its_hold_ends() {
    for table in TABLES {
        assert_eq!(contact_ticks(table, |_| {}), (BODY_AFTER..=WINDOW_TICKS).collect::<Vec<u32>>(), "{table:?}: the ticks a ground body moves the Dragon");
        let older = contact_ticks(table, |c| c.calib.air_to_ground_window = AirToGroundWindow::TotalPlusBothTransitions);
        assert_eq!(older, (BODY_AFTER..=60).collect::<Vec<u32>>(), "{table:?}: under total_plus_both_transitions");
    }
}

/// (8) Plants: net_ground_window_dropped, ground_end_both_transitions, ground_end_bare_hold. combat.NET_GROUND_ONSET =
/// landing_tick, the vacuity check: the same net grounds
/// the Dragon on the landing tick, with no descent, and the Knight takes it on the next tick.
#[test]
fn under_landing_tick_the_net_grounds_its_flier_on_the_landing_tick() {
    for table in TABLES {
        let got = netted(table, "BabyDragon", |c| c.calib.net_ground_onset = NetGroundOnset::LandingTick);
        let landed = got.landed.expect("a net landed");
        assert_eq!(got.window[0], (landed, WINDOW_MS), "{table:?}: the same window");
        assert!(got.descent.iter().all(|(_, ms)| *ms == 0), "{table:?}: a descent under landing_tick: {:?}", &got.descent[..6]);
        assert_eq!(got.ground, (landed..landed + WINDOW_TICKS).collect::<Vec<u32>>(), "{table:?}: the ground ticks");
        assert_eq!(got.knight_on.first().copied(), Some(landed + 1), "{table:?}: the Knight's first tick on it: {:?}", got.knight_on);
    }
}

/// (8) The ledger's value and names.
#[test]
fn the_ledger_ships_the_onset_after_the_transition() {
    assert_eq!(royalesim::state::Calib::shipped().net_ground_onset, NetGroundOnset::Client16635AfterTransition);
    assert_eq!(NetGroundOnset::from_calibration_name("client16635_after_transition"), Some(NetGroundOnset::Client16635AfterTransition));
    assert_eq!(NetGroundOnset::from_calibration_name("landing_tick"), Some(NetGroundOnset::LandingTick));
}

/// Plant: net_ground_window_dropped (the vacuity check: a unit on the ground gets no window).
#[test]
fn a_netted_knight_on_the_ground_gets_no_window() {
    for table in TABLES {
        let got = netted(table, "Knight", |_| {});
        assert!(got.thrown.is_some(), "{table:?}: the scene drifted: no net was thrown");
        assert!(!got.window.is_empty(), "{table:?}: the scene drifted: no net landed");
        assert!(got.window.iter().all(|(_, ms)| *ms == 0), "{table:?}: a ground unit was grounded: {:?}", got.window);
        assert!(got.descent.iter().all(|(_, ms)| *ms == 0), "{table:?}: a ground unit took a descent: {:?}", got.descent);
    }
}

/// The older tables' stated gap: no TransitionDuration in their frozen files, so their nets open 3000 ms, not 2950, and (8)
/// under the shipped onset have no descent: the flier is a ground unit from the landing tick for the same ticks as before
/// 0.1.72, whichever arm reads the window.
#[test]
fn the_older_tables_open_their_total_duration_alone_from_the_landing() {
    for table in OLDER {
        let got = netted(table, "BabyDragon", |_| {});
        let landed = got.landed.expect("a net landed");
        assert_eq!(got.window[0], (landed, TOTAL_MS), "{table:?}: the window is its TotalDuration alone: {:?}", &got.window[..3]);
        assert!(got.descent.iter().all(|(_, ms)| *ms == 0), "{table:?}: no descent: {:?}", &got.descent[..6]);
        assert_eq!(got.ground, (landed..landed + (TOTAL_MS / TICK_MS) as u32).collect::<Vec<u32>>(), "{table:?}: the ground ticks");
        assert_eq!(first_contact(table, |_| {}), Some(1), "{table:?}: the first tick a ground body moves the Dragon");
        let older = netted(table, "BabyDragon", |c| c.calib.air_to_ground_window = AirToGroundWindow::TotalPlusBothTransitions);
        assert_eq!((older.window, older.ground, older.knight_on), (got.window, got.ground, got.knight_on), "{table:?}: the two readings part");
    }
}

/// (5) Plants: net_ground_window_dropped, net_grounds_on_landing, net_onset_bare_transition, hash_skips_ground_onset,
/// ground_end_both_transitions, ground_end_bare_hold.
#[test]
fn the_window_is_state_and_resumes_hash_for_hash() {
    let (mut s, h) = battle(TABLES[0]);
    let v = s.scenario_spawn_now(Team::Red, "BabyDragon", n(AT.0, AT.1 + 4500), None).expect("a red Baby Dragon");
    let (mut thrown, mut landed) = (false, None);
    for _ in 0..400 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)));
        let top = s.entity(v).expect("the Dragon").max_hp;
        assert!(s.debug_set_hp(v, top));
        s.tick();
        if nets(&s, h) > 0 {
            thrown = true;
        } else if thrown && landed.is_none() {
            landed = Some(s.tick_count());
        }
        if landed.is_some() {
            break;
        }
    }
    let l = landed.expect("the scene drifted: no net landed");
    assert_eq!(s.entity(v).expect("the Dragon").grounded_ms, WINDOW_MS, "the window on the landing tick {l}");
    assert_eq!(s.entity(v).expect("the Dragon").ground_onset_ms, 300, "the descent on the landing tick {l}");
    assert_eq!(s.entity(v).expect("the Dragon").status_flags & 512, 0, "status bit 9 waits for the descent");
    let i = v.index as usize;
    let hashed = edit_is_hashed(&s, |doc| {
        let g = doc["ents"]["grounded_ms"][i].as_i64().expect("the window is saved");
        doc["ents"]["grounded_ms"][i] = serde_json::Value::from(g + TICK_MS as i64);
    });
    assert!(hashed, "a save edited only in the netted flier's window loads under the old hash: the window is not hashed");
    let hashed = edit_is_hashed(&s, |doc| {
        let g = doc["ents"]["ground_onset_ms"][i].as_i64().expect("the descent is saved");
        doc["ents"]["ground_onset_ms"][i] = serde_json::Value::from(g - TICK_MS as i64);
    });
    assert!(hashed, "a save edited only in the netted flier's descent loads under the old hash: the descent is not hashed");
    let mut loaded = BattleState::load(&s.save()).expect("the save loads");
    for k in 0..90 {
        s.tick();
        loaded.tick();
        assert_eq!(loaded.state_hash(), s.state_hash(), "the loaded battle parts from the saved one on tick {k} after the save");
    }
    assert_eq!(s.entity(v).map(|e| e.grounded_ms), Some(0), "the window ends {} ticks after the landing", WINDOW_MS / TICK_MS);
    assert_eq!(loaded.entity(v).map(|e| e.grounded_ms), Some(0));
}

/// (6) Plants: net_ground_window_dropped, net_grounds_on_landing, net_onset_bare_transition. The two older arms of
/// spells.AIR_TO_GROUND_WINDOW: TotalDuration and both transitions, 3400 ms, the Knight letting go nine ticks later than
/// under the shipped one, and TotalDuration alone, 3000 ms, one tick later.
#[test]
fn under_the_older_readings_the_same_net_holds_its_flier_longer() {
    use AirToGroundWindow as W;
    for table in TABLES {
        for (arm, ms, last) in [(W::TotalPlusBothTransitions, OLD_WINDOW_MS, 68), (W::TotalDuration, TOTAL_MS, 60)] {
            let got = netted(table, "BabyDragon", |c| c.calib.air_to_ground_window = arm);
            let landed = got.landed.expect("a net landed");
            assert_eq!(got.window[0], (landed, ms), "{table:?} {arm:?}: {:?}", &got.window[..3]);
            assert_eq!(got.knight_on, (landed + LAYER_AFTER..=landed + last).collect::<Vec<u32>>(), "{table:?} {arm:?}: the Knight's ticks on it");
        }
        // The loaded shape is the row's under every arm: only the reading of the two columns moves.
        assert_eq!(loaded_window(table), (TOTAL_MS, TRANSITION_MS));
    }
}

/// (6) The ledger's value and names.
#[test]
fn the_ledger_ships_the_windows_end_the_run_gives() {
    use AirToGroundWindow as W;
    assert_eq!(royalesim::state::Calib::shipped().air_to_ground_window, W::TotalLessTransitionPlusRun);
    for (name, arm) in [
        ("total_less_transition_plus_run", W::TotalLessTransitionPlusRun),
        ("total_plus_both_transitions", W::TotalPlusBothTransitions),
        ("total_duration", W::TotalDuration),
    ] {
        assert_eq!(W::from_calibration_name(name), Some(arm));
    }
}

// ---------------------------------------------------------------------------
// THE GUARD ON THE NET'S HIT (calibration combat.NET_HIT_DODGING)

/// The Evo Hunter's net as `table` loads it: its snare's buff index and whether its hit is guarded against a dodging
/// unit. The 15.535.29 table carries no gate, so its net reads false.
fn loaded_guard(table: CardTable) -> (u16, bool) {
    let db = CardDb::load_table(table).expect("the table loads");
    let i = db.index("Hunter_EV1").unwrap_or_else(|| panic!("the Evo Hunter: {:?}", db.rejected));
    let net = db.get(i).evo.as_ref().and_then(|e| e.net).expect("the Evo Hunter's net loads");
    (net.snare.buff, net.dodging_evades)
}

/// (7) Plant: net_guard_unread.
#[test]
fn the_tables_that_follow_the_data_guard_their_net_and_the_frozen_15535_one_does_not() {
    for table in TABLES {
        assert!(loaded_guard(table).1, "{table:?}: the client's rows guard the net's hit with '!is_dodging_damage'");
    }
    // The 16.402 install-time table is frozen as shipped too: its rows carry the same guard (written into its net block
    // when it was extracted), so it keeps it; its net carries no TransitionDuration, so its window is TotalDuration alone.
    assert!(loaded_guard(CardTable::Client160402017Install).1, "the frozen 16.402 table's rows carry '!is_dodging_damage'");
    assert!(!loaded_guard(CardTable::Client15535).1, "the 15.535.29 rows guard it with '!DASHING', which the engine never read");
}

/// What the net's landing found on a Golden Knight: the tick it landed, whether he was in a dash's flight then, and
/// whether the net's snare was on him after it.
#[derive(Debug)]
struct OnTheKnight {
    landed: u32,
    dodging: bool,
    snared: bool,
}

/// THE CHAIN SCENE UNDER THE NET (tests/ronin_parry_17456.rs's): the Evo Hunter held on AT with his net over Red's
/// Golden Knight, a blue Knight held 5000 ahead of him as the bait his chain goes for. The net is thrown, and
/// `press_after` ticks later Red presses his button; the net's landing then falls wherever his chain has got to.
/// `None` when the press was refused or no net landed.
fn net_on_the_dashing_knight(table: CardTable, press_after: u32) -> Option<OnTheKnight> {
    let (mut s, h) = battle_gk(table);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    let gk = s.scenario_spawn_now(Team::Red, "GoldenKnight", n(AT.0, AT.1 + 4500), None).expect("the Golden Knight");
    let bait = s.scenario_spawn_now(Team::Blue, "Knight", n(AT.0, AT.1 + 9500), None).expect("the bait");
    s.tick();
    let (snare, guard) = loaded_guard(table);
    assert!(guard, "{table:?}: the scene is about the guard");
    let bait_at = s.entity(bait).expect("the bait").pos;
    let mut thrown: Option<u32> = None;
    let mut pressed = false;
    for _ in 0..400u32 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)), "the Hunter is gone");
        let top = s.entity(h).expect("the Hunter").max_hp;
        assert!(s.debug_set_hp(h, top));
        assert!(s.debug_set_pos(bait, bait_at), "the bait is gone");
        let gk_top = s.entity(gk).expect("the Golden Knight").max_hp;
        assert!(s.debug_set_hp(gk, gk_top), "the Golden Knight is gone");
        let before = nets(&s, h);
        s.tick();
        let after = nets(&s, h);
        if thrown.is_none() && before == 0 && after > 0 {
            thrown = Some(s.tick_count() - 1);
        }
        if let (Some(t), false) = (thrown, pressed) {
            if s.tick_count() >= t + press_after {
                pressed = true;
                // A refused press is a scene that cannot say anything about the guard: the offset is unusable.
                s.press_ability_button(Team::Red, 0).ok()?;
            }
        }
        if thrown.is_some() && after == 0 {
            let landed = s.tick_count() - 1;
            let e = s.entity(gk)?;
            return Some(OnTheKnight { landed, dodging: s.is_dodging(gk), snared: e.buffs.iter().any(|b| b.id == snare + 1) });
        }
    }
    None
}

/// (7) Plant: net_guard_unread. The net lands on the Golden Knight at every point of his chain, and takes him exactly
/// when he is not in a dash's flight: a dodging unit takes neither the snare nor the window the snare comes with.
///
/// THE WINDOW HALF IS UNREACHABLE TODAY, and stated rather than pretended: no card that flies carries a `dash` block
/// (the Assassin, the Mega Knight and the Boss Bandit are the three that dash), so no flier can ever be dodging and the
/// guard on `ground_ms` changes nothing on any shipped table. It is written because the client's filter guards the
/// ActionAirToGround as well as the snares, and it would be a silent hole the day a flier dashes.
#[test]
fn a_net_landing_on_a_dashing_unit_takes_nothing_and_on_a_standing_one_takes_both() {
    for table in TABLES {
        let runs: Vec<(u32, OnTheKnight)> = (0..=20u32).filter_map(|k| net_on_the_dashing_knight(table, k).map(|r| (k, r))).collect();
        assert!(runs.len() >= 15, "{table:?}: too few runs came back to say anything: {}", runs.len());
        for (k, r) in &runs {
            assert_eq!(
                r.snared,
                !r.dodging,
                "{table:?}: press +{k}, the net landed on {} where he was dodging {}: {r:?}",
                r.landed,
                r.dodging
            );
        }
        // Non-vacuous: the scene really put the net on him both in his flight and standing.
        let dodging: Vec<u32> = runs.iter().filter(|(_, r)| r.dodging).map(|(k, _)| *k).collect();
        let standing: Vec<u32> = runs.iter().filter(|(_, r)| !r.dodging).map(|(k, _)| *k).collect();
        assert!(!dodging.is_empty(), "{table:?}: no press put the net on him in his flight, so the guard was never read: {runs:?}");
        assert!(!standing.is_empty(), "{table:?}: no press put the net on him standing, so the control is missing: {runs:?}");
        for (_, r) in runs.iter().filter(|(_, r)| r.dodging) {
            assert!(!r.snared, "{table:?}: the snare landed on him in his flight on {}: {r:?}", r.landed);
        }
    }
}

/// (7) The frozen table's own guard: the 15.535.29 rows say `!DASHING`, no key is written, and its net snares a unit in
/// its dash's flight as it always did. Stated so that the three tables that follow the data are not silently joined by
/// the one that does not.
#[test]
fn the_frozen_15535_net_still_snares_a_dashing_knight() {
    let (mut s, h) = battle_gk(CardTable::Client15535);
    assert!(!loaded_guard(CardTable::Client15535).1);
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    let gk = s.scenario_spawn_now(Team::Red, "GoldenKnight", n(AT.0, AT.1 + 4500), None).expect("the Golden Knight");
    let bait = s.scenario_spawn_now(Team::Blue, "Knight", n(AT.0, AT.1 + 9500), None).expect("the bait");
    s.tick();
    let bait_at = s.entity(bait).expect("the bait").pos;
    let snare = loaded_guard(CardTable::Client15535).0;
    let mut thrown: Option<u32> = None;
    let mut pressed = false;
    let mut seen: Vec<(u32, bool, bool)> = Vec::new();
    for _ in 0..400u32 {
        assert!(s.debug_set_pos(h, n(AT.0, AT.1)), "the Hunter is gone");
        let top = s.entity(h).expect("the Hunter").max_hp;
        assert!(s.debug_set_hp(h, top));
        assert!(s.debug_set_pos(bait, bait_at), "the bait is gone");
        let gk_top = s.entity(gk).expect("the Golden Knight").max_hp;
        assert!(s.debug_set_hp(gk, gk_top), "the Golden Knight is gone");
        let before = nets(&s, h);
        s.tick();
        let after = nets(&s, h);
        if thrown.is_none() && before == 0 && after > 0 {
            thrown = Some(s.tick_count() - 1);
        }
        if let (Some(t), false) = (thrown, pressed) {
            if s.tick_count() >= t + 3 {
                pressed = true;
                s.press_ability_button(Team::Red, 0).expect("the press is taken");
            }
        }
        if thrown.is_some() && after == 0 {
            let e = s.entity(gk).expect("the Golden Knight lives");
            seen.push((s.tick_count() - 1, s.is_dodging(gk), e.buffs.iter().any(|b| b.id == snare + 1)));
            break;
        }
    }
    let (landed, dodging, snared) = *seen.first().expect("the scene drifted: no net landed on him");
    assert!(snared, "the frozen table's net is unguarded, so it snares him on {landed} whatever he is doing");
    assert!(dodging, "the scene drifted: the press +3 did not put the net on him in his flight (landed {landed})");
}
