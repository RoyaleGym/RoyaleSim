//! combat.CAGE_CAPTIVE_SHOTS: when an Evo Goblin Cage's drag moves its captive against the tick's projectiles, and when
//! the captive's hide (invisible, no hit lands) takes it (state.rs `cage_pass`, `phase_projectile`).
//!
//! THE LAW, measured on client 15.535.29 (Oracle's sp-grab-*: a cage at (14500, 11500), 5000 from Blue's right princess
//! tower, a red troop walked in down x 14730): the tower's arrow at the dragged captive landed, on the Knight on the
//! drag's fifth step (G + 15), on a Giant on the fourth, on a Mini P.E.K.K.A. and four Skeleton probes on the snap tick
//! (G + 16); the tower held the captive as its target through G + 17 and let it go on G + 18. So the cages' pass runs
//! before the shots step, and the hide lands on the tick after the snap.
//!
//! WHAT IS PINNED, on that scene (a red Knight played at (14500, 17500)), G its grab's tick (the take + 3; its last walk
//! step G - 2 under the shipped combat.CAGE_HOLD_START = client16402_take_plus_2, G itself on client 15.535.29):
//!   1. client15535_before_shots_hidden_after_snap: the tower's arrow (109 at level 11) lands on the Knight on G + 15, the
//!      drag's fifth step, its first loss, as the client's did (drawn after the shots step, it lands on G + 16: the
//!      plant's tick); after_shots_hidden_on_snap: nothing lands on it before the cage's first hit on G + 20;
//!   2. client15535_before_shots_hidden_after_snap: the tower holds the Knight as its target on G + 17 and not on G + 18;
//!      after_shots_hidden_on_snap: not on G + 17.
//!
//!   3. client16635_hidden_two_after_snap (client 16.635, a recorded battle: the snap on t2690, a tower's arrow took its 173 on
//!      t2691; tables of client 16.635 and newer): over forty put-down ticks of a blue Musketeer beside the cage, some shot of
//!      hers lands on the tick after the snap, G + 17, and none on G + 18 or G + 19; under
//!      client15535_before_shots_hidden_after_snap none lands on G + 17; the tower lets the Knight go on G + 18 under both.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! cage_captive_shots`):
//!   * `cage_drag_after_shots` -- the new arm's cages drag after the shots step: (1) goes red;
//!   * `cage_hide_on_snap` -- the new arm hides the captive on the snap tick: (2) goes red;
//!   * `captive_hidden_at_snap_plus_1` -- client16635_hidden_two_after_snap still hides it before the shots of the tick after
//!     the snap: (3) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::entity::EntityKind;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, CageCaptiveShots, CageDeployTake, CageHoldStart};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// The cage's point: 5000 from Blue's right princess tower (14500, 6500).
const CAGE: (i32, i32) = (14500, 11500);

/// What `scene` reads: the Knight's points, hitpoints and the tower's target by tick, and its grab's tick G.
type Scene = (Vec<(i32, i32)>, Vec<i32>, Vec<bool>, usize);

/// The Knight's points, hitpoints and the tower's target by tick, from the tick it is put down, and the index of its
/// grab's tick G (its last walk step, the first whose point the next tick keeps once it has walked, + 2).
fn scene(arm: CageCaptiveShots) -> Scene {
    scene_with(arm, None)
}

