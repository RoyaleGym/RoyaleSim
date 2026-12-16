//! THE SUMMON LAYOUT: where a card's N summons stand around the tap and how long
//! each waits before its deploy countdown, as the live 16.402 corpus shows it.
//! Calibration `formation.LAYOUT = client16402`; state.rs `formation_members` is
//! the caller and owns the frames, the clamps and the queue.
//!
//! THE MODEL, in native units (1 tile = 1000) and integer degrees, every division a
//! truncation toward zero:
//!   radius   SummonRadius, or (blank) the primary character's CollisionRadius
//!            replaced by its SpawnRadius when that is set;
//!   lane     the lane of the NEAREST lane-marked half-tile cell to the tap
//!            (`nearest_lane`), which decides whether the ring is mirrored in x;
//!   offset   `member_offset`: a ring whose count keys the base angle and the
//!            mirrored lane, scaled by 577 / trunc(1000 sin(90 / SummonNumber) /
//!            1024); a LINE along x under SummonWidth; a spiral for eight or more; a
//!            second summon interleaved on the doubled ring;
//!   y clamp  a GROUND member's y into the deployable range of the tap's tile
//!            column (state.rs `ground_y_range`);
//!   bounds   every member into [250, W - 250] x [250, H - 250] native;
//!   stagger  `stagger_ms`: member k waits k x SummonDeployDelay before its
//!            DeployTime countdown; the second summon's j-th member (j + 1) x
//!            SummonDeployDelaySecond.
//! Trigonometry is the 91-entry table `SIN_1024` (round(sin x 1024) per degree,
//! `sin1024`). The caller converts subtiles to native and back (x18, exact both
//! ways for a native point).
//!
//! EVIDENCE (tests/formations.rs over tests/fixtures/formations/measured.json, made
//! by tools/make_formation_fixture.py): every clean multi-unit deploy of the live
//! corpus -- Skeletons, Goblins, Minions, Skeleton Warriors, Spear Goblins,
//! Barbarians, Minion Horde, Bats (SpawnAngleShift 45), Wall Breakers, Skeleton
//! Dragons, Archers, Goblin Gang (3 + 3), Rascals (1 + 2), Royal Hogs (the line)
//! and the 15-strong Skeleton Army's spiral, on both sides and both lanes -- is
//! reproduced member by member: 197 members exact (within 3 native) on every
//! member the contact law had not yet moved. The centred square grid the engine
//! laid before (`formation_grid`, the engine_grid arm) is 500-1500 native off on
//! every swarm.
//!
//! NOT MODELLED: a card whose units come from SummonCharactersList carries an
//! explicit per-member offsets table (SummonCharactersOffsetsX/Y,
//! CharactersOffsetsXMirrored -- the Three Musketeers); card.rs leaves such a card
//! on its `count` alone and calibration formation.LAYOUT records the gap.
#![allow(unexpected_cfgs)]

use crate::arena::Arena;
use crate::fixed::Vec2;

/// `round(sin(d degrees) x 1024)` for d = 0..=90, the resolution the measured
/// rings have: in tests/fixtures/formations/measured.json the five Bats stand 1404
/// native from their tap (SummonRadius 750; `scale_radius` gives the ring 1405 and
/// the per-axis truncation of each offset lands the members at 1404) and the five
/// Barbarians 1311 (700, ring and members alike). tests/formations.rs re-derives
/// every entry from an integer-only series and pins the table to it.
pub const SIN_1024: [i16; 91] = [
    0, 18, 36, 54, 71, 89, 107, 125, 143, 160, 178, 195, 213, 230, 248, 265, 282, 299, 316, 333, 350, 367, 384, 400,
    416, 433, 449, 465, 481, 496, 512, 527, 543, 558, 573, 587, 602, 616, 630, 644, 658, 672, 685, 698, 711, 724, 737,
    749, 761, 773, 784, 796, 807, 818, 828, 839, 849, 859, 868, 878, 887, 896, 904, 912, 920, 928, 935, 943, 949, 956,
    962, 968, 974, 979, 984, 989, 994, 998, 1002, 1005, 1008, 1011, 1014, 1016, 1018, 1020, 1022, 1023, 1023, 1024,
    1024,
];

/// sin(deg) x 1024 for any integer degree: the angle reduced into [0, 360),
/// folded onto the table's quadrant, negated past 180.
pub fn sin1024(deg: i32) -> i32 {
    let a = deg.rem_euclid(360);
    let (e, neg) = if a >= 180 { (a - 180, true) } else { (a, false) };
    let d = if e < 91 { e } else { 180 - e };
    let v = SIN_1024[d as usize] as i32;
    if neg {
        -v
    } else {
        v
    }
}

