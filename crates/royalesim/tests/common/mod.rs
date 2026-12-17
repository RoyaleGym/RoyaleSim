//! Shared helpers for the royalesim integration tests.
//!
//! THE DATA GATE: every battle here loads the real
//! data/derived/cards.json through the one card loader (`CardDb::load_repo`) and
//! panics if it is absent or came from the fallback set. A battle test on the
//! fallback cards would be simulating a different game and passing anyway.
//!
//! NOTHING HERE COPIES A CARD STAT OR A CALIBRATION VALUE. Where a test needs a
//! number (a range, a radius, a sight) it reads it from the loaded CardDb or
//! `Calib::shipped()`.
#![allow(dead_code)]
#![allow(unexpected_cfgs)]

use royalesim::arena::Arena;
use royalesim::card::{CardDb, CardSource};
use royalesim::entity::EntityKind;
use royalesim::fixed::Vec2;
use royalesim::state::{footprint_of, BattleConfig, BattleState, EntityView};
use royalesim::{EntityId, Phase, Team, LEGACY_TICK_PHASES, TICK_PHASES};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// data/derived/cards.json, loaded once per test binary. Panics (never falls
/// back) if the derived data is missing: regenerate it with tools/extract_cards.py.
pub fn cards() -> CardDb {
    static CELL: OnceLock<CardDb> = OnceLock::new();
    CELL.get_or_init(|| {
        let db = CardDb::load_repo().unwrap_or_else(|e| {
            panic!("data/derived/cards.json unavailable ({e}); run tools/extract_cards.py -- refusing to test on fallback cards")
        });
        assert_eq!(db.source, CardSource::DerivedJson);
        assert!(!db.towers_from_fallback, "cards.json has no towers; the fallback towers are not the game's");
        assert!(db.cards.len() >= 20, "cards.json parsed to only {} simulable cards", db.cards.len());
        db
    })
    .clone()
}

pub fn config() -> BattleConfig {
    BattleConfig::with_cards(cards())
}

/// CLIENT 16.635'S ARMS ON `cfg`'S OWN CARDS: cards.CARD_TABLE names the 16.635 table, which the arms shipped from that
/// client's battles ask for (`CardTable::follows_client_16635`; on the 15.535.29 table, `config`'s, they play as the arms
/// before them), while the battle runs the cards it was given. For a scene written on `config`'s cards whose subject is one
/// of those arms. Such a battle must not be saved and loaded: the save would name a table it did not run.
pub fn under_16635(cfg: &mut BattleConfig) {
    cfg.calib.card_table = royalesim::state::CardTable::Client160635007Nov03;
}

/// THE 16.635 TABLE UNDER THE SHIPPED LEDGER: its card values and that client's arms.
pub fn config_16635() -> BattleConfig {
    let db = CardDb::load_table(royalesim::state::CardTable::Client160635007Nov03).expect("the 16.635 table");
    let calib = calib_for_table(&db);
    let mut cfg = BattleConfig::with_cards(db);
    cfg.calib = calib;
    cfg
}

/// THE 17.456 CLIENT'S CALIBRATION: the shipped ledger under `client_arms("17.456")`, its table (cards.CARD_TABLE =
/// client172612006) and the pulse arm its per-hit buffs need (status.BUFF_PULSE_AMOUNT = per_pulse).
pub fn calib_17456() -> royalesim::state::Calib {
    let o = royalesim::client_arms::client_overrides("17.456").expect("the 17.456 client");
    royalesim::state::Calib::shipped_with_overrides(&o).expect("its overrides apply").0
}

/// THE 17.456 CLIENT'S SEASON 90 CALIBRATION: the shipped ledger under `client_arms("17.456-20261207")`, its table
/// (cards.CARD_TABLE = client172612006_20261207) and per_pulse.
pub fn calib_17456_20261207() -> royalesim::state::Calib {
    let o = royalesim::client_arms::client_overrides("17.456-20261207").expect("the 17.456 Season 90 client");
    royalesim::state::Calib::shipped_with_overrides(&o).expect("its overrides apply").0
}

/// The calibration of a battle on `db` in a test that runs the 16.635 and the 17.456 tables side by side, each under
/// its own client's arms: the engine's 17.456 table (its `version`, whatever records a test patched) takes
/// `calib_17456`, its Season 90 table `calib_17456_20261207`, any other the shipped ledger with cards.CARD_TABLE =
/// client160635007_20261103 (the 16.635 table).
pub fn calib_for_table(db: &CardDb) -> royalesim::state::Calib {
    if db.version == royalesim::card::CARDS_172612006_VERSION {
        return calib_17456();
    }
    if db.version == royalesim::card::CARDS_172612006_20261207_VERSION {
        return calib_17456_20261207();
    }
    let mut c = royalesim::state::Calib::shipped();
    c.card_table = royalesim::state::CardTable::Client160635007Nov03;
    c
}

