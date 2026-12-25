//! THE 16.402 CONTACT AND LOCOMOTION LAW AS MEASURED: one movement update of a
//! ground unit, settled against every live capture of client 16.402.
//!
//! WHAT THE LAW DOES. Each tick every attack update runs, then every MOVE update in
//! creation order -- so unit i sees units j < i already moved and j > i where they
//! started -- while which units count as neighbours is decided on the positions
//! frozen at the start of the tick. A walking unit's update (the walk update):
//!   1. avoidance scan: every entity whose circle overlaps the circle of
//!      radius min(R, 500) around the look-ahead point `pos + facing` (facing has
//!      length 256) votes on which way to steer; statics win over movers, the last
//!      seen wins; the offset is set to +-200 or moved +-20 and clamped to +-200;
//!   2. decay: |offset| -= 10 toward zero, every walk tick;
//!   3. separation scan: every overlapping neighbour (centre distance <=
//!      R_me + R_e, both sides, buildings and towers included) adds a push of
//!      `min(299, trunc(min(overlap, 300) x M_e / M_me)) + 1` away from it to an
//!      accumulator, one count per neighbour;
//!   4. the step toward the current waypoint's centre: heading
//!      `trunc((aim - pos) << 8 / dist)`, step `trunc(heading x min(speed, dist, 250)
//!      / 256)` per axis, rotated by the offset (`v' = ((256 - |a|) v + a perp(v)) >> 8`,
//!      renormalised to the step length), plus the accumulator's mean capped at 150,
//!      written to the position, then the reached test
//!      `proj(aim - pos', segment) <= 1000` that pops the waypoint.
//!
//! THE KNOCKBACK LADDER (calibration knockback.DISPLACEMENT_LAW = client16402;
//! measured on the live 16.402 captures, settled step for step on the Giant of
//! capture 20260918-122757.b1 ticks 1216..1223): a landing push does not displace
//! the unit, it ARMS a countdown. `start_pushback` aims a target point `L` away from
//! the UNIT, further along the source-to-unit line (`target = unit + (tdiv(dx x L, d),
//! tdiv(dy x L, d))` with `(dx, dy) = unit - source`; `L = min(strength,
//! MAX_PUSHBACK_LENGTH)`) and loads the speed `25n` with `n` the smallest
//! `25n(n+1)/2 >= L`; every tick after that `pushback_step` REPLACES the walk: the
//! separation scan still runs (the unit is pushed by and pushes its neighbours),
//! the speed drops by 25 BEFORE the move, `move_towards(target, speed)` takes a
//! step of `min(speed, dist, 250)` -- so the ladder reads 150, 125, ..., 25, 0 and
//! then ONE 25-UNIT STEP BACKWARD (a negative speed is not clamped) -- with the
//! avoidance offset rotating the step but neither scanned nor decayed and the
//! facing untouched; the ladder is active while the speed is `>= 0`, and the tick
//! it turns negative drops the path (a replan follows). `start_pushback`,
//! `ladder_speed`, `pushback_step`, `blocked_or_water` and `nearest_land` below are
//! that law; state.rs `apply_effects` arms it and `phase_path16402` runs it.
//!
//! UNITS: native millitiles throughout, i32 arithmetic guarded against 32-bit
//! overflow (`tdiv` truncates toward zero, `>> 8` floors).
#![allow(unexpected_cfgs)]

use crate::fixed::isqrt as isqrt64;

/// Truncating division (toward zero).
#[inline]
pub fn tdiv(a: i32, b: i32) -> i32 {
    a / b
}

/// trunc(v / 256) toward zero, the way the step scaling rounds.
#[inline]
pub fn trunc_shr8(v: i32) -> i32 {
    if v < 0 {
        (v + 0xff) >> 8
    } else {
        v >> 8
    }
}

/// The overflow guard: true when |v| > 46340.
#[inline]
fn guard(v: i32) -> bool {
    !(-46340..=46340).contains(&v)
}

/// Guarded `x*x + y*y`, INT_MAX on overflow.
#[inline]
pub fn len_sq(x: i32, y: i32) -> i32 {
    if guard(x) || guard(y) {
        return i32::MAX;
    }
    let (xx, yy) = (x * x, y * y);
    if (yy as u32) > ((xx ^ i32::MAX) as u32) {
        return i32::MAX;
    }
    xx + yy
}

/// Integer square root; equal to floor(sqrt(n)) on the whole guarded range
/// (verified against math.isqrt for n <= 46340^2).
#[inline]
pub fn isqrt(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    isqrt64(n as i64) as i32
}

/// isqrt of the guarded squared distance.
#[inline]
pub fn distance(px: i32, py: i32, x: i32, y: i32) -> i32 {
    isqrt(len_sq(x - px, y - py))
}

/// Rescale to length L: `len = isqrt(len_sq)`; when len != 0, `v = v * L / len` per
/// axis (truncating). Returns len.
#[inline]
pub fn normalize_to(v: &mut (i32, i32), l: i32) -> i32 {
    let n = isqrt(len_sq(v.0, v.1));
    if n != 0 {
        v.0 = tdiv(v.0 * l, n);
        v.1 = tdiv(v.1 * l, n);
    }
    n
}

/// THE MASS EVERY ENTITY CARRIES, as loaded from the card data: an empty Mass
/// column (every tower and building) becomes
/// `tdiv(floor(R^2 / 250) x R, 62500)`, then every Mass is clamped to [1, 20]. King and
/// princess towers, Tombstone and Goblin Hut (R >= 1000) weigh 20, a Cannon 13, a
/// Tesla 8 -- which is why a Knight (Mass 6) touching a tower flies back at the 150
/// cap (583 of 584 live ticks against buildings reproduce with this).
#[inline]
pub fn loaded_mass(mass_column: i32, r: i32) -> i32 {
    let mut m = mass_column;
    if m == 0 {
        let t = (((r as i64) * (r as i64)) / 250) as i32;
        m = tdiv(t.wrapping_mul(r), 62500);
    }
    m.clamp(1, 20)
}

/// One entity as the contact law sees it. Positions are CURRENT (written back
/// between units, in update order); `start` is the start-of-tick position the
/// neighbour grouping below uses.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub x: i32,
    pub y: i32,
    /// Start-of-tick position (the grouping is fixed before anything moves).
    pub start_x: i32,
    pub start_y: i32,
    /// Team index (0 / 1).
    pub side: u8,
    /// CollisionRadius and Mass (the card-data columns, after `loaded_mass`).
    pub r: i32,
    pub mass: i32,
    /// Air units never touch ground units (mixed pairs are skipped).
    pub air: bool,
    /// Walks (troops); false for buildings and towers.
    pub mover: bool,
    /// Alive, and collidable (false while jumping / dashing / with NO_CHECKCOLLISIONS). `alive` false with
    /// `collidable` true: met by no separation scan, still by the avoidance scans (a deflecting Monk, state.rs).
    pub alive: bool,
    pub collidable: bool,
    /// The neighbour's own avoidance offset (movers only; 0 otherwise).
    pub offset: i32,
    /// The neighbour's facing (length 256) and whether its heading counts in the
    /// avoidance dot product (states 8/0/2/10 and a busy special attack zero it).
    pub dir: (i32, i32),
    pub heading_counts: bool,
    /// A troop the avoidance scan and the grouping meet as STATIC (`mover` stays true, so
    /// the separation scan still meets it as a troop): a member waiting out its stagger
    /// under movement.WAITING_HEADING = static_obstacle.
    pub avoid_static: bool,
    /// Grouped in the index as a walker (span r + 250) whatever `mover` and `avoid_static` say: a soldier dying on the
    /// tick, a static blocker of an Evo Skeleton Army Spectral's first scan that the index still holds as the walker it
    /// was (spawner.SPECTRAL_PARENT_BLOCKER = client15535_static_walker_group).
    pub group_walker: bool,
    /// The body's place in CREATION order (`Entities::creation_seq`), which breaks a tie between two bodies first
    /// sighted in one group (`Index::query`).
    pub seq: u32,
    /// Met by the separation scans alone, by no avoidance scan: a Mighty Miner on his lane switch's first underground step
    /// under movement.LANE_SWITCH_FIRST_STEP_CONTACT = client16635_first_step_pushes (state.rs `lane_first`).
    pub separation_only: bool,
}

/// The order neighbours are visited in, which decides the steering: the vote below
/// keeps the LAST neighbour seen, and this order reproduces 242139 of 242232 live
/// offsets. Entities are grouped by a 1024-unit grid over the arena -- an entity
/// belongs to every group its circle (grown by 250 for a walker) covers, taken at its
/// START-OF-TICK position -- and the groups over the query circle are walked
/// column-outer, row-inner, each entity counted at its first sighting and only while
/// the circles strictly overlap at the CURRENT positions (`dist2 < (R_e + r)^2`).
pub struct Index {
    pub cols: i32,
    pub rows: i32,
}