/// round(sin(d degrees) x 2^30) for d = 0..=90: the fine table `rounded_degree` scores directions with.
const SIN_2P30: [i64; 91] = [
    0, 18739379, 37473049, 56195305, 74900443, 93582766,
    112236583, 130856211, 149435979, 167970228, 186453311, 204879599,
    223243478, 241539355, 259761657, 277904834, 295963357, 313931728,
    331804471, 349576144, 367241333, 384794656, 402230767, 419544355,
    436730145, 453782903, 470697435, 487468587, 504091252, 520560366,
    536870912, 553017922, 568996477, 584801711, 600428808, 615873009,
    631129609, 646193961, 661061475, 675727625, 690187940, 704438018,
    718473518, 732290163, 745883746, 759250125, 772385229, 785285058,
    797945680, 810363241, 822533958, 834454122, 846120104, 857528349,
    868675383, 879557810, 890172315, 900515665, 910584710, 920376381,
    929887697, 939115760, 948057759, 956710970, 965072759, 973140576,
    980911966, 988384560, 995556083, 1002424350, 1008987269, 1015242840,
    1021189159, 1026824413, 1032146887, 1037154959, 1041847103, 1046221891,
    1050277989, 1054014162, 1057429273, 1060522280, 1063292242, 1065738315,
    1067859754, 1069655912, 1071126243, 1072270298, 1073087729, 1073578288,
    1073741824,
];

/// sin(deg) x 2^30, rounded, for any integer degree (the same symmetry as `sin1024`).
fn sin_2p30(deg: i32) -> i64 {
    let a = deg.rem_euclid(360);
    let (e, neg) = if a >= 180 { (a - 180, true) } else { (a, false) };
    let d = if e < 91 { e } else { 180 - e };
    let v = SIN_2P30[d as usize];
    if neg {
        -v
    } else {
        v
    }
}

/// A direction's angle ROUNDED to a whole degree, 0..360, in the ring convention (angle a points at (cos a, sin a)):
/// the degree whose direction `v` agrees with most, scored on the 2^30 table, so it is the nearest degree except on an
/// exact half-degree tie, where the lower one wins. Measured on client 15.535.29: a Night Witch facing (255, 22), at
/// 4.93 degrees, lays her Bat ring at 5; the `sin1024` table's own argmax picks 4 there (spawner.SPAWN_POINT). A Battle
/// Ram heading (28, -254) lays its death ring at -84, that is 276 (spawner.DEATH_SPAWN_LAYOUT). A zero vector gives 0.
pub fn rounded_degree(v: crate::fixed::Vec2) -> i32 {
    #[cfg(not(clash_plant = "rounded_degree_coarse"))]
    let score = |d: i32| sin_2p30(d + 90) * v.x as i64 + sin_2p30(d) * v.y as i64;
    #[cfg(clash_plant = "rounded_degree_coarse")]
    let score = |d: i32| sin1024(d + 90) as i64 * v.x as i64 + sin1024(d) as i64 * v.y as i64; // PLANT: the 1024 pick.
    (0..360).max_by_key(|d| (score(*d), -d)).unwrap_or(0)
}

/// round(atan(i / 128)) in whole degrees for i = 0..=128: the octant table `octant_degree` reads a heading through.
pub const RING_OCTANT_128: [u8; 129] = [
    0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4, 5, 5, 6, 6, 7,
    7, 8, 8, 8, 9, 9, 10, 10, 11, 11, 11, 12, 12, 13, 13, 14,
    14, 14, 15, 15, 16, 16, 17, 17, 17, 18, 18, 19, 19, 19, 20, 20,
    21, 21, 21, 22, 22, 22, 23, 23, 24, 24, 24, 25, 25, 25, 26, 26,
    27, 27, 27, 28, 28, 28, 29, 29, 29, 30, 30, 30, 31, 31, 31, 32,
    32, 32, 33, 33, 33, 34, 34, 34, 35, 35, 35, 35, 36, 36, 36, 37,
    37, 37, 37, 38, 38, 38, 39, 39, 39, 39, 40, 40, 40, 40, 41, 41,
    41, 41, 42, 42, 42, 42, 43, 43, 43, 43, 44, 44, 44, 44, 45, 45,
    45,
];

/// A HEADING'S RING DEGREE AS CLIENT 16.402 READS IT (spawner.DEATH_RING_AXIS = client16402_heading_octant128), 0..360 in
/// the ring convention (angle a points at (cos a, sin a)): its minor axis over its major, times 128, truncated, looked up
/// in RING_OCTANT_128 (b), then 90 - b past the diagonal and the result placed in the heading's quadrant. Measured on
/// client 16.402 (parity's r63 census, the ob3 live set and the 160402017 scenes): every Battle Ram death ring laid by a
/// standing Ram, 97 of 97 (70 live), where `rounded_degree` fits 72 and a step of 256 82: the heading (-29, 254),
/// 96.51 degrees, rings at 96 (the table's 6 at i = 14; rounding gives 97); (202, 156), 37.68, at 37. A zero vector gives 0.
pub fn octant_degree(v: crate::fixed::Vec2) -> i32 {
    let (ax, ay) = (v.x.unsigned_abs() as i64, v.y.unsigned_abs() as i64);
    if ax == 0 && ay == 0 {
        return 0;
    }
    let (minor, major) = (ax.min(ay), ax.max(ay));
    #[cfg(not(clash_plant = "ring_octant_rounded"))]
    let i = (minor * 128 / major) as usize;
    #[cfg(clash_plant = "ring_octant_rounded")]
    let i = ((minor * 128 + major / 2) / major) as usize; // PLANT (regression): the index rounded, not truncated.
    let b = RING_OCTANT_128[i.min(128)] as i32;
    let a = if ax >= ay { b } else { 90 - b };
    match (v.x >= 0, v.y >= 0) {
        (true, true) => a % 360,
        (false, true) => 180 - a,
        (false, false) => 180 + a,
        (true, false) => (360 - a) % 360,
    }
}

