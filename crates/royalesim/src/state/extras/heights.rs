//! HOW HIGH A UNIT, A SHOT AND A FLYING SPELL STAND (`z` and `vz` of `Battle.state_json(extra=True)`, state/extras.rs), in
//! native units (1000 a tile), 0 on the ground. The battle is played on the ground plane: it keeps no height, and NO RULE
//! READS ONE OF THESE. Each is worked out from what the battle keeps anyway, by the client's own law for it, and compared
//! with recorded battles' heights tick by tick.
//!
//! `vz` is what `z` gains over the next tick by the same law.
//!
//! WHERE THE VALUE IS NOT THE CLIENT'S OWN:
//!   - a shot keeps no point it was fired from, so its time in flight is counted in its steps: its height is one step of its
//!     arc off now and then (95 in 100 readings within 50, 98 in 100 within 350 of the client's);
//!   - a shot a Deflect sent back is taken to leave the ground, though it leaves the height it was caught at;
//!   - a unit that lands (a leap, a falling Royal Hog, a unit a ball lets into it) is on the ground on its landing tick,
//!     where the client keeps its last height one tick more;
//!   - a flier a net lets go is at its height again at once, where the client takes four ticks to climb back;
//!   - a knock's last step, which the client takes below the ground, stops at it;
//!   - a unit a Barbarian King pulls keeps its own height: how it rises is not known;
//!   - a death's bomb, a deploy's or a landing's blow and a Phoenix's fireball, which stand where they land, read 0.
use super::*;
use crate::fixed::SUBTILE_PER_MILLITILE as K;

/// WHAT THE CLIENT'S ROWS SAY OF A FLIGHT'S HEIGHT (py.rs `ReadNames::shot_flight`, `spell_flight`), native units; all 0 on
/// a card table without the columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlightRow {
    /// ProjectileStartZ: how far above its firer's own height a shot leaves.
    pub start: i64,
    /// ConstantHeight: the height it starts at and aims at in place of its firer's; 0 for none.
    pub constant: i64,
    /// What a flight aims at that lets a rolling or a straight one go: half the height of that one's body.
    pub aim: i64,
    /// Gravity.
    pub gravity: i64,
}

/// The JumpHeight of every unit whose dash runs a fixed time (DashConstantTime: the Mega Knight and his evolution).
const TIMED_DASH_HEIGHT: i64 = 3000;
/// MegaKnight_EV1_uppercut_send_flying's Height and Duration.
const UPPERCUT_HEIGHT: i64 = 8000;
const UPPERCUT_MS: i64 = 900;
/// GiantHero_Slap_Knockback's Height (its Duration is the slap's flight time).
const SLAP_HEIGHT: i64 = 9000;
/// A spell a King Tower casts leaves from this many times his CollisionRadius; a thrown one (a Log, a Barbarian Barrel)
/// from THROWN_RADII times.
const CAST_RADII: i64 = 3;
const THROWN_RADII: i64 = 5;
/// A Goblin Machine's rocket: goblin_machine_rocket's ProjectileStartZ and GoblinMachineRocketProjectile's Gravity.
const ROCKET_START_Z: i64 = 5000;
const ROCKET_GRAVITY: i64 = 44;
/// ChefTower_pancake_projectile's Gravity.
const PANCAKE_GRAVITY: i64 = 125;
/// An Evo Cannon's bombs: how high each drops from (BombZOffset) by its area's fall (LifeDuration, ms), and the steps it
/// takes (the projectile's Speed).
const BOMB_DROP_Z: i64 = 80_000;
const BOMB_DROP_Z_1200: i64 = 70_000;
const BOMB_FALL: i64 = 3076;
/// A Hero Balloon's trooper leaves this far above the hero (StartPositionZOffset).
const TROOPER_START_Z: i64 = 1000;
/// An Evo Furnace's spirit: its StartPositionZOffset, its projectile's Gravity and the whole ticks of its flight.
const SPIRIT_START_Z: i64 = 6000;
const SPIRIT_GRAVITY: i64 = 450;
const SPIRIT_TICKS: i64 = 9;

/// The height `t` of `total` whole ticks into a flight from height `z0` to height `za` under Gravity `g`: combat.rs
/// `arc_height` with an aim above the ground.
fn arc(z0: i64, za: i64, g: i64, t: i64, total: i64) -> i64 {
    let total = total.max(1);
    (t - total) * t * (g * -500 / 1000) + (za - z0) * t / total + z0
}

