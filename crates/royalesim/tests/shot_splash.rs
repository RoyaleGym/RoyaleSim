//! A SPLASH SHOT'S OWN LAYERS AND PUSHBACK (card.rs `ShotSplashDef`, `shot_splash_of`; combat.rs `fire`, the landing in
//! `step_projectiles`): a troop's or a building's shot that splashes and is no straight shot to a range lands its splash
//! on the layers its projectile ROW's AoeToAir / AoeToGround name, not on the ones its attacker targets, and pushes each
//! unit it hits by the row's Pushback.
//!
//! THE CLIENT'S ROWS (16.635 and 17.456; the 15.535 and 16.402 tables carry the same): WallbreakerProjectile, its _EV1 and
//! WallbreakerMiniProjectile set AoeToAir and AoeToGround on a troop whose AttacksAir is blank (it targets ground
//! buildings); GoblinRocketSpell, the Goblin Rocket Silo's rocket, the same with Pushback 1800. Every other splash row
//! names its attacker's own layers and no pushback. Seen on client 16.402 (liveplay-20261007-154147-A): a Wall Breaker's
//! blast took all five of an enemy Bats' 81 off them on the frame it took 331 off a Barbarian and a princess tower.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test shot_splash`):
//!   - shot_splash_attacker_layers -> `a_wall_breakers_blast_reaches_the_flier_beside_it` and
//!     `the_rocket_reaches_the_air_and_pushes_what_it_hits` red (the flier takes nothing);
//!   - shot_splash_unpushed -> `the_rocket_reaches_the_air_and_pushes_what_it_hits` red (nothing pushed);
//!   - shot_splash_pushes_the_spared -> `the_rocket_reaches_the_air_and_pushes_what_it_hits` red (the Knight still waiting out
//!     its stagger, whom the hit spares, is pushed).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::{CardDb, KnockbackDef, ShotSplashDef};
use royalesim::entity::EntityKind;
use royalesim::fixed::{isqrt, milli, Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::move16402::start_pushback;
use royalesim::state::{BattleConfig, BattleState, CardTable};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

fn dist(a: Vec2, b: Vec2) -> i64 {
    let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
    isqrt(dx * dx + dy * dy)
}

/// The three tables a battle runs on: the legacy 15.535 one (`common::config`), 16.635 and 17.456, each under its own
/// client's arms.
fn configs() -> Vec<(&'static str, BattleConfig)> {
    let mut out = vec![("15.535", config())];
    for (name, table) in [("16.635", CardTable::Client160635007Nov03), ("17.456", CardTable::Client172612006)] {
        let db = CardDb::load_table(table).expect("the table");
        let calib = calib_for_table(&db);
        let mut cfg = BattleConfig::with_cards(db);
        cfg.calib = calib;
        out.push((name, cfg));
    }
    out
}

/// Every record of the table whose shot's splash parts from its attacker's own layers or pushes: (name, its splash).
fn parted(db: &CardDb) -> Vec<(String, ShotSplashDef)> {
    db.cards
        .iter()
        .filter_map(|c| c.shot_splash.filter(|s| (s.hits_air, s.hits_ground) != (c.attacks_air, c.attacks_ground) || s.knockback.is_some()).map(|s| (c.name.clone(), s)))
        .collect()
}

/// The loader reads the row's layers and pushback for every splash shot that is no straight shot, and they part from the
/// attacker's on the Wall Breakers' rows and the rocket alone.
#[test]
fn the_wall_breakers_and_the_rocket_alone_part_from_their_attackers() {
    let both = ShotSplashDef { hits_air: true, hits_ground: true, knockback: None };
    let rocket = ShotSplashDef { hits_air: true, hits_ground: true, knockback: Some(KnockbackDef { distance: milli(1800), all: false }) };
    for (table, cfg) in configs() {
        let db: &CardDb = &cfg.cards;
        let mut got = parted(db);
        got.sort_by(|a, b| a.0.cmp(&b.0));
        let want: Vec<(String, ShotSplashDef)> = [
            ("GoblinRocketSilo2", rocket),
            ("Wallbreaker_mini", both),
            ("Wallbreakers", both),
            ("Wallbreakers_EV1", both),
        ]
        .into_iter()
        .map(|(n, s)| (n.to_string(), s))
        .collect();
        assert_eq!(got, want, "{table}: the records whose splash parts from their attacker's");
        // Not vacuous: the reading covers the ordinary splash shots too, each on its attacker's own layers.
        let wizard = db.get(db.index("Wizard").expect("the Wizard"));
        assert_eq!(wizard.shot_splash, Some(ShotSplashDef { hits_air: true, hits_ground: true, knockback: None }), "{table}: the Wizard's");
        let bomber = db.get(db.index("Bomber").expect("the Bomber"));
        assert_eq!(bomber.shot_splash, Some(ShotSplashDef { hits_air: false, hits_ground: true, knockback: None }), "{table}: the Bomber's");
        // A direct shot and a straight one carry none.
        for name in ["Musketeer", "ElectroDragon", "Bowler"] {
            assert_eq!(db.get(db.index(name).expect(name)).shot_splash, None, "{table}: {name}");
        }
    }
}

/// A lone level-11 Wall Breaker walking from (3500, 22500) into Red's left princess tower (its partner taken off at once, its hitpoints held
/// so the tower's shots cannot stop it), a red Balloon (a flier) held 800 beside it and a red Giant (ground) 1300 on its
/// other side, both building-targeters that never strike it, their hitpoints raised to 3000: (the shot's level-11
/// damage, the Balloon's drops, the Giant's drops).
fn wall_breaker_blast(mut cfg: BattleConfig) -> (i32, Vec<i32>, Vec<i32>) {
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "Wallbreakers", n(3500, 22500), None).expect("the Wall Breakers");
    s.tick();
    let wbs: Vec<EntityId> = find_live(&s, Team::Blue, "Wallbreakers").iter().map(|e| e.id).collect();
    assert_eq!(wbs.len(), 2, "the pair");
    assert!(s.debug_set_pos(wbs[1], n(15000, 3000)));
    assert!(s.debug_set_hp(wbs[1], 0));
    let wb = wbs[0];
    // Put on (3500, 22500) itself (a Blue tap there is relocated to Blue's own half), out of every Blue tower's reach of
    // the two held beside it.
    assert!(s.debug_set_pos(wb, n(3500, 22500)));
    let idx = s.entity(wb).expect("the Wall Breaker").card_idx;
    let damage = s.cards().scaled(idx, 11, s.cards().get(idx).damage).expect("level 11");
    let balloon = s.scenario_spawn_now(Team::Red, "Balloon", n(4300, 22500), None).expect("a red Balloon");
    let giant = s.scenario_spawn_now(Team::Red, "Giant", n(2200, 22500), None).expect("a red Giant");
    for v in [balloon, giant] {
        assert!(s.debug_set_hp(v, 3000));
    }
    assert!(s.entity(balloon).expect("the Balloon").flying && !s.entity(giant).expect("the Giant").flying);
    let (mut hp_b, mut hp_g) = (3000, 3000);
    let (mut drops_b, mut drops_g) = (Vec::new(), Vec::new());
    let mut after = None;
    for _ in 0..400 {
        if let Some(at) = s.entity(wb).map(|e| e.pos) {
            let _ = s.debug_set_hp(wb, 300);
            assert!(s.debug_set_pos(balloon, Vec2::new(at.x + 800 * K, at.y)));
            assert!(s.debug_set_pos(giant, Vec2::new(at.x - 1300 * K, at.y)));
        }
        s.tick();
        let (b, g) = (s.entity(balloon).expect("the Balloon").hp, s.entity(giant).expect("the Giant").hp);
        if b != hp_b {
            drops_b.push(hp_b - b);
            hp_b = b;
        }
        if g != hp_g {
            drops_g.push(hp_g - g);
            hp_g = g;
        }
        if s.entity(wb).is_none() {
            // The blast lands the tick after the fire (combat.RANGE_POINT_SHOT); a few more ticks to be sure of it.
            after = Some(after.map_or(4, |k: u32| k - 1));
            if after == Some(0) {
                break;
            }
        }
    }
    assert!(after.is_some(), "the Wall Breaker never fired");
    (damage, drops_b, drops_g)
}