/// A RING MEMBER'S OFFSET IN WHOLE NATIVE UNITS, in subtiles: each axis of `radius` (subtiles) x the sine table at
/// `deg` / 1024, computed in native units and truncated toward zero, then scaled back. Measured on client 15.535.29:
/// the Battle Ram's Barbarians stand at (-62, +596) and (+62, -596) from its death point (radius 600), the Night
/// Witch's Bats at (-130, +1494) and (+130, -1494) from her; the subtile arithmetic leaves the fraction and moves a
/// member 1 native. A two-member ring's members are then exact negations of each other.
pub fn ring_offset_native(radius: i32, deg: i32) -> crate::fixed::Vec2 {
    use crate::fixed::SUBTILE_PER_MILLITILE as K;
    let r = (radius / K) as i64;
    #[cfg(not(clash_plant = "ring_offset_subtile"))]
    let (x, y) = ((r * sin1024(deg + 90) as i64 / 1024) as i32 * K, (r * sin1024(deg) as i64 / 1024) as i32 * K);
    #[cfg(clash_plant = "ring_offset_subtile")]
    let (x, y) = {
        // PLANT (regression): the subtile arithmetic, which keeps the fraction.
        let _ = r;
        ((radius as i64 * sin1024(deg + 90) as i64 / 1024) as i32, (radius as i64 * sin1024(deg) as i64 / 1024) as i32)
    };
    crate::fixed::Vec2::new(x, y)
}

/// AN ATTACHED RIDER'S OFFSET FROM ITS MOUNT on an arc behind it (calibration rider.OFFSET_LAW = arc_behind_mount),
/// in subtiles: rider k of `number` stands `radius` (subtiles; the mount's SpawnRadius) from the mount's centre, at the
/// mount's heading `facing` rounded to a whole degree (`rounded_degree`) plus A_k = 180 + shift + (number - 1 - k) x
/// max_angle / number, in whole native units (`ring_offset_native`). `shift` and `max_angle` are the rider row's
/// SpawnAngleShift and SpawnMaxAngle. Measured on client 15.535.29 on the Goblin Giant (SpawnRadius 900, two Spear
/// Goblins with SpawnAngleShift -22 and SpawnMaxAngle 90, so A_0 = 203 and A_1 = 158): exact to the native unit at six
/// headings in five runs. The formula for another SpawnNumber is inferred: no other row carries such a block.
pub fn rider_arc_offset(radius: i32, facing: crate::fixed::Vec2, number: i32, k: i32, shift_deg: i32, max_angle_deg: i32) -> crate::fixed::Vec2 {
    let n = number.max(1);
    let a = 180 + shift_deg + (n - 1 - k) * max_angle_deg / n;
    ring_offset_native(radius, rounded_degree(facing) + a)
}

/// `rider_arc_offset` with the mount's heading read as client 16.635 reads it (calibration rider.OFFSET_DEGREE =
/// client16635_heading_octant128): its whole degree through the octant table of step 128 (`octant_degree`), not rounded.
/// Measured on client 16.635 (parity r102, the oracle's il-mg-16635 set): wherever the two readings part, 2017 of 2017
/// Goblin Giant riders stood on this arc to the native unit; a mount heading (122, -224), at -61.4 degrees, lays its
/// riders at -62, where rounding gives -61 and leaves each rider about 16 off.
pub fn rider_arc_offset_octant(radius: i32, facing: crate::fixed::Vec2, number: i32, k: i32, shift_deg: i32, max_angle_deg: i32) -> crate::fixed::Vec2 {
    let n = number.max(1);
    let a = 180 + shift_deg + (n - 1 - k) * max_angle_deg / n;
    ring_offset_native(radius, octant_degree(facing) + a)
}

/// `trunc(v / 1024)`, toward zero for a negative product too.
#[inline]
fn shr10_trunc(v: i32) -> i32 {
    v / 1024
}