/// The shipped config with the FRAME-PLANNED pathfinder, the FIXED-DISTANCE
/// knockback and the OWN-FRAME formation clamp selected. The shipped search
/// (path16402.rs, pathfinding.PATH_SEARCH = client16402) reproduces the client's recorded
/// routes and is NOT seat-symmetric -- its scan and
/// neighbour orders are in absolute arena coordinates, so rotated twins can publish
/// different equal-cost routes. The shipped knockback (move16402.rs, the measured
/// ladder) is frame-free arithmetic except at two absolute-frame points the game
/// has: the zero-vector direction (knockback.ZERO_VECTOR_DIRECTION =
/// client16402_x_by_id_parity, +-x by id parity) and the water ejection's first-minimum
/// tie (rows from the top). Every seat-symmetry gate (tests/mirror.rs,
/// tests/setup_spawn_order.rs) measures the OTHER systems under this config; the
/// measured route asymmetry is pinned by mirror.rs
/// `the_shipped_search_is_absolute_grid_not_seat_symmetric`, the ladder's symmetry
/// off those two points by tests/knockback16402.rs.
pub fn symmetric_config() -> BattleConfig {
    let mut c = config();
    c.calib.path_search = royalesim::state::PathSearch::TraceFittedAstar;
    c.calib.knock_law = royalesim::state::KnockLaw::FixedDistance;
    c.calib.knock_stacking = royalesim::state::KnockStacking::VectorSum;
    c.calib.knock_zero_vector = royalesim::state::KnockZeroVector::CasterForward;
    // The launch recoil (knockback.ATTACK_PUSHBACK = ladder_away_from_target) IS the 16.402 ladder, which has no code
    // under the fixed-distance knockback: the loader refuses that pairing. Its old arm, none, goes with the pair (py.rs
    // `selected_calib` selects the same), and the result is checked as the loader checks a ledger, at the end.
    #[cfg(not(clash_plant = "symmetric_config_keeps_attack_recoil"))]
    {
        c.calib.attack_pushback = royalesim::state::AttackPushback::None;
    }
    // The summon formation's ground clamp (formation.GROUND_Y_CLAMP): the shipped
    // per-side formula is the measured one and is not the rotation of itself at the
    // back edge; the own-frame arm is (tests/formations.rs pins both).
    c.calib.formation_ground_y_clamp = royalesim::state::GroundYClamp::DeployColumnRangeOwnFrame;
    // The summon formation's deploy point (formation.GROUND_DEPLOY_POINT): the
    // measured one-unit offsets are a SEAT asymmetry in y and an ABSOLUTE-frame one
    // in x, on a ground summon only, so a rotation gate would be measuring them
    // rather than the system under test. `none` lays the ring on the tap itself,
    // which is what a flying summon measures on both seats.
    c.calib.formation_ground_deploy_point = royalesim::state::GroundDeployPoint::None;
    // The illegal troop tap (placement.ILLEGAL_TROOP_TAP): refuse, the scenario API's unrelocated placement. A relocating arm
    // stacks distinct taps that land on one tile, and a stacked pair's split then reads the scene's creation order, not the
    // system under test (parity r97: mirror_vines_and_void parted at tick 1 under client16635_nearest_legal_tile, its Knight
    // stacked on its Giant on both seats and split 312.5 native by team_seq against the reversed Red creation order).
    c.calib.illegal_troop_tap = royalesim::state::IllegalTroopTap::Refuse;
    // The death-spawn slide (spawner.DEATH_SPAWN_PUSHBACK): client_ring_slide, the shipped arm
    // since the round-6 flip, lays its ring in the ABSOLUTE frame for both seats, so a Red death
    // is not the rotation of a Blue one. This selects the old arm, not_read. Battle::new's
    // `death_spawn_pushback` kwarg is the Python selector, and the name is in py.rs
    // SYMMETRY_SELECTABLE_CALIB_FIELDS (mirror.rs `every_asymmetric_calib_key_is_selectable_from_python`).
    c.calib.death_spawn_pushback = royalesim::state::DeathSpawnPushback::NotRead;
    // A summon member's first tower (targeting.FIRST_TOWER_PICK): client_spawn_lane flips a member's lane
    // against its deploy point in ABSOLUTE coordinates, as measured, so a member between x 9005 and 9495 of a
    // deploy at 9500 flips and its rotated twin does not. client_spawn_lane_own_frame runs the same rule in the
    // owner's frame. mirror.rs `a_summon_on_the_flip_band_is_symmetric_only_in_its_own_frame` deploys there.
    c.calib.first_tower_pick = royalesim::state::FirstTowerPick::ClientSpawnLaneOwnFrame;
    // A troop tap at the own crown towers (placement.TROOP_TOWER_TAPS): the shipped client16402_half_open_relocate
    // judges the own king block HALF-OPEN in ABSOLUTE coordinates, as measured, so a tap on its max edge is legal for
    // one seat and its rotated twin is not. closed_block, the old arm, is the same for both seats.
    c.calib.placement_troop_tower_taps = royalesim::state::TroopTowerTaps::ClosedBlock;
    // A troop or spell tap (placement.TAP_SNAP): the shipped client16402_tile_centre takes a tap at its tile's centre,
    // and a tap on a tile BOUNDARY snaps up for one seat and down for its rotated twin (a tap at own y 11000 is taken
    // at own 11500 for Blue and own 10500 for Red), so a rotation gate would be measuring its own scene's geometry. The
    // client's taps are tile indices and never on a boundary. none, the old arm, takes the raw tap for both seats.
    // Battle::new's `tap_snap` kwarg is the Python selector (py.rs SYMMETRY_SELECTABLE_CALIB_FIELDS).
    c.calib.placement_tap_snap = royalesim::state::TapSnap::None;
    // An even-footprint building's snap (placement.SNAP_EVEN_CORNER): the shipped absolute floors the tap in the ARENA's
    // frame, as client 15.535.29 does, so a 2x2 box tapped at a point takes one corner for Blue and the other for its
    // rotated twin. placer_frame, the old arm, floors in each placer's own frame. No kwarg: calibration_overrides
    // {"placement.SNAP_EVEN_CORNER": "placer_frame"} reaches it.
    c.calib.placement_snap_even = royalesim::state::PlacementSnapEven::PlacerFrame;
    // A troop tap on an own building (placement.TROOP_BUILDING_TAPS): the shipped as_tower_tap moves it off the box as
    // a tap on an own crown tower is moved, by placement.TOWER_TAP_PUSH's measured axis push, which reads arena
    // coordinates. not_relocated, the old arm, judges the tap where it is for both seats. No kwarg:
    // {"placement.TROOP_BUILDING_TAPS": "not_relocated"}.
    c.calib.placement_troop_building_taps = royalesim::state::TroopBuildingTaps::NotRelocated;
    // A rolling hit's shape (spells.ROLLING_HIT_SHAPE): the shipped client15535_max_y_edge_open leaves the swept
    // rectangle's max-y edge open in ARENA coordinates, as measured, so an exact front-edge touch is a miss for a +y
    // roll and a hit for its rotated twin. rect_vs_circle_edge, the old arm, closes every edge for both seats. No
    // kwarg: {"spells.ROLLING_HIT_SHAPE": "rect_vs_circle_edge"} (py.rs SYMMETRY_SELECTABLE_CALIB_FIELDS).
    c.calib.rolling_hit_shape = royalesim::state::RollHitShape::RectVsCircleEdge;
    // A landing spell's ring (spells.RELEASE_GROUND_POINT): the shipped client16402_one_unit moves the Goblin Barrel's ring
    // one unit as formation.GROUND_DEPLOY_POINT moves a summon's, a seat asymmetry in y and an absolute one in x. none,
    // the old arm, lays it on the landing point for both seats. No kwarg: {"spells.RELEASE_GROUND_POINT": "none"}.
    c.calib.release_ground_point = royalesim::state::ReleaseGroundPoint::None;
    // THE c4 FLIP'S ASYMMETRIC ARMS (parity r66 shipped the 15.535.29 arms for client 16.402; parity's r68 probe ran each
    // flipped key alone under the pre-flip symmetric config over every file that calls this). An equal-distance tie
    // (targeting.EQUAL_DISTANCE_TIE): the shipped client15535_later_created breaks it by creation order, which a mirrored
    // scene's seats do not share (mirror.rs's equidistant and Zap / Arrows / Barrel scenes); own_frame_high_x keys it in
    // the attacker's frame.
    c.calib.equal_distance_tie = royalesim::state::EqualDistanceTie::OwnFrameHighX;
    // A line formation (formation.LINE_FRAME, formation.LINE_CENTRE_SEARCH): the shipped client15535_y_reflection lays a
    // Red line as Blue's reflected in y, not rotated, and client15535_interleaved_first_ring searches its centre in the
    // arena's order (formations.rs's ring rotation, the Royal Hogs); rotation and ring_corner_walk are the same for both
    // seats.
    c.calib.line_frame = royalesim::state::LineFrame::Rotation;
    c.calib.line_centre_search = royalesim::state::LineCentreSearch::RingCornerWalk;
    // A building or troop tap relocated off a box with two equally near fits (placement.RELOCATION_TIE_ORDER,
    // placement.TROOP_RELOCATION_TIE_ORDER): the shipped client15535_interleaved_ring and client15535_arena_clockwise take
    // the tie in the ARENA's order; placer_frame_first_found takes it in the placer's frame, so the seats mirror.
    c.calib.relocation_tie_order = royalesim::state::RelocationTieOrder::PlacerFrameFirstFound;
    c.calib.troop_relocation_tie_order = royalesim::state::TroopRelocationTieOrder::PlacerFrameFirstFound;
    // A tap on a building's box (placement.ENEMY_BUILDING_TAPS): the shipped client15535_tile_box_ring floors every box's
    // low corner to the tile grid in ARENA coordinates, which moves an off-grid building's box (a hero's turret) one way
    // for Blue and the other for its rotated twin; ignored centres every box on its building's point.
    c.calib.placement_enemy_building_taps = royalesim::state::EnemyBuildingTaps::Ignored;
    // A deploy at explicit offsets (formation.EXPLICIT_OFFSETS_FRAME, the Three Musketeers): the shipped
    // owner_frame_negated_side1_left_lane_x_mirror mirrors x for side 1 on its own left lane alone, as measured, so a Red deploy
    // there is not the rotation of its Blue twin; owner_frame_negated, the old arm, is the same for both seats. No kwarg:
    // {"formation.EXPLICIT_OFFSETS_FRAME": "owner_frame_negated"} (py.rs SYMMETRY_SELECTABLE_CALIB_FIELDS).
    c.calib.explicit_offsets_frame = royalesim::state::ExplicitOffsetsFrame::OwnerFrameNegated;
    // An Evo Skeleton Barrel's drop offsets (spawner.EVO_BARREL_OFFSET_FRAME): the shipped client16635_x_as_written keeps x as
    // written and turns y with the side, so a Red drop is not the rotation of a Blue one; owner_frame, the old arm, turns both.
    // No kwarg: {"spawner.EVO_BARREL_OFFSET_FRAME": "owner_frame"} (py.rs SYMMETRY_SELECTABLE_CALIB_FIELDS).
    c.calib.evo_barrel_offset_frame = royalesim::state::EvoBarrelOffsetFrame::OwnerFrame;
    // An Arrows wave (spells.WAVE_AREA_MODEL): the shipped client16635_ring_chain (parity r107) gives each cast its own draws
    // of the battle's generator and lays the ring out unmirrored, as the client does, so a Red volley is not the rotation of
    // its Blue twin's (mirror.rs `mirror_zap_arrows_and_goblin_barrels_from_both_seats` parted on its tick 21);
    // single_disc_one_hit_per_wave, the old arm, lands each wave on the tap for both seats. No kwarg:
    // {"spells.WAVE_AREA_MODEL": "single_disc_one_hit_per_wave"} (py.rs SYMMETRY_SELECTABLE_CALIB_FIELDS).
    c.calib.wave_area_model = royalesim::state::WaveAreaModel::SingleDiscOneHitPerWave;
    c.calib.validate().unwrap_or_else(|e| panic!("symmetric_config() is a calibration the loader refuses: {e}"));
    c
}

/// A position in hundredths of a tile.
pub fn t(x100: i32, y100: i32) -> Vec2 {
    Vec2::from_tiles_100(x100, y100)
}

/// The SEAT mirror of a Blue position for Red: the 180-degree rotation
/// (W - x, H - y). NOT the y-reflection (x, H - y), and not (W - x, y).
pub fn mirror(s: &BattleState, p: Vec2) -> Vec2 {
    let a = s.arena();
    Vec2::new(a.width - p.x, a.height - p.y)
}

/// (x, H - y): the point on the SAME engine lane on the other side of the river.
/// A placement helper for head-on scenarios (two units meeting on one bridge),
/// NOT a symmetry: under the seat rotation a unit's twin is on the other bridge.
pub fn same_lane_opposite(s: &BattleState, p: Vec2) -> Vec2 {
    Vec2::new(p.x, s.arena().height - p.y)
}

/// How far a knockback ladder (move16402.rs `ladder_speed`, the 25-per-tick countdown,
/// the step `min(speed, dist, 250)`, the final back-step) carries a unit whose target
/// is `l` NATIVE units away, in native units -- derived from the law, never pasted:
/// `25n(n-1)/2 - 25` when the ladder covers `l`, less when a step is cut by the 250 cap.
pub fn ladder_travel(l: i32) -> i32 {
    let mut rem = royalesim::move16402::ladder_speed(l);
    let (mut dist, mut total) = (l, 0);
    loop {
        rem -= royalesim::move16402::PUSHBACK_DECEL;
        let step = rem.min(dist.max(1)).min(250);
        total += step;
        dist -= step;
        if rem < 0 {
            return total;
        }
    }
}