impl Index {
    pub fn new(width_cells: i32, height_cells: i32) -> Index {
        Index { cols: (width_cells * 500 + 0x3ff) >> 10, rows: (height_cells * 500 + 0x3ff) >> 10 }
    }

    /// The group span an entity covers, clipped to the grid.
    fn span(&self, b: &Body) -> Option<(i32, i32, i32, i32)> {
        if b.r <= 0 {
            return None;
        }
        #[cfg(not(clash_plant = "group_walker_unread"))]
        let walker = (b.mover && !b.avoid_static) || b.group_walker;
        #[cfg(clash_plant = "group_walker_unread")]
        let walker = b.mover && !b.avoid_static; // PLANT (regression): a static body grouped as a walker spans its radius.
        let rr = if walker { b.r + 250 } else { b.r };
        let (c0, c1) = ((b.start_x - rr) >> 10, (b.start_x + rr) >> 10);
        let (r0, r1) = ((b.start_y - rr) >> 10, (b.start_y + rr) >> 10);
        let (c0, c1) = (c0.max(0), c1.min(self.cols - 1));
        let (r0, r1) = (r0.max(0), r1.min(self.rows - 1));
        if c0 > c1 || r0 > r1 {
            return None;
        }
        Some((c0, c1, r0, r1))
    }

    /// The neighbours of a circle, in visit order: every collidable entity, both
    /// sides, no class filtered out. Two bodies first sighted in one group are met in
    /// UPDATE order, which is creation order (`Body::seq`; the move pass runs in it,
    /// calibration match.TICK_ORDER), then by index; returns indices.
    ///
    /// The tie goes by `seq`, not by the index into `bodies`: the engine builds
    /// `bodies` over its entity SLOTS, which a LIFO free list reuses, so once anything
    /// has died the index is not creation order. Read on client 16.402
    /// (20260918-130203.b2 t1568): a deploying Ice Spirit whose look circle lies in one
    /// group with two waiting Goblins, mirror images across its heading, both created
    /// that tick; the later-created one is met last and decides, -190, where the
    /// slot order met the other one last and gave +190.
    ///
    /// Over the 21 avoidance starts of the 16.402 corpus whose candidate blockers disagree on the
    /// sign, this order names the client's sign on 20; creation order alone names 18 and "the
    /// nearest decides" 19.
    pub fn query(&self, bodies: &[Body], x: i32, y: i32, r: i32, out: &mut Vec<usize>) {
        out.clear();
        let (qc0, qc1) = (((x - r) >> 10).max(0), ((x + r) >> 10).min(self.cols - 1));
        let (qr0, qr1) = (((y - r) >> 10).max(0), ((y + r) >> 10).min(self.rows - 1));
        if qc0 > qc1 || qr0 > qr1 {
            return;
        }
        // (first group column, first group row, creation order, index) of every entity
        // whose circle overlaps the query circle now
        let mut hits: Vec<(i32, i32, u32, usize)> = Vec::new();
        for (i, b) in bodies.iter().enumerate() {
            // the overlap first: it leaves out nearly every body, and only the rest need their groups
            let rr = b.r + r;
            if len_sq(x - b.x, y - b.y) >= rr * rr {
                continue;
            }
            let Some((c0, c1, r0, r1)) = self.span(b) else { continue };
            let (fc, lc) = (c0.max(qc0), c1.min(qc1));
            let (fr, lr) = (r0.max(qr0), r1.min(qr1));
            if fc > lc || fr > lr {
                continue;
            }
            #[cfg(not(clash_plant = "slot_order_group_tie"))]
            hits.push((fc, fr, b.seq, i));
            #[cfg(clash_plant = "slot_order_group_tie")]
            hits.push((fc, fr, 0, i)); // PLANT (regression): a tie inside one group goes by slot, as before the fix.
        }
        hits.sort_unstable();
        out.extend(hits.into_iter().map(|h| h.3));
    }
}

/// A walking unit's contact state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contact {
    /// The accumulator and its count, filled by the
    /// separation scan and drained by `move_towards` in the same update.
    pub acc: (i32, i32),
    pub count: i32,
    /// The avoidance offset, multiples of 10 in [-190, 190] between ticks.
    pub offset: i32,
    /// collision.ATTRACT_CONTACT_MEAN = client16402_in_mean_uncapped: the accumulator holds a pull, so its mean is not capped
    /// (`collision_mean`); cleared when the mean is taken.
    pub uncapped: bool,
}

/// The avoidance scan. `me` is the index of the unit in
/// `bodies`; `waypoint` is the centre of the current waypoint when the path holds at
/// least two nodes (a static obstacle whose circle contains it drops that node --
/// the returned bool asks the caller to pop it).
pub fn avoidance_scan(index: &Index, bodies: &[Body], me: usize, con: &mut Contact, waypoint: Option<(i32, i32)>, charged: bool, scratch: &mut Vec<usize>) -> bool {
    avoidance_scan_route(index, bodies, me, con, |k| waypoint.filter(|_| k == 0), charged, scratch) > 0
}

/// `avoidance_scan` over a route: `node(k)` is the waypoint that comes next once `k` nodes are dropped, None when fewer than two
/// nodes are left then. Returns how many the scan drops: each body without motion, in the scan's order, drops the one that is next
/// when its turn comes, if its circle holds it (pathfinding.AVOIDANCE_DROPS = client16635_one_an_obstacle; the caller's `node`
/// gives one_a_scan none past the first).
// Ported from crforge core/src/main/java/org/crforge/core/pathfinding/move/AvoidanceHandler.java @ 1f4243c4aec474199ba83edc329b651686c350c6 (https://github.com/voonhous/crforge), adapted
pub fn avoidance_scan_route(
    index: &Index,
    bodies: &[Body],
    me: usize,
    con: &mut Contact,
    node: impl Fn(usize) -> Option<(i32, i32)>,
    charged: bool,
    scratch: &mut Vec<usize>,
) -> usize {
    let u = bodies[me];
    let (look_x, look_y) = (u.x + u.dir.0, u.y + u.dir.1);
    let radius = u.r.min(500);
    index.query(bodies, look_x, look_y, radius, scratch);
    let mut static_count = 0;
    let mut dyn_count = 0;
    let mut static_flag = true;
    let mut dyn_flag = true;
    let mut drops = 0;
    for &j in scratch.iter() {
        if j == me {
            continue;
        }
        let e = bodies[j];
        if u.air != e.air {
            continue;
        }
        if !e.collidable || e.separation_only {
            continue;
        }
        // side = (e.x - x) * dir.y + (y - e.y) * dir.x
        let side = (e.x - u.x).wrapping_mul(u.dir.1).wrapping_add((u.y - e.y).wrapping_mul(u.dir.0));
        if !e.mover || e.avoid_static {
            // a static neighbour (a building, a tower, or a member waiting out its stagger
            // under movement.WAITING_HEADING = static_obstacle)
            if let Some((wx, wy)) = node(drops) {
                if len_sq(wx - e.x, wy - e.y) < e.r * e.r {
                    drops += 1;
                }
            }
            static_count += 1;
            static_flag = side < 0;
            continue;
        }
        // a moving neighbour
        let mut dot = u.dir.0.wrapping_mul(e.dir.0).wrapping_add(u.dir.1.wrapping_mul(e.dir.1));
        if !e.heading_counts {
            dot = 0;
        }
        if charged {
            if u.mass > e.mass {
                continue;
            }
            if dot > 0 {
                continue;
            }
        } else if dot > 0 {
            continue;
        }
        dyn_count += 1;
        dyn_flag = if e.offset != 0 { e.offset > 0 } else { side < 0 };
    }
    let flag = if static_count > 0 { static_flag } else { dyn_flag };
    if dyn_count + static_count > 0 {
        if con.offset == 0 {
            con.offset = if flag { 200 } else { -200 };
        } else if static_count > 0 {
            // Only a STATIC blocker refreshes a running offset; dynamic blockers
            // alone leave it to decay. Measured on the live 16.402 corpus:
            // 242139/242232 offsets exact.
            let c = if flag { con.offset + 20 } else { con.offset - 20 };
            con.offset = c.clamp(-200, 200);
        }
    }
    drops
}

/// |offset| shrinks by 10 toward zero, every walk tick, right
/// after the scan.
#[inline]
pub fn decay_offset(con: &mut Contact) {
    let c = con.offset;
    con.offset = if c > 0 { c.max(10) - 10 } else { c.min(-10) + 10 };
}

/// The separation scan over the CURRENT
/// positions of every overlapping neighbour.
pub fn separation_scan(index: &Index, bodies: &[Body], me: usize, con: &mut Contact, scratch: &mut Vec<usize>) {
    separation_scan_with(index, bodies, me, con, scratch, (false, false));
}