/// Lane ids as the arena's lane bits name them: 1 = left, 2 = right, in the frame
/// the point is given in (state.rs passes the OWNER's frame, so 1 is own-left).
pub const LANE_NONE: u8 = 0;
/// A LINE'S PLACE (a SummonWidth line of two or more with no second summon: the Royal Recruits', the Royal Hogs'; state.rs
/// `formation_members_with`), in the owner's frame, native. The line is laid around a tile centre: the tap's, when the
/// line may stand there, else the nearest one (to the tap) where it may, looked for ring by ring around the tap's tile
/// (each ring from its top-left corner down its left edge, along its bottom, up its right edge and back along its top;
/// the first of equals kept). It may stand on a tile centre `c` whose ground point `e` (`c` + `ground`, the
/// formation.GROUND_DEPLOY_POINT offset) is out of the king's zone (LINE_KING_ZONE_*) and where `may_stand` lets it (the
/// owner's half, or under formation.LINE_TERRITORY = client16402_troop_territory the card's troop territory), whose ends
/// stand no more than half a tile off the arena, and none of whose members (`e` + its offset) stands on a princess
/// tower's rows (LINE_PRINCESS_*) or behind the king (LINE_KING_*). None when no tile within LINE_SEARCH_RINGS rings is
/// one: the tap stands.
///
/// Fitted on client 15.535.29 (Oracle's sp-rrtap-*: 59 accepted Royal Recruits taps on side 0, x 2500 to 17000 and y 3500
/// to 11500): 57 are this law's, centre to the native unit (6499: the tile centre 6500 less the left half's ground
/// offset). Side 1's two taps are not fitted here. The other two are the exact ties of the princess rows, a tap on y 6500 with 4500 and 8500 equally
/// near: (4500, 6500) went up and (13500, 6500) down, where this order takes the other; no ring order fits all five
/// such taps. A tap in the king's zone itself was refused by the client (9000, 4000); here it is placed.
///
/// `back_open` (formation.LINE_KING_BACK_ROW = client16402_open): the back row behind the king (y below LINE_KING_BACK_ROW_Y)
/// is open to the line: the king's zone and the members' king rule start there, and a centre on the back row stands on
/// the tiles the arena opens there (LINE_BACK_ROW_OPEN_X).
///
/// `second_row` (formation.LINE_KING_BACK_ROW = client16635_second_row_members): the members' king rule starts at
/// LINE_KING_MEMBER_FLOOR_Y (`king_member_floor`), so a member may stand in the king's columns on the second row; the
/// centre's king zone is unchanged.
///
/// `side_margin` (formation.LINE_SIDE_MARGIN = client172612006_row_margin, `line_side_margin`): the tile columns the centre
/// keeps off each side, in place of the half tile its ends may stand off the arena.
#[allow(clippy::too_many_arguments)]
pub fn line_centre(tap: Vec2, offsets: &[Vec2], ground: Vec2, width: i32, back_open: bool, second_row: bool, side_margin: Option<i32>, may_stand: &dyn Fn(Vec2) -> bool) -> Option<Vec2> {
    let cell = LINE_CELL;
    let half = offsets.iter().map(|o| o.x.abs()).max().unwrap_or(0);
    let floor = if back_open { LINE_KING_BACK_ROW_Y } else { i32::MIN };
    let member_floor = king_member_floor(floor, second_row);
    let valid = |c: Vec2| {
        let e = c.add(ground);
        if off_sides(c.x, half, width, side_margin) || !may_stand(e) {
            return false;
        }
        if back_open && c.y < LINE_KING_BACK_ROW_Y && !(LINE_BACK_ROW_OPEN_X.0..LINE_BACK_ROW_OPEN_X.1).contains(&c.x) {
            return false;
        }
        if (LINE_KING_ZONE_X.0..LINE_KING_ZONE_X.1).contains(&e.x) && (floor..LINE_KING_ZONE_Y).contains(&e.y) {
            return false;
        }
        offsets.iter().all(|o| {
            let m = e.add(*o);
            let princess = (LINE_PRINCESS_Y.0..LINE_PRINCESS_Y.1).contains(&m.y) && LINE_PRINCESS_X.iter().any(|(a, b)| (*a..*b).contains(&m.x));
            let king = (LINE_KING_COLUMNS.0..LINE_KING_COLUMNS.1).contains(&m.x) && (member_floor..LINE_KING_BACK_Y).contains(&m.y);
            !princess && !king
        })
    };
    let (tx, ty) = (tap.x.div_euclid(cell), tap.y.div_euclid(cell));
    let centre = |dx: i32, dy: i32| Vec2::new((tx + dx) * cell + cell / 2, (ty + dy) * cell + cell / 2);
    if valid(centre(0, 0)) {
        return Some(centre(0, 0));
    }
    let mut best: Option<(i64, Vec2)> = None;
    for r in 1..=LINE_SEARCH_RINGS {
        let (mut dx, mut dy) = (-r, r);
        for (sx, sy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            for _ in 0..2 * r {
                let c = centre(dx, dy);
                if valid(c) {
                    let d = c.dist2(tap);
                    if best.map_or(true, |(b, _)| d < b) {
                        best = Some((d, c));
                    }
                }
                dx += sx;
                dy += sy;
            }
        }
    }
    best.map(|(_, c)| c)
}