/// The ticks a ladder for `l` native units runs: one per speed value down to 0, plus
/// the back-step tick.
pub fn ladder_ticks(l: i32) -> i32 {
    royalesim::move16402::ladder_speed(l) / royalesim::move16402::PUSHBACK_DECEL + 1
}

/// The distance a landed push of `push` SUBTILES finally carries a unit, subtiles,
/// under `calib`'s knockback.DISPLACEMENT_LAW.
pub fn knock_carry(calib: &royalesim::state::Calib, push: i32) -> i32 {
    use royalesim::fixed::SUBTILE_PER_MILLITILE as K;
    match calib.knock_law {
        royalesim::state::KnockLaw::FixedDistance => push,
        royalesim::state::KnockLaw::Client16402 => ladder_travel(push / K) * K,
    }
}

pub fn card_stat<'a>(s: &'a BattleState, name: &str) -> &'a royalesim::card::CardDef {
    let db = s.cards();
    db.get(db.index(name).unwrap_or_else(|| panic!("card {name} not simulable")))
}

/// Tick until `pred` holds or `max` ticks pass. Returns ticks run.
pub fn run_until(s: &mut BattleState, max: u32, mut pred: impl FnMut(&BattleState) -> bool) -> u32 {
    for k in 0..max {
        if pred(s) {
            return k;
        }
        s.tick();
    }
    max
}

/// Whether a snapshot field is hashed. `edit` changes one field of `s`'s save and nothing else; the edited save keeps
/// the hash `save()` wrote. If the field is hashed, the load's self-check refuses the edited save (save_load.rs
/// `load_rejects_corruption_and_foreign_card_data` pins that refusal). If it is not hashed, the edited save loads.
///
/// An edited save cannot load, so the refusal is the evidence. The helper first proves that the JSON round trip alone
/// loads to the same state and that the edit changed something, so a refusal comes from the edit.
pub fn edit_is_hashed(s: &BattleState, edit: impl FnOnce(&mut serde_json::Value)) -> bool {
    let mut v: serde_json::Value = serde_json::from_slice(&s.save()).expect("a snapshot is JSON");
    let same = BattleState::load(&serde_json::to_vec(&v).unwrap()).unwrap_or_else(|e| panic!("the unedited save does not load: {e}"));
    assert_eq!(same.state_hash(), s.state_hash(), "the unedited save loads to another state");
    let before = v.clone();
    edit(&mut v);
    assert_ne!(v, before, "the edit changed nothing");
    match BattleState::load(&serde_json::to_vec(&v).unwrap()) {
        Ok(_) => false,
        Err(e) => {
            assert!(e.starts_with("snapshot self-check failed"), "the edited save was refused for another reason: {e}");
            true
        }
    }
}

pub fn find_live<'a>(s: &'a BattleState, team: Team, card: &str) -> Vec<EntityView<'a>> {
    s.entities().filter(|e| e.team == team && e.card == card).collect()
}

// ---------------------------------------------------------------------------
// invariants

/// Overlap tolerances, stated so the gate can be argued with.
///
/// WHY PERSISTENCE AND NOT A CEILING: an enemy may legally be deployed on top of
/// a troop (only buildings block a deploy), which creates ANY overlap in the
/// Spawn phase, and SEPARATION_ITERATIONS is one pass (calibration, guess). So a
/// single-tick ceiling is not an invariant of this engine. What is: separation
/// CONVERGES -- a deep overlap does not survive long. Measured on the
/// scripted battle (seed 0xC1A5): max consecutive ticks a pair spent
/// above 25% / 50% / 100% of the smaller radius = 23 / 12 / 1, with a single
/// 180% tick from a Giant deployed onto a Hog-Valkyrie column. The limits below
/// are those measurements with margin, not a fit to the answer.
#[derive(Clone, Copy, Debug)]
pub struct Tolerance {
    /// (percent of the smaller radius, max consecutive ticks a pair may exceed it)
    pub limits: [(i64, u32); 2],
}

pub const DEFAULT_TOLERANCE: Tolerance = Tolerance { limits: [(50, 20), (100, 3)] };

/// THE LIVE GAME'S CROWDS OVERLAP MORE THAN A NAIVE SEPARATION MODEL ALLOWS.
/// Measured over every 16.402 capture in the trace corpus (troop pairs, deploying
/// units excluded): overlaps above 50 % of the smaller radius run up to 207 consecutive
/// ticks, above 100 % up to 42, above 150 % up to 24 (histogram: 811 pair-ticks in
/// 50-75 %, 275 in 100-125 %, 178 at 200 % or more). Under the shipped contact law
/// (move16402.rs: the mean push is capped at 150 native units per tick and buildings
/// carry no Mass) the engine reproduces that, so its invariant is a looser sanity
/// bound: nothing may sit at 100 % for longer than 95 ticks or at 150 % for 90.
///
/// THE 90 IS A CHARACTERISATION OF A KNOWN DEFECT AND NOT A CLAIM ABOUT THE GAME.
/// It was 40 until 2026-09-23. What changed is not the game and not the engine's contact
/// law: `match.START_MANA` was promoted to the measured 6, both sides play a different
/// battle, and the different battle walked into `movement.ATTACKING_UNIT_MOVEMENT = frozen`,
/// the arm that shipped until 2026-09-24: the engine skipped the whole move pass for a unit
/// whose attack phase held it, so nothing could separate an attacking crowd, and the scripted battle's
/// Skeleton Army sat above 150 % for 87 consecutive ticks, peaking at 193 %. The 90 has NOT
/// been re-measured under separation_only, which ships since then. (The first
/// report of this said 41 ticks, which was where the OLD limit tripped rather than how long
/// the run was: a limit that fails fast cannot measure what it is failing on, and the number
/// it prints is its own threshold plus one.)
///
/// THE INVARIANT IS NOT TOO STRICT, which is why this is a characterisation rather than a
/// correction. Measured over the 73-fixture replay corpus, same-layer troop pairs with
/// deploying ticks excluded: 222 pairs exceed 150 %, and the longest run is SIX ticks for
/// every one of them but a single outlier at 120. The engine's 41 is far outside what the
/// game does. 90 is the engine's own measured worst of 87 plus a small margin, so the bound
/// catches any WORSENING while the defect stands.
///
/// TWO FIXES WERE TRIED AND BOTH MEASURED WORSE, so the next person does not spend the
/// hour again. Separating a phase-held unit (`separation_only`) drops the parity corpus
/// from 56.5 % of non-tower unit-ticks within 250 native to 50.5, and DOUBLES the
/// alive/missing/extra share from 10.8 % to 22.4: the push takes the unit out of range, it
/// stops attacking, battles run long and units that should die survive. Leaving the route
/// intact across the hold gives 50.6, so the replan is not the cost either. What is needed
/// is a push the unit's ATTACK survives.
///
/// IT LANDED ON 2026-09-24 as movement.ATTACKING_UNIT_MOVEMENT = separation_only, and this
/// limit was NOT tightened in the same change: the shipped arm's worst run on the scripted
/// battle had not been measured under it, and a bound written before its measurement is a
/// guess wearing a number. Tighten it toward the game's own six from that measurement.
/// `the_frozen_foil_still_packs_the_crowd` in tests/battle.rs keeps the defect visible on the
/// arm that has it, so the foil still asks to be un-ignored if anyone breaks it.
pub const CLIENT16402_TOLERANCE: Tolerance = Tolerance { limits: [(100, 95), (150, 90)] };

/// Stateful every-tick invariant checker.
///
/// 1. No ground troop's centre touches a water cell (or leaves the arena).
/// 2. No ground troop's centre is strictly inside a building footprint.
/// 3. No same-layer troop pair overlaps beyond a tolerance for longer than its
///    tick limit (see `Tolerance`).
/// 4. The phase trace of the tick just run equals TICK_PHASES exactly (if the
///    caller enabled tracing before the tick).
pub struct Invariants {
    pub tol: Tolerance,
    runs: BTreeMap<(u32, u32, u32, u32, usize), u32>,
    pub worst_pct: i64,
    pub worst_run: [u32; 2],
    pub ticks_checked: u32,
    pub ground_troop_ticks: u64,
}

impl Invariants {
    pub fn new(tol: Tolerance) -> Self {
        Invariants { tol, runs: BTreeMap::new(), worst_pct: 0, worst_run: [0, 0], ticks_checked: 0, ground_troop_ticks: 0 }
    }

