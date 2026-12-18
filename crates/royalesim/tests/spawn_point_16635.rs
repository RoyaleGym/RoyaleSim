//! WHERE ONE SPAWNED UNIT STANDS (state.rs `single_spawn_point`, `spawn_square_refused`, `spawn_inset`):
//! spawner.RELEASE_WATER_POINT = client16635_x_plus_1 and spawner.SPAWN_POINT_INSET = client16635_250, on the tables of client
//! 16.635 and newer.
//!
//! THE LAW, measured on recorded battles of client 16.635: one unit spawned on a point of its own stands on it, or one unit to
//! its right when a cell under (x - 1 .. x, y - 1 .. y) is water or outside the arena, whatever its side (100 of 100 on river
//! water; 86 of 86 on a bridge's cells on the point); and every spawned unit is held to 250 .. 17750 and 250 .. 31750 (22 of
//! 22 beyond the line).
//!
//! PLANTS (`RUSTFLAGS='--cfg clash_plant="NAME"' CARGO_TARGET_DIR=target/plant cargo test --profile gate --test
//! spawn_point_16635`):
//!   - wet_child_unmoved -> `a_furnace_spirit_over_the_river_stands_one_unit_to_the_right` red (it keeps the point);
//!   - spawn_point_uninset -> `an_evolved_furnaces_spirit_beside_the_wall_is_held_250_inside` red (it stands past 17750).
#![allow(unexpected_cfgs)]
mod common;

use common::*;
use royalesim::fixed::{Vec2, SUBTILE_PER_MILLITILE as K};
use royalesim::state::{BattleState, CardTable, ReleaseWaterPoint, SpawnPointInset};
use royalesim::{EntityId, Team};

fn n(x: i32, y: i32) -> Vec2 {
    Vec2::new(x * K, y * K)
}

/// Where the first spirit of a `team` Furnace held at `at` stands on its first frame, from where the Furnace stands then
/// (its step of that tick taken), native.
fn first_spirit(water: ReleaseWaterPoint, table: CardTable, team: Team, at: (i32, i32)) -> (i32, i32) {
    let mut cfg = config();
    cfg.calib.release_water_point = water;
    cfg.calib.card_table = table;
    let mut s = BattleState::new(0, cfg);
    s.spawn_unit(team, "FirespiritHut", n(at.0, at.1), None).expect("the Furnace");
    s.tick();
    let f = find_live(&s, team, "FirespiritHut")[0].id;
    for _ in 0..60 {
        assert!(s.debug_set_pos(f, n(at.0, at.1)));
        s.tick();
        if let Some(e) = s.entities().find(|e| e.spawned_by == Some(f)) {
            let p = s.entity(f).expect("the Furnace").pos;
            return ((e.pos.x - p.x) / K, (e.pos.y - p.y) / K);
        }
    }
    panic!("no spirit in 60 ticks");
}

/// A Furnace's spirit stands 1500 ahead of it: over the river one unit right of that point, for both sides; on a bridge's cell,
/// and on the tables of older clients, on the point. Plant: wet_child_unmoved.
#[test]
fn a_furnace_spirit_over_the_river_stands_one_unit_to_the_right() {
    use ReleaseWaterPoint::{Client16635KeptOnWater as Kept, Client16635XPlus1 as Step};
    let now = CardTable::Client160635007Nov03;
    assert_eq!(first_spirit(Step, now, Team::Blue, (8500, 14000)), (1, 1500), "side 0, on water");
    assert_eq!(first_spirit(Step, now, Team::Red, (9500, 18000)), (1, -1500), "side 1, on water: to the right of the arena's frame");
    assert_eq!(first_spirit(Step, now, Team::Blue, (3500, 14000)), (0, 1500), "a bridge's cell is dry");
    assert_eq!(first_spirit(Step, now, Team::Blue, (9000, 12000)), (0, 1500), "on land");
    assert_eq!(first_spirit(Kept, now, Team::Blue, (8500, 14000)), (0, 1500), "the old arm keeps the point");
    assert_eq!(first_spirit(Step, CardTable::Client160402017Install, Team::Blue, (8500, 14000)), (0, 1500), "a table before 16.635 plays the old arm");
}

/// The x (native) of the quick spirits an Evo Furnace held at `at` launches while it attacks a Golem, each on its first frame.
fn quick_spirits(arm: SpawnPointInset, at: (i32, i32)) -> Vec<i32> {
    let mut cfg = config();
    cfg.decks = [vec!["FirespiritHut".into(), "Knight".into()], vec!["Knight".into()]];
    cfg.forms = [vec![1, 0], Vec::new()];
    cfg.calib.spawn_point_inset = arm;
    if arm == SpawnPointInset::EachPathsOwn {
        // the land search after a launched spirit's first step (the water key's) holds it inside too
        cfg.calib.release_water_point = ReleaseWaterPoint::Client16635KeptOnWater;
    }
    under_16635(&mut cfg);
    let mut s = BattleState::new(7, cfg);
    past_deploy_lockout(&mut s);
    s.spawn_unit(Team::Blue, "FirespiritHut_EV1", n(at.0, at.1), None).expect("the Furnace");
    s.tick();
    let f = find_live(&s, Team::Blue, "FirespiritHut_EV1")[0].id;
    let gat = n(at.0, at.1 + 4000);
    let g = s.scenario_spawn_now(Team::Red, "Golem", gat, None).expect("a red Golem");
    let (mut seen, mut out): (Vec<EntityId>, Vec<i32>) = (Vec::new(), Vec::new());
    for _ in 0..140 {
        assert!(s.debug_set_pos(f, n(at.0, at.1)) && s.debug_set_pos(g, gat));
        let top = s.entity(g).expect("the Golem").max_hp;
        assert!(s.debug_set_hp(g, top));
        s.tick();
        for e in s.entities().filter(|e| e.spawned_by == Some(f)) {
            if !seen.contains(&e.id) {
                seen.push(e.id);
                // behind the Furnace: the launched ones, not its interval's 1500 ahead
                if e.pos.y < n(0, at.1).y {
                    out.push(e.pos.x / K);
                }
            }
        }
    }
    out
}

/// An Evo Furnace 1499 from the wall launches its first quick spirit to x 17999: it is made at 17750 and takes its first step
/// from there (at most 120). Plant: spawn_point_uninset.
#[test]
fn an_evolved_furnaces_spirit_beside_the_wall_is_held_250_inside() {
    let held = quick_spirits(SpawnPointInset::Client16635Inset250, (16500, 10000));
    assert!(held.len() >= 2 && held.iter().all(|x| (250..=17750).contains(x)), "held inside: {held:?}");
    assert!(held.iter().any(|x| *x > 17600), "one was launched at the wall: {held:?}");
    let free = quick_spirits(SpawnPointInset::EachPathsOwn, (16500, 10000));
    assert!(free.iter().any(|x| *x > 17750), "the old arm leaves it past the line: {free:?}");
    assert_eq!(config().calib.spawn_point_inset, SpawnPointInset::Client16635Inset250, "shipped");
}