/// A LINE'S PLACE AS CLIENT 15.535.29 SEARCHES IT (formation.LINE_CENTRE_SEARCH = client15535_interleaved_first_ring),
/// in ABSOLUTE arena coordinates, native: the tap clamped to the arena ([0, width - 1] x [0, height - 1]); ring 0 its
/// tile alone; ring r >= 1 visited for i in 0..2r, the four sides in turn, (i - r, -r), (-r, r - i), (r - i, r),
/// (r, i - r) (tile offsets, -y toward side 0's king); the squared distance to the clamped tap, the best replaced only on
/// a strictly smaller one; the ring that found a place finished and the search stopped (up to LINE_SEARCH_RINGS_CLIENT
/// rings, 0 included). A tile is judged as `line_centre` judges one, in the owner's frame (`mirror_y`: side 1's
/// y-reflection, x kept; `offsets` and `ground` given in that frame), but the king's zone on the centre TILE (columns
/// LINE_KING_TILE_COLS, rows below LINE_KING_TILE_ROWS), not on the ground point. Returns the tile centre, absolute.
/// Read by Oracle on client 15.535.29 (2026-10-05; it reads the same rule in 16.402) and checked on its Royal Recruits
/// tap sweep (client 15.535.29, 246 runs): 245 reproduced, where `line_centre`'s order misses the 13 exact ties
/// ((4500, 6500) up to (6499, 8500), (13500, 6500) down to (11500, 4500), (10000, 6250) to (10500, 8500)); the one miss,
/// (9000, 4000), the client refused before any search.
/// `back_open` as `line_centre`'s: the king's zone from the second row of tiles, the members' king rule from
/// LINE_KING_BACK_ROW_Y. `may_stand` as `line_centre`'s, given the ground point in the owner's frame. `second_row` as
/// `line_centre`'s: the members' king rule from LINE_KING_MEMBER_FLOOR_Y, the centre tile's king zone unchanged.
/// `side_margin` as `line_centre`'s.
#[allow(clippy::too_many_arguments)]
pub fn line_centre_client(tap_abs: Vec2, offsets: &[Vec2], ground: Vec2, width: i32, height: i32, mirror_y: bool, back_open: bool, second_row: bool, side_margin: Option<i32>, may_stand: &dyn Fn(Vec2) -> bool) -> Option<Vec2> {
    let cell = LINE_CELL;
    let half = offsets.iter().map(|o| o.x.abs()).max().unwrap_or(0);
    let frame = |c: Vec2| if mirror_y { Vec2::new(c.x, height - c.y) } else { c };
    let (floor, first_row) = if back_open { (LINE_KING_BACK_ROW_Y, LINE_KING_BACK_ROW_Y / cell) } else { (i32::MIN, i32::MIN) };
    let member_floor = king_member_floor(floor, second_row);
    let valid = |c_abs: Vec2| {
        let c = frame(c_abs);
        let e = c.add(ground);
        if off_sides(c.x, half, width, side_margin) || !may_stand(e) {
            return false;
        }
        if back_open && c.y < LINE_KING_BACK_ROW_Y && !(LINE_BACK_ROW_OPEN_X.0..LINE_BACK_ROW_OPEN_X.1).contains(&c.x) {
            return false;
        }
        let (col, row) = (c.x.div_euclid(cell), c.y.div_euclid(cell));
        if (LINE_KING_TILE_COLS.0..LINE_KING_TILE_COLS.1).contains(&col) && (first_row..LINE_KING_TILE_ROWS).contains(&row) {
            return false;
        }
        offsets.iter().all(|o| {
            let m = e.add(*o);
            let princess = (LINE_PRINCESS_Y.0..LINE_PRINCESS_Y.1).contains(&m.y) && LINE_PRINCESS_X.iter().any(|(a, b)| (*a..*b).contains(&m.x));
            let king = (LINE_KING_COLUMNS.0..LINE_KING_COLUMNS.1).contains(&m.x) && (member_floor..LINE_KING_BACK_Y).contains(&m.y);
            !princess && !king
        })
    };
    let tap = Vec2::new(tap_abs.x.clamp(0, width - 1), tap_abs.y.clamp(0, height - 1));
    let (tx, ty) = (tap.x.div_euclid(cell), tap.y.div_euclid(cell));
    let centre = |dx: i32, dy: i32| Vec2::new((tx + dx) * cell + cell / 2, (ty + dy) * cell + cell / 2);
    let mut best: Option<(i64, Vec2)> = None;
    for r in 0..LINE_SEARCH_RINGS_CLIENT {
        let ring: Vec<(i32, i32)> = if r == 0 { vec![(0, 0)] } else { (0..2 * r).flat_map(|i| [(i - r, -r), (-r, r - i), (r - i, r), (r, i - r)]).collect() };
        for (dx, dy) in ring {
            let c = centre(dx, dy);
            if valid(c) {
                let d = c.dist2(tap);
                if best.map_or(true, |(b, _)| d < b) {
                    best = Some((d, c));
                }
            }
        }
        if best.is_some() {
            break;
        }
    }
    best.map(|(_, c)| c)
}