    pub fn check(&mut self, s: &BattleState) -> Result<(), String> {
        self.ticks_checked += 1;
        let arena: &Arena = s.arena();
        let ents: Vec<EntityView> = s.entities().collect();
        let buildings: Vec<(EntityId, royalesim::arena::Shape)> = ents
            .iter()
            .filter(|e| e.kind.is_building())
            .map(|e| (e.id, footprint_of(s, e.id).expect("building has a footprint")))
            .collect();
        // UNDER THE SHIPPED CONTACT LAW (PATH_SEARCH = client16402) the
        // first two invariants are not the client's: buildings carry no Mass, so the
        // separation impulse pushes a unit out of a footprint by one native unit per
        // tick and melee units stand INSIDE a tower's box while attacking it (their
        // goal cell is within Range + own radius of the centre); and nothing ejects
        // a unit the crowd pushed onto a river cell (the game's water clamp only
        // runs in capture mode). Both stay asserted for the frame-planned arm.
        let client16402 = s.config().calib.path_search == royalesim::state::PathSearch::Client16402;
        if client16402 && self.ticks_checked == 1 {
            self.tol = CLIENT16402_TOLERANCE;
        }
        for e in ents.iter().filter(|e| e.kind == EntityKind::Troop && !e.flying) {
            self.ground_troop_ticks += 1;
            if client16402 {
                let inside = e.pos.x < 0 || e.pos.y < 0 || e.pos.x > arena.width || e.pos.y > arena.height;
                if inside {
                    return Err(format!("tick {}: ground troop {} {:?} at {:?} is out of bounds", s.tick_count(), e.card, e.id, e.pos));
                }
                continue;
            }
            if !arena.is_passable_ground(e.pos) {
                return Err(format!("tick {}: ground troop {} {:?} at {:?} is on water / out of bounds", s.tick_count(), e.card, e.id, e.pos));
            }
            for (bid, shape) in &buildings {
                if shape.penetrates(e.pos, 0) {
                    return Err(format!(
                        "tick {}: ground troop {} {:?} centre {:?} inside footprint of building {:?} {:?}",
                        s.tick_count(),
                        e.card,
                        e.id,
                        e.pos,
                        bid,
                        shape
                    ));
                }
            }
        }
        // An attached rider (card.rs `AttachDef`) stands on its mount by definition, and is no body of
        // the contact law (state.rs `carry_riders`): it takes no part in the overlap check.
        let troops: Vec<&EntityView> = ents.iter().filter(|e| e.kind == EntityKind::Troop && e.attached_to.is_none()).collect();
        let mut now = BTreeMap::new();
        for (a_i, a) in troops.iter().enumerate() {
            for b in troops.iter().skip(a_i + 1) {
                if a.flying != b.flying {
                    continue;
                }
                let need = (a.radius + b.radius) as i64;
                let d2 = a.pos.dist2(b.pos);
                if d2 >= need * need {
                    continue;
                }
                let overlap = need - royalesim::fixed::isqrt(d2);
                let pct = overlap * 100 / (a.radius.min(b.radius).max(1) as i64);
                self.worst_pct = self.worst_pct.max(pct);
                for (k, (limit_pct, limit_ticks)) in self.tol.limits.iter().enumerate() {
                    if pct <= *limit_pct {
                        continue;
                    }
                    let key = (a.id.index, a.id.generation, b.id.index, b.id.generation, k);
                    let run = self.runs.get(&key).copied().unwrap_or(0) + 1;
                    now.insert(key, run);
                    self.worst_run[k] = self.worst_run[k].max(run);
                    if run > *limit_ticks {
                        return Err(format!(
                            "tick {}: {} {:?} at {:?} and {} {:?} at {:?} overlap {}% of the smaller radius for {} consecutive ticks (limit {}% for {} ticks)",
                            s.tick_count(),
                            a.card,
                            a.id,
                            a.pos,
                            b.card,
                            b.id,
                            b.pos,
                            pct,
                            run,
                            limit_pct,
                            limit_ticks
                        ));
                    }
                }
            }
        }
        self.runs = now;
        if let Some(trace) = s.phase_trace() {
            let want = expected_phases(&s.config().calib);
            if trace != want.as_slice() {
                return Err(format!("tick {}: phase trace {:?} != the match.TICK_ORDER list {:?}", s.tick_count(), trace, want));
            }
        }
        Ok(())
    }
}

/// The phase list a battle under `calib` must run: lib.rs `TICK_PHASES` (the
/// measured order, match.TICK_ORDER = client16402) or `LEGACY_TICK_PHASES`.
/// The regression plant `phase_order` runs the legacy list under the shipped
/// key, which is what turns every phase-traced battle red.
pub fn expected_phases(calib: &royalesim::state::Calib) -> Vec<Phase> {
    match calib.tick_order {
        royalesim::state::TickOrder::Client16402 => TICK_PHASES.to_vec(),
        royalesim::state::TickOrder::LegacyMoveBeforeAttack => LEGACY_TICK_PHASES.to_vec(),
    }
}

/// How much of a unit's deploy time is gone by the end of the tick it
/// materialises in (calibration match.TICK_ORDER): under the measured order the
/// countdown runs after the move pass of that very tick, so
/// the first frame already shows DeployTime - TICK_MS; under the legacy order the
/// countdown ran in Upkeep, before the Spawn phase, and the first frame shows the
/// full DeployTime. Either way the first step is on spawn + DeployTime / TICK_MS.
pub fn spawn_tick_countdown(calib: &royalesim::state::Calib) -> i32 {
    match calib.tick_order {
        royalesim::state::TickOrder::Client16402 => calib.tick_ms,
        royalesim::state::TickOrder::LegacyMoveBeforeAttack => 0,
    }
}

/// The most hitpoints an entity can lose in ONE tick to its own LifeTime drain
/// (calibration lifetime.HP_DECAY = linear_drain; 0 for anything without a LifeTime,
/// and 0 under the expiry_hit arm). A drop BIGGER than this is damage; a drop at or
/// below it may be a building bleeding its own life away, which most tests must not
/// read as a hit.
pub fn drain_step(s: &BattleState, id: royalesim::EntityId) -> i32 {
    (s.lifetime_drain(id) + 99) / 100
}

// ---------------------------------------------------------------------------
// mirror comparison

/// One entity reduced to what must be identical to its mirror twin, written in
/// the entity's OWN TEAM FRAME (Red rotated 180 degrees), with no slot index, no
/// generation and no team_seq. Two states are mirror images iff the multiset of
/// Blue tuples equals the multiset of Red tuples.
///
/// Matching by multiset rather than by (team, team_seq) is deliberate: it keeps
/// the comparison valid when the two teams spawn their units in different
/// orders, which is exactly what makes slot indices differ between twins and
/// what the id-tiebreak plant needs in order to bite.
pub type Canon = (
    (String, u8, (i32, i32), i32, i32, u8, i32, i32, bool, (i32, i32), Vec<(i32, i32)>, Option<(String, (i32, i32))>),
    // Spell state on the entity: stun timer, resume-retarget flag, and the
    // knockback slide (timer, and the remaining displacement -- a WORLD vector, so
    // both components flip sign under the rotation, like a projectile's carry); the
    // knockback ladder: active, speed, and the target POINT in the team's frame
    // (native units); the river leap's state-5 flag (a jumper on one seat only
    // would otherwise pass a rotation gate).
    (i32, bool, i32, (i32, i32), bool, i32, (i32, i32), bool),
    // Hide state (Tesla): the state code and its timer, both frame-free
    // scalars.
    (u8, i32),
    // Spawner state: ms to the next emission and the units left in the
    // current wave, frame-free scalars. The owner id (`spawned_by`) differs between
    // twins and is not compared.
    (i32, i32),
    // Charge state (Prince): the charged flag and the run-up progress,
    // frame-free scalars, plus the effective step. Without them every mirror test
    // would stay green over a seat-asymmetric charge; a frame transform applied to
    // either IS the bug.
    (bool, i32, i32),
);

/// A position in `team`'s own frame: identity for Blue, the 180-degree rotation for
/// Red. Written out here, NOT read from `Arena::to_frame`: the instrument must not
/// share code with the thing it measures, or a plant that breaks the engine's frame
/// (`reflection_frame`) breaks the checker the same way and they agree.
fn frame(s: &BattleState, team: Team, p: Vec2) -> (i32, i32) {
    let a = s.arena();
    match team {
        Team::Blue => (p.x, p.y),
        Team::Red => (a.width - p.x, a.height - p.y),
    }
}

fn canon_entity(s: &BattleState, e: &EntityView) -> Canon {
    let target = e.target.and_then(|id| s.entity(id)).map(|t| (t.card.to_string(), frame(s, e.team, t.pos)));
    let knock_rem = match e.team {
        Team::Blue => (e.knock_rem.x, e.knock_rem.y),
        Team::Red => (-e.knock_rem.x, -e.knock_rem.y),
    };
    // the ladder's target is a NATIVE point, meaningful while the ladder runs: the
    // frame transform in native units (and (0, 0) when it does not)
    let push_target = {
        let k = royalesim::fixed::SUBTILE_PER_MILLITILE;
        let a = s.arena();
        match (e.push_active, e.team) {
            (false, _) => (0, 0),
            (true, Team::Blue) => (e.push_target.x, e.push_target.y),
            (true, Team::Red) => (a.width / k - e.push_target.x, a.height / k - e.push_target.y),
        }
    };
    (
        (
            e.card.to_string(),
            e.kind as u8,
            frame(s, e.team, e.pos),
            e.hp,
            e.shield,
            e.attack_phase as u8,
            e.attack_ms,
            e.deploy_ms,
            e.target_locked,
            (e.move_frac.x, e.move_frac.y),
            e.route.iter().map(|p| frame(s, e.team, *p)).collect(),
            target,
        ),
        (e.stun_ms, e.retarget_on_resume, e.knock_ms, knock_rem, e.push_active, e.push_speed, push_target, e.jumping),
        (e.hide_state as u8, e.hide_ms),
        (e.spawn_ms, e.spawn_wave_left),
        (e.charged, e.charge_progress, e.effective_speed),
    )
}

