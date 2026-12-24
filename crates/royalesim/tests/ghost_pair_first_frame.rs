//! targeting.GHOST_PAIR_FIRST_FRAME: whether an Evo Ghost's pair (card.rs `GhostDef`) may be an enemy's target on its
//! first frame (state.rs `phase_spawn`, `ghost_pair_unit`).
//!
//! THE READING (client 15.535.29): sp-ghost-ab-s0 t1057, a pair put down 1,999 from Red's left princess tower, which took
//! the Ghost 2,770 away on that tick and held it, where the engine's towers took the pair members and killed them (the
//! scene's first divergence); earlier pairs were taken from their 2nd frame (sp-ghost-summons-s0 t830).
//!
//! The scene: a red Musketeer with nothing else in sight; a blue pair member put down 4,000 ahead of it, across the
//! river on Blue's bank.
//!
//! spells.GHOST_PAIR_AREA_BIRTH (client 17.456, RoyaleSim 0.1.74, run by both 17.456 setups): the pair is in no area's reach
//! on that first frame either. Recorded 17.456 battles: a pair made on the tick an Evo Wizard's shield-lost blast (449,
//! radius 3000) struck around the hit Wizard stood through it with its 130 hitpoints, unpushed.
//!
//! PLANTS (regression; `RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! ghost_pair_first_frame`):
//!   - ghost_pair_first_frame_targetable -> `a_ghost_pair_is_no_target_on_its_first_frame` red;
//!   - ghost_pair_struck_on_birth_tick -> `on_the_17456_tables_a_ghost_pair_is_out_of_an_areas_reach_on_its_first_tick` red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, GhostPairFirstFrame};
use royalesim::Team;

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Whether the Musketeer held the pair member as its target on the member's first frame, and on its second.
fn scene(arm: GhostPairFirstFrame) -> (bool, bool) {
    let mut cfg: BattleConfig = config();
    cfg.decks = [vec!["Ghost".into(), "Knight".into()], vec!["Musketeer".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    cfg.calib.ghost_pair_first_frame = arm;
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    let musk = s.scenario_spawn_now(Team::Red, "Musketeer", n(9000, 18500), None).expect("the Musketeer");
    for _ in 0..30 {
        assert!(s.debug_set_pos(musk, n(9000, 18500)));
        s.tick();
    }
    assert!(s.entity(musk).expect("the Musketeer").target.is_none(), "the scene drifted: the Musketeer has a target before the pair");
    s.spawn_unit(Team::Blue, "Ghost_EV1_Summon_Left", n(9000, 14500), None).expect("the pair member");
    assert!(s.debug_set_pos(musk, n(9000, 18500)));
    s.tick();
    let member = find_live(&s, Team::Blue, "Ghost_EV1_Summon_Left").first().expect("the member is on the board").id;
    let first = s.entity(musk).expect("the Musketeer").target == Some(member);
    assert!(s.debug_set_pos(musk, n(9000, 18500)));
    s.tick();
    let second = s.entity(musk).expect("the Musketeer").target == Some(member);
    (first, second)
}

/// Plant: ghost_pair_first_frame_targetable.
#[test]
fn a_ghost_pair_is_no_target_on_its_first_frame() {
    assert_eq!(scene(GhostPairFirstFrame::Client15535Untargetable), (false, true), "client15535_untargetable: (frame 1, frame 2)");
    assert!(scene(GhostPairFirstFrame::Targetable).0, "targetable: the Musketeer did not take it on its first frame (vacuous)");
}

#[test]
fn the_shipped_arm_lets_it_be_taken() {
    assert_eq!(Calib::shipped().ghost_pair_first_frame, GhostPairFirstFrame::Client15535Untargetable);
}

/// spells.GHOST_PAIR_AREA_BIRTH = client172612006_unseen_on_birth_tick (client 17.456, RoyaleSim 0.1.74), run by both 17.456
/// setups: a blue Fireball that lands on the tick a red pair member is made under it does the member nothing, where under
/// struck_on_birth_tick it is struck (hurt, or killed on that tick); a Knight put down the same way is struck under the new
/// arm too (it is the pair's alone). The scene runs on both 17.456 tables, each under its own setup (tests/common
/// `calib_for_table`), the old arm set over it for the control. Plant: ghost_pair_struck_on_birth_tick.
#[test]
fn on_the_17456_tables_a_ghost_pair_is_out_of_an_areas_reach_on_its_first_tick() {
    use royalesim::state::GhostPairAreaBirth as Arm;
    for (name, c) in [("17.456", calib_17456()), ("17.456-20261207", calib_17456_20261207())] {
        assert_eq!(c.ghost_pair_area_birth, Arm::Client172612006UnseenOnBirthTick, "{name}: the arm its setup runs");
    }
    assert_eq!(Calib::shipped().ghost_pair_area_birth, Arm::StruckOnBirthTick, "the ledger keeps struck_on_birth_tick");
    let at = n(9000, 20000);
    for table in [CardTable::Client172612006, CardTable::Client172612006Dec07] {
        let battle = |arm: Option<Arm>| {
            let db = royalesim::card::CardDb::load_table(table).unwrap_or_else(|e| panic!("{table:?}: {e}"));
            let calib = calib_for_table(&db);
            assert_eq!(calib.card_table, table);
            let mut cfg = BattleConfig::with_cards(db);
            cfg.calib = calib;
            cfg.decks = [vec!["Ghost".into(), "Knight".into()], vec!["Knight".into()]];
            cfg.forms = [vec![1, 0], Vec::new()];
            cfg.card_level = [11, 11];
            cfg.tower_level = [11, 11];
            if let Some(a) = arm {
                cfg.calib.ghost_pair_area_birth = a;
            }
            let mut s = BattleState::new(7, cfg);
            past_deploy_lockout(&mut s);
            s
        };
        // The ticks from the cast to the landing, on a Knight that stands there.
        let mut s = battle(None);
        let k = s.scenario_spawn_now(Team::Red, "Knight", at, None).expect("the Knight");
        s.spawn_unit(Team::Blue, "Fireball", at, Some(6)).expect("the Fireball"); // level 6: a Knight lives through it
        let mut flight = 0;
        while s.entity(k).is_some_and(|e| e.hp == e.max_hp) {
            assert!(s.debug_set_pos(k, at) && flight < 200, "{table:?}: the Fireball never landed");
            s.tick();
            flight += 1;
        }
        // A red `card` put down at `at` on the Fireball's landing tick: the hitpoints it lost on its first tick, None if that
        // tick killed it.
        let first_tick = |arm: Option<Arm>, card: &str| -> Option<i32> {
            let mut s = battle(arm);
            s.spawn_unit(Team::Blue, "Fireball", at, Some(6)).expect("the Fireball");
            for _ in 0..flight - 1 {
                s.tick();
            }
            let before: Vec<_> = find_live(&s, Team::Red, card).iter().map(|e| e.id).collect();
            s.spawn_unit(Team::Red, card, at, None).expect("the play");
            s.tick();
            find_live(&s, Team::Red, card).iter().find(|e| !before.contains(&e.id)).map(|e| e.max_hp - e.hp)
        };
        let member = "Ghost_EV1_Summon_Left";
        assert!(first_tick(None, "Knight").is_some_and(|l| l > 0), "{table:?}: the scene: a Knight put down there is struck as it lands");
        assert_eq!(first_tick(None, member), Some(0), "{table:?}, client172612006_unseen_on_birth_tick: the pair member is untouched");
        assert_ne!(first_tick(Some(Arm::StruckOnBirthTick), member), Some(0), "{table:?}, struck_on_birth_tick: the pair member is struck on its first tick");
    }
}