/// `line_centre_client`: the king's zone, in centre-tile columns [a, b) and rows below this, owner's frame.
pub const LINE_KING_TILE_COLS: (i32, i32) = (7, 11);
pub const LINE_KING_TILE_ROWS: i32 = 5;
/// `line_centre_client`: rings 0 to 30.
pub const LINE_SEARCH_RINGS_CLIENT: i32 = 31;

/// formation.LINE_SIDE_MARGIN = client172612006_row_margin: the side margin of a line SummonWidth wide, the tile columns its
/// centre keeps off each side edge: DeployWTileMargin of the rows that set the width, the same on clients 16.402 and 16.635
/// (Royal Recruits 6, Royal Hogs 2, the two 17000 wide event lines 4). None: a width no row has.
pub fn line_side_margin(summon_width: i32) -> Option<i32> {
    match summon_width {
        14000 => Some(6),
        3500 => Some(2),
        17000 => Some(4),
        _ => None,
    }
}

/// Is a line's centre `x` too near a side edge? With a margin, in one of its tile columns; without, when an end of the line
/// (`half` from the centre) stands more than half a tile off the arena.
fn off_sides(x: i32, half: i32, width: i32, margin: Option<i32>) -> bool {
    match margin {
        Some(m) => !(m..width / LINE_CELL - m).contains(&x.div_euclid(LINE_CELL)),
        None => x - half < -LINE_CELL / 2 || x + half > width + LINE_CELL / 2,
    }
}

/// `line_centre`'s tile, native.
pub const LINE_CELL: i32 = 1000;
/// `line_centre`: the king's zone a line's ground point may not stand in (x, then below this y), native, owner's frame.
pub const LINE_KING_ZONE_X: (i32, i32) = (6500, 11500);
pub const LINE_KING_ZONE_Y: i32 = 5000;
/// `line_centre`: the princess towers' columns and rows no member may stand on, native, owner's frame.
pub const LINE_PRINCESS_X: [(i32, i32); 2] = [(2000, 5000), (13000, 16000)];
pub const LINE_PRINCESS_Y: (i32, i32) = (5000, 8000);
/// `line_centre`: the king's columns, behind whose LINE_KING_BACK_Y no member may stand, native, owner's frame.
pub const LINE_KING_COLUMNS: (i32, i32) = (7000, 11000);
pub const LINE_KING_BACK_Y: i32 = 4000;
/// `line_centre`, `line_centre_client` under formation.LINE_KING_BACK_ROW = client16402_open: the back row behind the
/// king, below this y (native, owner's frame), is open to a line; the king's tower stands from here.
pub const LINE_KING_BACK_ROW_Y: i32 = 1000;
/// `line_centre`, `line_centre_client` under formation.LINE_KING_BACK_ROW = client16635_second_row_members: the y (native,
/// owner's frame) from which no member may stand in the king's columns (LINE_KING_COLUMNS, below LINE_KING_BACK_Y). The
/// second row, y 1000 to 2000, is open to the members. Measured on client 16.635 (parity r102): a Royal Recruits line
/// beside the king on the second row (centre x 6500 or 11500) stood there, two of its six in the king's columns.
pub const LINE_KING_MEMBER_FLOOR_Y: i32 = 2000;

/// The y (native, owner's frame) from which a line's members' king rule runs (`line_centre`, `line_centre_client`):
/// `floor` (the king's own rows under formation.LINE_KING_BACK_ROW = client16402_open, every row under closed), or,
/// with `second_row` (client16635_second_row_members), no lower than LINE_KING_MEMBER_FLOOR_Y.
fn king_member_floor(floor: i32, second_row: bool) -> i32 {
    if second_row {
        floor.max(LINE_KING_MEMBER_FLOOR_Y)
    } else {
        floor
    }
}
/// Under client16402_open, a back-row centre's x span, native: the tiles the arena's back row opens whole (arena.json
/// back_row_open_half_cols 11 to 24, x 5500 to 12500, behind the king; its ends half tiles).
pub const LINE_BACK_ROW_OPEN_X: (i32, i32) = (6000, 12000);
/// `line_centre` under formation.LINE_TERRITORY = own_half: the owner's half ends here (a ground point on or past it is the
/// river's or the enemy's).
pub const LINE_OWN_HALF_Y: i32 = 15000;
/// `line_centre`: how many rings around the tap's tile it looks at.
pub const LINE_SEARCH_RINGS: i32 = 18;

pub const LANE_LEFT: u8 = 1;
pub const LANE_RIGHT: u8 = 2;