/// combat.rs `fire`: the blast reaches the flier beside it as well as the ground unit, each its whole damage (302 at level
/// 11 on the 16.635 and 17.456 tables: 118 x 256 %). Plant: shot_splash_attacker_layers (the Balloon takes nothing).
#[test]
fn a_wall_breakers_blast_reaches_the_flier_beside_it() {
    for (table, cfg) in configs() {
        let (damage, balloon, giant) = wall_breaker_blast(cfg);
        if table != "15.535" {
            assert_eq!(damage, 302, "{table}: the blast at level 11");
        }
        assert_eq!(giant, [damage], "{table}: the Giant, on the ground, takes the blast");
        assert_eq!(balloon, [damage], "{table}: the Balloon, in the air beside it, takes the blast too");
    }
}

/// What a victim of the rocket shows after the landing tick: (hitpoints lost, its push ladder armed, the ladder's first
/// speed and target (native), the first speed and target `start_pushback` arms for Pushback 1800 from the king's centre).
type Pushed = (i32, bool, i32, (i32, i32), i32, (i32, i32));

/// A level-11 Blue Goblin Rocket Silo tapped on (14500, 11500): its last row's rocket flies at the red king. Ten steps
/// before it lands three red units are put down mid-deploy (`scenario_spawn_copy_deploying`), their hitpoints 5000: a
/// Knight (ground) 2000 below the king's centre and a Baby Dragon (a flier) 2000 to its right, each with its own deploy
/// time (1000 ms) to run, and a second Knight 2000 to its left with 3000 ms, so it is still waiting out a stagger when the
/// rocket lands (formation.STAGGER_WAIT: unhittable and immovable). Returns (the rocket's level-11 damage, the Knight, the
/// Baby Dragon, the waiting Knight), each read after the landing tick.
fn rocket_landing(mut cfg: BattleConfig) -> (i32, Pushed, Pushed, Pushed) {
    cfg.card_level = [11, 11];
    cfg.tower_level = [11, 11];
    let cap = cfg.calib.max_pushback_length;
    let mut s = BattleState::new(15, cfg);
    past_deploy_lockout(&mut s);
    let king = s.entities().find(|e| e.team == Team::Red && e.kind == EntityKind::KingTower).map(|e| (e.id, e.pos)).expect("the red king");
    let (kid, kpos) = king;
    s.spawn_unit_tapped(Team::Blue, "GoblinRocketSilo", n(14500, 11500), None).expect("the Goblin Rocket Silo is played");
    let silo2 = s.cards().index("GoblinRocketSilo2").expect("the silo's last row");
    let damage = s.cards().scaled(silo2, 11, s.cards().get(silo2).damage).expect("level 11");
    let at = [Vec2::new(kpos.x, kpos.y - 2000 * K), Vec2::new(kpos.x + 2000 * K, kpos.y), Vec2::new(kpos.x - 2000 * K, kpos.y)];
    let mut victims: Option<Vec<EntityId>> = None;
    let mut king_hp = s.entity(kid).expect("the king").hp;
    let mut landed = false;
    for _ in 0..450 {
        if victims.is_none() {
            let close = s.projectiles().iter().find(|p| p.team == Team::Blue && p.firer_card == Some(silo2) && dist(p.pos, p.aim) <= 10 * i64::from(p.speed));
            if let Some(p) = close {
                assert_eq!(p.push, Some((milli(1800), false)), "the rocket carries its row's Pushback");
                assert!(p.hits_air && p.hits_ground, "the rocket reaches both layers");
                let spawns = [(Team::Red, "Knight", at[0], Some(5000), None), (Team::Red, "BabyDragon", at[1], Some(5000), None), (Team::Red, "Knight", at[2], Some(5000), None)];
                victims = Some(s.scenario_spawn_copy_deploying(&spawns, &[1000, 1000, 3000]).expect("the three victims"));
            }
        }
        s.tick();
        let now = s.entity(kid).expect("the king").hp;
        if now < king_hp {
            assert!(victims.is_some(), "the rocket landed before the victims were put down");
            landed = true;
            break;
        }
        king_hp = now;
    }
    assert!(landed, "the rocket never landed on the king");
    let v = victims.expect("the victims");
    let src = (kpos.x / K, kpos.y / K);
    // Away from the king's centre, 1800 native: the Knight straight down, the Dragon straight right, the waiting Knight
    // straight left.
    let read = |id: EntityId, at: Vec2, away: (i32, i32)| -> Pushed {
        let e = s.entity(id).expect("the victim");
        assert!(e.deploying, "the victim must still be deploying: it stands where it was put");
        assert_eq!(e.pos, at, "the victim stands where it was put");
        let from = (at.x / K, at.y / K);
        let want = start_pushback(from, src, 1800, cap, None).expect("a push");
        assert_eq!(want.target, (from.0 + 1800 * away.0, from.1 + 1800 * away.1), "the law's target is 1800 away from the king");
        (5000 - e.hp, e.push_active, e.push_speed, (e.push_target.x, e.push_target.y), want.speed, want.target)
    };
    (damage, read(v[0], at[0], (0, -1)), read(v[1], at[1], (1, 0)), read(v[2], at[2], (-1, 0)))
}