// Ported from crforge core/src/main/java/org/crforge/core/pathfinding/move/RouteFollower.java @ f0659dafabfb9d2a4a8d3b22a9d14de306f5e4de (https://github.com/voonhous/crforge), adapted
// (RouteFollower.jumpVisit, RouteFollower.dashVisit; Apache-2.0, see THIRD_PARTY_NOTICES.md)
/// A RIVER LEAP: the height its step leaves a unit at, `done` whole steps before its landing point of `steps` in all, with
/// JumpHeight `height`. 0 within a step of the point.
fn leap(done: i64, steps: i64, height: i64) -> i64 {
    if done <= 1 {
        return 0;
    }
    let p = (done.min(steps - done) * 2).clamp(0, 32);
    ((p - ((p * p) >> 6)) * height) >> 4
}

/// A TIMED DASH `ms` into its `whole` ms: up to two thirds of its height in the first quarter, to the top at half time, and
/// down the same way.
fn timed_dash(ms: i64, whole: i64, height: i64) -> i64 {
    let (quarter, half, last) = ((whole / 4).max(1), whole / 2, whole * 3 / 4);
    let low = height * 2 / 3;
    if ms < quarter {
        ms * low / quarter
    } else if ms < half {
        (ms - quarter) * (height - low) / (half - quarter).max(1) + low
    } else if ms < last {
        (ms - half) * (low - height) / (last - half).max(1) + height
    } else if ms < whole {
        (last - ms) * low / (whole - last).max(1) + low
    } else {
        0
    }
}

// Ported from crforge core/src/main/java/org/crforge/core/battle/unit/KnockbackRun.java @ f0659dafabfb9d2a4a8d3b22a9d14de306f5e4de (https://github.com/voonhous/crforge), adapted
// (KnockbackRun.arc; Apache-2.0, see THIRD_PARTY_NOTICES.md)
/// A KNOCK INTO THE AIR (an uppercut, a slap) after `n` updates of its `ms`, with the row's Height `top`; None before its
/// first update and past its last.
fn knock(top: i64, ms: i64, dt: i64, n: i64) -> Option<i64> {
    if n < 1 || n > ms / dt + 1 {
        return None;
    }
    let half = (ms / 2).max(1);
    let share = top / (half / dt).max(1);
    Some(
        (0..n)
            .map(|k| {
                let left = ms - k * dt;
                if half >= left {
                    ((half - left) * 100 / half * 2 + 10) * share / -100
                } else {
                    (190 - (ms - left) * 100 / half * 2) * share / 100
                }
            })
            .sum(),
    )
}

fn native(a: Vec2, b: Vec2) -> i64 {
    let (dx, dy) = (i64::from((a.x - b.x) / K), i64::from((a.y - b.y) / K));
    isqrt(dx * dx + dy * dy)
}

impl BattleState {
    /// A unit's `z` and `vz`.
    pub(super) fn unit_heights(&self, i: usize) -> (i64, i64) {
        let z = self.unit_height(i, 0);
        (z, self.unit_height(i, 1) - z)
    }