/// `separation_scan` for a unit its own side does not push when `skip.0` (a carried NO_PUSHED_BY_ALLY buff, status.rs
/// `BuffDef::no_pushed_by_ally`: the Hero Wizard's shot's HeroWizardNoMove), and the other side does not when `skip.1`
/// (NO_PUSHED_BY_ENEMY, `BuffDef::no_pushed_by_enemy`: the Evo Valkyrie's after each attack): those neighbours are
/// passed over. The table's word; unmeasured on its own.
pub fn separation_scan_with(index: &Index, bodies: &[Body], me: usize, con: &mut Contact, scratch: &mut Vec<usize>, skip: (bool, bool)) {
    let u = bodies[me];
    if u.r == 0 || !u.collidable {
        return;
    }
    index.query(bodies, u.x, u.y, u.r + 20, scratch); // R + 20
    let r_static = u.r.min(500);
    for &j in scratch.iter() {
        if j == me {
            continue;
        }
        let e = bodies[j];
        if u.air != e.air || !e.collidable || !e.alive {
            continue;
        }
        // NO_PUSHED_BY_ALLY: `skip.0`.
        #[cfg(not(clash_plant = "ally_push_kept"))]
        if skip.0 && e.side == u.side {
            continue;
        }
        // NO_PUSHED_BY_ENEMY: `skip.1`.
        #[cfg(not(clash_plant = "enemy_push_kept"))]
        if skip.1 && e.side != u.side {
            continue;
        }
        let my_r = if e.mover { u.r } else { r_static };
        let sum_r = e.r + my_r;
        let (mut dx, mut dy) = (u.x - e.x, u.y - e.y);
        if dx.abs() > sum_r || dy.abs() > sum_r {
            continue;
        }
        let mut d2 = dx * dx + dy * dy;
        if d2 == 0 {
            dy = if u.side == 0 { -1 } else { 1 };
            dx = 0;
            d2 = 1;
        }
        if d2 > sum_r * sum_r {
            continue; // touching counts as overlap
        }
        let dist = isqrt(d2).max(1);
        let overlap = (sum_r - dist).clamp(0, 300);
        let mut mag = tdiv(overlap * e.mass, u.mass.max(1));
        if mag >= 299 {
            mag = 299;
        }
        mag += 1; // -> 1..300
        con.acc.0 += tdiv(dx * mag, dist);
        con.acc.1 += tdiv(dy * mag, dist);
        con.count += 1;
    }
    // (a unit sharing its exact x or y with two static bodies: `align_static_push`)
}

/// How far from the unit `align_static_push` looks for the two static bodies, native (collision.ALIGNED_STATIC_PUSH, named in the
/// key's meaning).
pub const ALIGNED_STATIC_REACH: i32 = 1000;

/// collision.ALIGNED_STATIC_PUSH = client16635_copied, at the end of a separation scan (`separation_scan_with`, the same `skip`)
/// that met a static neighbour: when two bodies without motion of the unit's own layer, listed within `ALIGNED_STATIC_REACH` of
/// it, stand on exactly its x or exactly its y, and one axis of the summed push is 0, that axis takes the other's value, sign and
/// all. The bodies need not touch it, nor push at all: a dummy, or a building that died on the tick, counts.
// Ported from crforge core/src/main/java/org/crforge/core/pathfinding/move/AlignedStaticCheck.java @ 1f4243c4aec474199ba83edc329b651686c350c6 (https://github.com/voonhous/crforge), adapted
// Ported from crforge core/src/main/java/org/crforge/core/pathfinding/move/PushPass.java @ 1f4243c4aec474199ba83edc329b651686c350c6 (https://github.com/voonhous/crforge), adapted
pub fn align_static_push(index: &Index, bodies: &[Body], me: usize, con: &mut Contact, scratch: &mut Vec<usize>, skip: (bool, bool)) {
    let u = bodies[me];
    if u.r == 0 || !u.collidable || (con.acc.0 != 0) == (con.acc.1 != 0) {
        return; // (a push along both axes, or none, stays as it is)
    }
    // a walker that died on the tick has no motion left, but a walker's body (`group_walker`)
    let still = |e: &Body| !e.mover && !e.group_walker && e.air == u.air;
    index.query(bodies, u.x, u.y, u.r + 20, scratch);
    let met = |e: &Body| still(e) && e.collidable && e.alive && !(if e.side == u.side { skip.0 } else { skip.1 });
    if !scratch.iter().any(|&j| j != me && met(&bodies[j])) {
        return;
    }
    index.query(bodies, u.x, u.y, ALIGNED_STATIC_REACH, scratch);
    let in_line = scratch.iter().filter(|&&j| j != me && still(&bodies[j]) && (bodies[j].x == u.x || bodies[j].y == u.y)).count();
    // PLANT (regression) aligned_push_one_axis: the push keeps to its one axis.
    if in_line < 2 || cfg!(clash_plant = "aligned_push_one_axis") {
        return;
    }
    if con.acc.0 != 0 {
        con.acc.1 = con.acc.0;
    } else {
        con.acc.0 = con.acc.1;
    }
}

/// What `move_towards` did.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moved {
    pub x: i32,
    pub y: i32,
    /// The new facing (length 256) when the heading was set.
    pub dir: Option<(i32, i32)>,
    /// The waypoint is reached (pop it).
    pub reached: bool,
    /// THE CONTACT PUSH ACTUALLY APPLIED this tick, after the mean and the 150 cap: the
    /// quantity that moved the unit, not the accumulator before clamping. (0, 0) when
    /// nothing overlapped, which is a real value rather than an absence.
    pub push: (i32, i32),
    /// How many neighbours contributed to that mean. 0 when nothing overlapped.
    pub push_count: i32,
}

/// THE AVOIDANCE ROTATION: the step `(sx, sy)` of length `step` turned by an avoidance offset, back at its length.
#[inline]
fn turned((sx, sy): (i32, i32), offset: i32, step: i32) -> (i32, i32) {
    let a = offset.clamp(-256, 256);
    let k = 256 - a.abs();
    let vx = ((sx * k) >> 8) + ((a * sy) >> 8);
    let vy = ((k * sy) >> 8) + ((-(sx * a)) >> 8);
    let mut t = (vx, vy);
    normalize_to(&mut t, step);
    t
}

/// The step toward `(tx, ty)` for an ordinary walking unit (no external hit
/// displacement): heading, step, the avoidance rotation, the collision mean, the
/// position write, the reached test. `seg` is the frozen segment direction;
/// `state4_ground` turns a water cell edge into a wall (deploying ground units).
#[allow(clippy::too_many_arguments)]
pub fn move_towards(
    u: (i32, i32),
    tx: i32,
    ty: i32,
    speed: i32,
    set_dir: bool,
    con: &mut Contact,
    seg: (i32, i32),
    state4_ground: bool,
    is_water: impl Fn(i32, i32) -> bool,
    width_cells: i32,
    height_cells: i32,
) -> Moved {
    move_towards_extra(u, tx, ty, speed, set_dir, con, seg, state4_ground, is_water, width_cells, height_cells, (0, 0))
}

/// `move_towards` with an EXTRA displacement summed into the step before the single
/// position write. Today its only caller passes the Tornado's attract
/// (`status.ATTRACT_LAW`), which the corpus shows is added to the walk rather than
/// replacing it and is NOT subject to the knockback gates.
///
/// ONE POSITION WRITE, not two. Summing into `(sx, sy)` and calling `grid_move` once is
/// identical to a second independent `grid_move` except where the water or grid-edge
/// clamp fires -- which is exactly the case a Tornado cast at the river creates, so the
/// choice is not cosmetic. Neither cast in the corpus discriminates it; one write is
/// shipped because it is the one the walk and the collision push already share.
#[allow(clippy::too_many_arguments)]
pub fn move_towards_extra(
    u: (i32, i32),
    tx: i32,
    ty: i32,
    speed: i32,
    set_dir: bool,
    con: &mut Contact,
    seg: (i32, i32),
    state4_ground: bool,
    is_water: impl Fn(i32, i32) -> bool,
    width_cells: i32,
    height_cells: i32,
    extra: (i32, i32),
) -> Moved {
    let (x, y) = u;
    let dist = distance(x, y, tx, ty).max(1);
    let step = speed.min(dist).min(250);
    let (dx, dy) = (tx - x, ty - y);
    let dirx = tdiv(dx << 8, dist);
    let diry = tdiv(dy << 8, dist);
    let mut sx = trunc_shr8(dirx * step);
    let mut sy = trunc_shr8(diry * step);
    let mut new_dir = None;
    if set_dir {
        let mut d = (dx, dy);
        if normalize_to(&mut d, 256) != 0 {
            new_dir = Some(d);
        }
    }
    if con.offset != 0 {
        (sx, sy) = turned((sx, sy), con.offset, step);
    }
    let (push, push_count) = collision_mean(con);
    sx += push.0;
    sy += push.1;
    // THE ATTRACT, added after the collision mean and before the one position write.
    sx += extra.0;
    sy += extra.1;
    // the position write (flag = deploying ground unit only)
    let (nx, ny) = grid_move(x, y, sx, sy, state4_ground, &is_water, width_cells, height_cells);
    // the reached test
    Moved { x: nx, y: ny, dir: new_dir, reached: segment_reached((nx, ny), (tx, ty), seg, REACHED), push, push_count }
}