/// The lane bits of the nearest lane-marked half-tile cell to `p`'s cell,
/// Euclidean on the cell grid, the FIRST minimum winning in the scan order columns
/// outer / rows inner; 0 when no cell carries a lane bit. On the shipped map this
/// is simply "left of the centre column" (tests/formations.rs pins it and the
/// rotation symmetry of the scan), which is all the corpus can tell apart.
pub fn nearest_lane(arena: &Arena, p: Vec2) -> u8 {
    let lanes = arena.bit_lane_left | arena.bit_lane_right;
    let (cx, cy) = arena.subtile_to_half(p);
    let mut best: Option<(i64, u8)> = None;
    for i in 0..arena.cols {
        for j in 0..arena.rows {
            let bits = arena.cell_bits(i, j) & lanes;
            if bits == 0 {
                continue;
            }
            let dx = (i - cx) as i64;
            let dy = (j - cy) as i64;
            let d2 = dx * dx + dy * dy;
            if best.map_or(true, |(b, _)| d2 < b) {
                best = Some((d2, bits));
            }
        }
    }
    best.map_or(LANE_NONE, |(_, b)| b)
}

/// The layout's inputs, in the caller's frame (state.rs: the owner's).
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// SummonNumber as passed (the primaries), >= 1.
    pub primaries: i32,
    /// SummonCharacterSecondCount (0 without a second summon).
    pub seconds: i32,
    /// The ring's radius input, native (SummonRadius / SpawnRadius / CollisionRadius).
    pub radius: i32,
    /// SummonWidth, native (0 = a ring, else a line).
    pub width: i32,
    /// SpawnAngleShift of the primary character, degrees.
    pub angle_shift: i32,
    /// The tap's lane (`nearest_lane`), 1 / 2 / 0.
    pub lane: u8,
    /// globals.csv LOGIC_LANE_ID_BASED_DEPLOY_SEQUENCE.
    pub lane_mirror: bool,
}

/// THE RING COUNT the layout keys on: SummonNumber alone, or, with a second
/// summon, twice the larger count (the Goblin Gang's 3 + 3 stand on a hexagon,
/// the Rascals' 1 + 2 on a square).
pub fn ring_count(primaries: i32, seconds: i32) -> i32 {
    if seconds > 0 {
        2 * primaries.max(seconds)
    } else {
        primaries + seconds
    }
}

/// Member `k`'s offset from the tap, native, for SIDE 0 (y toward the enemy). The
/// caller computes in the owner's frame and rotates, so both seats get the
/// placement the corpus shows (tests/formations.rs: Red's rings are the
/// rotations of Blue's, under the shipped globals.csv
/// LOGIC_LANE_ID_BASED_DEPLOY_SEQUENCE = TRUE).
pub fn member_offset(l: Layout, k: i32) -> Vec2 {
    let n = l.primaries.max(1);
    let s = l.seconds.max(0);
    let mut ring = ring_count(n, s);
    let mut k = k;
    let mut radius = l.radius;
    let g = l.lane_mirror;
    // Per ring count: base angle, mirrored lane, ring count.
    let (mut base, mirror_lane): (i32, u8) = match ring {
        1 => return Vec2::default(),
        2 => {
            // A pair: unscaled radius, the angle shift added once (Archers stand
            // 500 either side of the tap).
            let mut mirror = l.lane == LANE_LEFT && g;
            return finish(l, n, s, ring, k, radius, l.angle_shift + 90, &mut mirror);
        }
        3 => (180, LANE_LEFT),
        4 => (45, LANE_RIGHT),
        5 => (180, LANE_RIGHT),
        6 => (0, LANE_RIGHT),
        7 => {
            // One at the tap, the other six on a hexagon that no lane mirrors.
            if k == 0 {
                return Vec2::default();
            }
            k -= 1;
            ring = 6;
            let mut mirror = false;
            radius = scale_radius(radius, n, l.width, ring);
            return finish(l, n, s, ring, k, radius, l.angle_shift, &mut mirror);
        }
        _ => (0, LANE_RIGHT), // eight or more keep their count
    };
    let mut mirror = l.lane == mirror_lane && g;
    radius = scale_radius(radius, n, l.width, ring);
    base += l.angle_shift;
    if ring >= 7 {
        // The big swarm's spiral -- member k sits at radius x ((3k) mod 7) / 6
        // (Skeleton Army: 0, 1/2, 1, 1/3, 5/6, 1/6, 2/3, 0, ...).
        radius = radius * ((3 * k) % 7) / 6;
    }
    finish(l, n, s, ring, k, radius, base, &mut mirror)
}

/// With no SummonWidth and three or more on the ring, the radius becomes
/// `radius x 577 / trunc(1000 x sin(90 / SummonNumber) / 1024)` -- so three
/// Skeletons at SummonRadius 700 stand 807 from the tap, six Minions at 600 stand
/// 1341, five Barbarians at 700 stand 1311 (all measured live). `90 / SummonNumber`
/// is an integer degree (four Goblins: sin 22, not 22.5). A SummonNumber above 90
/// would make the divisor zero, so it is floored at 1 here.
fn scale_radius(radius: i32, primaries: i32, width: i32, ring: i32) -> i32 {
    if width != 0 || ring < 3 {
        return radius;
    }
    let s = sin1024(90 / primaries.max(1));
    let denom = shr10_trunc(1000 * s).max(1);
    radius * 577 / denom
}