    /// The height of the unit in slot `i` after the last tick that ran (`ahead` 0) or after the next one (1).
    fn unit_height(&self, i: usize, ahead: u32) -> i64 {
        let (e, cards, id, dt) = (&self.ents, &self.cfg.cards, self.ents.id_of(i), i64::from(self.dt()));
        let card = cards.get(e.card[i]);
        let now = i64::from(self.tick) - 1 + i64::from(ahead);
        // PLANT (tests/export_extras.rs) heights_of_rows_alone: a unit stands at its row's height whatever carries it.
        let own = if e.flying[i] { i64::from(card.flying_height) } else { 0 };
        if cfg!(clash_plant = "heights_of_rows_alone") {
            return own;
        }
        // a Hero Wizard's lift: up over its transition from the second tick after the press, down over the same
        if let Some(l) = self.lifts.iter().find(|l| l.id == id) {
            if let Some(AbilityEffect::GroundToAir { unit, transition_ms, total_ms, .. }) = self.effect_of(l.ground) {
                let (top, t, n) = (i64::from(cards.get(*unit).flying_height), (i64::from(*transition_ms) / dt).max(1), now - i64::from(l.fired));
                return top * ((n - 1).clamp(0, t) - (n - i64::from(*total_ms) / dt + 2).clamp(0, t)) / t;
            }
        }
        // a falling Royal Hog
        if let Some((f, land)) = self.falls.iter().find(|f| f.id == id).and_then(|f| f.land_at.map(|l| (f, i64::from(l)))) {
            if let Some(d) = cards.get(f.card).evo.as_ref().and_then(|v| v.fall.as_ref()) {
                let grounded = land + i64::from(self.cfg.calib.fall_grounding == FallGrounding::Client15535LateKeptWalk);
                let steps = (i64::from(d.transition_ms) / dt).max(1);
                let left = if now >= grounded { 0 } else { (grounded + 1 - now).clamp(0, steps) };
                return i64::from(cards.get(f.card).flying_height) * left / steps;
            }
        }
        // thrown: an uppercut, a slap
        let uppercut = self.evo.uppercuts.iter().find(|r| r.id == id).and_then(|r| knock(UPPERCUT_HEIGHT, UPPERCUT_MS, dt, now - i64::from(r.mark) - 2));
        let slap = self.slaps.runs.iter().find(|r| r.phase == 2 && r.target == Some(id)).and_then(|r| {
            let Some(AbilityEffect::Slap(d)) = self.effect_of(e.card[r.id.index as usize]) else { return None };
            knock(SLAP_HEIGHT, i64::from(d.flight_ms), dt, now - i64::from(r.mark) - 1)
        });
        if let Some(z) = uppercut.or(slap) {
            return z.max(own);
        }
        // in an Evo Goblin Cage or an Evo Giant Snowball's ball: on the ground
        if own > 0 && (!self.evo.cages.is_empty() || self.spells.iter().any(|s| matches!(s.motion, SpellMotion::CaptureRoll { .. }))) {
            let (_, state, left) = self.held_read(id);
            if state == 3 && !(ahead > 0 && left == 1) {
                return 0;
            }
        }
        // a flier the Vines or a net pulled down: down over the catch's transition, then on the ground a tick before it is a
        // ground unit (card.rs `GroundDef::onset_ms`)
        let held = i64::from(e.grounded_ms[i]) - i64::from(ahead) * dt;
        if own > 0 && held > 0 {
            let t = self.catch_transition_ms(i);
            let down = (i64::from(e.ground_onset_ms[i]) - (1 + i64::from(ahead)) * dt).clamp(0, t);
            return own * down / t;
        }
        // a timed dash and a river leap show each step's height a tick after it
        let stood = i64::from(self.read_tags.of(i, id.generation).1) + i64::from(ahead);
        if e.dash_state.get(i) == Some(&DashState::Dashing) {
            if let Some(whole) = card.dash.as_ref().and_then(|d| d.constant_time_ms) {
                return own + timed_dash((stood - 1).max(0) * dt, i64::from(whole), TIMED_DASH_HEIGHT);
            }
        }
        if let (true, Some(jump), Some(node)) = (e.jumping[i], card.jump, e.route[i].last()) {
            let step = i64::from(jump.speed).max(1);
            let left = native(e.pos[i], *node);
            let whole = left + (stood - i64::from(ahead) - 1).max(0) * step;
            // the step before the one that ends the tick read; the leap is over on the tick whose step lands it
            let lands = ahead > 0 && (left - step).max(0) / step <= 1;
            if stood < 3 || lands {
                return own;
            }
            return own + leap((left + (1 - i64::from(ahead)) * step) / step, whole / step, i64::from(jump.height_raw));
        }
        own
    }

    /// The TransitionDuration, ms, of the catch that holds the flier in slot `i` down: an Evo Hunter's net where his snare is
    /// on it, else the Vines' one tick.
    fn catch_transition_ms(&self, i: usize) -> i64 {
        let dt = i64::from(self.dt());
        let net = self.cfg.cards.cards.iter().filter_map(|c| c.evo.as_ref().and_then(|v| v.net)).find(|n| self.ents.buff_slots(i).iter().any(|b| b.id == n.snare.buff + 1 && b.ms > 0));
        net.map_or(dt, |n| i64::from(n.ground.transition_ms).max(dt))
    }

    /// The height a shot flies at for unit `id`: its own, its row's once it is gone, the ground once its slot is another's.
    fn aimed_height(&self, id: EntityId) -> i64 {
        let i = id.index as usize;
        if self.ents.is_alive(id) {
            self.unit_height(i, 0)
        } else if self.ents.holds(id) {
            i64::from(self.cfg.cards.get(self.ents.card[i]).flying_height)
        } else {
            0
        }
    }