/// THE SUB-STEP OF THE UNDERGROUND WALK under movement.SPAWN_PATHFIND_STEP = client_250_substeps (state.rs
/// `tunnel_step`), native: a tick's SpawnPathfindSpeed is taken in pieces of at most this, each re-aimed at the route's
/// next node. The same 250 that caps a walker's step (`move_towards`): a constant of the measured law, not a column.
pub const TUNNEL_SUBSTEP: i32 = 250;

/// ONE STEP OF THE UNDERGROUND WALK (movement.SPAWN_PATHFIND_STATES; state.rs `tunnel_step`), native units: at most
/// `speed` straight toward `aim`, each axis through the 1/256 direction and the truncation the walk's step uses
/// (`move_towards`), with no 250 cap, no contact and no water edge (the unit is under ground). Returns the new point
/// and the new facing (length 256), None when already on `aim`. Measured on client 16.402: the Goblin Drill's dig
/// steps 300 on the axes and 297-299 on the diagonals, the Miner 650 and 646-647.
pub fn tunnel_step(u: (i32, i32), aim: (i32, i32), speed: i32) -> ((i32, i32), Option<(i32, i32)>) {
    let (x, y) = u;
    let dist = distance(x, y, aim.0, aim.1).max(1);
    let step = speed.max(0).min(dist);
    let (dx, dy) = (aim.0 - x, aim.1 - y);
    let sx = trunc_shr8(tdiv(dx << 8, dist) * step);
    let sy = trunc_shr8(tdiv(dy << 8, dist) * step);
    let mut d = (dx, dy);
    let dir = if normalize_to(&mut d, 256) != 0 { Some(d) } else { None };
    ((x + sx, y + sy), dir)
}

/// ONE STEP OF A DASH (combat.DASH_ATTACK = client_dash; state.rs `phase_path16402`), native: at most `len` toward
/// `goal` through `tunnel_step`'s arithmetic (the walk's 1/256 direction, then the truncated step). There is no snap
/// onto the goal. With `true` when this step was the arrival (the goal was within `len`): the dash moves no further
/// after it, though the truncation can leave it a native short. Measured on client 15.535.29, exact on every step:
///   - the Bandit's two dashes in sweep-Assassin, 8 and 19 half-steps of 250; the direct rescale to 250 took the
///     8th as (197, 153) against the client's (196, 153), and drifted the second dash by up to 6;
///   - the Mega Knight's two jumps in sweep-MegaKnight, 250 a tick. Each rests one native short of its goal cell's
///     centre, (11749, 13249) and (14249, 23750), and stays there.
pub fn dash_half_step(p: (i32, i32), goal: (i32, i32), len: i32) -> ((i32, i32), bool) {
    let arrived = distance(p.0, p.1, goal.0, goal.1) <= len;
    #[cfg(not(clash_plant = "dash_step_direct_rescale"))]
    let q = tunnel_step(p, goal, len).0;
    // PLANT (regression): the earlier reading, the vector to the goal rescaled to `len` directly, landing on the goal.
    #[cfg(clash_plant = "dash_step_direct_rescale")]
    let q = {
        let mut v = (goal.0 - p.0, goal.1 - p.1);
        if arrived || normalize_to(&mut v, len) == 0 {
            goal
        } else {
            (p.0 + v.0, p.1 + v.1)
        }
    };
    (q, arrived)
}

/// `dash_half_step` turned by the avoidance offset still running through the dash (combat.DASH_OFFSET_DECAY =
/// client16635_decays), 0 for none.
pub fn dash_half_step_turned(p: (i32, i32), goal: (i32, i32), len: i32, offset: i32) -> ((i32, i32), bool) {
    let (q, arrived) = dash_half_step(p, goal, len);
    if offset == 0 {
        return (q, arrived);
    }
    let step = len.min(distance(p.0, p.1, goal.0, goal.1).max(1));
    let t = turned((q.0 - p.0, q.1 - p.1), offset, step);
    ((p.0 + t.0, p.1 + t.1), arrived)
}

/// Has a unit under ground at `p` reached `node` (spawner.TUNNEL_REACHED)? `by_projection`, `seg` the direction frozen toward it:
/// what is left along that segment, each axis truncated, is at most `reach`; else its distance is at most `reach` + 1.
/// PLANT (regression) tunnel_reached_by_distance: the new arm tests the distance too.
pub fn tunnel_node_reached(p: (i32, i32), node: (i32, i32), seg: (i32, i32), reach: i32, by_projection: bool) -> bool {
    if by_projection && !cfg!(clash_plant = "tunnel_reached_by_distance") {
        return segment_reached(p, node, seg, reach);
    }
    distance(p.0, p.1, node.0, node.1) <= reach + 1
}

/// What is left to a walker's next node along its segment at most, for the node to be reached (`move_towards`).
pub const REACHED: i32 = 1000;

/// THE REACHED TEST: what is left from `p` to `node` along the segment direction `seg`, each axis truncated, is at most `reach`.
#[inline]
pub fn segment_reached(p: (i32, i32), node: (i32, i32), seg: (i32, i32), reach: i32) -> bool {
    let (rx, ry) = (node.0 - p.0, node.1 - p.1);
    trunc_shr8(rx.wrapping_mul(seg.0)) + trunc_shr8(ry.wrapping_mul(seg.1)) <= reach
}

/// THE COLLISION MEAN a separation scan left in `con`: the accumulator over its count,
/// scaled back to 150 when it is longer (`len_sq >= 22501`), with the count; `con` is
/// drained. (0, 0) and 0 when nothing overlapped (the accumulator is then untouched). The
/// one reading of the 150 cap, shared by the walk (`move_towards_extra`) and the
/// death-spawn slide (`death_slide_step`).
#[inline]
fn collision_mean(con: &mut Contact) -> ((i32, i32), i32) {
    if con.count <= 0 {
        return ((0, 0), 0);
    }
    let mut t = (tdiv(con.acc.0, con.count), tdiv(con.acc.1, con.count));
    // collision.ATTRACT_CONTACT_MEAN = client16402_in_mean_uncapped: a mean holding a pull is not capped. PLANT (regression)
    // pulled_mean_capped: it is capped all the same.
    let uncapped = con.uncapped && !cfg!(clash_plant = "pulled_mean_capped");
    if len_sq(t.0, t.1) >= 22501 && !uncapped {
        normalize_to(&mut t, 150);
    }
    let n = con.count;
    con.count = 0;
    con.acc = (0, 0);
    con.uncapped = false;
    (t, n)
}

// ---------------------------------------------------------------------------
// the death-spawn slide (calibration spawner.DEATH_SPAWN_PUSHBACK = client_ring_slide)

/// How far from the death point, native, a member of a death spawn whose row sets
/// DeathSpawnPushback is born, and how far it slides out each tick until it is at
/// DeathSpawnRadius. Constants of the measured law, like the 250 step cap and the 150
/// impulse cap above -- not columns, and named in the ledger key's `meaning` rather than
/// in its value. Measured on client 16.402 (3 Golem deaths and 1 Lava Hound death): every
/// child first seen 250 from the death point, then 250 further out each tick after larger
/// early steps, for both cards. The Golemites' larger first step (400 and 351) is what the
/// contact law's push between the two newborns adds here (`death_slide_step`); what makes
/// the Pups' first two steps 263 to 398 is open, and so is what the 250 is in the client.
pub const DEATH_SLIDE_START: i32 = 250;
pub const DEATH_SLIDE_STEP: i32 = 250;

/// The most ticks a CONTAINER's members slide (a building parent: the Skeleton Barrel's; state.rs
/// `release_fuse_end`, entity.rs `death_slide_capped`). Measured on client 15.535.29 (6 clean
/// container rings, bit-identical): the members move on the 4 ticks after the tick they appear and
/// never after, those that reach DeathSpawnRadius stopping there and the last-created one at 1301
/// of its 1480. A troop parent's slide (the Golem's, the Lava Hound's Pups, 8 ticks and more) has
/// no cap.
pub const CONTAINER_SLIDE_TICKS: u8 = 4;

