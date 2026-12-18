//! HOW HIGH A UNIT, A SHOT AND A FLYING SPELL STAND (`z` and `vz` of `Battle.state_json(extra=True)`, state/extras.rs), in
//! native units (1000 a tile), 0 on the ground. The battle is played on the ground plane, and NO RULE READS ONE OF THESE.
//! Each is worked out by the law the game's rows and a second engine of the game give for it.
//!
//! WHAT EACH HAS BEEN HELD AGAINST. THE CLIENT'S OWN HEIGHTS (17.456): shots and spells in flight, in 45 battles run on the client
//! itself; of units a river leap, a Mega Knight's dash, a Barbarian King's pull and a net's way down and up, tick by tick; and, read
//! off the shots that flew at such units, a Royal Hog's fall, the Vines' hold and a Bandit's dash (0 throughout). A SECOND ENGINE
//! ALONE, which replays recorded 16.635 battles exactly in position and hitpoints: a throw (an uppercut, a slap), a Hero Wizard's
//! lift and the heights below the ground.
//!
//! `vz` is what `z` gains over the next tick by the same law. `z` goes below 0 for the last steps of a knocked ground unit.
//!
//! WHAT IS KEPT FOR IT, and for it alone (in no state hash, saved as optional fields): where a shot was launched and how high
//! its firer stood (combat.rs `ShotShown`), the same of a thrown trooper (state.rs `ThrowShown`), and the height a unit shows while it is off its own (state.rs `UnitShown`): the
//! height of a step shows one tick after the step. A battle loaded from a save made before RoyaleSim 0.1.73 has
//! neither for what was under way: a unit shows its own height until a tick has run, and a shot's time in flight is counted
//! in its steps until it is gone.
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
    /// The card table carries no such columns: the height is not available.
    pub absent: bool,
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
/// ChefTower_pancake_projectile's Gravity; it leaves from the ground.
const PANCAKE_GRAVITY: i64 = 125;
/// An Evo Hunter's net: the height it is thrown from and Hunter_EV1_bear_trap_projectile's Gravity.
const NET_START_Z: i64 = 1000;
const NET_GRAVITY: i64 = 20;
/// A troop card's deploy projectile comes down from CAST_RADII over this many CollisionRadii of the King Tower.
const DEPLOY_FALL_RADII: i64 = 5;
/// An Evo Cannon's bombs: how high each drops from (BombZOffset) by its area's fall (LifeDuration, ms). Each falls that far
/// in its fall's ticks, whole units a tick.
const BOMB_DROP_Z: i64 = 80_000;
const BOMB_DROP_Z_1200: i64 = 70_000;
/// A Lightning's bolt stands this high for the one tick it takes to land.
const BOLT_START_Z: i64 = 10;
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
        let shown = self.shown_of(self.ents.id_of(i));
        let z = shown.map_or_else(|| self.own_height(i), |s| i64::from(s.z));
        (z, self.next_height(i, shown) - z)
    }

    fn shown_of(&self, id: EntityId) -> Option<&UnitShown> {
        self.read_tags.shown.iter().find(|s| s.id == id)
    }

    /// Its height with nothing acting on it: a flier's FlyingHeight, else the ground.
    fn own_height(&self, i: usize) -> i64 {
        if self.ents.flying[i] { i64::from(self.cfg.cards.get(self.ents.card[i]).flying_height) } else { 0 }
    }

    /// The length of the timed dash the unit in slot `i` is on, ms.
    fn timed_dash_ms(&self, i: usize) -> Option<i64> {
        (self.ents.dash_state.get(i) == Some(&DashState::Dashing)).then(|| self.cfg.cards.get(self.ents.card[i]).dash.as_ref()?.constant_time_ms.map(i64::from)).flatten()
    }

    /// The distance left on the river leap of the unit in slot `i`, native units.
    fn leap_left(&self, i: usize) -> Option<i64> {
        if !self.ents.jumping[i] {
            return None;
        }
        self.ents.route[i].last().map(|node| native(self.ents.pos[i], *node))
    }

    /// The whole distance of that leap: as it started, or as far as a push has put the unit since.
    fn leap_whole(&self, i: usize, left: i64, shown: Option<&UnitShown>) -> i64 {
        let start = shown.map_or(0, |s| i64::from(s.leap));
        if start > 0 && self.ents.push_active[i] { start.max(left) } else { start }
    }

    /// A TICK'S START: the height every unit will show after it, for those that are off their own height or may be
    /// (`ReadTags::shown`).
    pub(in crate::state) fn note_heights(&mut self) {
        let old = std::mem::take(&mut self.read_tags.shown);
        let runs = !self.lifts.is_empty() || !self.falls.is_empty() || !self.evo.uppercuts.is_empty() || !self.slaps.runs.is_empty() || !self.warps.pulls.is_empty();
        let holds = !self.evo.cages.is_empty() || self.spells.iter().any(|s| matches!(s.motion, SpellMotion::CaptureRoll { .. }));
        let mut shown = Vec::new();
        for i in 0..self.ents.capacity() {
            let e = &self.ents;
            if !e.alive[i] {
                continue;
            }
            let id = e.id_of(i);
            let off = e.jumping[i]
                || (e.flying[i] && (e.grounded_ms[i] > 0 || holds && self.held_read(id).1 == HELD_INSIDE))
                || self.timed_dash_ms(i).is_some()
                || runs && self.carried(id);
            let before = old.iter().find(|s| s.id == id);
            if !off && before.is_none() {
                continue;
            }
            let own = self.own_height(i);
            let mut s = before.copied().unwrap_or(UnitShown { id, z: own as i32, leap: 0, climbs: false });
            s.leap = match (self.leap_left(i), self.cfg.cards.get(self.ents.card[i]).jump) {
                (Some(left), _) if s.leap > 0 => self.leap_whole(i, left, Some(&s)) as i32,
                // it took off last tick; on a battle loaded from an older save it may have been on its way for longer
                (Some(left), Some(jump)) => left as i32 + (i32::from(self.read_tags.of(i, id.generation).1) - 1).max(0) * jump.speed,
                _ => 0,
            };
            let z = self.next_height(i, Some(&s));
            // a net's last tick: from the next on it climbs
            let let_go = own > 0 && e.grounded_ms[i] > 0 && e.grounded_ms[i] <= self.dt() && self.catch_transition_ms(i) > i64::from(self.dt());
            s.climbs = (let_go || s.climbs) && z < own;
            s.z = z as i32;
            if off || z != own {
                shown.push(s);
            }
        }
        self.read_tags.shown = shown;
    }

    /// Is unit `id` on one of the runs that lift, throw or drop it?
    fn carried(&self, id: EntityId) -> bool {
        self.lifts.iter().any(|l| l.id == id)
            || self.falls.iter().any(|f| f.id == id && f.land_at.is_some())
            || self.evo.uppercuts.iter().any(|r| r.id == id)
            || self.slaps.runs.iter().any(|r| r.phase == 2 && r.target == Some(id))
            || self.warps.pulls.iter().any(|r| r.victims.iter().any(|v| v.id == id))
    }

    /// The height the unit in slot `i` shows after the next tick, `shown` what is kept of it.
    fn next_height(&self, i: usize, shown: Option<&UnitShown>) -> i64 {
        let (e, cards, id, dt) = (&self.ents, &self.cfg.cards, self.ents.id_of(i), i64::from(self.dt()));
        let card = cards.get(e.card[i]);
        let next = i64::from(self.tick);
        let own = self.own_height(i);
        // PLANT (tests/export_extras.rs) heights_of_rows_alone: a unit stands at its row's height whatever carries it.
        if cfg!(clash_plant = "heights_of_rows_alone") {
            return own;
        }
        // a Hero Wizard's lift: up over its transition from the second tick after the press, down over the same
        if let Some(l) = self.lifts.iter().find(|l| l.id == id) {
            if let Some(AbilityEffect::GroundToAir { unit, transition_ms, total_ms, .. }) = self.effect_of(l.ground) {
                let (top, t, n) = (i64::from(cards.get(*unit).flying_height), (i64::from(*transition_ms) / dt).max(1), next - i64::from(l.fired));
                return top * ((n - 1).clamp(0, t) - (n - i64::from(*total_ms) / dt + 2).clamp(0, t)) / t;
            }
        }
        // a falling Royal Hog: down by its transition, on the ground on the tick after its row's last in the air. Measured on
        // client 17.456 off the shots at falling hogs: 79 readings of 15 hogs, 400 lower on each than a tick earlier in the fall.
        if let Some((f, land)) = self.falls.iter().find(|f| f.id == id).and_then(|f| f.land_at.map(|l| (f, i64::from(l)))) {
            if let Some(d) = cards.get(f.card).evo.as_ref().and_then(|v| v.fall.as_ref()) {
                let steps = (i64::from(d.transition_ms) / dt).max(1);
                return i64::from(cards.get(f.card).flying_height) * (land + 1 - next).clamp(0, steps) / steps;
            }
        }
        // pulled by a Barbarian King: half a sine over its own height, held to the cap in all, none yet on the first of the
        // pull's steps. Measured on client 17.456: 135 readings of nine units, every one of the pull's ticks.
        // PLANT (tests/barbarian_king_pull.rs) arc_pull_height_flat: a pulled unit keeps its own height, as before.
        if let Some(r) = self.warps.pulls.iter().find(|r| r.victims.iter().any(|v| v.id == id) && !cfg!(clash_plant = "arc_pull_height_flat")) {
            if let Some(AbilityEffect::ArcPull(d)) = self.effect_of(r.card) {
                let (_, _, first, last) = self.pull_times(d, r.made);
                let (k, n) = (next - i64::from(first), i64::from(last) - i64::from(first) + 1);
                if (0..=n).contains(&k) {
                    let up = i64::from(d.peak) * i64::from(crate::formation::sin1024((180 * k / n) as i32)) / 1024;
                    return (own + up).min(i64::from(d.peak_cap));
                }
            }
        }
        // thrown, an uppercut or a slap: over the ground or its own height, whichever is higher, and under it on the last steps
        let uppercut = self.evo.uppercuts.iter().find(|r| r.id == id).and_then(|r| knock(UPPERCUT_HEIGHT, UPPERCUT_MS, dt, next - i64::from(r.mark) - 2));
        let slap = self.slaps.runs.iter().find(|r| r.phase == 2 && r.target == Some(id)).and_then(|r| {
            let Some(AbilityEffect::Slap(d)) = self.effect_of(e.card[r.id.index as usize]) else { return None };
            knock(SLAP_HEIGHT, i64::from(d.flight_ms), dt, next - i64::from(r.mark) - 1)
        });
        if let Some(z) = uppercut.or(slap) {
            return if z < 0 { own + z } else { z.max(own) };
        }
        if own > 0 {
            // in an Evo Goblin Cage or an Evo Giant Snowball's ball: on the ground
            let holds = !self.evo.cages.is_empty() || self.spells.iter().any(|s| matches!(s.motion, SpellMotion::CaptureRoll { .. }));
            if holds && self.held_read(id).1 == HELD_INSIDE {
                return 0;
            }
            // a flier the Vines or a net pulled down: down over the catch's transition, on the ground as it becomes a ground
            // unit (card.rs `GroundDef::onset_ms`), there to the window's last tick, and up again after it: over a net's
            // transition, at once from the Vines. Measured on client 17.456 on a netted Lava Hound (one scene, its own height and
            // the shots at it): 3000, 2000, 1000, 0, and after the window's last tick 1000, 2000, 3000, 4000.
            if e.grounded_ms[i] > 0 {
                let t = self.catch_transition_ms(i);
                return own * (i64::from(e.ground_onset_ms[i]) - dt).clamp(0, t) / t;
            }
            if let Some(s) = shown.filter(|s| s.climbs) {
                return (i64::from(s.z) + own * dt / self.net_transition_ms()).min(own);
            }
        }
        // the tick ends it has stood through in the dash or the leap it is on
        let stood = i64::from(self.read_tags.of(i, id.generation).1);
        if let Some(whole) = self.timed_dash_ms(i) {
            return own + timed_dash(stood * dt, whole, TIMED_DASH_HEIGHT);
        }
        if let (Some(left), Some(jump)) = (self.leap_left(i), card.jump) {
            // the height of the step it took this tick: none on the tick it took off
            let step = i64::from(jump.speed).max(1);
            if stood < 2 {
                return own;
            }
            let whole = self.leap_whole(i, left, shown);
            let whole = if whole > 0 { whole } else { left + (stood - 1) * step };
            return own + leap(left / step, whole / step, i64::from(jump.height_raw));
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

    /// The TransitionDuration, ms, of an Evo Hunter's net.
    fn net_transition_ms(&self) -> i64 {
        let net = self.cfg.cards.cards.iter().find_map(|c| c.evo.as_ref().and_then(|v| v.net));
        net.map_or(1, |n| i64::from(n.ground.transition_ms)).max(i64::from(self.dt()))
    }

    /// The FlyingHeight of CardDb card `card`'s row, which a landed Royal Hog's row keeps.
    fn row_height(&self, card: u16) -> i64 {
        let flier = self.cfg.cards.cards.iter().find(|c| c.evo.as_ref().and_then(|v| v.fall.as_ref()).is_some_and(|f| f.grounded.unit == card));
        i64::from(flier.unwrap_or(self.cfg.cards.get(card)).flying_height)
    }

    /// WHERE THE SHOTS MADE SINCE THE LAST CALL WERE LAUNCHED (`ShotShown`), before any of them moves: at the head of the
    /// Projectile phase and where a tick ends. `up` is how high its firer stands, or for a chain's hop the unit it leaves.
    pub(in crate::state) fn note_launches(&mut self) {
        for k in 0..self.projectiles.len() {
            let p = &self.projectiles[k];
            if p.tag.uid != 0 || p.tag.shown.is_some() {
                continue;
            }
            let by = if p.tag.parent_uid.is_some() { p.chain.as_ref().and_then(|c| c.hit.iter().rev().find(|h| **h != p.target)).copied() } else { p.firer };
            let up = by.filter(|b| self.ents.holds(*b)).map_or(0, |b| self.stands(b));
            let shown = combat::ShotShown { from: p.pos, up: up as i32, aimed: None, caught: None };
            self.projectiles[k].tag.shown = Some(shown);
        }
        self.note_aims();
        // a trooper on the tick it leaves its hero
        if !self.throws.is_empty() || !self.read_tags.throws_shown.is_empty() {
            let mut kept = std::mem::take(&mut self.read_tags.throws_shown);
            kept.retain(|t| self.throws.iter().any(|r| r.flying && r.hero == t.hero));
            for r in self.throws.iter().filter(|r| r.flying && r.moves == 0) {
                if !kept.iter().any(|t| t.hero == r.hero) {
                    let up = if self.ents.holds(r.hero) { self.stands(r.hero) } else { i64::from(self.cfg.cards.get(r.card).flying_height) };
                    kept.push(ThrowShown { hero: r.hero, from: r.pos, up: up as i32 });
                }
            }
            self.read_tags.throws_shown = kept;
        }
    }

    /// THE HEIGHT EACH SHOT WAS LAST AIMED AT (`ShotShown::aimed`): its target's, while that lives. Measured on client 17.456:
    /// the three shots in flight at a target that died off its row's height flew on to the height it had, not to its row's.
    pub(in crate::state) fn note_aims(&mut self) {
        for k in 0..self.projectiles.len() {
            let t = self.projectiles[k].target;
            if self.projectiles[k].tag.shown.is_some() && self.ents.is_alive(t) {
                let at = self.stands(t) as i32;
                if let Some(s) = self.projectiles[k].tag.shown.as_mut() {
                    s.aimed = Some(at);
                }
            }
        }
    }

    /// The height unit `id` shows now, dead or alive, while its slot holds it.
    fn stands(&self, id: EntityId) -> i64 {
        self.shown_of(id).map_or_else(|| self.own_height(id.index as usize), |s| i64::from(s.z))
    }

    /// The height a shot flies at for unit `id`: its own, its row's once it is gone, the ground once its slot is another's
    /// (a shot keeps the height it was last aimed at: `note_aims`).
    fn aimed_height(&self, id: EntityId) -> i64 {
        if self.ents.is_alive(id) {
            self.stands(id)
        } else if self.ents.holds(id) {
            self.row_height(self.ents.card[id.index as usize])
        } else {
            0
        }
    }

    /// The height shot `p` left from, its `z` and its `vz`, its row's columns `f` (a returned shot's: those of the flight it
    /// was caught on).
    pub fn shot_heights(&self, p: &Projectile, f: &FlightRow) -> (i64, i64, i64) {
        let cards = &self.cfg.cards;
        let firer = p.firer_card.filter(|c| (*c as usize) < cards.cards.len()).map(|c| cards.get(c));
        // PLANT (tests/progress_exports.rs) launch_point_unread: a shot's time in flight is counted in its steps, as before.
        let shown = p.tag.shown.filter(|_| !cfg!(clash_plant = "launch_point_unread"));
        let up = shown.map_or_else(|| firer.map_or(0, |c| i64::from(c.flying_height)), |s| i64::from(s.up));
        // the two thrown by an action of the unit's, whose heights are the action's own
        let rocket = p.fixed && p.tag.other_row && firer.is_some_and(|c| c.name == "GoblinMachine");
        let net = p.tag.other_row && !p.deflected && p.ground_ms > 0;
        let speed = i64::from(p.speed / K).max(1);
        let flown = |from: Vec2, at: Vec2, aim: Vec2| (native(at, from) / speed, native(aim, from) / speed);
        let start = if f.constant > 0 {
            f.constant
        } else if firer.is_some_and(|c| c.kind == CardKind::Spell) {
            BOLT_START_Z
        } else if p.pancake {
            0
        } else if rocket {
            ROCKET_START_Z
        } else if net {
            NET_START_Z
        } else if p.deflected {
            // it starts back at the height the caught flight had where it was caught
            shown.and_then(|s| s.caught.map(|c| (s.from, c))).map_or(0, |(at, c)| {
                let (t, total) = flown(c.from, at, c.aim);
                arc(f.start + i64::from(c.up), 0, f.gravity, t, total)
            })
        } else if p.tag.parent_uid.is_some() {
            // a chain goes on from the unit it last hit, a bounce from the ground
            if p.chain.is_some() { up } else { 0 }
        } else {
            f.start + up
        };
        let gravity = if rocket {
            ROCKET_GRAVITY
        } else if net {
            NET_GRAVITY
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
            // PLANT (tests/export_extras.rs) aimed_height_unkept: a shot whose target is gone flies at its row's height, or the ground.
            let kept = shown.and_then(|s| s.aimed).filter(|_| !self.ents.is_alive(p.target) && !cfg!(clash_plant = "aimed_height_unkept"));
            kept.map_or_else(|| self.aimed_height(p.target), i64::from)
        };
        let waits = p.chain.as_ref().is_some_and(|c| c.wait > 0) || p.straight.as_ref().is_some_and(|s| s.hold > 0);
        if waits || p.straight.as_ref().is_some_and(|s| s.period > 0) {
            return (start, start, 0);
        }
        let left = native(p.aim, p.pos);
        let mut frac = p.frac;
        let on = combat::projectile_advance(self.cfg.calib.projectile_step, p.pos, p.aim, p.speed.max(1), &mut frac, p.team);
        // whole ticks of flight as the client counts them: the distance from the launch point over the speed
        let (now, then) = match shown {
            Some(s) => (flown(s.from, p.pos, p.aim), flown(s.from, on, p.aim)),
            None => {
                // a shot of an older save: in its steps, each off the axes a little short of the speed
                let k = i64::from(p.tag.flown);
                let along = p.pos.x == p.aim.x || p.pos.y == p.aim.y || k == 0;
                let (t, total) = if along { (k, k + left / speed) } else { (k - 1, k - 1 + ((left - k / 2).max(0) + speed) / speed) };
                ((t, total), (t + 1, total))
            }
        };
        let z = arc(start, aim, gravity, now.0, now.1);
        (start, z, if on == p.aim && p.straight.is_none() { aim } else { arc(start, aim, gravity, then.0, then.1) } - z)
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
        let flight = |from: Vec2, pos: Vec2, aim: Vec2, mut frac: Vec2| -> (i64, i64) {
            let c = &self.cfg.calib;
            let on = combat::projectile_advance(c.projectile_step, pos, aim, (speed as i32 * c.projectile_speed_to_subtiles_per_tick).max(1), &mut frac, s.team);
            let at = |p: Vec2| arc(CAST_RADII * king, 0, f.gravity, native(p, from) / speed, native(aim, from) / speed);
            (at(pos), if on == aim { 0 } else { at(on) } - at(pos))
        };
        let cast = s.depth == 0 && (def.kind == CardKind::Spell || cards.cards.iter().any(|c| c.evo.as_ref().and_then(|v| v.mirror) == Some(s.card)));
        let barrage = def.evo.as_ref().and_then(|v| v.barrage.as_ref());
        let z = match &s.motion {
            SpellMotion::Flight { delay_ms, .. } if cast && *delay_ms > 0 => (CAST_RADII * king, 0),
            SpellMotion::Flight { pos, aim, frac, .. } if cast => flight(launch, *pos, *aim, *frac),
            // an Evo Cannon's bomb: at the height it drops from until its fall starts, and down on the tick before its blow
            SpellMotion::Flight { pos, delay_ms, .. } if barrage.is_some() => {
                let fall_ms = barrage.and_then(|b| b.bombs.iter().find(|b| b.x == pos.x)).map_or(1200, |b| i64::from(b.fall_ms()));
                let (drop, ticks) = (if fall_ms == 1200 { BOMB_DROP_Z_1200 } else { BOMB_DROP_Z }, (fall_ms / dt).max(1));
                let at = |n: i64| if n <= 1 { 0 } else { drop - drop / ticks * (ticks + 2 - n).max(0) };
                let n = up(i64::from(*delay_ms), dt) + 1;
                (at(n), at(n - 1) - at(n))
            }
            // a troop card's deploy projectile (a Mega Knight's) comes down at its point over the last ticks of its wait
            SpellMotion::Flight { delay_ms, .. } if s.depth == 0 && !def.summon_only && def.deploy_projectile.is_some() => {
                let Some(SpellShape::Projectile { speed, .. }) = def.deploy_projectile.as_ref().map(|d| &d.shape) else { return ((0, 0), Vec::new()) };
                let total = (DEPLOY_FALL_RADII * king / i64::from(*speed).max(1)).max(1);
                let at = |n: i64| CAST_RADII * king * n.clamp(0, total) / total;
                let n = up(i64::from(*delay_ms), dt) + 1;
                (at(n), at(n - 1) - at(n))
            }
            // a Phoenix's fireball leaves from the height it flew at, the tick before it lands
            SpellMotion::Flight { .. } if s.depth == 0 && def.death_projectile.is_some() => (i64::from(def.flying_height), -i64::from(def.flying_height)),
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
        // an arrow leaves from the King Tower's centre plus its offset from the point, a quarter of it sideways (spell.rs `ring_volley`)
        let each: Vec<(i64, i64)> = arrows
            .iter()
            .map(|a| {
                let from = Vec2::new(launch.x + (((a.aim.x - tap.x) / K) >> 2) * K, launch.y + a.aim.y - tap.y);
                if *delay_ms > 0 { (CAST_RADII * king, 0) } else { flight(from, a.pos, a.aim, a.frac) }
            })
            .collect();
        (each.first().copied().unwrap_or((0, 0)), each)
    }

    /// The `z` and `vz` of a Hero Balloon's trooper: straight down at its target from over the hero, as it covers the ground
    /// from where it left him.
    pub(super) fn trooper_heights(&self, r: &ThrowRun, speeds: &[i32], at: Vec2, aim: Vec2) -> (i64, i64) {
        let shown = self.read_tags.throws_shown.iter().find(|t| t.hero == r.hero);
        let top = TROOPER_START_Z + shown.map_or_else(|| i64::from(self.cfg.cards.get(r.card).flying_height), |t| i64::from(t.up));
        if !r.flying {
            return (top, 0);
        }
        let speed = |n: u32| speeds.get((n / THROW_SPEED_BLOCK_TICKS) as usize).or(speeds.last()).copied().unwrap_or(1).max(1);
        // the ground covered and the whole of it: from the launch point, or on a battle loaded from an older save by its steps
        let gone: i64 = (0..r.moves).map(|n| i64::from(speed(n))).sum();
        let z = |p: Vec2| {
            let (done, whole) = shown.map_or((gone, gone + native(aim, p)), |t| (native(p, t.from), native(aim, t.from)));
            top - top * done / whole.max(1)
        };
        let mut frac = r.frac;
        let c = &self.cfg.calib;
        let on = combat::projectile_advance(c.projectile_step, at, aim, speed(r.moves) * c.projectile_speed_to_subtiles_per_tick, &mut frac, r.team);
        (z(at), if on == aim { 0 } else if shown.is_some() { z(on) } else { (z(at) - top * i64::from(speed(r.moves)) / (gone + native(aim, at)).max(1)).max(0) } - z(at))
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

    /// A Hog Rider's leap, a Mega Knight's dash, an uppercut and a slap, the height of every tick as the second engine has it.
    #[test]
    fn the_laws_give_the_reference_heights() {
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