    /// Shot `p`'s `z` and `vz`, its row's columns `f`.
    pub(super) fn shot_heights(&self, p: &Projectile, f: &FlightRow) -> (i64, i64) {
        let firer = p.firer_card.filter(|c| (*c as usize) < self.cfg.cards.cards.len()).map(|c| self.cfg.cards.get(c));
        let own = firer.map_or(0, |c| i64::from(c.flying_height));
        let rocket = p.fixed && p.tag.other_row && p.straight.is_none() && p.firer.is_some_and(|id| self.evo.rockets.iter().any(|r| r.id == id));
        let hop = p.tag.parent_uid.is_some() && p.chain.is_some();
        let start = if f.constant > 0 {
            f.constant
        } else if p.pancake {
            0
        } else if rocket {
            ROCKET_START_Z
        } else if hop {
            // a chain goes on from the unit it last hit
            p.chain.as_ref().and_then(|c| c.hit.iter().rev().find(|h| **h != p.target)).map_or(0, |h| self.aimed_height(*h))
        } else if p.deflected || p.tag.parent_uid.is_some() {
            0
        } else {
            f.start + own
        };
        let gravity = if rocket {
            ROCKET_GRAVITY
        } else if p.pancake {
            PANCAKE_GRAVITY
        } else {
            f.gravity
        };
        let aim = if p.straight.is_some() {
            start
        } else if p.carrier.is_some() {
            f.aim
        } else if p.fixed {
            f.constant
        } else {
            self.aimed_height(p.target)
        };
        let waits = p.chain.as_ref().is_some_and(|c| c.wait > 0) || p.straight.as_ref().is_some_and(|s| s.hold > 0);
        if waits || p.straight.as_ref().is_some_and(|s| s.period > 0) {
            return (start, 0);
        }
        // whole ticks of flight, as the client counts them: the distance from the start over its speed, each step off the
        // axes a little short of its speed
        let speed = i64::from(p.speed / K).max(1);
        let (k, left) = (i64::from(p.tag.flown), native(p.aim, p.pos));
        let along = p.pos.x == p.aim.x || p.pos.y == p.aim.y;
        let (t, total) = if along || k == 0 { (k, k + left / speed) } else { (k - 1, k - 1 + ((left - k / 2).max(0) + speed) / speed) };
        let z = arc(start, aim, gravity, t, total);
        let lands = p.straight.is_none() && left <= speed;
        (z, if lands { aim } else { arc(start, aim, gravity, t + 1, total) } - z)
    }

    /// Spell object `s`'s `z` and `vz`, and each of its arrows' where it is a volley, its row's columns `f`.
    pub(super) fn spell_heights(&self, s: &Spell, f: &FlightRow) -> ((i64, i64), Vec<(i64, i64)>) {
        let (cards, dt) = (&self.cfg.cards, i64::from(self.dt()));
        let def = cards.get(s.card);
        let shape = spell::shape_of(def).and_then(|d| spell::shape_at(&d.shape, s.depth));
        let king = cards.index(crate::card::KING_TOWER).map_or(0, |k| i64::from(cards.get(k).collision_radius / K));
        let launch = self.cfg.arena.king_tower_pos(s.team);
        let speed = i64::from(match shape {
            Some(SpellShape::Projectile { speed, .. }) => *speed,
            Some(SpellShape::CaptureRoll(d)) => d.flight_speed,
            _ => 1,
        })
        .max(1);
        // a flight from `from` at `pos` to `aim`: whole ticks over the ground at its speed
        let flight = |from: Vec2, pos: Vec2, aim: Vec2| -> (i64, i64) {
            let (t, total, left) = (native(pos, from) / speed, native(aim, from) / speed, native(aim, pos));
            let z = arc(CAST_RADII * king, 0, f.gravity, t, total);
            (z, if left <= speed { 0 } else { arc(CAST_RADII * king, 0, f.gravity, t + 1, total) } - z)
        };
        let cast = s.depth == 0 && (def.kind == CardKind::Spell || cards.cards.iter().any(|c| c.evo.as_ref().and_then(|v| v.mirror) == Some(s.card)));
        let barrage = def.evo.as_ref().and_then(|v| v.barrage.as_ref());
        let z = match &s.motion {
            SpellMotion::Flight { delay_ms, .. } if cast && *delay_ms > 0 => (CAST_RADII * king, 0),
            SpellMotion::Flight { pos, aim, .. } if cast => flight(launch, *pos, *aim),
            // an Evo Cannon's bomb: it falls by its speed, its wait above before that at the height it drops from
            SpellMotion::Flight { pos, delay_ms, .. } if barrage.is_some() => {
                let bomb = barrage.and_then(|b| b.bombs.iter().find(|b| b.x == pos.x && b.fall_ms() == 1200));
                let drop = if bomb.is_some() { BOMB_DROP_Z_1200 } else { BOMB_DROP_Z };
                let at = |n: i64| (drop - BOMB_FALL * (drop / BOMB_FALL + 1 - n).max(0)).max(0);
                let n = up(i64::from(*delay_ms), dt) + 1;
                let z = at(n);
                (z, if n <= 1 { -z } else { at(n - 1) - z })
            }
            // a thrown spell comes straight at its point from its least distance behind it
            SpellMotion::Airborne { pos, aim, .. } => match shape {
                Some(SpellShape::Rolling { airborne_speed, airborne_min_distance, .. }) => {
                    let (speed, whole, left) = (i64::from(*airborne_speed).max(1), i64::from(airborne_min_distance / K), native(*aim, *pos));
                    let (t, total) = ((whole - left).max(0) / speed, whole / speed);
                    let z = arc(THROWN_RADII * king, f.aim, f.gravity, t, total);
                    (z, if left <= speed { f.aim } else { arc(THROWN_RADII * king, f.aim, f.gravity, t + 1, total) } - z)
                }
                _ => (0, 0),
            },
            SpellMotion::Rolling { .. } => (f.aim, 0),
            _ => (0, 0),
        };
        let SpellMotion::Volley { tap, delay_ms, arrows, .. } = &s.motion else { return (z, Vec::new()) };
        // an arrow leaves a quarter of its offset from the point beside the King Tower's centre
        let each: Vec<(i64, i64)> = arrows
            .iter()
            .map(|a| {
                let from = Vec2::new(launch.x + (((a.aim.x - tap.x) / K) >> 2) * K, launch.y + (((a.aim.y - tap.y) / K) >> 2) * K);
                if *delay_ms > 0 { (CAST_RADII * king, 0) } else { flight(from, a.pos, a.aim) }
            })
            .collect();
        (each.first().copied().unwrap_or((0, 0)), each)
    }