/// THE SLIDE'S RADIAL STEP: the point `step` further from `centre` than `p`, on the ray from
/// `centre` through `p`, and never past `radius`, each axis truncated toward zero; and
/// whether that point is AT `radius`, which is the slide's last tick. Unit-free: the 16.402
/// move pass calls it in native units (`death_slide_step`), the frame-planned path arms in
/// subtiles. The ray is the member's CURRENT direction from the death point, so a contact
/// push that turned it is kept (spawner.DEATH_SLIDE_AIM = current_ray, the arm before the
/// 2026-09-28 round 9 flip; the shipped fixed_end_point steps toward the member's end point
/// instead, `death_slide_toward`, which the captures fit). A point on the centre has no ray: it stays, and the slide
/// ends. A point already AT OR PAST `radius` (a push carried it out mid-slide) also stays
/// where it is, and the slide ends: nothing measured puts a member past the radius
/// mid-slide, and this reading moves it nowhere rather than pull it back in by any
/// distance in one tick.
pub fn death_slide_to(p: (i32, i32), centre: (i32, i32), radius: i32, step: i32) -> ((i32, i32), bool) {
    let (vx, vy) = ((p.0 - centre.0) as i64, (p.1 - centre.1) as i64);
    let d = isqrt64(vx * vx + vy * vy);
    if d == 0 {
        return (p, true);
    }
    // Plant death_slide_pulls_back (regression) drops this test: a member past the radius is
    // then brought back onto it in one tick.
    #[cfg(not(clash_plant = "death_slide_pulls_back"))]
    if d >= radius as i64 {
        return (p, true);
    }
    let reach = d + step as i64;
    #[cfg(not(clash_plant = "death_slide_unclamped"))]
    let r = reach.min(radius as i64);
    #[cfg(clash_plant = "death_slide_unclamped")]
    let r = reach; // PLANT (regression): the slide runs past DeathSpawnRadius.
    ((centre.0 + (vx * r / d) as i32, centre.1 + (vy * r / d) as i32), reach >= radius as i64)
}

/// THE SLIDE'S STEP TOWARD ITS FIXED END POINT (calibration spawner.DEATH_SLIDE_AIM = fixed_end_point), native:
/// at most `step` straight toward `end`, each axis through the 1/256 direction and the truncation the walk's step
/// uses (`tunnel_step`, `move_towards`), and whether this step reaches it (the end within `step`), which is the
/// slide's last tick. Where the member stands does not turn the aim: a contact push that took it off its ring line
/// is walked back onto the line on the way out. On the last step the truncation can leave the member a unit short
/// of `end` on an axis that is not zero (a Pup on the 300-degree line lands on (1249, -2164) from the death point
/// for its end (1250, -2165)), and the slide ends there all the same. A member already on `end` stays and ends.
///
/// Read off client 16.402 and 15.535.29 (every Lava Pup ring in the corpus and the scenario fixtures): from its 3rd
/// frame on, a Pup's step is this step toward the death point + its ring direction x DeathSpawnRadius, to the unit,
/// on 185 of 199 steps off the ring line, where `death_slide_to`'s current ray gives none of them. The 1/256 reading
/// is what makes (125, -215), (-141, -205) and (105, -177): exact v x 250 / d gives (126, -216), (-142, -205) and a
/// landing on the end point itself.
pub fn death_slide_toward(p: (i32, i32), end: (i32, i32), step: i32) -> ((i32, i32), bool) {
    let dist = distance(p.0, p.1, end.0, end.1);
    if dist == 0 {
        return (p, true);
    }
    let (q, _) = tunnel_step(p, end, step);
    (q, dist <= step)
}

/// ONE TICK OF THE DEATH-SPAWN SLIDE in the 16.402 move pass (state.rs `phase_path16402`):
/// the slide's step of DEATH_SLIDE_STEP -- `death_slide_to`'s radial step along the current ray,
/// or, given the member's fixed `end` point (spawner.DEATH_SLIDE_AIM = fixed_end_point),
/// `death_slide_toward`'s step toward it -- plus the collision mean of `con` (the
/// separation scan the caller ran for this member, capped at 150 as in the walk) and `extra`
/// (the Tornado's pull), in ONE position write through `grid_move`. No heading, no avoidance
/// rotation, no reached test. Returns what moved (`dir` None) and whether this was the
/// slide's last tick; the contact push is added after that test, so a member pushed on its
/// last tick ends where the push leaves it.
///
/// On a Golem death this gives the measured tracks exactly: the first-moved Golemite's
/// radius 250, 650, 900, 1150, 1400, 1500 (its sibling 500 away takes the 150 cap on the
/// first tick) and the other's 250, 601, 851, 1101, 1351, 1500 (it finds the first already
/// moved, 900 away, and takes 101).
#[allow(clippy::too_many_arguments)]
pub fn death_slide_step(
    u: (i32, i32),
    centre: (i32, i32),
    radius: i32,
    end: Option<(i32, i32)>,
    con: &mut Contact,
    state4_ground: bool,
    is_water: impl Fn(i32, i32) -> bool,
    width_cells: i32,
    height_cells: i32,
    extra: (i32, i32),
) -> (Moved, bool) {
    // PLANT death_slide_aim_ray (tests/death_slide_aim.rs): the fixed_end_point arm steps along the current ray.
    #[cfg(clash_plant = "death_slide_aim_ray")]
    let end: Option<(i32, i32)> = {
        let _ = end;
        None
    };
    let ((tx, ty), done) = match end {
        Some(e) => death_slide_toward(u, e, DEATH_SLIDE_STEP),
        None => death_slide_to(u, centre, radius, DEATH_SLIDE_STEP),
    };
    let (push, push_count) = collision_mean(con);
    let sx = tx - u.0 + push.0 + extra.0;
    let sy = ty - u.1 + push.1 + extra.1;
    let (nx, ny) = grid_move(u.0, u.1, sx, sy, state4_ground, &is_water, width_cells, height_cells);
    (Moved { x: nx, y: ny, dir: None, reached: false, push, push_count }, done)
}

/// The position write: `pos += step`, then, with the flag, an axis that
/// crossed into a water cell (or out of the grid) is clamped to the edge of the cell
/// it started in. Without the flag only the grid edge clamps.
/// (The grid test and the water test are kept as two arms per axis so each
/// clamp reads on its own, even where the two arms coincide.)
#[allow(clippy::too_many_arguments, clippy::if_same_then_else)]
pub fn grid_move(ox: i32, oy: i32, dx: i32, dy: i32, flag: bool, is_water: &impl Fn(i32, i32) -> bool, width_cells: i32, height_cells: i32) -> (i32, i32) {
    let (col, row) = (tdiv(ox, 500), tdiv(oy, 500));
    let (cx0, cy0) = (col * 500, row * 500);
    let (xoff, yoff) = (ox - cx0, oy - cy0);
    let (mut px, mut py) = (ox + dx, oy + dy);
    let nx = xoff + dx;
    if dx > 0 && nx >= 500 {
        let ncol = col + 1;
        if (row | ncol) < 0 || ncol >= width_cells || row >= height_cells {
            px = cx0 + 499;
        } else if flag && is_water(ncol, row) {
            px = cx0 + 499;
        }
    } else if dx < 0 && nx < 0 {
        let ncol = col - 1;
        if (row | ncol) < 0 || width_cells < col || row >= height_cells {
            px = cx0;
        } else if flag && is_water(ncol, row) {
            px = cx0;
        }
    }
    let ny = yoff + dy;
    if dy > 0 && ny >= 500 {
        let nrow = row + 1;
        if (nrow | col) < 0 || col >= width_cells || nrow >= height_cells {
            py = cy0 + 499;
        } else if flag && is_water(col, nrow) {
            py = cy0 + 499;
        }
    } else if dy < 0 && ny < 0 {
        let nrow = row - 1;
        if (nrow | col) < 0 || col >= width_cells || height_cells < row {
            py = cy0;
        } else if flag && is_water(col, nrow) {
            py = cy0;
        }
    }
    (px, py)
}

/// The DIRECT AIM of a unit with an empty path and a target out of range: the point
/// `reach` away from the target on the line toward the unit; a zero vector aims
/// straight down the y axis.
#[inline]
pub fn direct_aim(unit: (i32, i32), target: (i32, i32), reach: i32) -> (i32, i32) {
    let mut v = (unit.0 - target.0, unit.1 - target.1);
    if isqrt(len_sq(v.0, v.1)) == 0 {
        v.1 = 1;
    }
    normalize_to(&mut v, reach);
    (target.0 + v.0, target.1 + v.1)
}

/// The segment direction from the position to the LAST node's centre,
/// normalised to 256 (unchanged when the vector is zero).
#[inline]
pub fn segment_dir(x: i32, y: i32, node_centre: (i32, i32)) -> (i32, i32) {
    let mut d = (node_centre.0 - x, node_centre.1 - y);
    normalize_to(&mut d, 256);
    d
}

// ---------------------------------------------------------------------------
// knockback: the ladder (calibration knockback.DISPLACEMENT_LAW = client16402)

/// The ladder's decrement per tick and its speed quantum. A constant of the law, like
/// the 250 step cap and the 150 impulse cap above -- not a column and not a ledger
/// value: the live Giant's ladder reads 150, 125, ..., 25, 0, -25.
pub const PUSHBACK_DECEL: i32 = 25;

/// What `start_pushback` armed: the target point (native units) and the first speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PushStart {
    pub target: (i32, i32),
    pub speed: i32,
}

/// The ladder's first speed for a push of length `l` -- `25n` with `n` the smallest
/// such that `25n(n+1)/2 >= l` (`do { v += 25; s += v } while (s < l)`). `l` in
/// (525, 700] gives 175 (the live Giant: 150, 125, ..., 0, -25); the 2018 Fireball's
/// 1800 gives 300 (n = 12: 1950 >= 1800 > 1650).
#[inline]
pub fn ladder_speed(l: i32) -> i32 {
    let (mut v, mut s) = (0, 0);
    loop {
        v += PUSHBACK_DECEL;
        s += v;
        if s >= l {
            break;
        }
    }
    v
}