/// A live spell object reduced like `Canon`, in its CASTER's frame: (card, level,
/// damage, motion kind, [position, aim, carry, roll start], [delay, travelled, length],
/// number of entities a rolling spell has already hit). The carry is a world vector
/// (both components flip for Red); the hit SET holds entity ids, which differ between
/// twins, so only its size is comparable -- who was hit shows up in hp and positions.
pub type CanonSpell = (String, i32, i32, u8, [(i32, i32); 4], [i32; 3], usize);

pub fn canon_spells(s: &BattleState, team: Team) -> Vec<CanonSpell> {
    use royalesim::spell::SpellMotion;
    let carry = |f: Vec2| match team {
        Team::Blue => (f.x, f.y),
        Team::Red => (-f.x, -f.y),
    };
    let mut out: Vec<CanonSpell> = s
        .spells()
        .iter()
        .filter(|sp| sp.team == team)
        .map(|sp| {
            let name = s.cards().get(sp.card).name.clone();
            let (kind, pts, nums, hits) = match &sp.motion {
                SpellMotion::Flight { pos, aim, frac, delay_ms } => (0, [frame(s, team, *pos), frame(s, team, *aim), carry(*frac), (0, 0)], [*delay_ms, 0, 0], 0),
                SpellMotion::Airborne { pos, aim, frac, roll_start, roll_len } => {
                    (1, [frame(s, team, *pos), frame(s, team, *aim), carry(*frac), frame(s, team, *roll_start)], [0, 0, *roll_len], 0)
                }
                SpellMotion::Rolling { pos, travelled, len, hit } => (2, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [0, *travelled, *len], hit.len()),
                SpellMotion::Area { pos } => (3, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [0, 0, 0], 0),
                SpellMotion::Pulsing(p) => (4, [frame(s, team, p.pos), (0, 0), (0, 0), (0, 0)], [p.life_ms, p.next_ms, 0], 0),
                SpellMotion::Fuse { pos, ms } => (5, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [*ms, sp.depth as i32, 0], 0),
                SpellMotion::Strikes { pos, life_ms, next_ms, k, struck } => (6, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [*life_ms, *next_ms, *k as i32], struck.len()),
                SpellMotion::Scheduled { pos, born, fired } => (7, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [*born as i32, *fired as i32, 0], 0),
                SpellMotion::Attached { pos, part, life_ms, next_ms, .. } => (8, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [*life_ms, *next_ms, *part as i32], 0),
                SpellMotion::CaptureRoll { pos, travelled, age, captives, .. } => (9, [frame(s, team, *pos), (0, 0), (0, 0), (0, 0)], [*age as i32, *travelled, 0], captives.len()),
                // A ring volley's wave (spells.WAVE_AREA_MODEL = client16635_ring_chain): its tap and its first arrow in the
                // air. The client does not mirror a volley, so twins' waves differ under that arm.
                SpellMotion::Volley { tap, delay_ms, arrows, struck } => {
                    (10, [frame(s, team, *tap), arrows.first().map_or((0, 0), |a| frame(s, team, a.pos)), (0, 0), (0, 0)], [*delay_ms, arrows.len() as i32, 0], struck.len())
                }
            };
            (name, sp.level, sp.damage, kind, pts, nums, hits)
        })
        .collect();
    out.sort();
    out
}

/// Per-team sorted canonical tuples, plus the projectile multiset per team.
/// A projectile reduced like `Canon`: (pos, aim, speed, damage, splash, carry).
pub type CanonProjectile = ((i32, i32), (i32, i32), i32, i32, i32, (i32, i32));

pub fn canon_team(s: &BattleState, team: Team) -> (Vec<Canon>, Vec<CanonProjectile>) {
    let mut ents: Vec<Canon> = s.entities().filter(|e| e.team == team).map(|e| canon_entity(s, &e)).collect();
    ents.sort();
    let mut proj: Vec<_> = s
        .projectiles()
        .iter()
        .filter(|p| p.team == team)
        // Projectiles steer in WORLD coordinates (combat::step_projectiles), so
        // their sub-subtile carry is a world-frame vector: BOTH components flip
        // sign under the rotation, which the frame transform of positions does not
        // do (under a y-reflection only y would flip).
        .map(|p| {
            let f = match team {
                Team::Blue => (p.frac.x, p.frac.y),
                Team::Red => (-p.frac.x, -p.frac.y),
            };
            (frame(s, team, p.pos), frame(s, team, p.aim), p.speed, p.damage, p.splash, f)
        })
        .collect();
    proj.sort();
    (ents, proj)
}

/// A team's tower hp as [king, own-left, own-right]. `tower_hp` is in ENGINE lane
/// order for both teams, and Red's own-left tower is its engine-Right one, so the
/// rotation twin of Blue's [k, l, r] is Red's [k, r, l].
pub fn own_frame_tower_hp(s: &BattleState, team: Team) -> [i32; 3] {
    let h = s.tower_hp(team);
    match team {
        Team::Blue => h,
        Team::Red => [h[0], h[2], h[1]],
    }
}

/// Err describing the first difference if `s` is not its own mirror image.
pub fn check_mirror(s: &BattleState) -> Result<(), String> {
    let (be, bp) = canon_team(s, Team::Blue);
    let (re, rp) = canon_team(s, Team::Red);
    if be.len() != re.len() {
        return Err(format!("tick {}: Blue has {} entities, Red has {}", s.tick_count(), be.len(), re.len()));
    }
    for (b, r) in be.iter().zip(re.iter()) {
        if b != r {
            return Err(format!("tick {}: mirror mismatch\n  Blue {:?}\n  Red  {:?}", s.tick_count(), b, r));
        }
    }
    if bp != rp {
        return Err(format!("tick {}: projectile mismatch\n  Blue {:?}\n  Red  {:?}", s.tick_count(), bp, rp));
    }
    let (bs, rs) = (canon_spells(s, Team::Blue), canon_spells(s, Team::Red));
    if bs != rs {
        return Err(format!("tick {}: spell mismatch\n  Blue {:?}\n  Red  {:?}", s.tick_count(), bs, rs));
    }
    if s.tower_hp(Team::Blue) != own_frame_tower_hp(s, Team::Red) {
        return Err(format!("tick {}: tower hp {:?} vs Red own-frame {:?}", s.tick_count(), s.tower_hp(Team::Blue), own_frame_tower_hp(s, Team::Red)));
    }
    let (cb, cr) = (s.crowns()[0], s.crowns()[1]);
    if cb != cr {
        return Err(format!("tick {}: crowns {cb} vs {cr}", s.tick_count()));
    }
    if s.elixir_raw(Team::Blue) != s.elixir_raw(Team::Red) {
        return Err(format!("tick {}: elixir differs", s.tick_count()));
    }
    if s.king_active(Team::Blue) != s.king_active(Team::Red) {
        return Err(format!("tick {}: king activation differs", s.tick_count()));
    }
    Ok(())
}

/// Count of every card on the field per team, for readable failure output.
pub fn census(s: &BattleState) -> BTreeMap<(u8, String), usize> {
    let mut m = BTreeMap::new();
    for e in s.entities() {
        *m.entry((e.team as u8, e.card.to_string())).or_insert(0) += 1;
    }
    m
}

// ---------------------------------------------------------------------------
// the scripted battle (shared by battle.rs and mechanics.rs)

/// Hard cap: regulation + overtime from calibration, plus a margin. Read, not typed.
pub fn tick_cap(cfg: &BattleConfig) -> u32 {
    let c = &cfg.calib;
    (((c.regular_time_s + c.overtime_s) as i64 * 1000 / c.tick_ms as i64) + 20) as u32
}

pub const BLUE_DECK: [&str; 8] = ["Knight", "Archer", "Musketeer", "Giant", "HogRider", "Minions", "BabyDragon", "Valkyrie"];
pub const RED_DECK: [&str; 8] = ["SkeletonArmy", "Cannon", "Tesla", "Prince", "Wizard", "Knight", "Giant", "Minions"];

/// Deterministic scripted policy. Every `period` ticks each team tries the card
/// at a rotating hand slot; if it is affordable it goes to a lane position in the
/// team's own half chosen by card kind and a per-team alternating lane. All
/// positions are written for Blue and rotated (W - x, H - y) for Red, so the
/// alternation is own-left / own-right for both seats.
pub struct Script {
    pub period: u32,
    pub plays: [u32; 2],
    pub rejected: [u32; 2],
    /// Accepted spell casts per team (a subset of `plays`).
    pub spell_casts: [u32; 2],
    /// How many OPPORTUNITIES this script has had, which is what picks the card. It was
    /// the absolute tick until the opening deploy lockout landed; with the lockout the
    /// first opportunity moved from tick 0 to tick 120, and indexing by the tick started
    /// the deck three cards in -- a DIFFERENT battle, not the same one 120 ticks later.
    /// The characterisations in `battle.rs` pin quantities measured on this exact battle,
    /// so that would have re-baselined them silently: the crowd-overlap run read 2 ticks
    /// against the 87 it is pinned at, which looks exactly like the engine changing.
    pub opportunities: u32,
}