/// The angles, the trig, the line, the side negation and the lane mirror. `ring`
/// is the ring count after the case-7 adjustment.
#[allow(clippy::too_many_arguments)]
fn finish(l: Layout, n: i32, s: i32, ring: i32, k: i32, radius: i32, base: i32, mirror: &mut bool) -> Vec2 {
    let w = l.width;
    // SummonWidth with exactly one second summon -- (+-W, -+radius), no trig.
    if w != 0 && s == 1 {
        if k == 0 {
            return Vec2::default();
        }
        let x = if *mirror { -w } else { w };
        let y = -radius; // side 0
        return Vec2::new(x, y);
    }
    let mut base = base;
    let (ay, ax, ysign) = if s > 0 {
        // A second summon interleaves on the doubled ring.
        let half = (360 / ring) / 2;
        let (mut a, mut esi) = (half, half);
        if n < s {
            a = (180 / s) / 2 + half;
        } else if n > s {
            esi = (180 / n) / 2 + half;
        }
        let mut edi = if k > 0 { a } else { 90 };
        if n == 1 {
            base = 0;
        } else {
            edi = a;
        }
        if n > 1 && s == 1 {
            base = 0;
            if k < n {
                edi = 90 / n;
            }
        }
        if k < n {
            let ang = k * 360 / ring;
            edi += base;
            (edi + ang, edi + ang + 90, -1)
        } else {
            let ang = (k - n) * 360 / ring;
            esi += base;
            (ang + esi + 180, ang + esi + 270, -1)
        }
    } else {
        // The plain ring.
        let ang = k * 360 / ring;
        (ang + base + 90, ang + base + 180, 1)
    };
    let mut x = shr10_trunc(sin1024(ax) * radius);
    let mut y = sin1024(ay) * radius / (ysign * 1024);
    if w != 0 {
        // The LINE -- W x k / (ring - 1) - W / 2 along x, the odd members `radius`
        // off the even ones in y (the Royal Hogs: four abreast over 3500); side 0
        // negates both and the mirror becomes "left lane", without the global.
        x = w * k / (ring - 1).max(1) - w / 2;
        y = (k % 2) * radius - radius / 2;
        x = -x;
        y = -y;
        *mirror = l.lane == LANE_LEFT;
    } else {
        y = -y; // side 0
    }
    if *mirror {
        x = -x;
    }
    Vec2::new(x, y)
}

/// How long member `k` waits before its DeployTime countdown starts, ms (measured
/// on the corpus' deploy-end ticks: Goblins 200 ms apart, the Rascals' Girls on
/// the second delay). `primary_is_building`: a summoned BUILDING's members all
/// take the flat SummonDeployDelay -- a hypothesis, no such card is in the slice.
pub fn stagger_ms(k: i32, primaries: i32, delay_ms: i32, delay_second_ms: i32, primary_is_building: bool) -> i32 {
    if delay_ms > 0 && primary_is_building {
        return delay_ms;
    }
    if k != 0 && delay_ms > 0 {
        return delay_ms * k;
    }
    if delay_second_ms > 0 && k >= primaries {
        return delay_second_ms * (k - primaries + 1);
    }
    0 // plain deploy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_table_shape() {
        assert_eq!(sin1024(0), 0);
        assert_eq!(sin1024(30), 512);
        assert_eq!(sin1024(90), 1024);
        assert_eq!(sin1024(180), 0);
        assert_eq!(sin1024(270), -1024);
        assert_eq!(sin1024(450), 1024);
        assert_eq!(sin1024(-90), -1024);
        assert_eq!(sin1024(120), sin1024(60));
        assert!(SIN_1024.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn ring_count_doubles_with_a_second_summon() {
        assert_eq!(ring_count(3, 0), 3);
        assert_eq!(ring_count(3, 3), 6);
        assert_eq!(ring_count(1, 2), 4);
        assert_eq!(ring_count(15, 0), 15);
    }

    #[test]
    fn stagger_rules() {
        // primaries: k x delay; k = 0 plain
        assert_eq!(stagger_ms(0, 4, 200, 0, false), 0);
        assert_eq!(stagger_ms(3, 4, 200, 0, false), 600);
        // no delay at all
        assert_eq!(stagger_ms(2, 3, 0, 0, false), 0);
        // the second summon's own delay when the first is blank
        assert_eq!(stagger_ms(0, 1, 0, 100, false), 0);
        assert_eq!(stagger_ms(1, 1, 0, 100, false), 100);
        assert_eq!(stagger_ms(2, 1, 0, 100, false), 200);
        // a second summon under the first delay: k x delay carries on
        assert_eq!(stagger_ms(5, 3, 100, 0, false), 500);
        // a summoned building: flat
        assert_eq!(stagger_ms(0, 2, 100, 0, true), 100);
        assert_eq!(stagger_ms(1, 2, 100, 0, true), 100);
    }
}