/// ARMING a push a PROJECTILE carries: `L = min(strength, MAX)`, and no running
/// ladder is ever compared against (the gate refused a second push already; see
/// state.rs `arm_ladder`). `pos` is the unit's native position, `src` the source
/// point, `max_len` MAX_PUSHBACK_LENGTH. `zero_dir` is the unit direction taken
/// when the unit stands ON the source (`d == 0`): calibration
/// knockback.ZERO_VECTOR_DIRECTION selects it (the shipped value is +-x by the
/// parity of the unit's id); `None` leaves the unit unpushed.
///
/// The target is `pos + (tdiv(dx x L, d), tdiv(dy x L, d))` and the speed
/// `ladder_speed(L)`; `None` when `d == 0` with no direction or `L <= 0`.
pub fn start_pushback(pos: (i32, i32), src: (i32, i32), strength: i32, max_len: i32, zero_dir: Option<(i32, i32)>) -> Option<PushStart> {
    let (mut dx, mut dy) = (pos.0 - src.0, pos.1 - src.1); // AWAY from the source
    // the square sum is unguarded 32-bit; the arena keeps it in range
    let mut d = isqrt(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy)));
    if d == 0 {
        let (zx, zy) = zero_dir?;
        dx = zx;
        dy = zy;
        d = 1;
    }
    let l = strength.min(max_len);
    if d > 0 && l > 0 {
        Some(PushStart { target: (pos.0 + tdiv(dx.wrapping_mul(l), d), pos.1 + tdiv(dy.wrapping_mul(l), d)), speed: ladder_speed(l) })
    } else {
        None
    }
}

/// ONE LADDER TICK from its countdown on: `remaining -= 25` BEFORE the move, then
/// `move_towards(target, remaining)` with the facing untouched (`set_dir = false`)
/// and the avoidance offset in `con` rotating the step as it stands (the scan and
/// the decay are the walk tick's and do not run here). The caller runs the
/// separation scan first when the pre-decrement remaining is `> 0`, reads
/// `active = remaining >= 0` afterwards and drops the path the tick it turns
/// negative. `state4_ground` is the position write's deploying flag: the water edge
/// clamps a deploying ground unit only.
#[allow(clippy::too_many_arguments)]
pub fn pushback_step(
    u: (i32, i32),
    target: (i32, i32),
    remaining: &mut i32,
    con: &mut Contact,
    seg: (i32, i32),
    state4_ground: bool,
    is_water: impl Fn(i32, i32) -> bool,
    width_cells: i32,
    height_cells: i32,
) -> Moved {
    pushback_step_extra(u, target, remaining, con, seg, state4_ground, is_water, width_cells, height_cells, (0, 0))
}

/// `pushback_step` with the Tornado's attract summed in. THIS ARM IS IN THE EVIDENCE:
/// the Knight of capture 20260920-081819 was pulled for eight ticks while its own
/// knockback ladder was running, and subtracting the 216-native pull from its
/// displacement leaves exactly the 200, 174, 149, 124, 99, 75, 49, 24 ladder that
/// `knockback.DISPLACEMENT_LAW` already records. A pull that deferred to the ladder, or
/// that the ladder's gates refused, would have produced neither.
#[allow(clippy::too_many_arguments)]
pub fn pushback_step_extra(
    u: (i32, i32),
    target: (i32, i32),
    remaining: &mut i32,
    con: &mut Contact,
    seg: (i32, i32),
    state4_ground: bool,
    is_water: impl Fn(i32, i32) -> bool,
    width_cells: i32,
    height_cells: i32,
    extra: (i32, i32),
) -> Moved {
    *remaining -= PUSHBACK_DECEL;
    move_towards_extra(u, target.0, target.1, *remaining, false, con, seg, state4_ground, is_water, width_cells, height_cells, extra)
}

/// ONE TICK OF A PUSH CARRIED BY A DEATH SLIDE'S COUNT (knockback.DEATH_SLIDE_KNOCK = client172612006_slide_count_kept;
/// state.rs `phase_path16402_for`'s pushback tick): `pushback_step_extra` with the speed held, `move_towards(target,
/// speed)` with no 25 taken off first, the facing untouched and the avoidance offset in `con` turning the step as it
/// stands. The caller runs the separation scan first, as on a ladder tick, and ends the carry (the speed to 0) on the
/// slide's last tick. A push of 700 (the Log's) starts at 175, which the 1/256 heading takes to 174 a tick.
#[allow(clippy::too_many_arguments)]
pub fn pushback_hold_step(
    u: (i32, i32),
    target: (i32, i32),
    speed: i32,
    con: &mut Contact,
    seg: (i32, i32),
    state4_ground: bool,
    is_water: impl Fn(i32, i32) -> bool,
    width_cells: i32,
    height_cells: i32,
    extra: (i32, i32),
) -> Moved {
    move_towards_extra(u, target.0, target.1, speed, false, con, seg, state4_ground, is_water, width_cells, height_cells, extra)
}

/// The octagonal length `max(|a|, |b|) + ((min(|a|, |b|) x 53) >> 7)`, the metric
/// `nearest_land` ranks its candidates by.
#[inline]
pub fn octagonal_len(a: i32, b: i32) -> i32 {
    let (a, b) = (a.wrapping_abs(), b.wrapping_abs());
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    hi.wrapping_add(((lo.wrapping_mul(0x35) as u32) >> 7) as i32)
}

/// A position a ground unit cannot stand on: out of the grid, or its cell carries
/// any of the blocked bits, or the water bit. `bits` is the cell byte in the
/// CALLER'S encoding (arena.rs `cell_bits`, whose bit values are arena.json's
/// `bits`, not the tilemap's), so the caller names the water bit and the blocked
/// mask in that encoding: the engine passes `arena.bit_water` and an EMPTY blocked
/// mask, since arena.json marks no cell blocked for this purpose
/// (knockback.WATER_RESOLUTION not_modelled).
pub fn blocked_or_water(x: i32, y: i32, width_cells: i32, height_cells: i32, water_bit: u8, blocked_mask: u8, bits: impl Fn(i32, i32) -> u8) -> bool {
    if (x | y) < 0 || x >= width_cells * 500 || y >= height_cells * 500 {
        return true;
    }
    let b = bits(tdiv(x, 500), tdiv(y, 500));
    b & blocked_mask != 0 || b & water_bit != 0
}