    /// The `z` and `vz` of a Hero Balloon's trooper: straight down at its target from over the hero as it covers the ground.
    pub(super) fn trooper_heights(&self, r: &ThrowRun, speeds: &[i32], at: Vec2, aim: Vec2) -> (i64, i64) {
        let top = i64::from(self.cfg.cards.get(r.card).flying_height) + TROOPER_START_Z;
        if !r.flying {
            return (top, 0);
        }
        let speed = |n: u32| i64::from(speeds.get((n / THROW_SPEED_BLOCK_TICKS) as usize).or(speeds.last()).copied().unwrap_or(1));
        let gone: i64 = (0..r.moves).map(speed).sum();
        let left = native(aim, at);
        let z = |left: i64| top * left / (gone + native(aim, at)).max(1);
        (z(left), z((left - speed(r.moves)).max(0)) - z(left))
    }

    /// The `z` and `vz` of an Evo Furnace's spirit `left` ticks before it lands.
    pub(super) fn spirit_heights(&self, left: i64) -> (i64, i64) {
        let at = |left: i64| if left <= 0 { 0 } else { arc(SPIRIT_START_Z, 0, SPIRIT_GRAVITY, (SPIRIT_TICKS - left).max(0), SPIRIT_TICKS) };
        (at(left), at(left - 1) - at(left))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recorded Hog Rider's leap, a Mega Knight's dash, an uppercut and a slap (client 16.635), the height of every tick.
    #[test]
    fn the_laws_give_the_recorded_heights() {
        let dash: Vec<i64> = (0..=16).map(|k| timed_dash(k * 50, 800, 3000)).collect();
        assert_eq!(dash, [0, 500, 1000, 1500, 2000, 2250, 2500, 2750, 3000, 2750, 2500, 2250, 2000, 1500, 1000, 500, 0]);
        let thrown: Vec<i64> = (1..=19).map(|n| knock(8000, 900, 50, n).unwrap()).collect();
        assert_eq!(thrown, [1687, 3178, 4474, 5575, 6480, 7190, 7705, 8024, 8148, 8060, 7776, 7297, 6623, 5753, 4688, 3428, 1972, 321, -1543]);
        assert_eq!((knock(8000, 900, 50, 0), knock(8000, 900, 50, 20)), (None, None));
        let slapped: Vec<i64> = (1..=30).map(|n| knock(9000, 1500, 50, n).unwrap()).collect();
        assert_eq!(
            slapped,
            [
                1140, 2208, 3192, 4092, 4920, 5664, 6324, 6912, 7416, 7836, 8184, 8448, 8628, 8736, 8760, 8700, 8568, 8352, 8052, 7680, 7224, 6684, 6072, 5376, 4596, 3744, 2808, 1788, 696, -480
            ]
        );
        // the Hog's: 2450 from his landing node, 160 a step
        let hog: Vec<i64> = (1..14).map(|k| leap((2450 - k * 160) / 160, 2450 / 160, 4000)).collect();
        assert_eq!(hog, [500, 1000, 1500, 1750, 2250, 2500, 2750, 2750, 2500, 2250, 1750, 1500, 1000]);
    }
}