/// Spell decks for the scripted battle WITH spells: every thin-slice spell appears,
/// and both sides carry at least three.
pub const SPELL_BLUE_DECK: [&str; 8] = ["Knight", "Musketeer", "Giant", "Fireball", "Zap", "Log", "HogRider", "Valkyrie"];
pub const SPELL_RED_DECK: [&str; 8] = ["Arrows", "GoblinBarrel", "Minions", "Fireball", "Wizard", "Log", "Prince", "Cannon"];

/// Where a scripted `team` casts `card` right now, best first (engine coordinates):
/// an area spell on the enemy non-tower entity with the most hp (or, with none, the
/// enemy princess tower of the lane); the Log a tile and a half in front of the enemy
/// troop deepest in `team`'s half (or in front of its own princess); a Goblin Barrel on
/// an enemy princess tower. Deterministic (slot order breaks hp ties); not symmetric
/// between seats, and not meant to be -- it is a smoke policy, not a strategy.
pub fn spell_targets(s: &BattleState, team: Team, card: &str, lane_right: bool) -> Vec<Vec2> {
    let a = s.arena();
    let enemy = team.other();
    let lane = |right: bool| if right { royalesim::arena::Lane::Right } else { royalesim::arena::Lane::Left };
    let towers: Vec<EntityId> = s.tower_ids(enemy).iter().flatten().copied().collect();
    let princess = |t: Team, right: bool| a.princess_tower_pos(t, lane(right));
    let fwd = -royalesim::arena::Arena::own_side_dy(team);
    let mut out = Vec::new();
    match card {
        "Log" => {
            let own_half = |p: Vec2| (p.y - a.height / 2) * fwd < 0;
            let deepest = s
                .entities()
                .filter(|e| e.team == enemy && e.kind == EntityKind::Troop && !e.flying && own_half(e.pos))
                .min_by_key(|e| (e.pos.y * fwd, e.id.index))
                .map(|e| e.pos);
            if let Some(p) = deepest {
                out.push(Vec2::new(p.x, p.y - fwd * 3 * royalesim::fixed::SUBTILE / 2));
            }
            let pr = princess(team, lane_right);
            out.push(Vec2::new(pr.x, pr.y + fwd * 3 * royalesim::fixed::SUBTILE));
        }
        "GoblinBarrel" => {
            out.push(princess(enemy, lane_right));
            out.push(princess(enemy, !lane_right));
            out.push(a.king_tower_pos(enemy));
        }
        _ => {
            let best = s
                .entities()
                .filter(|e| e.team == enemy && !towers.contains(&e.id))
                .max_by_key(|e| (e.hp, std::cmp::Reverse(e.id.index)))
                .map(|e| e.pos);
            out.extend(best);
            out.push(princess(enemy, lane_right));
            out.push(a.king_tower_pos(enemy));
        }
    }
    out
}

impl Script {
    pub fn new(period: u32) -> Self {
        Script { period, plays: [0, 0], rejected: [0, 0], spell_casts: [0, 0], opportunities: 0 }
    }

    pub fn blue_pos(s: &BattleState, card: &str, lane_right: bool) -> Vec2 {
        let c = card_stat(s, card);
        let x = if lane_right { 1450 } else { 350 };
        match c.kind {
            royalesim::card::CardKind::Building => t(900, 1000),
            _ if c.is_flying() => t(x, 1350),
            _ if c.target_only_buildings => t(x, 1400),
            _ if c.range >= royalesim::fixed::milli(4000) => t(x, 900),
            _ => t(x, 1200),
        }
    }

    pub fn step(&mut self, s: &mut BattleState) {
        // A finished battle refuses every deploy with GameOver, which the "refused
        // at every offset" panic below would report as a scenario bug. With
        // time.SPEED_TO_SUBTILES_PER_TICK at 18 the scripted battle ENDS inside the
        // window save_load.rs drives, so the script has to notice.
        if s.is_done() {
            return;
        }
        // THE OPENING LOCKOUT (match.DEPLOY_LOCKOUT_TICKS): the engine refuses every deploy
        // until tick 90, so a script that tries during it is not finding a defect -- it is
        // asking for something no client can do. SKIPPED RATHER THAN SWALLOWED: treating
        // TooEarly like NotEnoughElixir, as a refusal the walker accepts, would let a
        // battle that deployed NOTHING satisfy every assertion about what it deployed.
        if s.tick_count() < s.config().calib.deploy_lockout_ticks.max(0) as u32 {
            return;
        }
        if s.tick_count() % self.period != 0 {
            return;
        }
        let turn = self.opportunities as usize;
        self.opportunities += 1;
        for team in [Team::Blue, Team::Red] {
            let ti = team as usize;
            let hand: Vec<String> = s.hand(team).iter().map(|x| x.to_string()).collect();
            if hand.is_empty() {
                continue;
            }
            let pick = hand[(turn + ti) % hand.len()].clone();
            let lane_right = self.plays[ti] % 2 == 1;
            // A building may already stand on the preferred spot (buildings live
            // 30-40 s), so the script offers a short fixed list of alternatives.
            // Only when EVERY alternative is refused is it a defect.
            let base = Self::blue_pos(s, &pick, lane_right);
            let mut placed = false;
            let mut last_err = None;
            let is_spell = card_stat(s, &pick).kind == royalesim::card::CardKind::Spell;
            let candidates: Vec<Vec2> = if is_spell {
                spell_targets(s, team, &pick, lane_right)
            } else {
                [0, -250, 250, -500, 500]
                    .iter()
                    .map(|dx100| {
                        let blue = Vec2::new(base.x + dx100 * (royalesim::fixed::SUBTILE / 100), base.y);
                        match team {
                            Team::Blue => blue,
                            Team::Red => mirror(s, blue),
                        }
                    })
                    .collect()
            };
            for pos in candidates {
                match s.deploy(team, &pick, pos) {
                    // The Ok now carries WHERE the card went down, which this walker does
                    // not need: it counts plays.
                    Ok(_) => {
                        self.plays[ti] += 1;
                        if is_spell {
                            self.spell_casts[ti] += 1;
                        }
                        placed = true;
                    }
                    Err(royalesim::state::DeployError::NotEnoughElixir { .. }) => placed = true,
                    Err(e) => last_err = Some((pos, e)),
                }
                if placed {
                    break;
                }
            }
            if !placed {
                self.rejected[ti] += 1;
                panic!("tick {}: scripted deploy {team:?} {pick} refused at every offset: {last_err:?}", s.tick_count());
            }
        }
    }
}

pub fn scripted_config() -> BattleConfig {
    let mut cfg = config();
    cfg.decks = [BLUE_DECK.iter().map(|s| s.to_string()).collect(), RED_DECK.iter().map(|s| s.to_string()).collect()];
    cfg
}

pub struct BattleRun {
    pub hashes: Vec<u64>,
    pub final_state: BattleState,
    pub inv: Invariants,
    pub max_live: usize,
    pub plays: [u32; 2],
    pub spell_casts: [u32; 2],
    /// Ticks on which at least one spell object was live.
    pub spell_ticks: u32,
}

pub fn spell_scripted_config() -> BattleConfig {
    let mut cfg = config();
    cfg.decks = [SPELL_BLUE_DECK.iter().map(|s| s.to_string()).collect(), SPELL_RED_DECK.iter().map(|s| s.to_string()).collect()];
    cfg
}

/// Run the scripted battle to completion (or the cap), checking invariants on
/// every tick when `invariants` is set, and recording state_hash after every tick.
/// Step a battle past the opening deploy lockout (`match.DEPLOY_LOCKOUT_TICKS`).
///
/// The engine refuses EVERY deploy until tick 90, so a test that deploys at tick 0 is no
/// longer testing its own subject: every answer is `TooEarly` and the thing it meant to ask
/// about is never reached. Fourteen tests in this suite were in exactly that state.
pub fn past_deploy_lockout(s: &mut BattleState) {
    while s.tick_count() < s.config().calib.deploy_lockout_ticks.max(0) as u32 {
        s.tick();
    }
}

/// A DELIBERATE CROWD, because the scripted battle's was an accident.
///
/// `battle.rs` used to characterise `movement.ATTACKING_UNIT_MOVEMENT` on a pile-up that
/// emerged from the scripted battle's opening seconds. That pile-up was scenario luck: adding
/// the opening deploy lockout, or changing the retarget rule, each collapsed its 87-tick run
/// to 2 WITHOUT TOUCHING THE DEFECT (the 2x2 is recorded in `battle.rs`). A characterisation
/// two unrelated changes can erase is not measuring the thing it is named for.
///
/// So the crowd is BUILT rather than waited for: a Giant standing still and fifteen skeletons
/// placed on top of it, close enough to overlap from the first tick and all in range of it. An
/// attacking unit's move pass is skipped entirely under the shipped arm, so nothing separates
/// them, which is the state the defect is about.
///
/// The offsets are a fixed integer list -- no trigonometry, no floats -- so the scenario is
/// identical on every platform and cannot drift the way the emergent one did.
pub struct CrowdRun {
    pub inv: Invariants,
    /// the state hash after every tick, so a caller can ask whether two arms ran the SAME
    /// battle rather than only whether they ended the same way
    pub hashes: Vec<u64>,
}