/// THE WATER EJECTION a ladder tick applies to a ground unit standing on a blocked
/// or water cell at the start of a tick with remaining `> 0` (flying and hovering
/// units are exempt; calibration knockback.WATER_RESOLUTION, a hypothesis until a
/// push ends on the river). The position is clamped 250 inside the grid; if its own
/// cell is not water it is returned as clamped; else the candidates
/// `(xc - 2250 + 500k, yc + 250 + 500j)` for `j = -5..=5` and `k = 0..=10`, each
/// inside the grid and not on water, are ranked by the octagonal length of their
/// offset and the FIRST minimum in scan order (rows outer from -5, columns inner
/// from the left, strict `<`) wins -- an absolute-frame tie, like the search's, not
/// a seat frame. The two range guards test the candidate 250 further out than the
/// point they admit.
pub fn nearest_land(x: i32, y: i32, width_cells: i32, height_cells: i32, is_water: impl Fn(i32, i32) -> bool) -> (i32, i32) {
    let xc = x.max(250).min(width_cells * 500 - 250);
    let yc = y.max(250).min(height_cells * 500 - 250);
    if !is_water(tdiv(xc, 500), tdiv(yc, 500)) {
        return (xc, yc);
    }
    let mut best = i32::MAX;
    let (mut bx, mut by) = (xc, yc);
    for j in -5..=5 {
        if j * 500 + yc < -250 {
            continue;
        }
        let cy = j * 500 + yc + 250;
        let row = tdiv(cy, 500);
        let dy = cy - yc;
        for k in 0..=10 {
            let off = k * 500;
            if off + xc - 2500 < -250 {
                continue;
            }
            let cx = off + xc - 2250;
            if cx >= width_cells * 500 || cy >= height_cells * 500 {
                continue;
            }
            if is_water(tdiv(cx, 500), row) {
                continue;
            }
            let dist = octagonal_len(off - 2250, dy);
            if dist < best {
                best = dist;
                by = cy;
                bx = cx;
            }
        }
    }
    (bx, by)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(x: i32, y: i32, r: i32, mass: i32, mover: bool, side: u8) -> Body {
        Body { x, y, start_x: x, start_y: y, side, r, mass, air: false, mover, alive: true, collidable: true, offset: 0, dir: (0, 256), heading_counts: true, avoid_static: false, group_walker: false, seq: 0, separation_only: false }
    }

    #[test]
    fn a_tie_inside_one_group_goes_by_creation_order() {
        // 20260918-130203.b2 t1568 in miniature: a walker heading up between two static
        // blockers mirrored across its heading, both first sighted in the look group. The
        // LAST static met sets the sign: the left one gives +200, the right one -200. The
        // right one was created later, but it sits in the LOWER slot (a reused one). The
        // plant slot_order_group_tie (the tie by slot, as before) turns this red.
        let index = Index::new(36, 64);
        let walker = body(4499, 14000, 400, 1, true, 0);
        let mut right = body(5260, 14500, 500, 3, false, 0);
        let mut left = body(3738, 14500, 500, 3, false, 0);
        (left.seq, right.seq) = (40, 41);
        let bodies = [walker, right, left];
        let mut scratch = Vec::new();
        let mut con = Contact::default();
        avoidance_scan(&index, &bodies, 0, &mut con, None, false, &mut scratch);
        assert_eq!(con.offset, -200, "the later-created (right) blocker is met last, whatever its slot");
    }

    #[test]
    fn a_waiting_member_read_as_static_refreshes_a_running_offset() {
        // A walker heading up (offset 110) with a same-facing troop just left of its
        // look-ahead point. As a moving blocker (heading zeroed) it leaves a running offset
        // alone; as a static obstacle it moves it 20 toward its side, and drops a waypoint
        // inside its circle. The separation scan meets it as a troop either way.
        let index = Index::new(36, 64);
        let walker = body(5000, 5000, 500, 1, true, 0);
        let mut member = body(4900, 5600, 500, 2, true, 0);
        member.heading_counts = false;
        let mut scratch = Vec::new();
        let mut con = Contact { offset: 110, ..Default::default() };
        let popped = avoidance_scan(&index, &[walker, member], 0, &mut con, Some((4750, 5750)), false, &mut scratch);
        assert_eq!((con.offset, popped), (110, false), "a moving blocker does not refresh a running offset");
        member.avoid_static = true;
        let mut con = Contact { offset: 110, ..Default::default() };
        let popped = avoidance_scan(&index, &[walker, member], 0, &mut con, Some((4750, 5750)), false, &mut scratch);
        assert_eq!((con.offset, popped), (130, true), "a static obstacle refreshes it by 20 and drops the waypoint");
        let mut con = Contact::default();
        separation_scan(&index, &[walker, member], 0, &mut con, &mut scratch);
        let mut troop = Contact::default();
        member.avoid_static = false;
        separation_scan(&index, &[walker, member], 0, &mut troop, &mut scratch);
        assert_eq!((con.acc, con.count), (troop.acc, troop.count), "separation is unchanged");
    }

    #[test]
    fn a_unit_the_other_side_does_not_push_is_passed_over_by_its_enemies_alone() {
        // A Valkyrie (R 500, Mass 7) overlapped by a red Knight above her and a blue Knight below her: with NO_PUSHED_BY_ENEMY
        // only the blue Knight pushes her; with NO_PUSHED_BY_ALLY only the red one.
        let index = Index::new(36, 64);
        let valk = body(9500, 8500, 500, 7, true, 0);
        let red = body(9500, 9200, 500, 6, true, 1);
        let blue = body(9500, 7800, 500, 6, true, 0);
        let bodies = vec![valk, red, blue];
        let mut scratch = Vec::new();
        let scan = |skip: (bool, bool), scratch: &mut Vec<usize>| {
            let mut con = Contact::default();
            separation_scan_with(&index, &bodies, 0, &mut con, scratch, skip);
            (con.acc, con.count)
        };
        let (both, only_blue, only_red) = (scan((false, false), &mut scratch), scan((false, true), &mut scratch), scan((true, false), &mut scratch));
        assert_eq!(both.1, 2, "both Knights push her");
        assert_eq!(only_blue.1, 1, "the red Knight is passed over");
        assert!(only_blue.0 .1 > 0, "the blue Knight below pushes her up: {:?}", only_blue.0);
        assert_eq!(only_red.1, 1, "the blue Knight is passed over");
        assert!(only_red.0 .1 < 0, "the red Knight above pushes her down: {:?}", only_red.0);
    }

    #[test]
    fn the_spawn_push_of_battle_f_sc2_is_reproduced() {
        // Battle F sc2: three Skeletons (R 500, Mass 1) at 807 from a Knight (R 500,
        // Mass 6) on their tile; each Skeleton is shoved exactly 150 straight away,
        // the Knight does not move (its three pushes cancel).
        let index = Index::new(36, 64);
        let knight = body(9500, 8500, 500, 6, true, 0);
        let s1 = body(9500, 9307, 500, 1, true, 0);
        let s2 = body(10199, 8097, 500, 1, true, 0);
        let s3 = body(8801, 8097, 500, 1, true, 0);
        let bodies = vec![s1, s2, s3, knight];
        let mut scratch = Vec::new();
        for (i, expect) in [(0, (0, 150)), (1, (130, -75)), (2, (-130, -75))] {
            let mut con = Contact::default();
            separation_scan(&index, &bodies, i, &mut con, &mut scratch);
            assert_eq!(con.count, 1, "skeleton {i} sees only the Knight");
            let b = bodies[i];
            let m = move_towards((b.x, b.y), b.x, b.y, 0, false, &mut con, (0, 0), false, |_, _| false, 36, 64);
            assert_eq!((m.x - b.x, m.y - b.y), expect, "skeleton {i}");
        }
        let mut con = Contact::default();
        separation_scan(&index, &bodies, 3, &mut con, &mut scratch);
        assert_eq!(con.count, 3);
        let m = move_towards((9500, 8500), 9500, 8500, 0, false, &mut con, (0, 0), false, |_, _| false, 36, 64);
        assert!((m.x - 9500).abs() <= 1 && (m.y - 8500).abs() <= 1, "the Knight's three pushes cancel: {:?}", (m.x, m.y));
    }

    #[test]
    fn each_static_body_drops_the_waypoint_that_is_next_when_its_turn_comes() {
        let index = Index::new(36, 64);
        let me = Body { dir: (0, 256), ..body(9000, 12000, 500, 1, true, 0) };
        // both beside its look circle, the left one met first (a column before the other)
        let (left, right) = (body(8300, 12500, 500, 1, false, 0), body(9700, 12500, 500, 1, false, 0));
        let drops = |nodes: &[(i32, i32)]| {
            let (mut con, mut scratch) = (Contact::default(), Vec::new());
            // (the route's next node is its last; two must be left for a drop)
            let node = |k: usize| (nodes.len() >= 2 + k).then(|| nodes[nodes.len() - 1 - k]);
            avoidance_scan_route(&index, &[me, left, right], 0, &mut con, node, false, &mut scratch)
        };
        let (in_left, in_right, clear) = ((8250, 12250), (9750, 12250), (9250, 14250));
        assert_eq!(drops(&[clear, in_right, in_left]), 2, "the left one's, then the right one's");
        assert_eq!(drops(&[clear, in_left, in_right]), 1, "the left one covers the second node alone when its turn comes");
        assert_eq!(drops(&[in_right, in_left]), 1, "the last node stays");
        assert_eq!(drops(&[clear, clear, clear]), 0);
    }

    /// Plant: aligned_push_one_axis.
    #[test]
    fn a_push_along_one_axis_is_copied_to_the_other_between_two_static_bodies_in_line() {
        let index = Index::new(36, 64);
        let me = body(9000, 12000, 500, 1, true, 0);
        let touching = body(9000, 13400, 1000, 1, false, 0); // above it, overlapping by 100
        let beside = body(10900, 12000, 1000, 1, false, 0); // on its row, 400 clear of it
        let push = |others: &[Body], skip: (bool, bool)| {
            let bodies: Vec<Body> = [me].into_iter().chain(others.iter().copied()).collect();
            let (mut con, mut scratch) = (Contact::default(), Vec::new());
            separation_scan_with(&index, &bodies, 0, &mut con, &mut scratch, skip);
            align_static_push(&index, &bodies, 0, &mut con, &mut scratch, skip);
            con.acc
        };
        let no = (false, false);
        assert_eq!(push(&[touching, beside], no), (-101, -101), "sign and all");
        assert_eq!(push(&[touching], no), (0, -101), "one body in line");
        assert_eq!(push(&[touching, Body { mover: true, ..beside }], no), (0, -101), "a troop in line is none");
        assert_eq!(push(&[touching, Body { y: 12001, start_y: 12001, ..beside }], no), (0, -101), "1 off the line");
        assert_eq!(push(&[touching, Body { x: 11000, start_x: 11000, ..beside }], no), (0, -101), "at 1000 plus its radius it is out");
        assert_eq!(push(&[touching, Body { collidable: false, alive: false, ..beside }], no), (-101, -101), "a dummy counts");
        assert_eq!(push(&[touching, touching], no), (-202, -202), "two on one point");
        // pushed by a troop alone it stays on its axis, whatever stands in line out of its reach
        let troop = Body { mover: true, ..touching };
        assert_eq!(push(&[troop, beside, Body { x: 7100, start_x: 7100, ..beside }], no), (0, -101));
        assert_eq!(push(&[touching, beside], (true, false)), (0, 0), "a static body that may not push it");
    }

    /// Plant: tunnel_reached_by_distance.
    #[test]
    fn a_tunnels_node_is_reached_by_what_is_left_along_its_segment() {
        let at = |r: (i32, i32), seg: (i32, i32), projected: bool| tunnel_node_reached((5000, 5000), (5000 + r.0, 5000 + r.1), seg, 650, projected);
        assert!(at((0, 650), (0, 256), true) && at((0, 650), (0, 256), false));
        assert!(!at((0, 651), (0, 256), true) && at((0, 651), (0, 256), false), "651 straight ahead");
        assert!(at((0, -650), (0, -256), true) && !at((0, -651), (0, -256), true), "down the arena");
        assert!(at((461, 461), (181, 181), true) && !at((462, 462), (181, 181), true), "each axis truncated: 325 + 325, 326 + 326");
    }

    #[test]
    fn a_dashs_step_is_turned_by_the_offset_still_running() {
        assert_eq!(dash_half_step_turned((9000, 9000), (9000, 14000), 250, 0), dash_half_step((9000, 9000), (9000, 14000), 250));
        // (0, 250) by 40: (39, 210), back at 250
        assert_eq!(dash_half_step_turned((9000, 9000), (9000, 14000), 250, 40), ((9045, 9246), false));
        assert_eq!(dash_half_step_turned((9000, 9000), (9000, 14000), 250, -40).0, (8954, 9246));
    }

    #[test]
    fn an_isolated_walk_step_is_the_measured_law() {
        // Knight S = 60 heading straight up the lane: dir (0,256), step (0,60)
        let mut con = Contact::default();
        let m = move_towards((3481, 8556), 3250, 9750, 60, true, &mut con, (0, 0), false, |_, _| false, 36, 64);
        assert_eq!((m.x - 3481, m.y - 8556), (tdiv(tdiv((3250 - 3481) << 8, distance(3481, 8556, 3250, 9750)) * 60, 256), tdiv(tdiv((9750 - 8556) << 8, distance(3481, 8556, 3250, 9750)) * 60, 256)));
        assert!(m.dir.is_some());
    }

    #[test]
    fn the_rotation_turns_the_step_by_atan2_of_the_offset() {
        // offset 190 on a step of (0, 60): ~70.8 degrees, length kept at 60 (to
        // within the integer renormalisation)
        let mut con = Contact { offset: 190, ..Default::default() };
        let m = move_towards((5000, 5000), 5000, 15000, 60, false, &mut con, (0, 256), false, |_, _| false, 36, 64);
        let (sx, sy) = (m.x - 5000, m.y - 5000);
        // 70.84 degrees off the +y axis is a tangent of 2.857, i.e. sx/sy = 2.857.
        // The +-2 degree window is a ratio in [2.58, 3.24], asserted in hundredths.
        assert!(sx > 0 && sy > 0, "the step turned out of the quadrant: {sx},{sy}");
        assert!((258..=324).contains(&(sx * 100 / sy)), "ratio {sx}/{sy}");
        assert!((58..=60).contains(&isqrt(sx * sx + sy * sy)), "length {}", isqrt(sx * sx + sy * sy));
    }

    #[test]
    fn loaded_mass_gives_buildings_their_mass() {
        assert_eq!(loaded_mass(0, 1400), 20, "king tower");
        assert_eq!(loaded_mass(0, 1000), 20, "princess tower / Tombstone / hut");
        assert_eq!(loaded_mass(0, 600), 13, "Cannon");
        assert_eq!(loaded_mass(0, 500), 8, "Tesla");
        assert_eq!(loaded_mass(28, 750), 20, "MegaMonk is clamped");
        assert_eq!(loaded_mass(6, 500), 6, "a Knight keeps its column");
        assert_eq!(loaded_mass(1, 500), 1, "a Skeleton keeps its column");
    }

    #[test]
    fn decay_walks_the_offset_to_zero_by_tens() {
        let mut c = Contact { offset: 200, ..Default::default() };
        decay_offset(&mut c);
        assert_eq!(c.offset, 190);
        c.offset = -10;
        decay_offset(&mut c);
        assert_eq!(c.offset, 0);
        decay_offset(&mut c);
        assert_eq!(c.offset, 0);
    }

    #[test]
    fn the_ladder_speed_is_the_smallest_triangular_cover() {
        // 25n(n+1)/2: 25, 75, 150, 250, 375, 525, 700, 900, ... the live Giant's L
        // sits in (525, 700] -> 175; the 2018 Fireball's 1800 in (1650, 1950] -> 300
        assert_eq!(ladder_speed(1), 25);
        assert_eq!(ladder_speed(25), 25);
        assert_eq!(ladder_speed(26), 50);
        assert_eq!(ladder_speed(525), 150);
        assert_eq!(ladder_speed(526), 175);
        assert_eq!(ladder_speed(700), 175);
        assert_eq!(ladder_speed(701), 200);
        assert_eq!(ladder_speed(1800), 300);
        assert_eq!(ladder_speed(40000), 1425, "n = 57: 25 x 57 x 58 / 2 = 41325 >= 40000 > 39900");
    }

    #[test]
    fn a_push_aims_l_away_along_the_source_line_and_caps_at_max() {
        let p = start_pushback((5000, 5000), (5000, 4000), 600, 40000, None).unwrap();
        assert_eq!(p, PushStart { target: (5000, 5600), speed: 175 });
        let p = start_pushback((5000, 5000), (4000, 5000), 100_000, 40000, None).unwrap();
        assert_eq!(p, PushStart { target: (45000, 5000), speed: ladder_speed(40000) });
        // d == 0: the unit direction given, distance 1, L along it exactly
        assert_eq!(start_pushback((5000, 5000), (5000, 5000), 1800, 40000, Some((-1, 0))).unwrap().target, (3200, 5000));
        assert_eq!(start_pushback((5000, 5000), (5000, 5000), 1800, 40000, None), None);
        assert_eq!(start_pushback((5000, 5000), (4000, 5000), 0, 40000, None), None);
    }

    #[test]
    fn the_ladder_reads_150_down_to_zero_then_one_step_back() {
        // the live Giant: L in (525, 700], v0 175, steps 150 125 100 75 50 25 0 -25
        let start = start_pushback((5000, 5000), (5000, 4400), 600, 40000, None).unwrap();
        let mut pos = (5000, 5000);
        let mut rem = start.speed;
        let mut steps = Vec::new();
        let mut active = true;
        while active {
            let mut con = Contact::default();
            let m = pushback_step(pos, start.target, &mut rem, &mut con, (0, 0), false, |_, _| false, 36, 64);
            steps.push(m.y - pos.1);
            assert!(m.dir.is_none(), "the facing is never touched");
            pos = (m.x, m.y);
            active = rem >= 0;
        }
        assert_eq!(steps, vec![150, 125, 100, 75, 50, 25, 0, -25]);
        assert_eq!(pos, (5000, 5500));
    }

    #[test]
    fn nearest_land_returns_the_clamped_point_off_water_and_the_first_octagonal_minimum_on_it() {
        // a river band on rows 30..=33 of a 36 x 64 grid
        let water = |_c: i32, r: i32| (30..=33).contains(&r);
        assert_eq!(nearest_land(5000, 5000, 36, 64, water), (5000, 5000));
        assert_eq!(nearest_land(100, 100, 36, 64, water), (250, 250), "clamped 250 inside the grid");
        // on the river's upper half: the row above (j = -1 -> yc - 250 lands on row 29 when
        // yc is in the first 250 of row 30)
        let (x, y) = nearest_land(9000, 15100, 36, 64, water);
        assert!(!water(tdiv(x, 500), tdiv(y, 500)));
        assert_eq!((x, y), (8750, 14850), "j = -1, k = 4: offset (-250, -250), the first octagonal minimum");
        // an encoding of the caller's own choosing: the function must read the two
        // masks it is handed and nothing else, so these use values the engine never
        // passes (water 4, blocked 8 | 1)
        assert!(blocked_or_water(9000, 15100, 36, 64, 4, 9, |_, _| 4));
        assert!(blocked_or_water(-1, 100, 36, 64, 4, 9, |_, _| 0));
        assert!(blocked_or_water(100, 100, 36, 64, 4, 9, |_, _| 8), "a bit of the blocked mask counts");
        assert!(!blocked_or_water(100, 100, 36, 64, 4, 9, |_, _| 2));
        // in the engine's encoding (arena.json WATER 32, NO_DEPLOY 16, no blocked mask):
        // a NO_DEPLOY cell is not "blocked" for the teleport
        assert!(blocked_or_water(100, 100, 36, 64, 32, 0, |_, _| 32));
        assert!(!blocked_or_water(100, 100, 36, 64, 32, 0, |_, _| 16));
        assert_eq!(octagonal_len(3, 4), 4 + ((3 * 53) >> 7));
        assert_eq!(octagonal_len(-1000, 0), 1000);
    }
}
