//! combat.GUARD_KNOCKED_CHARGE: a Little Prince's guard knocked back on its first charge frame (state.rs `guard_moves`,
//! `GuardRun::ghost`, `GuardRun::knock_last`; card.rs GUARD_LADDER_LANDING_TICKS).
//!
//! THE LAW, measured on client 16.635 (parity r103, Live's 16.635 battles; the ledger has the rows): the guard takes no
//! charge step while the knockback carries it, and its charge ends with the knockback, whatever its clock has reached:
//! the knockback's closing step (its ladder's step back, the tick after the last tick it holds the guard) drops the
//! charge's route, and the charge lands on the next tick. The guard is then freed as any landed guard is, so its first
//! walk step comes 4 ticks after the closing step. In 20261103-174413-A a Fireball knocked a guard on its age 5: the
//! slide's closing step came on t347 and the guard's first walk step on t351.
//!
//! THE SCENE (tests/little_prince.rs's `guard_fireball`, on 16.635's table): a blue Little Prince (level 16) held at
//! (9000, 12500) and pressed on the scene's tick 40; a red Fireball (level 11) cast 600 north of the guard's birth point,
//! on each cast tick that lands its hit on the guard's ages 3 .. 6, so its knockback still runs on the guard's first charge
//! frame (age 7). C is the knockback's closing step (the guard's first step north after its slide south), F the guard's
//! first step after C. WHAT IS PINNED:
//!   1. the shipped value (client16635_lands_after_ladder): F = C + 4 for every such cast tick;
//!   2. client16635_knock_replaces_charge (the old value, the vacuity check): F follows the charge's clock, not the
//!      knockback, so F - C is not 4 for every such cast tick;
//!   3. the shipped value is client16635_lands_after_ladder.
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --test guard_knocked_landing`):
//!   * `ladder_landing_late` -- the guard lands a tick later, 3 ticks after the last tick its knockback holds it: (1) goes
//!     red.
//!   * `ladder_landing_unread` -- the guard lands with its charge's clock: (1) goes red.
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::card::CardDb;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleConfig, BattleState, Calib, CardTable, GuardKnockedCharge};
use royalesim::Team;

const AT: (i32, i32) = (9000, 12500);

/// One tick of the guard: its age (ticks since its first frame), its point, its hitpoints.
type Row = (u32, Vec2, i32);

fn n(p: (i32, i32)) -> Vec2 {
    Vec2::new(p.0 * K, p.1 * K)
}

/// 16.635's table: blue's Little Prince at level 16, red's Fireball at level 11, under combat.GUARD_KNOCKED_CHARGE = `arm`.
fn config16635(arm: GuardKnockedCharge) -> BattleConfig {
    let table = CardTable::Client160635007Nov03;
    let mut cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    cfg.calib.card_table = table;
    cfg.calib.guard_knocked_charge = arm;
    cfg.decks = [vec!["LittlePrince".into(), "Knight".into()], vec!["Fireball".into(), "Knight".into()]];
    cfg.card_level = [16, 11];
    cfg.tower_level = [16, 16];
    cfg
}

/// The Little Prince held at AT and pressed on the scene's tick 40, under `arm`; when `cast`, a red Fireball cast on that
/// tick at `aim`: the guard's rows from its first frame through its age 40.
fn guard_rows(arm: GuardKnockedCharge, cast: Option<(u32, Vec2)>) -> Vec<Row> {
    let mut s = BattleState::try_new(0, config16635(arm)).expect("the decks load");
    past_deploy_lockout(&mut s);
    s.scenario_set_elixir_milli(Team::Blue, 10_000);
    let lp = s.scenario_spawn_now(Team::Blue, "LittlePrince", n(AT), None).expect("the Little Prince");
    for _ in 0..30 {
        assert!(s.debug_set_pos(lp, n(AT)));
        s.tick();
    }
    let mut first: Option<u32> = None;
    let mut rows = Vec::new();
    for k in 0..120u32 {
        if s.entity(lp).is_some() {
            assert!(s.debug_set_pos(lp, n(AT)));
        }
        if let Some((_, aim)) = cast.filter(|c| c.0 == k) {
            s.spawn_unit(Team::Red, "Fireball", aim, None).expect("the Fireball");
        }
        if k == 40 {
            s.press_ability_button(Team::Blue, 0).expect("the press");
        }
        s.tick();
        let Some((p, hp)) = find_live(&s, Team::Blue, "ChampionGuard").first().map(|e| (e.pos, e.hp)) else { continue };
        let f = *first.get_or_insert(s.tick_count() - 1);
        let age = s.tick_count() - 1 - f;
        rows.push((age, p, hp));
        if age >= 40 {
            break;
        }
    }
    rows
}

/// (H, C, F) of a guard's rows: the age its hitpoints first drop, its knockback's closing step (its first step north after
/// it slid south) and its first step after C.
fn slide_end(rows: &[Row]) -> Option<(u32, u32, u32)> {
    let h = rows.windows(2).find(|w| w[1].2 < w[0].2).map(|w| w[1].0)?;
    let after: Vec<(u32, Vec2, Vec2)> = rows.windows(2).filter(|w| w[1].0 > h).map(|w| (w[1].0, w[0].1, w[1].1)).collect();
    let slid = after.iter().position(|w| w.2.y < w.1.y)?;
    let c = after.iter().skip(slid).find(|w| w.2.y > w.1.y).map(|w| w.0)?;
    let f = after.iter().find(|w| w.0 > c && w.2 != w.1).map(|w| w.0)?;
    Some((h, c, f))
}

#[test]
fn a_guard_knocked_into_its_charge_lands_on_the_tick_after_its_knockback_ends() {
    let new = GuardKnockedCharge::Client16635LandsAfterLadder;
    let bare = guard_rows(new, None);
    let birth = bare.first().expect("the scene drifted: no guard").1;
    let aim = Vec2::new(birth.x, birth.y + 600 * K);
    let casts: Vec<u32> = (0..60u32)
        .filter(|&c| slide_end(&guard_rows(new, Some((c, aim)))).is_some_and(|e| (3..=6).contains(&e.0)))
        .collect();
    assert!(casts.len() >= 2, "the scene drifted: the cast ticks that land the Fireball on the guard's ages 3 .. 6: {casts:?}");
    let mut old_gaps = Vec::new();
    for &c in &casts {
        let rows = guard_rows(new, Some((c, aim)));
        let (_, close, f) = slide_end(&rows).expect("the knocked guard's slide");
        assert_eq!(f - close, 4, "client16635_lands_after_ladder: the first step after the closing step (cast {c}): {rows:?}");
        let old = guard_rows(GuardKnockedCharge::Client16635KnockReplacesCharge, Some((c, aim)));
        let (_, old_close, old_f) = slide_end(&old).expect("the knocked guard's slide under the old value");
        old_gaps.push(old_f - old_close);
    }
    assert!(
        old_gaps.iter().any(|&g| g != 4),
        "client16635_knock_replaces_charge (the vacuity check): the first step after the closing step came 4 later for every \
         cast {casts:?}: {old_gaps:?}"
    );
}

/// Since parity r103 (client16635_knock_replaces_charge from parity r93, charges before it; client 15.535.29 keeps charges).
#[test]
fn the_shipped_value_is_client16635_lands_after_ladder() {
    assert_eq!(Calib::shipped().guard_knocked_charge, GuardKnockedCharge::Client16635LandsAfterLadder);
    let table = CardTable::Client160635007Nov03;
    let cfg = BattleConfig::with_cards(CardDb::load_table(table).expect("the table loads"));
    assert_eq!(cfg.calib.guard_knocked_charge, GuardKnockedCharge::Client16635LandsAfterLadder);
}