/// combat.rs `fire` and `step_projectiles`: the rocket's splash takes its whole damage (1600 at level 11: 625 x 256 %) off
/// the ground Knight and the Baby Dragon in the air, and arms each one's push ladder away from the king's centre, 1800
/// native (`start_pushback`: the Knight's target 1800 below it, the Dragon's 1800 to its right). The Knight still waiting
/// out its stagger takes neither the damage nor the push. Plants: shot_splash_attacker_layers (the Dragon takes nothing),
/// shot_splash_unpushed (neither is pushed), shot_splash_pushes_the_spared (the waiting Knight is pushed).
#[test]
fn the_rocket_reaches_the_air_and_pushes_what_it_hits() {
    for (table, cfg) in configs() {
        let (damage, knight, dragon, waiting) = rocket_landing(cfg);
        assert_eq!(damage, 1600, "{table}: the rocket at level 11");
        for (who, (lost, active, speed, target, want_speed, want_target)) in [("Knight", knight), ("Baby Dragon", dragon)] {
            assert_eq!(lost, damage, "{table}: the {who} takes the rocket");
            assert!(active, "{table}: the {who}'s push ladder is armed");
            assert_eq!((speed, target), (want_speed, want_target), "{table}: the {who}'s ladder");
        }
        assert_eq!((waiting.0, waiting.1), (0, false), "{table}: the Knight waiting out its stagger takes neither the rocket nor its push");
    }
}