pub fn run_crowd(cfg: BattleConfig, ticks: u32) -> Invariants {
    run_crowd_full(cfg, ticks).inv
}

pub fn run_crowd_full(mut cfg: BattleConfig, ticks: u32) -> CrowdRun {
    cfg.decks = [BLUE_DECK.iter().map(|s| s.to_string()).collect(), RED_DECK.iter().map(|s| s.to_string()).collect()];
    let mut s = BattleState::new(0xC30D, cfg);
    // MID-ARENA ON THE RED HALF, and the teams are that way round on purpose: the crowd is
    // RED so no red crown tower ever shoots it, and the Giant it attacks is BLUE and stands
    // more than seven tiles from every red tower, so nothing outside the scenario fires a
    // shot. A crowd inside a tower's range is a crowd being thinned by something else.
    let mid = Vec2::new(9 * royalesim::fixed::SUBTILE, 39 * royalesim::fixed::SUBTILE / 2);
    // hundredths of a tile from the Giant's centre; a skeleton's collision radius is 50
    // millitiles, so neighbours 30 hundredths apart start well inside each other
    const RING: [(i32, i32); 15] = [
        (-40, -40), (0, -45), (40, -40), (-55, -15), (55, -15),
        (-30, 0), (30, 0), (0, 30), (-60, 25), (60, 25),
        (-25, 55), (25, 55), (0, 65), (-45, 45), (45, 45),
    ];
    let mut spawns: Vec<(Team, &str, Vec2, Option<i32>)> = vec![(Team::Blue, "Giant", mid, None)];
    for (dx, dy) in RING {
        let p = Vec2::new(mid.x + dx * royalesim::fixed::SUBTILE / 100, mid.y + dy * royalesim::fixed::SUBTILE / 100);
        spawns.push((Team::Red, "Skeletons", p, None));
    }
    s.scenario_spawn_batch(&spawns).expect("the crowd scenario must place");
    let mut inv = Invariants::new(DEFAULT_TOLERANCE);
    let mut hashes = vec![s.state_hash()];
    for _ in 0..ticks {
        s.tick();
        hashes.push(s.state_hash());
        inv.check(&s).expect("the crowd scenario must not break an invariant");
    }
    CrowdRun { inv, hashes }
}

pub fn run_scripted(seed: u64, invariants: bool, perturb: Option<u32>) -> BattleRun {
    run_scripted_with(scripted_config(), seed, invariants, perturb)
}

/// `run_scripted` on a caller-supplied config (decks must be set).
pub fn run_scripted_with(cfg: BattleConfig, seed: u64, invariants: bool, perturb: Option<u32>) -> BattleRun {
    let cap = tick_cap(&cfg);
    let mut s = BattleState::new(seed, cfg);
    let mut script = Script::new(40);
    let mut hashes = vec![s.state_hash()];
    let mut max_live = 0;
    let mut inv = Invariants::new(DEFAULT_TOLERANCE);
    let mut spell_ticks = 0;
    while !s.is_done() && s.tick_count() < cap {
        script.step(&mut s);
        if perturb == Some(s.tick_count()) {
            // PLANT for the determinism gate: nudge one live troop by ONE subtile.
            // A FREE troop: not deploying and touching nobody, so the nudge cannot be
            // undone on the same tick by the separation scan of a unit it overlaps
            // (a Skeleton Army member inside the spiral, the first troop of the
            // scripted battle at tick 300, walks back onto the unperturbed point
            // within one tick). Of those, the one with the MOST hp: a nudged unit that dies before the next hash takes
            // the nudge with it (dead units are not hashed), which is what the first free troop of the scripted battle
            // at tick 300 did once the 2026-09-28 placement batch moved its plays (a Knight on 46 hp, killed on 301).
            let all: Vec<(EntityId, Vec2, i32)> = s.entities().map(|e| (e.id, e.pos, e.radius)).collect();
            let id = s
                .entities()
                .filter(|e| {
                    e.kind == royalesim::entity::EntityKind::Troop
                        && !e.deploying
                        && all.iter().all(|(oid, opos, orad)| *oid == e.id || opos.dist2(e.pos) > ((e.radius + orad + 2 * royalesim::fixed::SUBTILE_PER_MILLITILE) as i64).pow(2))
                })
                .max_by_key(|e| (e.hp, std::cmp::Reverse(e.id.index)))
                .map(|e| (e.id, e.pos));
            if let Some((id, pos)) = id {
                let before = s.state_hash();
                // one NATIVE unit (18 subtiles): the game's positions are native
                // integers and the shipped law re-quantises every write, so a
                // sub-native nudge would be erased on the same tick
                assert!(s.debug_set_pos(id, Vec2::new(pos.x + royalesim::fixed::SUBTILE_PER_MILLITILE, pos.y)), "perturbation did not apply");
                assert_ne!(before, s.state_hash(), "a plant must verify its own edit landed");
            } else {
                panic!("perturbation found no troop to perturb at tick {}", s.tick_count());
            }
        }
        if invariants {
            s.set_phase_trace(true);
        }
        s.tick();
        hashes.push(s.state_hash());
        spell_ticks += u32::from(!s.spells().is_empty());
        max_live = max_live.max(s.live_count());
        if invariants {
            if let Err(e) = inv.check(&s) {
                panic!("{e}\ncensus: {:?}", census(&s));
            }
        }
    }
    BattleRun { hashes, final_state: s, inv, max_live, plays: script.plays, spell_casts: script.spell_casts, spell_ticks }
}


/// Ticks until every one of `team`'s hand slots holds a card again (the hand refill timer, state.rs `refill_hands`),
/// at most 40 ticks; returns the ticks taken. A scene that cycles cards faster than one per refill period calls this
/// between plays, so its next play finds a card in the slot.
pub fn tick_until_refilled(s: &mut BattleState, team: Team) -> u32 {
    let mut k = 0;
    // `hand` reads "" for a slot waiting on the timer; a deck too small to fill four slots has fewer entries.
    while k < 40 && s.hand(team).contains(&"") {
        s.tick();
        k += 1;
    }
    k
}

/// THE ROW AND THE CHECK AGREE (state.rs `AbilityButton::available`, `check_ability_button`): a button the row calls
/// available is refused by the check only for what the row leaves out (the elixir, a pending press, the opening
/// lockout, game over), and one it calls unavailable is refused. Called every tick through the windows that bite
/// (a Warp's wait and pick, a Flag's window, a Tomb's window): plant `ability_available_ignores_windows` reddens them.
pub fn assert_buttons_agree(s: &BattleState, team: Team) {
    use royalesim::state::DeployError;
    for (k, b) in s.ability_buttons(team).iter().enumerate() {
        let v = s.check_ability_button(team, k);
        let outside = matches!(
            v,
            Err(DeployError::NotEnoughElixir { .. } | DeployError::CardPending | DeployError::TooEarly { .. } | DeployError::GameOver)
        );
        if b.available {
            assert!(v.is_ok() || outside, "tick {}: button {k} reads available, the check says {v:?}", s.tick_count());
        } else {
            assert!(v.is_err(), "tick {}: button {k} reads unavailable, the check takes the press", s.tick_count());
        }
    }
}