/// `scene`, on the 16.635 table and with a blue Musketeer put down 4000 left of the cage `musk` ticks after the Knight, held
/// there and topped up, when `musk` is some.
fn scene_with(arm: CageCaptiveShots, musk: Option<usize>) -> Scene {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["GoblinCage".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.cage_captive_shots = arm;
    if musk.is_some() {
        under_16635(&mut cfg);
    }
    // The shipped take and hold, client 16.402's (tests/evo_goblin_cage.rs; client 15.535.29's on_deploy_end and at_grab,
    // this file's measurements, were removed in RoyaleSim 0.1.62).
    cfg.calib.cage_deploy_take = CageDeployTake::Client16402AfterDeployTick;
    cfg.calib.cage_hold_start = CageHoldStart::Client16402TakePlus2;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "GoblinCage_EV1", n(CAGE.0, CAGE.1), None).expect("the cage");
    for _ in 0..25 {
        s.tick();
    }
    let tower: EntityId = s
        .entities()
        .find(|e| e.team == Team::Blue && e.kind == EntityKind::PrincessTower && e.pos.x == 14500 * K)
        .expect("Blue's right princess tower")
        .id;
    s.scenario_set_elixir_milli(Team::Red, 10_000);
    s.deploy(Team::Red, "Knight", n(14500, 17500)).expect("the red Knight's play");
    let mut knight = None;
    for _ in 0..40 {
        s.tick();
        if let Some(e) = find_live(&s, Team::Red, "Knight").first() {
            knight = Some(e.id);
            break;
        }
    }
    let knight: EntityId = knight.expect("the red Knight");
    let (mut pts, mut hps, mut held) = (Vec::new(), Vec::new(), Vec::new());
    let mut gunner: Option<EntityId> = None;
    for at in 0..160 {
        if musk == Some(at) {
            gunner = Some(s.scenario_spawn_now(Team::Blue, "Musketeer", n(CAGE.0 - 4000, CAGE.1), None).expect("the Musketeer"));
        }
        if let Some(m) = gunner {
            let top = s.entity(m).expect("the Musketeer").max_hp;
            assert!(s.debug_set_pos(m, n(CAGE.0 - 4000, CAGE.1)) && s.debug_set_hp(m, top));
        }
        s.tick();
        // The cage's blows kill him long after the ticks read here.
        let Some(k) = s.entity(knight) else { break };
        pts.push((k.pos.x / K, k.pos.y / K));
        hps.push(k.hp);
        held.push(s.entity(tower).expect("the tower").target == Some(knight));
    }
    let g = (2..pts.len() - 1).find(|&k| pts[k - 1] != pts[k - 2] && pts[k] != pts[k - 1] && pts[k + 1] == pts[k]).expect("the Knight was never grabbed");
    // combat.CAGE_HOLD_START = client16402_take_plus_2: its last walk step is the take + 1, two ticks before the grab (the
    // take + 3) these offsets count from
    let g = g + 2;
    assert_eq!(pts[g + 16], CAGE, "the scene drifted: the Knight is not on the cage's point on G + 16: {:?}", &pts[g..g + 18]);
    (pts, hps, held, g)
}

#[test]
fn a_tower_shot_lands_on_the_dragged_captive() {
    let (_, hps, _, g) = scene(CageCaptiveShots::Client15535BeforeShotsHiddenAfterSnap);
    let top = hps[g];
    let first = (g..g + 20).find(|&k| hps[k] < top).expect("client15535_before_shots_hidden_after_snap: no shot landed before the cage's first hit");
    assert_eq!(first - g, 15, "client15535_before_shots_hidden_after_snap: the first loss, as G + n: {:?}", &hps[g..g + 20]);
    assert_eq!(top - hps[first], 109, "the tower's arrow (level 11)");
    let (_, old, _, h) = scene(CageCaptiveShots::AfterShotsHiddenOnSnap);
    assert!(old[h..h + 20].iter().all(|x| *x == old[h]), "after_shots_hidden_on_snap: a hit landed before the cage's: {:?}", &old[h..h + 20]);
}

#[test]
fn the_tower_holds_the_captive_through_the_tick_after_the_snap() {
    let (_, _, held, g) = scene(CageCaptiveShots::Client15535BeforeShotsHiddenAfterSnap);
    assert!(held[g + 16], "the scene drifted: the tower does not hold the Knight on the snap tick");
    assert_eq!((held[g + 17], held[g + 18]), (true, false), "client15535_before_shots_hidden_after_snap: the tower's hold on G + 17 and G + 18");
    let (_, _, old, h) = scene(CageCaptiveShots::AfterShotsHiddenOnSnap);
    assert!(!old[h + 17], "after_shots_hidden_on_snap: the tower still held the hidden Knight on G + 17");
}

/// Plant: captive_hidden_at_snap_plus_1.
#[test]
fn a_shot_already_flying_lands_on_the_tick_after_the_snap_and_on_none_after_it() {
    let on = |arm: CageCaptiveShots| {
        let mut lost = [0; 4]; // scenes with a loss on G + 16 .. G + 19
        // she is put down with him in her reach already, so that her shots fall on every tick of her 20
        for j in 40..80 {
            let (_, hps, held, g) = scene_with(arm, Some(j));
            assert_eq!((held[g + 17], held[g + 18]), (true, false), "{arm:?}, {j}: the tower's hold on G + 17 and G + 18");
            for (k, l) in lost.iter_mut().enumerate() {
                *l += i32::from(hps[g + 16 + k] < hps[g + 15 + k]);
            }
        }
        lost
    };
    let new = on(CageCaptiveShots::Client16635HiddenTwoAfterSnap);
    assert!(new[1] > 0 && new[2..] == [0, 0], "client16635_hidden_two_after_snap: scenes with a loss on G + 16 .. G + 19: {new:?}");
    let old = on(CageCaptiveShots::Client15535BeforeShotsHiddenAfterSnap);
    assert!(old[0] > 0 && old[1..] == [0, 0, 0], "client15535_before_shots_hidden_after_snap: {old:?}");
    assert_eq!(config().calib.cage_captive_shots, CageCaptiveShots::Client16635HiddenTwoAfterSnap, "shipped");
}