/// THE c4 FLIP'S OLD ARMS (parity r66): the 114 keys whose client 16.402 value the flip moved to the 15.535.29 arm the
/// current client shares (the 15.535.29 arm list, retired in RoyaleSim 0.1.62), each at the value it shipped before. A test
/// file written on the engine before the flip runs them (`config_pre_flip`), as an old-arm pin does; each key's own tests
/// read both of its arms.
/// Keys inert since RoyaleSim 0.1.62 (they acted only under an arm removed then) are left out: setting them changes nothing.
pub const PRE_FLIP_ARMS: &[(&str, &str)] = &[
    ("collision.ATTRACT_CONTACT_MEAN", "\"after_mean\""),
    ("collision.CAGE_CAPTIVE_AVOIDANCE", "\"scanned\""),
    ("collision.DRILL_RISE_BODY", "\"hide_time\""),
    ("combat.CAGE_CAPTIVE_SHOTS", "\"after_shots_hidden_on_snap\""),
    ("combat.CAGE_RELEASE_SCAN", "\"stunned\""),
    ("combat.DART_POISON_PULSE", "\"single_take\""),
    ("combat.DASH_CHAIN_AIM", "\"target_centre\""),
    ("combat.DASH_CHAIN_IMMUNITY", "\"none\""),
    ("combat.DASH_RANGE_TARGET_POINT", "\"start_of_tick\""),
    ("combat.DIRECT_HIT_BUFF_COUNTDOWN", "\"resolve_landing\""),
    ("combat.EVO_CHAIN_HOP_FIRST_STEP", "\"next_tick\""),
    ("combat.EVO_CHAIN_HOP_WAIT", "\"at_once\""),
    ("combat.EVO_CHAIN_SHOT_LAUNCH", "\"fire_tick\""),
    ("combat.EVO_IMPACT_AREA_ANCHOR", "\"landing_point\""),
    ("combat.FAR_SHOT_SELECT_MOMENT", "\"as_attack_select\""),
    ("combat.HELD_SHOT_TEST", "\"tested\""),
    ("combat.LAUNCH_PAST_TARGET", "\"clamped\""),
    ("combat.LOAD_FIRST_HIT_KILL_WAIT", "\"waits\""),
    ("combat.LOAD_FIRST_HIT_LEAVE", "\"runs_on\""),
    ("combat.LOAD_TIMER_TARGET_LOSS", "\"runs_on\""),
    ("combat.LOST_TARGET_SWING", "\"cancelled\""),
    ("combat.NET_CAST_WINDOW", "\"target_hold\""),
    ("combat.NET_INITIAL_COOLDOWN", "\"after_deploy\""),
    ("combat.NET_LAUNCH", "\"extra_and_wait\""),
    ("combat.POST_KILL_DOOM_ETA", "\"ignored\""),
    ("combat.RAMP_GRACE_MOVE", "\"point_changed\""),
    ("combat.RAMP_STUN_RESTART", "\"paused\""),
    ("combat.RETARGET_WAIT_REACH_LOSS", "\"client_after_reach_loss\""),
    ("combat.SIEGE_RESET_HOLD", "\"next_tick\""),
    ("combat.SPIN_BEGIN", "\"press_tick\""),
    ("combat.TIMED_JUMP_BLOW_STOP", "\"flies_to_goal\""),
    ("combat.UPPERCUT_STAND", "\"none\""),
    ("combat.WARP_HIDING", "\"arrival\""),
    ("formation.ARMY_GENERAL_POINT", "\"tap\""),
    ("formation.LINE_CENTRE_SEARCH", "\"ring_corner_walk\""),
    ("formation.LINE_FRAME", "\"rotation\""),
    ("formation.LINE_LANE", "\"tap\""),
    ("hide.DRILL_UNDER_SHOT", "\"lands\""),
    ("hide.SHOT_AT_HIDING_BUILDING", "\"dropped\""),
    ("movement.AVOIDANCE_OBSTACLE_TAG", "\"not_read\""),
    ("movement.CAPTURE_DRAG_FACING", "\"walk_facing\""),
    ("movement.CAST_HOLD_HEADING", "\"counted\""),
    ("movement.CHAIN_LANDED_BODY", "\"landed_body\""),
    ("movement.DEATH_BOMB_AVOIDANCE", "\"none\""),
    ("movement.DEFLECT_CONTACT", "\"hidden\""),
    ("movement.DEFLECT_STAY_TIME", "\"active_time\""),
    ("movement.HELD_FACING", "\"unchanged\""),
    ("movement.HELD_WAYPOINT_TEST", "\"not_run\""),
    ("movement.JUMP_LANDING_SCOPE", "\"move_pass\""),
    ("placement.ENEMY_BUILDING_TAPS", "\"ignored\""),
    ("placement.RELOCATION_TIE_ORDER", "\"placer_frame_first_found\""),
    ("placement.TROOP_RELOCATION_TIE_ORDER", "\"placer_frame_first_found\""),
    ("spawner.ACTION_GROUP_SPAWN_ORDER", "\"listed\""),
    ("spawner.BARREL_DROP_POINT", "\"status_phase\""),
    ("spawner.CONTAINER_BURST_PUSH", "\"none\""),
    ("spawner.CONTAINER_RING_WATER", "\"eject_nearest_land\""),
    ("spawner.DEATH_BOMB_TIMING_SCOPE", "\"containers\""),
    ("spawner.DEATH_PROJECTILE_COPIES", "\"one\""),
    ("spawner.DEATH_RING_DIRECTION", "\"target_first\""),
    ("spawner.DEATH_SPAWN_PROJECTILE", "\"none\""),
    ("spawner.EVO_COPY_COUNT", "\"after_reap\""),
    ("spawner.EVO_COPY_POINT", "\"client15535_ahead_outward_behind\""),
    ("spawner.FIRST_STEP_DYING_CONTACT", "\"pushed\""),
    ("spawner.HERO_TOMB_EMISSION_NUDGE", "\"none\""),
    ("spawner.SOUL_OFFSET_ROUNDING", "\"floor\""),
    ("spawner.SOUL_POINT_BASE", "\"pre_move\""),
    ("spawner.SPECTRAL_BIRTH_POINT", "\"soldier_point\""),
    ("spawner.SPECTRAL_FIRST_UPDATE", "\"none\""),
    ("spawner.SPECTRAL_PARENT_BLOCKER", "\"none\""),
    ("spawner.THROWN_UNIT_DEATH_BLOW", "\"reached\""),
    ("spawner.TOMB_PRESS_SPAWN_FIRST_UPDATE", "\"post_move\""),
    ("spells.CAPTURE_ROUTE", "\"kept\""),
    ("spells.CLONE_HOLD_DEPLOY", "\"hold_time\""),
    ("spells.CLONE_OFFSET", "\"owner_axis_slide_over_hold\""),
    ("spells.CLONE_SLIDE_ROUTE", "\"kept\""),
    ("status.ATTRACT_ONSET", "\"area_first_tick\""),
    ("status.ATTRACT_WATER_EDGE", "\"walk_rule\""),
    ("status.BUFF_DEATH_SPAWN_FIRST_UPDATE", "\"next_tick\""),
    ("status.BUFF_DEATH_SPAWN_UNDELAYED_DEPLOY", "\"zero\""),
    ("status.FIRST_HIT_BUFF_COUNTDOWN", "\"landing_tick\""),
    ("status.HEAL_PULSE_LANDING", "\"after_hits\""),
    ("targeting.CHASE_DROP_KNOCKED_TARGET", "\"client_holds_knocked\""),
    ("targeting.CHASE_DROP_MEASURE", "\"max_abs\""),
    ("targeting.CHASE_DROP_WALKING_AWAY", "\"any_target\""),
    ("targeting.CHASE_HOLD_SCOPE", "\"every_holder\""),
    ("targeting.DOOMED_DROP_SPEAR_MEMBERS", "\"melee\""),
    ("targeting.DRILL_RISE_TARGETABLE", "\"hidden_through_rise\""),
    ("targeting.EQUAL_DISTANCE_TIE", "\"own_frame_high_x\""),
    ("targeting.GHOST_PAIR_FIRST_FRAME", "\"targetable\""),
    ("targeting.KNOCKED_LOST_TARGET", "\"held_none\""),
    ("targeting.KNOCKED_TARGET_HOLD", "\"held_while_knocked\""),
    ("targeting.LAUNCH_BEYOND_KEEP", "\"rescan\""),
    ("targeting.LAUNCH_BEYOND_POSITION", "\"start_of_tick\""),
    ("targeting.NEWBORN_FIRST_TARGET", "\"scan_at_emission\""),
    ("targeting.SLAP_FLIGHT_SIGHT_HOLD", "\"held\""),
    ("targeting.SLAP_FLIGHT_TARGETABILITY", "\"ground\""),
    ("targeting.SNIPE_LOCK_RELEASE", "\"ahead_below_min\""),
    ("targeting.SNIPE_REPICK", "\"nearest_ahead\""),
    ("targeting.UPPERCUT_FLIGHT_TARGETABILITY", "\"ground\""),
    ("targeting.WALKING_KEEP_REACH", "\"own_radius\""),
    ("transform.DISMOUNT_HOP_WATER", "\"keep_water\""),
    ("transform.DISMOUNT_LEAP_STEP", "\"rebind_first\""),
    ("transform.DISMOUNT_MOUNT_ACQUIRE", "\"at_once\""),
    ("transform.DISMOUNT_MOUNT_BIRTH", "\"fitted_offset\""),
    ("transform.DISMOUNT_MOUNT_HOLD_BODY", "\"collides\""),
    ("transform.FALL_GROUNDING", "\"status_rebind\""),
];

/// `cfg`'s calib with PRE_FLIP_ARMS laid over it: every other setting it holds is kept.
pub fn pre_flip(cfg: &mut BattleConfig) {
    let ov: std::collections::BTreeMap<String, String> = PRE_FLIP_ARMS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let (old, _) = royalesim::state::Calib::shipped_with_overrides(&ov).expect("the pre-flip arms load");
    let shipped = serde_json::to_value(royalesim::state::Calib::shipped()).expect("a calib serializes");
    let old = serde_json::to_value(old).expect("a calib serializes");
    let mut mine = serde_json::to_value(&cfg.calib).expect("a calib serializes");
    for (k, v) in old.as_object().expect("a calib is an object") {
        if shipped.get(k) != Some(v) {
            mine[k] = v.clone();
        }
    }
    cfg.set_calib(serde_json::from_value(mine).expect("the pinned calib deserializes"));
}

/// `config()` on the c4 flip's old arms (`pre_flip`).
pub fn config_pre_flip() -> BattleConfig {
    let mut cfg = config();
    pre_flip(&mut cfg);
    cfg
}
