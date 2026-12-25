//! The attack pipeline. The shipped cycle (calibration combat.ATTACK_CYCLE =
//! progress_credit, measured on the live 16.402 corpus: 1690 fresh target entries,
//! 911 first projectile launches): a progress counter that a fresh cycle enters at
//! LoadTime + 50 and that fires on every multiple of HitSpeed, so the FIRST hit
//! lands HitSpeed - LoadTime after the target came into range and every later one
//! HitSpeed apart; a load timer that runs LoadTime -> 0 from every hit (and every
//! entry) and whose remainder is taken off the credit of a re-entry; a swing
//! already under way finishes on a target that stepped out of range; a charged
//! unit's progress snaps to the next multiple, so its hit lands on the entry tick
//! (charge.CHARGED_HIT_TIMING). The earlier arm -- windup (load_time) -> hit ->
//! cooldown (rest of hit_speed) -- is runnable as windup_load_time
//! (`attack_step_windup`).
//!
//! THE DAMAGE BUFFER
//!     No attack, projectile or death effect ever subtracts hp. They append `Hit`s
//!     to a `DamageBuffer`; `resolve` applies the whole buffer in one pass. Two
//!     Knights that swing on the same tick therefore both land, whatever their slot
//!     order. Applying damage inline instead makes the earlier slot win every
//!     mirror trade, which is a systematic asymmetry rather than a rounding detail.
//!
//! TIMING
//!     Timers are kept in MILLISECONDS and advanced by TICK_MS, with the overshoot
//!     carried into the next phase. So hit_speed 1100 at 50 ms/tick fires on ticks
//!     22 apart on average rather than rounding every period to 22 or 23, and
//!     changing TICK_MS in calibration.json needs no change here. The tick on which
//!     a windup starts counts toward it (UNVERIFIED off-by-one vs the real game).
//!
//! ARITHMETIC (calibration combat.DAMAGE_ARITHMETIC: guess)
//!     Integer hp and damage. Crown-tower reduction rounding is calibration
//!     combat.CROWN_TOWER_DAMAGE_ROUNDING (`CrownRounding`), default ceil_kept_share:
//!     ceil(damage * pct / 100). The evidence for ceil over a plain truncating
//!     `damage * pct / 100` is 8/8 Supercell-published level-11 crown values
//!     against 3/8 for floor (docs/spell-spec.md). It matters only for percents
//!     below 100: spells, and the non-thin-slice Miner.
//!     Simultaneous hits on one target within a tick are summed BEFORE shields are
//!     considered, and the sum is one hit: a shield absorbs that whole tick's damage
//!     and breaks with no overflow into hitpoints. Applying hits one by one would
//!     make the result depend on the order hits are processed (shield 100, hits 150
//!     and 30: 150-first leaks 30 into hp, 30-first leaks nothing). Whether the real
//!     game carries overflow past a breaking shield is UNVERIFIED.
#![allow(unexpected_cfgs)]

use crate::card::{CardDb, CardDef, CustomShotDef, KnockbackDef};
use crate::entity::{AttackPhase, EntityKind, Entities, HideState, SpatialHash};
use crate::fixed::{cos_pi_frac, in_range_edge, isqrt, sin_pi_frac, Vec2, SUBTILE_PER_MILLITILE as K, TRIG_ONE};
use crate::path::{advance, advance_client, native_in_frame};
use crate::state::{
    AttackCombo, AttackCycle, Calib, ComboPushback, LoadFirstHitLeave, RandomDelayStream, DamageReductionLaw, IdleBuffLaw, ChargeLevelScaling, ChargedHitTiming, CustomFirstProjectile, HitBeyondCancelRange, HitSpeedBuff, LaunchBeyondCancelRange, MultipleProjectiles, ProjectileLaunch,
    ProjectileStep, ProjectileYOffset, RangeProjectile, SpawnPathfindBody, StraightShotBuildingReach, DirectHitBuffCountdown, TargetBuffScope, VariableDamage,
    CreationHitKnock, MountBuffsOnClock, PingpongClock,
};
use crate::spell::{forward_dy, push_from, EffectBuffer, SpellCtx};
use crate::status::{BuffApply, BuffHit, Sel};
use crate::target::{in_attack_range, walking_own_radius, walks_for_reach};
use crate::{EntityId, Rng, Team};

const PERCENT: i64 = 100;

/// calibration.json combat.CROWN_TOWER_DAMAGE_ROUNDING.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum CrownRounding {
    /// ceil(damage * pct / 100) == damage + trunc0(damage * (pct - 100) / 100).
    CeilKeptShare,
    Floor,
    RoundHalfUp,
}

impl CrownRounding {
    pub fn from_calibration_name(s: &str) -> Option<Self> {
        match s {
            "ceil_kept_share" => Some(Self::CeilKeptShare),
            "floor" => Some(Self::Floor),
            "round_half_up" => Some(Self::RoundHalfUp),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Hit {
    pub target: EntityId,
    pub amount: i32,
    /// Lands on a HIDDEN building regardless of hide.HIDDEN_IMMUNE_TO_DAMAGE. Only
    /// the building-lifetime expiry hit (state.rs phase_status) sets it: a Tesla
    /// whose 40 s are up dies under ground. Every attack, projectile, spell and
    /// death-damage hit leaves it false and is dropped by `resolve` while the
    /// victim is Hidden. Snapshot format 6; absent in older snapshots = false.
    #[serde(default)]
    pub ignores_hide: bool,
    /// A PROJECTILE'S LANDING (`step_projectiles`, a homing shot on its target): combat.DASH_IMMUNE_HITS =
    /// client16402_projectile_lands_on_last_immune_tick lets it land on a dash immunity's last tick (`resolve`). False on
    /// every other hit. `default` so a buffer saved before it still reads.
    #[serde(default)]
    pub shot: bool,
    /// THE UNIT'S OWN DRAIN OR DEATH: a building's lifetime drain and expiry, a delayed kamikaze's drain, a
    /// kamikaze's death on its fire (state.rs). No DamageReduction applies to it (status.DAMAGE_REDUCTION,
    /// `reduce_hit`): the unit is not being hit by anything. Every other writer leaves it false. `default` so a
    /// buffer saved before it still reads.
    #[serde(default)]
    pub own: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct DamageBuffer {
    pub hits: Vec<Hit>,
    /// THE HERO ICE WIZARD'S SHOTS' HITS this tick, as (firer, victim) (`step_projectiles`), for its kill branch (state.rs
    /// `ice_kills`, which empties it each Resolve). Empty in every saved buffer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub firers: Vec<(EntityId, EntityId)>,
    /// The parts of this tick in `hits`: (the index the part begins at, the part) (state.rs `tick`, `begin_part`). `resolve`
    /// orders the tick's hits by them (`hit_order`) and empties the list; empty between ticks.
    #[serde(skip)]
    pub parts: Vec<(u32, HitPart, u32)>,
    /// spawner.FIRST_STEP_DYING_CONTACT = client16635_hit_order: the units this tick's hits killed, each with its lethal hit's
    /// place in the tick's order (from 1; 0 for one its own drain ended) and the hitpoints it had left before that hit (`resolve`). The same tick's Reap
    /// empties it.
    #[serde(skip)]
    pub lethal: Vec<(EntityId, u32, i32)>,
    /// Room `resolve` reuses: each hit that lands, as (its place in the tick's order, the slot it strikes, what it takes).
    #[serde(skip)]
    landing: Vec<LandedHit>,
    /// The same: the area each hit belongs to (`areas_of`).
    #[serde(skip)]
    areas: Vec<u32>,
}

/// One hit that lands (`DamageBuffer::landing`): its place in the tick's order (`DamageBuffer::place`), its victim's slot, its
/// amount.
type LandedHit = (HitPlace, usize, i64);

/// A hit's place in the tick's order (`DamageBuffer::place`), compared from the left: its part, whether it is a buff's pulse, the
/// turn inside the part, its area, its victim's creation, then the order written.
type HitPlace = (HitPart, bool, u32, u32, u32, usize);

/// WHICH AREA EACH HIT IS A SHARE OF, as the number of the area's first hit: a splash writes its victims' shares one after the
/// other, all of one amount (a crown tower's apart), each victim once. Client 16.635 lands them in their victims' creation order,
/// whatever order the engine found them in. A shot's landing and a unit's own drain (`Hit::shot`, `Hit::own`) are areas of one.
fn areas_of(hits: &[Hit], parts: &[(u32, HitPart, u32)], tower: impl Fn(EntityId) -> bool, out: &mut Vec<u32>) {
    out.clear();
    let (mut next, mut from, mut amount) = (0usize, 0usize, None::<i32>);
    for (k, h) in hits.iter().enumerate() {
        let single = |h: &Hit| h.shot || h.own;
        let mut new = k == 0 || single(h) || single(&hits[k - 1]);
        while parts.get(next).is_some_and(|p| p.0 as usize <= k) {
            next += 1;
            new = true;
        }
        let crown = tower(h.target);
        new = new || (!crown && amount.is_some_and(|a| a != h.amount)) || hits[from..k].iter().any(|g| g.target == h.target);
        // PLANT (regression) area_lands_by_slot: the shares of one area land in the order the engine found its victims in.
        new = new || cfg!(clash_plant = "area_lands_by_slot");
        if new {
            (from, amount) = (k, None);
        }
        if !crown {
            amount = Some(h.amount);
        }
        out.push(from as u32);
    }
}

/// THE PARTS OF A TICK A HIT IS WRITTEN IN, in the order client 16.635 lands them: what waited since the last tick; the attacks, one
/// attacker after the other by creation (`DamageBuffer::begin_turn`); the dashes' blows and the moves' hits; the buffs' pulses; the runs' hits (a tether's); the areas'; and the shots' and the flying spells'. The engine
/// writes the pulses first (its Status phase runs before its Attack phase), so the order is kept beside the hits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum HitPart {
    /// A building's own drain, its last hitpoint taken in its hit-points visit, before anything written is dealt. The engine
    /// writes it with the pulses (`Hit::own`).
    Drains,
    Waiting,
    Attacks,
    Moves,
    Pulses,
    Runs,
    Areas,
    Shots,
}

impl DamageBuffer {
    /// The hits written from here on belong to `part` (until the next call).
    pub fn begin_part(&mut self, part: HitPart) {
        self.parts.push((self.hits.len() as u32, part, 0));
    }

    /// The hits written from here on are, inside the part under way, those of the unit made `seq`-th (entities `creation_seq`):
    /// the attacks land in their attackers' creation order, whatever order the pass takes the slots in.
    pub fn begin_turn(&mut self, seq: u32) {
        let part = self.parts.last().map_or(HitPart::Waiting, |p| p.1);
        match self.parts.last_mut() {
            Some(p) if p.0 as usize == self.hits.len() => p.2 = seq,
            _ => self.parts.push((self.hits.len() as u32, part, seq)),
        }
    }

    /// The slots of the buildings whose own drain of this tick takes their last hitpoint (`HitPart::Drains`), while it is still
    /// to be dealt: dead already to what a spawner or an area makes on the tick.
    pub fn drained_out(&self, ents: &Entities) -> Vec<usize> {
        let pulses = |k: usize| self.parts.iter().rev().find(|p| p.0 as usize <= k).is_some_and(|p| p.1 == HitPart::Pulses);
        let out = |h: &Hit| {
            let i = h.target.index as usize;
            h.own && ents.is_alive(h.target) && ents.shield[i] <= 0 && h.amount >= ents.hp[i]
        };
        if cfg!(clash_plant = "drain_lands_with_the_hits") {
            return Vec::new();
        }
        self.hits.iter().enumerate().filter(|(k, h)| out(h) && pulses(*k)).map(|(_, h)| h.target.index as usize).collect()
    }

    /// Where hit `k` of `hits` on a unit made `seq`-th, a share of the area `area` (`areas_of`), falls in the tick's order. In
    /// `HitPart::Pulses` a unit's own drain (`own`) is a hit of `HitPart::Drains`; both go by the creation of the unit they strike.
    fn place(&self, k: usize, area: u32, own: bool, seq: u32) -> HitPlace {
        let (_, part, turn) = self.parts.iter().rev().find(|p| p.0 as usize <= k).copied().unwrap_or((0, HitPart::Waiting, 0));
        match part {
            // PLANT (regression) drain_lands_with_the_hits: a building that runs out dies after the tick's attacks land.
            HitPart::Pulses if own && !cfg!(clash_plant = "drain_lands_with_the_hits") => (HitPart::Drains, false, seq, 0, 0, k),
            HitPart::Pulses => (part, !own, seq, 0, 0, k),
            _ => (part, false, turn, area, seq, k),
        }
    }
}

/// Is `firer_card` a Hero Ice Wizard (card.rs `AbilityEffect::IceCube`), whose kills its button reads?
fn ice_firer(cards: &CardDb, firer_card: Option<u16>) -> bool {
    firer_card.is_some_and(|c| matches!(cards.get(c).ability.as_ref().map(|a| &a.effect), Some(crate::card::AbilityEffect::IceCube(_))))
}

/// spawner.ICE_KILL_LAUNCH = client16635_launch_not_a_kill: is `v` a kamikaze whose own launch took it this tick (its
/// lethal self-hit, `Hit::own`, among the hits `before` the shot's; or its hitpoints already gone), so that a Hero Ice
/// Wizard shot landing on it is not the hero's kill
/// (state.rs `ice_kills`)? The client's kamikaze is gone at its launch, before the tick's shots land, and its hero's kill
/// branch hears only a death its hit made. Measured on client 16.635 (parity r102, the oracle's il-mg-16635 set):
/// 2054d4dc t474, an Electro Spirit that launched on the tick the waiting hero's first shot landed on it; the client's
/// cube came on the landing + 6 behind the Rage Barbarian the same shot slowed, found by its mark, and none behind the
/// spirit. 0 against. PLANT (regression) ice_kill_launch_counted: the new arm still counts the launch as the hero's kill.
fn launched_kamikaze(ents: &Entities, cards: &CardDb, calib: &Calib, before: &[Hit], v: EntityId) -> bool {
    #[cfg(not(clash_plant = "ice_kill_launch_counted"))]
    let on = calib.ice_kill_launch == crate::state::IceKillLaunch::Client16635LaunchNotAKill;
    #[cfg(clash_plant = "ice_kill_launch_counted")]
    let on = {
        let _ = calib.ice_kill_launch;
        false
    };
    if !on || !ents.is_alive(v) {
        return false;
    }
    let vi = v.index as usize;
    let left = ents.hp[vi].max(0) + ents.shield[vi].max(0);
    cards.get(ents.card[vi]).kamikaze && (left == 0 || before.iter().any(|h| h.own && h.target == v && h.amount >= left))
}

/// An in-flight projectile: a homing shot, or a straight one (`straight`).
///
/// NOT `Copy`: a straight shot's hit set (`Straight::hit`), a Vec, rides on it.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Projectile {
    /// combat.TOWER_TROOP_COOKING = client16402_pancakes: the Royal Chef's pancake (state.rs `chef_cook_pass`): no damage;
    /// its landing on a live friend is handed to Resolve (`EffectBuffer::pancakes`). False on every other shot; `default`
    /// so a snapshot saved before it still loads; hashed only when set.
    #[serde(default)]
    pub pancake: bool,
    pub team: Team,
    pub pos: Vec2,
    pub target: EntityId,
    /// Last known target position; flown to if the target dies.
    pub aim: Vec2,
    /// Subtiles per tick.
    pub speed: i32,
    pub damage: i32,
    pub crown_pct: i32,
    pub splash: i32,
    pub hits_air: bool,
    pub hits_ground: bool,
    pub frac: Vec2,
    /// Born this tick (combat.PROJECTILE_LAUNCH = start_radius_next_tick): the
    /// Projectile phase of the fire tick skips it, its first step is the next
    /// tick's. Snapshot format 16; absent in older snapshots = false.
    #[serde(default)]
    pub fresh: bool,
    /// THE ATTACKER'S `attack_buff`, riding to the arrival tick (the Ice Spirit's
    /// Freeze, the Ice Wizard's slow): the buff lands where the damage lands, on the
    /// splash or on the one target (status.TARGET_BUFF_ON_SPLASH). None for every
    /// card without one. Snapshot format 18; absent in older snapshots = None.
    #[serde(default)]
    pub buff: Option<BuffApply>,
    /// The attacker's level-scaled per-pulse amount for that buff, 0 when it does not
    /// pulse. Snapshot format 18.
    #[serde(default)]
    pub pulse: i32,
    /// THE FIRER'S CARD (a `CardDb` index), for DISPLAY: which card's shot this is, so a
    /// viewer can tell a tower's bolt from a Musketeer's. It changes nothing the
    /// simulation does, so it is deliberately NOT in the state hash. None for a
    /// projectile restored from a snapshot older than this field -- which is why the
    /// export writes -2 for it rather than folding it into the -1 of a crown tower.
    #[serde(default)]
    pub firer_card: Option<u16>,
    /// THE FIRER ITSELF: the unit a shot a deflecting champion sends back flies to (card.rs `AbilityEffect::Deflect`,
    /// `step_projectiles`). Set by the fire that made the shot and read only where the shot lands on a unit whose
    /// deflect is active, so it is NOT in the state hash (every battle without a deflect hashes as it did); a snapshot
    /// restores it, and one saved before the field (`default` None) sends nothing back.
    #[serde(default)]
    pub firer: Option<EntityId>,
    /// A shot a deflect sent back: it is not deflected again. False on every other shot; hashed only when set.
    #[serde(default)]
    pub deflected: bool,
    /// combat.DEFLECT_CATCH = client16635_flight_height: where this shot's flight began (its point before its first step,
    /// noted there by `step_projectiles`) and the unit it flew at then, read for its flight height at a deflecting
    /// champion's area (`flight_height`). Noted only under that arm and only on a shot at a champion with a Deflect; None
    /// on every other shot. `default` so a snapshot saved before it still loads, skipped when None, hashed only when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight_start: Option<(Vec2, EntityId)>,
    /// HELD FOR A DASH'S END (combat.DASH_IMMUNE_HITS = client16402_held_to_immunity_end): the shot was flying at its target
    /// when the target's dash began (state.rs `phase_path16402_for` marks it), so it waits on a dash-immune target and lands
    /// on its first tick out of the immunity. False on every other shot, and on every shot under the shipped discarded;
    /// hashed only when set. `default` so a snapshot saved before it still loads.
    #[serde(default)]
    pub held: bool,
    /// A STRAIGHT SHOT (calibration combat.RANGE_PROJECTILE = straight_to_range, or a
    /// pellet of combat.MULTIPLE_PROJECTILES = client_fan): it flies to `aim`, the point
    /// ProjectileRange from its attacker, and never follows `target`, hitting what it
    /// passes (`step_straight`). None for every homing shot, which is every shot under the
    /// shipped arms. Added after SNAPSHOT_FORMAT 20; absent in older snapshots = None, and
    /// hashed only when present, so a battle without one hashes as it did.
    #[serde(default)]
    pub straight: Option<Straight>,
    /// THE THROWER OF A HOOK (calibration combat.SPECIAL_HOOK = client_hook_drag;
    /// `launch_hook`): Some only on a special projectile, which deals no damage and whose
    /// arrival hands (target, thrower) to Resolve to start the drag (`step_projectiles`).
    /// None on every other shot, and on every shot under the shipped not_read. `default` so a
    /// snapshot saved before it still loads; hashed only when Some.
    #[serde(default)]
    pub hook: Option<EntityId>,
    /// A SPARK CARRIER (calibration combat.SPAWN_PROJECTILE = client_spark_fan: the Firecracker's
    /// rocket): it flies to `aim` and never follows `target`, and where it lands it releases its
    /// card's sparks (`release_sparks`). None for every other shot, which is every shot under the
    /// shipped arm. Added after SNAPSHOT_FORMAT 20; absent in older snapshots = None, and hashed
    /// only when present.
    #[serde(default)]
    pub carrier: Option<Carrier>,
    /// A SHOT THAT KEEPS ITS AIM (calibration combat.NON_HOMING_AIM = fixed_at_fire): a splash shot whose
    /// row is not Homing (projectiles.csv Homing false: the Princess's, the Bomber's, the Mortar's) flies to
    /// `aim`, its target's start-of-tick position on the fire tick, lands there and splashes there, whatever
    /// its target does after the shot. False on every other shot, and on every shot under the shipped
    /// follows_target. Added after SNAPSHOT_FORMAT 20; absent in older snapshots = false, and hashed only when
    /// set.
    #[serde(default)]
    pub fixed: bool,
    /// The firer's (card, level) whose `projectile_area` this projectile leaves where it lands (the
    /// Heal Spirit's heal): an AreaRelease on the arrival tick. None for every other shot, and in a
    /// snapshot older than the field. In the state hash only when set.
    #[serde(default)]
    pub release: Option<(u16, i32)>,
    /// The firer's row sets ApplyBuffBeforeDamage (`CardDef::attack_buff_first`, the Mother Witch's): its
    /// buff lands before its damage (status.APPLY_BUFF_BEFORE_DAMAGE). In the state hash only on a shot
    /// whose buff has a death spawn, so every other shot hashes as before. `default` so a snapshot saved
    /// before it still loads.
    #[serde(default)]
    pub buff_first: bool,
    /// The firer's unified level, carried to the buff it lands (`BuffHit::src_level`). Hashed with
    /// `buff_first`, on the same shots only.
    #[serde(default)]
    pub src_level: i32,
    /// THE RUNE GIANT'S PROJECTILE (state.rs `launch_due_enchants`): Some only on the projectile that carries an
    /// enchant to a friend. It deals no damage: its landing on a live friend hands (friend, payload) to Resolve
    /// (`step_projectiles`), which puts the enchant on it. None on every other shot. `default` so a snapshot saved
    /// before it still loads; hashed only when Some.
    #[serde(default)]
    pub enchant: Option<EnchantPayload>,
    /// THE ENCHANT BONUS this shot was fired with (`enchant_bonus`): added to what it deals to each victim, `bonus`
    /// to a troop or a building and `bonus_crown` to a crown tower. 0 on every shot of an attacker that is not
    /// enchanted, or not on its bonus attack. `default`; hashed only when not 0.
    #[serde(default)]
    pub bonus: i32,
    #[serde(default)]
    pub bonus_crown: i32,
    /// THE EVO ELITE BARBARIANS' SPEAR (card.rs `SpearDef`): Some only on a thrown spear, whose trail areas
    /// `step_projectiles` makes as it flies. None on every other shot. `default` so a snapshot saved before it still
    /// loads; hashed only when Some.
    #[serde(default)]
    pub trail: Option<SpearTrail>,
    /// A CHAINED SHOT (card.rs `ChainHitDef`: the Electro Dragon's, the Electro Spirit's): the hops it has left and the
    /// units it has hit; where it lands on its live target it goes on from there (`step_projectiles`, `chain_next`).
    /// None on every other shot. `default` so a snapshot saved before it still loads; hashed only when Some.
    #[serde(default)]
    pub chain: Option<ChainHop>,
    /// AN EVO BOMBER'S BOUNCE (card.rs `BounceDef`): the bounces it has left and their length; where it lands it goes on
    /// (`step_projectiles`). None on every other shot. `default` so a snapshot saved before it still loads; hashed only
    /// when Some.
    #[serde(default)]
    pub bounce: Option<BounceHop>,
    /// targeting.DOOMED_ETA = client16635_launch_floor: the ETA in ms this shot registered on its target for the doomed set,
    /// and the target it registered on (state.rs `doom_eta_pass`: on the first Target phase the shot stands through, from
    /// where it stands, combat.rs `launch_eta_ms`; counted down a tick each Target phase after). Read in place of the step
    /// count while the shot still flies at that target (`doom_eta_ms`). None on every shot under the shipped steps.
    /// `default` so a snapshot saved before it still loads, skipped when None, hashed only when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doom_eta: Option<(EntityId, i32)>,
    /// THE PUSHBACK OF A SPLASH SHOT that is no straight shot (card.rs `ShotSplashDef::knockback`: the Goblin Rocket Silo's
    /// rocket): (Pushback in subtiles, PushbackAll). Each unit its landing splash hits is pushed radially from the landing
    /// point (`step_projectiles`, spell.rs `push_from`). None on every other shot. `default` so a snapshot saved before it
    /// still loads, skipped when None, hashed only when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push: Option<(i32, bool)>,
    /// THE AIR-TO-GROUND WINDOW OF A NET (card.rs `NetDef::ground`: the Evo Hunter's, whose hit runs an
    /// ActionAirToGround): ms a flier this shot lands on is a ground unit for (entity.rs `grounded_ms`, set in
    /// `step_projectiles` under spells.AIR_TO_GROUND_WINDOW as a Vines catch's window is). 0 on every other shot, and on
    /// a net that lands on a unit already on the ground; hashed only when set. `default` so a snapshot saved before it
    /// still loads.
    #[serde(default)]
    pub ground_ms: i32,
    /// THE DESCENT BEFORE A NET'S WINDOW TAKES HOLD (combat.NET_GROUND_ONSET = client16635_after_transition; state.rs
    /// `net_ground_onset_ms`, from the net's own TransitionDuration): ms after the landing before the flier this shot lands
    /// on is a ground unit (entity.rs `ground_onset_ms`). The window `ground_ms` still counts from the landing. 0 on every
    /// other shot, on a net thrown at a ground unit or under landing_tick, and on a net whose row carries no transition;
    /// hashed only when set. `default` so a snapshot saved before it still loads.
    #[serde(default)]
    pub ground_onset_ms: i32,
    /// THE GUARD ON A NET'S HIT (card.rs `NetDef::dodging_evades`, the client's `ExecuteIfTrue = '!is_dodging_damage'`):
    /// a unit in a dash's flight (`step_projectiles`'s `dodging`) takes neither the snare nor the window. False on every
    /// other shot, and on every net of a table whose rows carry no such gate. `default` so a snapshot saved before it
    /// still loads.
    #[serde(default)]
    pub net_guard: bool,
    /// A SHOT WHOSE ROW SAYS NoDeflect (card.rs `CardDef::shot_no_deflect`, `CustomShotDef::no_deflect`; calibration
    /// combat.DEFLECT_ROW_BEHAVIOUR): a deflecting champion's area neither catches it nor sends it back
    /// (`step_projectiles`); a chain's hops carry it on. Set by `fire` on the shot it makes from the attacker's own row (a
    /// straight shot never meets a catch, so it carries false); false on every other shot. `default` so a snapshot saved
    /// before it still loads; hashed only when set.
    #[serde(default)]
    pub no_deflect: bool,
    /// FOR READERS ONLY (py.rs `projectile_rows`): the shot's stable id and its ticks in flight, kept by state.rs
    /// `tag_for_readers` at each tick's end, and whether it flies on another row than its firer's own attack (`ObjTag`).
    /// Nothing the simulation does reads it, so it is NOT in the state hash. `default` so a snapshot saved before it
    /// still loads (its shots are tagged at the next tick's end), skipped when unset.
    #[serde(default, skip_serializing_if = "ObjTag::is_unset")]
    pub tag: ObjTag,
}

/// A SHOT'S READER TAG (`Projectile::tag`). `uid`: its stable id, unique in the battle across shots and spell objects
/// (state.rs `ReadTags::next_uid`), 0 until the end of the tick that made it (or, for one put down between ticks, the
/// start of the next). `flown`: the tick ends it has stood through since then, the steps it has taken. `other_row`:
/// made from another row than its firer's own attack (a hook, a pancake, an enchant, a net, a rocket, a power copy, a
/// deflected return), set where it is made; such a shot reports no row name. `seq`, `custom`, `spark`: which of its
/// firer's rows it was made from (an attack entry's, a CustomFirstProjectile, a spark).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ObjTag {
    #[serde(default)]
    pub uid: u32,
    #[serde(default)]
    pub flown: u16,
    #[serde(default)]
    pub other_row: bool,
    /// The firing unit's uid (team_seq x 2 + team) as it was when the shot was tagged, kept after the firer is gone (a
    /// firer killed on the tick it fired included: state.rs `tag_for_readers`), and carried to a shot made from this one
    /// (`copied`); None for a shot with no firer, or whose firer's slot another unit had taken by then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firer_uid: Option<u32>,
    /// The shot it was made from, by that shot's `uid`: a chain hop's last hop or the fired shot, a spark's carrier,
    /// a bounce's last flight (`copied`, `release_sparks`). None for a shot its firer made, or one made from a shot not
    /// yet tagged (made on the same tick).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_uid: Option<u32>,
    /// THE ROW IT WAS MADE FROM, for readers (py.rs `progress_json`'s `row`, `ReadNames::shot_row_of`): `seq` the attack
    /// sequence entry its firer fired it from (entities `attack_seq` at the fire: an Evo Musketeer's snipe, a Hero
    /// Bowler's siege shells, an Evo Archer's far shot, an Evo Elite Barbarian's spear; 1 for an Evo Princess's freezing
    /// volley, which state.rs `evo_after_fire` remakes), `custom` whether it flies on the entry's CustomFirstProjectile
    /// (the Princess's), `spark` a spark its carrier released (`release_sparks`). All 0 / false on every other shot, and
    /// in a snapshot saved before them; skipped when so.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub seq: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub custom: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spark: bool,
    /// What a reader is shown of its height (`ShotShown`), noted where it is tagged. None on a shot of a save made before
    /// RoyaleSim 0.1.73, for which the height is then estimated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<ShotShown>,
}

/// WHAT A READER IS SHOWN OF A SHOT'S HEIGHT, AND NO RULE MAY READ (state/extras/heights.rs alone does): where it was
/// launched, and how high what it left from stood then, native units. Like the rest of `ObjTag` it is in no state hash.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ShotShown {
    pub from: Vec2,
    pub up: i32,
    /// The height of its target when it was last aimed at, which a shot keeps once its target is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aimed: Option<i32>,
    /// On a shot a Deflect sent back: the flight it was caught on, which gives the height it starts back from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caught: Option<CaughtFlight>,
}

/// THE FLIGHT A DEFLECT CAUGHT (`ShotShown::caught`): where it was launched and how high its firer stood, the point it was
/// aimed at where it was caught, and the row it flew on (its firer's card, `ObjTag::seq`, `ObjTag::custom`). The shot sent
/// back flies on the same row.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct CaughtFlight {
    pub from: Vec2,
    pub up: i32,
    pub aim: Vec2,
    pub card: u16,
    pub seq: u8,
    pub custom: bool,
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

impl ObjTag {
    /// A shot made from another row than its firer's own attack (`other_row`).
    pub const OTHER: ObjTag = ObjTag { uid: 0, flown: 0, other_row: true, firer_uid: None, parent_uid: None, seq: 0, custom: false, spark: false, shown: None };

    /// The tag of a shot its firer fires from attack sequence entry `seq`, on the entry's CustomFirstProjectile when
    /// `custom` (`fire`).
    pub fn fired(seq: u8, custom: bool) -> ObjTag {
        // PLANT (tests/progress_exports.rs) shot_row_by_card: every shot reads its firer's Projectile column, as before.
        if cfg!(clash_plant = "shot_row_by_card") {
            return ObjTag::default();
        }
        ObjTag { seq, custom, ..ObjTag::default() }
    }

    pub fn is_unset(&self) -> bool {
        *self == ObjTag::default()
    }

    /// The tag of a shot made from shot `p` (a bounce, a chain hop): a new id, the same kind of row and firer, `p` its
    /// parent.
    pub fn copied(p: &ObjTag) -> ObjTag {
        ObjTag { other_row: p.other_row, firer_uid: p.parent_firer(), parent_uid: (p.uid != 0).then_some(p.uid), seq: p.seq, custom: p.custom, spark: p.spark, ..ObjTag::default() }
    }

    /// The firer uid a shot made from this one carries (a chain hop, a bounce, a spark): this one's, noted while its
    /// firer was named, so it holds after the firer is gone and its slot taken again (state.rs `tag_for_readers`).
    fn parent_firer(&self) -> Option<u32> {
        // PLANT (tests/progress_exports.rs) parent_firer_uid_dropped: a shot made from another is named afresh off its
        // firer's slot, -1 once that slot holds another unit.
        if cfg!(clash_plant = "parent_firer_uid_dropped") {
            return None;
        }
        self.firer_uid
    }

    /// The tag of a shot made from shot `p` of another row (a spark of its carrier): `p` its parent, its firer `p`'s.
    pub fn other_from(p: &ObjTag) -> ObjTag {
        ObjTag { firer_uid: p.parent_firer(), parent_uid: (p.uid != 0).then_some(p.uid), ..ObjTag::OTHER }
    }

    /// The tag of a spark carrier `p` releases (`release_sparks`): its firer's spark row (its projectile's
    /// SpawnProjectile), `p` its parent.
    pub fn spark_from(p: &ObjTag) -> ObjTag {
        // PLANT (tests/progress_exports.rs) spark_row_unnamed: a spark reads null, as before.
        if cfg!(clash_plant = "spark_row_unnamed") {
            return ObjTag::other_from(p);
        }
        ObjTag { firer_uid: p.parent_firer(), parent_uid: (p.uid != 0).then_some(p.uid), spark: true, ..ObjTag::default() }
    }
}

/// A spear's trail (`Projectile::trail`): the thrower's card and level (the area is the card's `projectile_area`), the
/// spear's steps so far and the next trail area's number.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct SpearTrail {
    pub card: u16,
    pub level: i32,
    pub steps: u16,
    pub next: u16,
}

/// What the Rune Giant's projectile carries (`Projectile::enchant`): the unit that sent it, its card (whose
/// `EnchantDef` the enchant runs) and its level (the bonus is scaled at it).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct EnchantPayload {
    pub source: EntityId,
    pub card: u16,
    pub level: i32,
}

/// The state of a spark carrier (`Projectile::carrier`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Carrier {
    /// The shot's launch point: the sparks fan about the line from here to where it lands.
    pub from: Vec2,
    /// The firing card (a `CardDb` index), whose `spark` row the sparks are.
    pub card: u16,
    /// Each spark's damage: the row's Damage scaled at the attacker's level when it fired.
    pub damage: i32,
    /// Each spark's enchant bonus (`Projectile::bonus`), taken when the shot was fired. `default`; hashed only when
    /// not 0.
    #[serde(default)]
    pub bonus: i32,
    #[serde(default)]
    pub bonus_crown: i32,
}

/// AN ENCHANT BONUS (`enchant_bonus`): what one hit adds, to a troop or a building (`hit`) and to a crown tower
/// (`crown`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Bonus {
    pub hit: i32,
    pub crown: i32,
}

impl Bonus {
    /// The bonus against a victim of `kind`.
    #[inline]
    pub fn on(self, kind: EntityKind) -> i32 {
        if kind.is_crown_tower() {
            self.crown
        } else {
            self.hit
        }
    }
}

/// THE ENCHANT BONUS of attacker `a`'s current attack, as (its direct hits, its sparks), both zero unless `a` carries
/// an enchant and this attack is a bonus attack. The caller has already counted this attack (state.rs, the attack
/// pass). Measured on client 15.535.29:
/// - enchant.BONUS_ATTACKS = every_third_attack_from_enchant: the bonus lands on the 3rd, 6th, 9th ... attack after
///   the enchant (AttackAmount 3), for as long as it lasts;
/// - enchant.BONUS_LEVEL_SCALING = instigator_level: AddedDamage 86 scaled at the Rune Giant's level (+220 at 11,
///   +182 at 9), whatever the carrier's level;
/// - enchant.MULTIPLIER = per_mille_of_level1_then_scaled: a listed attacker takes that many thousandths of the
///   level-1 figure, truncated, then scaled (the Electro Wizard +110 a bolt, the Hunter +20 a pellet);
/// - enchant.CROWN_TOWER_BONUS = crown_column_no_percent: a crown tower takes AddedCrownTowerDamage scaled the same
///   way, and the attacker's crown percent is not applied to it (a hypothesis: the two columns are equal on the one
///   row, and the Knight's percent is 100).
pub fn enchant_bonus(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize) -> (Bonus, Bonus) {
    use crate::state::{EnchantBonusAttacks, EnchantBonusLevel, EnchantCrownBonus, EnchantMultiplier};
    let none = (Bonus::default(), Bonus::default());
    let Some(s) = ents.enchant.get(a).copied().flatten() else { return none };
    let Some(def) = cards.get(s.card).enchant.as_ref() else { return none };
    let period = u32::from(def.period.max(1));
    #[cfg(not(any(clash_plant = "enchant_bonus_ignored", clash_plant = "enchant_bonus_first_three")))]
    let pays = match calib.enchant_bonus_attacks {
        EnchantBonusAttacks::EveryThirdFromEnchant => s.count > 0 && s.count % period == 0,
        EnchantBonusAttacks::FirstThree => s.count > 0 && s.count <= period,
    };
    #[cfg(clash_plant = "enchant_bonus_ignored")]
    let pays = {
        let _ = (calib.enchant_bonus_attacks, period);
        false // PLANT: an enchanted unit's attacks carry no bonus.
    };
    #[cfg(clash_plant = "enchant_bonus_first_three")]
    let pays = {
        let _ = calib.enchant_bonus_attacks;
        s.count > 0 && s.count <= period // PLANT: the bonus on the first AttackAmount attacks, then none.
    };
    if !pays {
        return none;
    }
    #[cfg(not(clash_plant = "enchant_scaled_by_carrier"))]
    let level = match calib.enchant_bonus_level {
        EnchantBonusLevel::Instigator => Some(s.level),
        EnchantBonusLevel::Carrier => Some(ents.level[a]),
        EnchantBonusLevel::Flat => None,
    };
    #[cfg(clash_plant = "enchant_scaled_by_carrier")]
    let level = {
        let _ = calib.enchant_bonus_level;
        Some(ents.level[a]) // PLANT: the bonus scaled at the carrier's level.
    };
    // A level-1 figure on the Rune Giant's ladder at `level`; a level the Rune Giant is not played at (the carrier's, under
    // carrier_level) keeps the level-1 figure.
    let scale = |base: i32| match level {
        Some(l) if calib.enchant_bonus_level == EnchantBonusLevel::Carrier && cards.level_multiplier(s.card, l).is_err() => base,
        Some(l) => cards.scaled(s.card, l, base).unwrap_or(base),
        None => base,
    };
    let part = |added: i32, m: i32| -> i32 {
        #[cfg(clash_plant = "enchant_multiplier_after_scaling")]
        {
            let _ = calib.enchant_multiplier;
            return scale(added) * m / PER_MILLE_I32; // PLANT: the per mille taken of the scaled bonus.
        }
        #[cfg(clash_plant = "enchant_multiplier_percent")]
        {
            let _ = calib.enchant_multiplier;
            return scale(added * m / PERCENT as i32); // PLANT: the table's values read as percents.
        }
        #[allow(unreachable_code)]
        match calib.enchant_multiplier {
            EnchantMultiplier::Level1ThenScaled => scale(added * m / PER_MILLE_I32),
            EnchantMultiplier::OfScaled => scale(added) * m / PER_MILLE_I32,
        }
    };
    let card = cards.get(ents.card[a]);
    let bonus = |m: i32| -> Bonus {
        let hit = part(def.added, m);
        #[cfg(not(clash_plant = "crown_bonus_from_added_damage"))]
        let crown = match calib.enchant_crown_bonus {
            EnchantCrownBonus::CrownColumn => part(def.added_crown, m),
            EnchantCrownBonus::AddedWithAttackerPercent => damage_against(EntityKind::PrincessTower, hit, card.crown_tower_damage_percent, calib.crown_rounding),
        };
        #[cfg(clash_plant = "crown_bonus_from_added_damage")]
        let crown = {
            let _ = (calib.enchant_crown_bonus, card);
            hit // PLANT: a crown tower takes the AddedDamage bonus.
        };
        Bonus { hit, crown }
    };
    let (direct, spark) = def.per_mille(ents.card[a]);
    (bonus(direct), bonus(spark))
}

/// `crate::card::PER_MILLE`, as the divisor the bonus arithmetic uses.
const PER_MILLE_I32: i32 = crate::card::PER_MILLE;

/// Add bonus (`hit`, `crown`) to the hits a splash just wrote (`hits`), in place: on every victim, or under
/// enchant.SPLASH_BONUS = primary_target_only on `primary` alone. Measured on client 15.535.29 (every_victim): a
/// Valkyrie's bonus swing gave its bonus to both victims. One Hit per victim, never a second one.
fn add_splash_bonus(ents: &Entities, calib: &Calib, hits: &mut [Hit], b: Bonus, primary: EntityId) {
    if b == Bonus::default() {
        return;
    }
    #[cfg(not(clash_plant = "splash_bonus_primary_only"))]
    let every = calib.enchant_splash_bonus == crate::state::EnchantSplashBonus::EveryVictim;
    #[cfg(clash_plant = "splash_bonus_primary_only")]
    let every = {
        let _ = calib.enchant_splash_bonus;
        false // PLANT: only the target the attack was aimed at takes the bonus.
    };
    for h in hits.iter_mut() {
        if every || h.target == primary {
            h.amount += b.on(ents.kind[h.target.index as usize]);
        }
    }
}

/// AN EVO BOMBER'S BOUNCES (`Projectile::bounce`): the bounces left, their length (subtiles), the point this flight
/// started from (the thrower's, then each landing's): the line a bounce goes on along, and every unit the throw's
/// landings have hit so far, sorted (a later landing spares them). `hit` is `default` so a battle saved before it loads.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct BounceHop {
    pub left: u8,
    pub range: i32,
    pub from: Vec2,
    #[serde(default)]
    pub hit: Vec<EntityId>,
}

/// A CHAINED SHOT'S HOPS (`Projectile::chain`): the hops left, the chain's radius (subtiles), every unit it has hit, in
/// order, and the ticks a hop still waits before its first step (CHAIN_HOP_WAIT_TICKS; 0 on the fired shot).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct ChainHop {
    pub left: u8,
    pub radius: i32,
    pub hit: Vec<EntityId>,
    #[serde(default)]
    pub wait: u8,
    /// THE EVO ELECTRO DRAGON'S CHAIN (card.rs `EvoChainDef`): endless, `hit` its last hits only. `default` so a battle
    /// saved before it loads.
    #[serde(default)]
    pub evo: Option<EvoHop>,
}

/// AN EVO ELECTRO DRAGON'S CHAIN (`ChainHop::evo`): this projectile's place in it (0: his shot) and the tick of his shot.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct EvoHop {
    pub n: u16,
    pub shot: u32,
}

/// A CHAINED SHOT'S HOP WAITS this many ticks on the target it hit before its first step, then flies at the shot's speed.
/// Measured on client 15.535.29 (Oracle's sp-chain-*: an Electro Dragon's shot, 2000 a tick, and an Electro Spirit's,
/// 1000): each next hit came 3 + ceil(hop / speed) ticks after the last, 16 hops of 420 to 3000.
pub const CHAIN_HOP_WAIT_TICKS: u8 = 3;

/// AN EVO ELECTRO DRAGON'S HOP after the first waits this many ticks on the unit it hit before its first step, under
/// combat.EVO_CHAIN_HOP_WAIT = client15535_two_ticks (state.rs `EvoChainHopWait`). Measured on client 15.535.29: its track
/// starts 2 ticks after the last one's landing, 67 of 77.
pub const EVO_CHAIN_HOP_WAIT_TICKS: u8 = 2;

/// THE NEXT TARGET OF A CHAINED SHOT (card.rs `ChainHitDef`): the closest enemy of `team` to the point `at` (the unit
/// the shot landed on, or under combat.CHAIN_HOP_DEAD_TARGET = client16402_hops_on_from_last_point the dead target's last
/// point), centre to centre and within the chain's radius, that the shot has not hit: alive, visible, above the ground,
/// in the air or on it as the shot hits (a crown tower included, as the default targets are). Ties by creation order.
/// combat.CHAIN_HOP_REACH: inclusive reaches a unit at exactly the radius; client16635_strict passes it over.
#[allow(clippy::too_many_arguments)]
pub fn chain_next(ents: &Entities, cards: &CardDb, calib: &Calib, tick: u32, team: Team, at: Vec2, hop: &ChainHop, hits_air: bool, hits_ground: bool) -> Option<EntityId> {
    let r2 = (hop.radius as i64) * (hop.radius as i64);
    // combat.CHAIN_HOP_REACH = client16635_strict: a unit at exactly the radius is passed over. Measured on client 16.635
    // (parity r101, the oracle's il-mg-16635 set): 966be339 t602, an Electro Dragon's shot on a deploying Knight passed
    // over a deploying Hero Ice Wizard exactly 4000 off; 626b9b83 t863, an Electro Spirit's on a Cannon passed over one
    // exactly 3000 off; the engine hopped to both, 0 against. PLANT (regression) chain_hop_reach_inclusive: the new arm
    // still reaches a unit at exactly the radius.
    #[cfg(not(clash_plant = "chain_hop_reach_inclusive"))]
    let strict = calib.chain_hop_reach == crate::state::ChainHopReach::Client16635Strict;
    #[cfg(clash_plant = "chain_hop_reach_inclusive")]
    let strict = false;
    // combat.CHAIN_HOP_SPECTRAL = client172612006_takes_spectral: an Evo Skeleton Army's Spectral (`army_spectral`) is a hop's
    // target as any visible enemy is, though its Invisible buff hides it from every other choice; the hop lands on it for
    // nothing (its NO_DAMAGE, `resolve`) and goes on from its point. Every other invisible unit (an Archer Queen's cape, a
    // hidden building) stays passed over. Measured on client 17.456 (recorded battles, RoyaleSim 0.1.75): an Electro Spirit's chain
    // through a crowd of soldiers and Spectrals took the nearest unit it had not hit at each of its 8 hops, Spectrals
    // included: from a soldier it went to a Spectral 908 off rather than a soldier 938 off, the Spectral kept its hitpoints,
    // and the next hop went on from the Spectral's point; skips_invisible took the soldier. PLANT (regression)
    // chain_hop_skips_spectral: the new arm still passes a Spectral over.
    #[cfg(not(clash_plant = "chain_hop_skips_spectral"))]
    let spectrals = calib.chain_hop_spectral == crate::state::ChainHopSpectral::Client172612006TakesSpectral;
    #[cfg(clash_plant = "chain_hop_skips_spectral")]
    let spectrals = false;
    (0..ents.capacity())
        .filter(|&j| ents.alive[j] && ents.hp[j] > 0 && ents.team[j] != team && !hop.hit.contains(&ents.id_of(j)))
        .filter(|&j| if ents.in_air(j) { hits_air } else { hits_ground })
        .filter(|&j| !ents.underground(j) && (!crate::target::invisible_at(calib, cards, ents, tick, j) || (spectrals && army_spectral(ents, cards, j))))
        .map(|j| (ents.pos[j].dist2(at), ents.creation_seq[j], j))
        .filter(|(d2, _, _)| if strict { *d2 < r2 } else { *d2 <= r2 })
        .min()
        .map(|(_, _, j)| ents.id_of(j))
}

/// AN EVO SKELETON ARMY'S SPECTRAL (card.rs `ArmyDef`): unit `j` is of its army's Spectral row, which takes no damage
/// (`CardDef::no_damage`), and carries that army's Spectral buff (`ArmyDef::spectral_buff`, the Invisible one it hangs on
/// itself for good). combat.CHAIN_HOP_SPECTRAL reads it (`chain_next`).
fn army_spectral(ents: &Entities, cards: &CardDb, j: usize) -> bool {
    let card = cards.get(ents.card[j]);
    card.no_damage
        && card.evo.as_ref().and_then(|v| v.army).is_some_and(|a| {
            a.spectral.unit == ents.card[j] && ents.buff_slots(j).iter().any(|s| !s.is_empty() && s.id - 1 == a.spectral_buff.buff)
        })
}

/// THE NEXT TARGET OF AN EVO ELECTRO DRAGON'S CHAIN (card.rs `EvoChainDef`): the closest enemy of `team` to unit `from`,
/// centre to centre within the chain's radius, not `from` itself, that is not one of the chain's last `remember` hits;
/// if there is none, the closest of those (a repeat). Alive, above the ground, in the air or on it as the shot hits,
/// visible unless `invisible`, and a crown tower only while `towers`. Ties by creation order.
#[allow(clippy::too_many_arguments)]
pub fn chain_next_remember(ents: &Entities, cards: &CardDb, calib: &Calib, tick: u32, team: Team, from: usize, hop: &ChainHop, remember: usize, towers: bool, invisible: bool, hits_air: bool, hits_ground: bool) -> Option<EntityId> {
    let r2 = (hop.radius as i64) * (hop.radius as i64);
    let recent = &hop.hit[hop.hit.len().saturating_sub(remember)..];
    let near = |j: usize| (ents.pos[j].dist2(ents.pos[from]), ents.creation_seq[j], j);
    // combat.EVO_CHAIN_HOP_REACH = inclusive: a unit at exactly the radius is reached.
    let within = |d2: i64| d2 <= r2;
    let cands: Vec<usize> = (0..ents.capacity())
        .filter(|&j| j != from && ents.alive[j] && ents.hp[j] > 0 && ents.team[j] != team)
        .filter(|&j| if ents.in_air(j) { hits_air } else { hits_ground })
        .filter(|&j| !ents.underground(j) && (invisible || !crate::target::invisible_at(calib, cards, ents, tick, j)))
        .filter(|&j| towers || !matches!(ents.kind[j], EntityKind::KingTower | EntityKind::PrincessTower))
        .filter(|&j| within(near(j).0))
        .collect();
    #[cfg(not(clash_plant = "evo_chain_no_repeat"))]
    let repeat = cands.iter().filter(|&&j| recent.contains(&ents.id_of(j))).map(|&j| near(j)).min();
    #[cfg(clash_plant = "evo_chain_no_repeat")]
    let repeat: Option<(i64, u32, usize)> = None; // PLANT (regression): the chain never repeats a target.
    cands.iter().filter(|&&j| !recent.contains(&ents.id_of(j))).map(|&j| near(j)).min().or(repeat).map(|(_, _, j)| ents.id_of(j))
}

/// The state of a straight shot (`Projectile::straight`). Distances SUBTILES. `Default` is a
/// one-way shot at the origin that holds nothing and has hit nothing (a spark is built from it).
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Straight {
    /// The attacker's centre at launch: the range, and a pingpong throw's distance, are
    /// measured from it.
    pub origin: Vec2,
    /// ProjectileRadius: an enemy is hit when its centre comes within this plus its radius.
    pub reach: i32,
    /// Pushback (0: none) and PushbackAll: a victim is pushed radially from the shot's centre.
    pub push: i32,
    pub push_all: bool,
    /// OnlyEnemies.
    pub only_enemies: bool,
    /// Ticks the shot still stands at its launch point after its creation tick before its
    /// first step (a fan pellet's release delay; 0 for a single shot).
    pub hold: i32,
    /// A PINGPONG throw's period in ticks (PingpongVisualTime / TICK_MS), 0 for a one-way
    /// shot. Nothing sets it while cards.json does not carry PingpongVisualTime.
    pub period: i32,
    /// The pingpong throw's start distance (ProjectileStartRadius).
    pub start: i32,
    /// Ticks since a pingpong throw (0 on its creation tick).
    pub t: i32,
    /// Every unit hit so far (on this leg, for a pingpong throw), kept sorted so the set --
    /// and the state hash -- is a function of who was hit, not of neighbour order.
    pub hit: Vec<EntityId>,
    /// THE SHOT IS GONE ON THE TICK IT HITS (calibration combat.PROJECTILE_COLLISIONS =
    /// client_columns on a CheckCollisions row: the Hunter's pellet). Every unit it reaches on
    /// that tick takes the hit; whether the client lets one pellet hit two units on one tick is
    /// unmeasured. False for every other shot, which flies on. Hashed only when set; absent in
    /// older snapshots = false.
    #[serde(default)]
    pub stop_on_hit: bool,
    /// THE THROWER OF A PINGPONG THROW (`period` > 0): while this shot is in flight its
    /// thrower's attack stands still, and it takes no new target (`throwers_out`). None on
    /// every one-way shot. Hashed only when set; absent in older snapshots = None.
    #[serde(default)]
    pub thrower: Option<EntityId>,
    /// combat.PINGPONG_CLOCK = client16635_thrower_hit_speed: the thrower's composed hit-speed tick read at the throw, ms
    /// (`period` and `t` are then ms: PingpongVisualTime and the ms elapsed). 0 on every other shot and under the old arm,
    /// where `period` and `t` count ticks. Hashed only when set; absent in older snapshots = 0.
    #[serde(default)]
    pub rate_ms: i32,
}

/// THE THROWERS WAITING FOR A PINGPONG THROW (combat.RANGE_PROJECTILE = straight_to_range on a
/// PingpongVisualTime row), by entity index: true for each live unit whose own throw is still
/// in `projectiles`. Empty when there is none, which is every tick of a battle without one.
///
/// Measured on client 15.535.29 (the Executioner's catalogue scenario, 3 throws) and in the
/// 16.402 corpus (the two Executioners of one battle, 11 throws): from the throw tick T through
/// T + 31 his attack progress stands at the value of the throw, and on T + 32 it takes its
/// first step again, so his throws are 49 ticks apart (247, 296, 345; 1403, 1452), not the 18
/// of HitSpeed 900. The throw is in flight for T .. T + 30 and is removed in the Projectile
/// phase of T + 31, which runs after that tick's Target and Attack phases, so "the throw is
/// still in the list" is the rule for all 32 ticks. While he waits he neither walks nor takes
/// a new target: a target killed on the way out reads none until T + 32 (359 -> 377 and
/// 1366 -> 1370), and he walks on T + 32 (377 and 1370).
pub fn throwers_out(ents: &Entities, projectiles: &[Projectile]) -> Vec<bool> {
    let mut out = Vec::new();
    #[cfg(clash_plant = "pingpong_thrower_unheld")]
    let projectiles: &[Projectile] = {
        let _ = projectiles;
        &[] // PLANT (regression): the thrower attacks on every HitSpeed while its throw is out, and walks off.
    };
    for p in projectiles {
        if let Some(t) = p.straight.as_ref().and_then(|s| s.thrower) {
            if ents.is_alive(t) {
                if out.is_empty() {
                    out = vec![false; ents.capacity()];
                }
                out[t.index as usize] = true;
            }
        }
    }
    out
}

/// combat.MULTIPLE_PROJECTILES = client_fan: the angle between neighbouring pellets of a fan,
/// degrees. Measured on client 15.535.29 on the Hunter (26 volleys: offsets 0, +7, -7, +14, -14,
/// +21, -21, +28, -28, +35 in creation order, to 0.06 degrees). The only row measured; another
/// MultipleProjectiles row may step otherwise.
pub const FAN_STEP_DEG: i64 = 7;

/// combat.MULTIPLE_PROJECTILES = client_fan: a pellet starts to move this many ticks after its
/// creation, drawn uniformly from the battle's Rng. Measured on client 15.535.29 on the Hunter:
/// 2 to 5 on all but one of about 250 pellets (a single 1). The client draws from its own
/// random stream, so the engine matches the range, not the order. The old arm of
/// combat.PROJECTILE_COLLISIONS; its new arm reads the row's RandomDelay instead (`release_hold`).
pub const FAN_RELEASE_TICKS: (i32, i32) = (2, 5);

/// combat.PROJECTILE_COLLISIONS = client_columns: the ticks a shot of a RandomDelay row stands
/// after its creation tick before its first step, ceil(U / TICK_MS) with U drawn uniformly from
/// 0..RandomDelay ms, one draw a shot, so its first step comes 1 + ceil(U / TICK_MS) ticks after
/// its creation. Measured on client 15.535.29 on the Hunter (RandomDelay 200, two battle seeds,
/// both sides): 136 pellet delays of 1-5 ticks, one of them 1 and 2-5 about equally often (36,
/// 28, 30 and 36 of the 130 in complete volleys), the spread of 1 + ceil(U / 50) for U uniform on
/// 0..200, whose 1 needs U = 0. The delays repeat by volley number on one seed, so they come from
/// the battle's random stream; that stream is the client's own, so the engine matches the law,
/// not the order. A row without RandomDelay stands 0 ticks and draws nothing.
fn release_hold(rng: &mut Rng, random_delay_ms: i32, tick_ms: i32) -> i32 {
    if random_delay_ms <= 0 {
        return 0;
    }
    let tick = tick_ms.max(1);
    #[cfg(not(clash_plant = "random_delay_unread"))]
    let u = rng.below(random_delay_ms as u32) as i32;
    #[cfg(clash_plant = "random_delay_unread")]
    let u = {
        let _ = rng;
        0 // PLANT (regression): the new arm reads no delay, so every shot steps on the tick after its creation.
    };
    (u + tick - 1) / tick
}

/// combat.DEPLOY_PROJECTILE = client_on_landing: the deploy projectile lands this many ticks
/// after the unit's first frame. Measured on client 15.535.29 on the Mega Knight (both sides:
/// first frame 259, the blow on 265). Whether it is a flight time (the row's Speed is 1000) or
/// a fixed delay is open; one card carries a deploy projectile.
pub const DEPLOY_PROJECTILE_DELAY_TICKS: i32 = 6;
/// combat.DEPLOY_PROJECTILE = client_on_landing_action_at_2: the deploy blow of a unit an ACTION makes (the Hero
/// Musketeer's turret, `fire_ability`) lands on the 2nd tick after its creation, measured on client 15.535.29.
pub const ACTION_DEPLOY_PROJECTILE_DELAY_TICKS: i32 = 2;

/// combat.SPAWN_PROJECTILE = client_spark_fan: the angle between neighbouring sparks of one landing,
/// degrees; the fan is centred on the carrier's flight line (`release_sparks`). Measured on client
/// 15.535.29 on the Firecracker (2 landings, 10 sparks: -32, -16, 0, +16, +32 to 0.05 degrees).
/// FirecrackerExplosion's SpawnRadius 80 over its SpawnCount 5 is also 16; one row cannot tell a
/// constant from that reading, so the constant is what is measured.
pub const SPARK_STEP_DEG: i64 = 16;

/// ONE TICK OF A FLYING PROJECTILE, a troop's, a building's or a crown tower's shot or a
/// spell's flight, under calibration combat.PROJECTILE_STEP. Returns the new position, `aim`
/// itself on the tick it arrives. `speed` is SUBTILES per tick. `team` is the projectile's
/// owner: the native arm reads positions on the native grid in that team's frame.
#[inline]
pub fn projectile_advance(step: ProjectileStep, pos: Vec2, aim: Vec2, speed: i32, frac: &mut Vec2, team: Team) -> Vec2 {
    match step {
        ProjectileStep::FractionCarry => advance(pos, aim, speed, frac).0,
        // client_native_truncated: path.rs `advance_client`, in native units, nothing carried.
        #[cfg(not(clash_plant = "projectile_step_carries_fraction"))]
        ProjectileStep::ClientNativeTruncated => {
            *frac = Vec2::default();
            advance_client(pos, aim, speed / K, team)
        }
        // PLANT (regression): the new arm steps exactly Speed and carries the remainder.
        #[cfg(clash_plant = "projectile_step_carries_fraction")]
        ProjectileStep::ClientNativeTruncated => {
            let _ = team;
            advance(pos, aim, speed, frac).0
        }
    }
}

/// `src` moved `amount` (SUBTILES) toward `tgt` by the client's arithmetic, in NATIVE units:
/// `src + trunc0(v * amount / isqrt(v.v))` with `v = tgt - src`, the result a whole native
/// position. A zero `v` takes the caster's forward axis. The start point of a shot under
/// combat.PROJECTILE_STEP = client_native_truncated and of every straight shot.
fn toward_native(src: Vec2, tgt: Vec2, amount: i32, team: Team) -> Vec2 {
    fan_aim(src, tgt, amount, 0, team)
}

/// The point `dist` (SUBTILES) from `src` on the bearing to `tgt` turned `deg` degrees
/// (positive = counter-clockwise in arena coordinates, the same for both seats: the client's
/// order is not mirrored), in NATIVE units: the aim point of a straight shot and of each
/// pellet of a fan. The turn is the integer rotation of `v = tgt - src` by fixed.rs
/// `cos_pi_frac` / `sin_pi_frac`; at 0 degrees it is exactly `src + trunc0(v * dist /
/// isqrt(v.v))`. `src` and `tgt` are read on the native grid in `team`'s frame (path.rs
/// `native_in_frame`), so a Red shot starts at the rotation of a Blue one.
fn fan_aim(src: Vec2, tgt: Vec2, dist: i32, deg: i64, team: Team) -> Vec2 {
    let (sx, sy) = (native_in_frame(src.x, team), native_in_frame(src.y, team));
    let (mut vx, mut vy) = (native_in_frame(tgt.x, team) - sx, native_in_frame(tgt.y, team) - sy);
    let mut n = isqrt(vx * vx + vy * vy);
    if n == 0 {
        (vx, vy, n) = (0, forward_dy(team) as i64, 1);
    }
    let (c, s) = (cos_pi_frac(deg, 180) as i128, sin_pi_frac(deg, 180) as i128);
    let (vx, vy) = (vx as i128, vy as i128);
    let (rx, ry) = (vx * c - vy * s, vx * s + vy * c);
    let den = (n as i128) * (TRIG_ONE as i128);
    let d = (dist / K) as i128;
    Vec2::new(((sx as i128 + rx * d / den) as i32) * K, ((sy as i128 + ry * d / den) as i32) * K)
}

/// combat.FAN_AIM_TURN = client16635_table_turn: the aim of a CheckCollisions fan pellet turned `deg` degrees off the
/// bearing from `src` to `tgt`, `dist` (SUBTILES) out, in NATIVE units: `v = tgt - src` turned by the 1024 sine table
/// (formation.rs `sin1024`), each axis truncated toward zero, then `src + trunc0(v' * dist / isqrt(v'.v'))`, scaled by
/// the turned vector's own length. At 0 degrees it is `fan_aim`'s point. Read on the native grid in `team`'s frame, as
/// `fan_aim` is. Measured on client 16.635 (parity r102, the oracle's il-mg-16635 set): 521 of 521 seen Hunter pellet
/// aims in 61 volleys (all of the far seat's), where `fan_aim` gives 70; the two part by up to 6 at the 6500 range.
pub fn fan_aim_table(src: Vec2, tgt: Vec2, dist: i32, deg: i64, team: Team) -> Vec2 {
    let (sx, sy) = (native_in_frame(src.x, team), native_in_frame(src.y, team));
    let (mut vx, mut vy) = (native_in_frame(tgt.x, team) - sx, native_in_frame(tgt.y, team) - sy);
    if vx == 0 && vy == 0 {
        (vx, vy) = (0, forward_dy(team) as i64);
    }
    let turn = deg as i32;
    let (c, s) = (i64::from(crate::formation::sin1024(turn + 90)), i64::from(crate::formation::sin1024(turn)));
    let (tx, ty) = ((c * vx - s * vy) / 1024, (s * vx + c * vy) / 1024);
    let len = isqrt(tx * tx + ty * ty).max(1);
    let d = i64::from(dist / K);
    Vec2::new(((sx + tx * d / len) as i32) * K, ((sy + ty * d / len) as i32) * K)
}

/// THE POWER SHOT'S SIDE COPIES (card.rs `PowerShotDef`; `fire`, right after the middle): `count` copies of `side`,
/// `distance` apart across the middle's line through its first point, each a straight shot of its own range from there
/// that stands a tick (`hold`) before its first step, as the client makes them on the tick after the middle. Measured on
/// client 15.535.29 (sp-form-EliteArcher-hero-s0): the middle's first frame t249, the copies' t250 at its first point 750
/// to each side, stepping 1,000 from t251.
fn power_copies(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, ti: usize, pw: crate::card::PowerShotDef, projectiles: &mut Vec<Projectile>) {
    let Some(middle) = projectiles.last().filter(|p| p.firer == Some(ents.id_of(a)) && p.straight.is_some()).cloned() else { return };
    let (team, src, tgt) = (ents.team[a], ents.pos[a], ents.pos[ti]);
    let base = fan_aim(src, tgt, 0, 0, team);
    let off = |d: i32, deg: i64| {
        let q = fan_aim(src, tgt, d, deg, team);
        Vec2::new(q.x - base.x, q.y - base.y)
    };
    let ahead = off(pw.side.shot.range, 0);
    let damage = own_damage(ents, cards, calib, a, cards.scaled(ents.card[a], ents.level[a], pw.side.damage).expect("level validated at spawn"));
    let crown_pct = own_crown_pct(ents, cards, a).unwrap_or(pw.side.crown_pct);
    let (push, push_all) = pw.side.shot.knockback.map_or((0, false), |k| (k.distance, k.all));
    for k in 0..pw.count {
        // Across the line, from -distance / 2 to +distance / 2 in `count` steps.
        let across = pw.distance * (2 * k - (pw.count - 1)) / 2;
        let side = if across >= 0 { off(across, 90) } else { off(-across, -90) };
        let pos = Vec2::new(middle.pos.x + side.x, middle.pos.y + side.y);
        projectiles.push(Projectile {
            pos,
            aim: Vec2::new(pos.x + ahead.x, pos.y + ahead.y),
            speed: pw.side.speed * calib.projectile_speed_to_subtiles_per_tick,
            damage,
            crown_pct,
            hits_air: pw.side.shot.hits_air,
            hits_ground: pw.side.shot.hits_ground,
            frac: Vec2::default(),
            straight: Some(Straight { origin: pos, reach: pw.side.shot.reach, push, push_all, only_enemies: pw.side.shot.only_enemies, hold: 1, period: 0, start: 0, t: 0, hit: Vec::new(), stop_on_hit: false, thrower: None, rate_ms: 0 }),
            tag: ObjTag::OTHER,
            ..middle.clone()
        });
    }
}

/// The offset of pellet `k` of a fan, degrees: 0, +7, -7, +14, -14, ... (`FAN_STEP_DEG`).
fn fan_offset_deg(k: i32) -> i64 {
    let m = ((k + 1) / 2) as i64 * FAN_STEP_DEG;
    if k % 2 == 1 {
        m
    } else {
        -m
    }
}

/// The projectiles one shot of `card` fires under combat.MULTIPLE_PROJECTILES.
fn fan_count(calib: &Calib, card: &CardDef) -> i32 {
    #[cfg(not(clash_plant = "fan_single_pellet"))]
    let n = card.multiple_projectiles.max(1);
    #[cfg(clash_plant = "fan_single_pellet")]
    let n = {
        let _ = card.multiple_projectiles;
        1 // PLANT (regression): the new arm fires one projectile a shot, as `one` does.
    };
    if calib.multiple_projectiles == MultipleProjectiles::ClientFan {
        n
    } else {
        1
    }
}

/// A pingpong throw's position `t` ticks after it (combat.RANGE_PROJECTILE = straight_to_range
/// on a PingpongVisualTime row), measured on client 15.535.29 on the Executioner's axe (within
/// 5): `start + (range - start) x sin(pi t / period)` from `origin` toward `apex`, the point
/// `range` out on the launch line, in NATIVE units. `origin` and `apex` are read on the
/// native grid in the thrower's frame (path.rs `native_in_frame`), so a Red throw is the rotation of a Blue one.
///
/// THE APEX TICK (t = period / 2) STANDS WHERE THE TICK BEFORE STOOD: the throw never reaches `range`. Client
/// 15.535.29 records the apex tick at the value one tick before it, and on client 16.402 it decides a hit: the
/// Executioner's axe of capture 20260920-082459 t3068 (period 30) stands on (2943, 15232), 6965 out, on t = 14, 15 and
/// 16. A Skeleton on (3969, 16333), 1504 from that point, is not hit and lives to strike the Princess on t3086; from
/// the apex, 7000 out on the same line, it would be 1479 away, inside the 1500 reach.
fn pingpong_pos(origin: Vec2, apex: Vec2, start: i32, t: i32, period: i32, team: Team) -> Vec2 {
    let t = if period > 0 && 2 * t == period { t - 1 } else { t };
    let (ox, oy) = (native_in_frame(origin.x, team), native_in_frame(origin.y, team));
    let (ux, uy) = (native_in_frame(apex.x, team) - ox, native_in_frame(apex.y, team) - oy);
    let range = isqrt(ux * ux + uy * uy).max(1);
    let start = (start / K) as i64;
    let d = start + (range - start) * sin_pi_frac(t as i64, period.max(1) as i64) / TRIG_ONE;
    Vec2::new(((ox + ux * d / range) as i32) * K, ((oy + uy * d / range) as i32) * K)
}

/// Damage after the crown-tower reduction, if the victim is a crown tower. Damage
/// and percent are non-negative, so every mode is a plain integer division.
#[inline]
pub fn damage_against(kind: EntityKind, amount: i32, crown_pct: i32, rounding: CrownRounding) -> i32 {
    if !kind.is_crown_tower() {
        return amount;
    }
    let n = (amount as i64) * (crown_pct as i64);
    #[cfg(clash_plant = "ct_floor")]
    let rounding = {
        // PLANT (regression): a truncating crown-tower reduction.
        let _ = rounding;
        CrownRounding::Floor
    };
    (match rounding {
        CrownRounding::CeilKeptShare => (n + PERCENT - 1) / PERCENT,
        CrownRounding::Floor => n / PERCENT,
        CrownRounding::RoundHalfUp => (n + PERCENT / 2) / PERCENT,
    }) as i32
}

/// Append a hit on every enemy of `team` whose hitbox edge is within `radius`
/// of `center`. Victim order does not matter: the buffer is summed.
///
/// ON RETURN `scratch` HOLDS EXACTLY THE VICTIMS THAT WERE HIT, compacted in
/// place out of the neighbour list the spatial hash filled. It is not a
/// convenience: `apply_attack_buff` rides this list, and an earlier version read
/// the RAW neighbour query -- `radius + hash.max_radius()` around the centre,
/// unfiltered -- so an Ice Spirit's freeze landed on the attacker's own team and on
/// units outside the splash disc
/// (`tests/status.rs::an_attack_buff_lands_on_the_splash_victims_only`).
#[allow(clippy::too_many_arguments)]
pub fn splash(
    ents: &Entities,
    hash: &SpatialHash,
    team: Team,
    center: Vec2,
    radius: i32,
    hits_air: bool,
    hits_ground: bool,
    amount: i32,
    crown_pct: i32,
    rounding: CrownRounding,
    out: &mut DamageBuffer,
    scratch: &mut Vec<u32>,
) {
    splash_passing(ents, hash, team, center, radius, hits_air, hits_ground, amount, crown_pct, rounding, out, scratch, None);
}

/// `splash`, passing over a landed guard in its bodiless window (combat.GUARD_LANDING_AREA = client16402_bodiless_passed_over,
/// entity.rs `landing_unscanned`): `pass` is (this tick, a unit's shot, the shot's own target, which is exempt).
#[allow(clippy::too_many_arguments)]
pub fn splash_passing(
    ents: &Entities,
    hash: &SpatialHash,
    team: Team,
    center: Vec2,
    radius: i32,
    hits_air: bool,
    hits_ground: bool,
    amount: i32,
    crown_pct: i32,
    rounding: CrownRounding,
    out: &mut DamageBuffer,
    scratch: &mut Vec<u32>,
    pass: Option<(u32, bool, Option<EntityId>)>,
) {
    splash_passing_sq(ents, hash, team, center, radius, hits_air, hits_ground, amount, crown_pct, rounding, out, scratch, pass, None, false);
}

/// `splash_passing`, a crown tower reached by its square when `crown_square` is set, its half-side spells.CROWN_SQUARE_HALF_SIDE's
/// rule (combat.TROOP_SPLASH_CROWN_REACH =
/// client16635_crown_square_strict: half-side 1000, the distance from `center` to it strictly below `radius`, spell.rs
/// `in_crown_square`). Measured on client 16.635 (parity r95, the oracle's il-mg-16635 set: an Ice Wizard's splash 2617 from a
/// princess tower's centre and 1293 from its square took it and slowed it, 4 battles; 5 first divergences). PLANT (regression)
/// troop_splash_crown_disc: the new arm still reaches it by the disc.
///
/// `building_square` (combat.TROOP_SPLASH_BUILDING_REACH = client172612006_square_strict, `Calib::splash_building_square`): an
/// ordinary building is reached by its square too, half-side its collision radius, strictly. Measured on client 17.456: a
/// Hero Ice Wizard's shot landing 2,768 from a Goblin Hut's centre (past 1500 + 1000) and 1,396 from its square took its 143
/// off it, a Skeleton Dragon's 2,223 from a Cannon's and 1,450 from its square its 241, and a Wizard's 1,595 from a Cannon's
/// square nothing.
#[allow(clippy::too_many_arguments)]
pub fn splash_passing_sq(
    ents: &Entities,
    hash: &SpatialHash,
    team: Team,
    center: Vec2,
    radius: i32,
    hits_air: bool,
    hits_ground: bool,
    amount: i32,
    crown_pct: i32,
    rounding: CrownRounding,
    out: &mut DamageBuffer,
    scratch: &mut Vec<u32>,
    pass: Option<(u32, bool, Option<EntityId>)>,
    crown_square: Option<crate::state::CrownSquareHalfSide>,
    building_square: bool,
) {
    #[cfg(clash_plant = "troop_splash_crown_disc")]
    let crown_square: Option<crate::state::CrownSquareHalfSide> = {
        let _ = crown_square;
        None
    };
    // the square's corner stands half-side x 1.415 from a tower's centre
    let broad = match crown_square {
        Some(r) => hash.max_radius().max(crate::spell::crown_square_corner(r, hash.max_radius())),
        None => hash.max_radius(),
    };
    let broad = if building_square { broad.max(hash.max_radius() * 1415 / 1000 + 1) } else { broad };
    hash.neighbours_within(ents, center, radius + broad, scratch);
    let mut kept = 0usize;
    for i in 0..scratch.len() {
        let v = scratch[i] as usize;
        if ents.team[v] == team || ents.hp[v] <= 0 {
            continue;
        }
        if let Some((t, shot, own)) = pass {
            if own != Some(ents.id_of(v)) && ents.landing_unscanned(v, t, shot) {
                continue;
            }
            // spells.AREA_NEWBORN = client16635_unseen_until_next: a splash or a blast passes over a unit made during its tick.
            if ents.unindexed(v, t) {
                continue;
            }
        }
        #[cfg(clash_plant = "acquire_delay_blocks_splash")]
        if ents.acquirable_from[v] > 0 {
            continue; // PLANT: a unit under targeting.SPAWNED_UNIT_ACQUIRE_DELAY is spared by a splash.
        }
        if if ents.in_air(v) { !hits_air } else { !hits_ground } {
            continue;
        }
        let reached = if let (Some(r), true) = (crown_square, ents.kind[v].is_crown_tower()) {
            crate::spell::in_crown_square_half(center, ents.pos[v], crate::spell::crown_square_half(r, ents, v), radius)
        } else if building_square && ents.kind[v] == EntityKind::Building {
            crate::spell::in_square(center, ents.pos[v], ents.radius[v], radius)
        } else if hash.strict_circles() {
            crate::fixed::in_range_edge_strict(center, ents.pos[v], radius, ents.radius[v])
        } else {
            in_range_edge(center, ents.pos[v], radius, ents.radius[v])
        };
        if reached {
            out.hits.push(Hit { target: ents.id_of(v), amount: damage_against(ents.kind[v], amount, crown_pct, rounding), ignores_hide: false, own: false, shot: false });
            scratch[kept] = v as u32;
            kept += 1;
        }
    }
    // PLANT (regression): the earlier scratch, the RAW neighbour query, so an
    // attack buff rides it onto the attacker's own team and past the splash disc.
    #[cfg(not(clash_plant = "buff_on_raw_neighbours"))]
    scratch.truncate(kept);
    #[cfg(clash_plant = "buff_on_raw_neighbours")]
    let _ = kept;
}

/// What one entity's attack step decided. Applied by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackStep {
    pub phase: AttackPhase,
    /// The progress counter (progress_credit) or the ms elapsed in `phase`
    /// (windup_load_time).
    pub ms: i32,
    /// The load timer (progress_credit only; 0 under windup_load_time).
    pub load_ms: i32,
    pub fired_at: Option<EntityId>,
    /// The charged snap fired this hit (charge.CHARGED_HIT_TIMING): the charge is
    /// consumed at the snap itself, whatever charge.RESET_ON_ATTACK says about an
    /// ordinary hit.
    pub charge_snapped: bool,
}

/// status.NO_ATTACK_BUFF = client17456_swing_cleared_load_runs: does entity `a` carry a buff whose row sets NO_ATTACK
/// (status.rs `BuffDef::no_attack`: the Barbarian King's pull's BarbarianKing_Stun_special_no_reset on Sparky and the Evo
/// Inferno Dragon, client 17.456.261210 on)? While it does, the attack step starts no swing and drops the one under way on
/// every tick (`attack_step_progress`, `attack_step_windup`): the unit's target stays and its load timer runs as an idle
/// unit's. No buff of an older table carries the tag, so on those tables this is false (the not_read arm).
#[inline]
pub fn no_attack_buffed(ents: &Entities, cards: &CardDb, a: usize) -> bool {
    // PLANT (tests/barbarian_king.rs) no_attack_buff_unread: the tag is not read; a held Sparky and Evo Inferno Dragon
    // attack through the pull.
    #[cfg(clash_plant = "no_attack_buff_unread")]
    {
        let _ = (ents, cards, a);
        false
    }
    #[cfg(not(clash_plant = "no_attack_buff_unread"))]
    ents.buffs_of(&cards.buffs, a).any(|b| b.no_attack)
}

/// Advance entity a's attack state by one tick, reading only. Dispatches on
/// calibration combat.ATTACK_CYCLE.
pub fn attack_step(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, can_act: bool) -> AttackStep {
    attack_step_scaled(ents, cards, calib, a, can_act, 100)
}

/// `attack_step` with the progress advance scaled to `advance_pct` percent (combat.TOWER_TROOP_BURST: the Dagger
/// Duchess's slot multiplier, state.rs `burst_step`); 100 is `attack_step`. The windup cycle ignores it.
pub fn attack_step_scaled(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, can_act: bool, advance_pct: i32) -> AttackStep {
    match calib.attack_cycle {
        AttackCycle::ProgressCredit => attack_step_progress(ents, cards, calib, a, can_act, advance_pct),
        AttackCycle::WindupLoadTime => attack_step_windup(ents, cards, calib, a, can_act),
    }
}

/// DOES UNIT `a`'s SWING AT `t` GO ON from where the two stand: `t` in its attack's reach, or the swing under way? Read by its
/// attack step, and by the Target phase a hit's stun still lets run (status.REFLECT_HOLD_START, state.rs `phase_target_with`).
pub fn swing_goes_on(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, t: EntityId) -> bool {
    let card = cards.get(ents.card[a]);
    let ti = t.index as usize;
    // targeting.VARIABLE_DAMAGE_WALK_REACH: a unit that walked on the previous tick (it still holds a walking goal,
    // entity.rs `route_goal`) is gated at the reach it walks to, which adds no own radius for an Inferno Dragon under
    // client16402_no_own_radius_walking (target.rs `walking_own_radius`); a standing one at Range + both radii.
    // client16402_deploy_end_walks_every_row: a just-deployed unit that has not walked yet is gated so too (`walks_for_reach`).
    let own = if walks_for_reach(
        calib,
        card,
        ents.deploy_ms[a],
        ents.move_ticks[a],
        ents.reach_settled.get(a).copied().unwrap_or(false),
        ents.walked_prev.get(a).copied().unwrap_or(false),
        ents.route_goal[a].is_some(),
    ) { walking_own_radius(calib, card, ents.radius[a]) } else { ents.radius[a] };
    let in_range = in_attack_range(calib, ents.pos[a], attack_reach(ents, card, a), own, ents.pos[ti], ents.radius[ti]);
    // THE HIT-STARTED TEST, `progress % HitSpeed > TICK_MS` -- a FLAT constant and
    // not the buffed advance, so a slowed unit's swing is still under way. `>=
    // TICK_MS` would be off by one and reachable on EVERY cycle of EVERY card: a
    // fire leaves the progress on an exact multiple of HitSpeed, so the tick after
    // the cycle restarts has remainder exactly 50 (Knight 1250 % 1200, Prince
    // 1450 % 1400, Musketeer 1050 % 1000), which is "not started" and lets the
    // range gate cancel (combat.ATTACK_CYCLE's boundary note).
    // combat.HIT_STARTED_FLAG = client172612006_cleared_by_hit: nor is one under way on the step after a hit (`phase`
    // Cooldown, which the hit's own step leaves), however far that step ran past it. At 50 a step a hit leaves at most 50,
    // so both readings agree; a raged Berserker's 150 a step can leave 100. Measured on client 17.456: 8 of 8 raged
    // Berserkers whose target had stepped out of reach as such a hit landed stopped and walked after it (one hit at progress
    // 4,900 of 600 a swing, its target then 2,056 off against a reach of 2,000: progress 0 on the next tick), and 18 of 18
    // past reach later in the swing ran on. The reference engine writes the flag after each step and clears it at the hit.
    let hit_started = ents.attack_ms[a] % card.hit_speed_ms.max(1) > calib.tick_ms && !(calib.hit_clears_started() && ents.attack_phase[a] == AttackPhase::Cooldown);
    in_range || hit_started
}

/// DOES UNIT `a`'s LOAD TIMER STAND ON THIS TICK FOR A HOLD (combat.LOAD_TIMER_TARGET_LOSS)? Read by its attack step, and by
/// the post-kill wait under combat.POST_KILL_WAIT_CLOCK = client16635_visits_from_removal, which counts the ticks it runs
/// (state.rs `phase_target_with`).
pub fn load_timer_held(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize) -> bool {
    // combat.LOAD_TIMER_TARGET_LOSS = client15535_stands_while_held: a unit stunned, frozen or knocked back keeps its load
    // timer on every tick of the hold (client 15.535.29: 10-tick stuns 33 of 33, 22-tick freezes 39 of 39; every loss
    // with no hold ran on).
    // PLANT (regression) held_load_runs_on: the new arm's held unit still runs its timer down.
    // A knockback LADDER (`push_active`) is not a hold: the timer runs on through it (client 15.535.29,
    // ladder_load_census.py: 108 of 112 ladders over a running timer ran on; the 4 that stood were the Hero Giant's slap,
    // whose flight is a stun, `held`).
    // PLANT (regression) ladder_load_stands: the new arm still holds the timer through a ladder.
    #[cfg(not(clash_plant = "ladder_load_stands"))]
    let knock_holds = ents.knocked(a) && !ents.push_active[a];
    #[cfg(clash_plant = "ladder_load_stands")]
    let knock_holds = ents.knocked(a);
    // combat.LOAD_TIMER_TARGET_LOSS = client16402_hit_hold_lag: the same hold, but the first tick of a hold a hit's buff
    // landed (entity.rs `load_hold` 3, state.rs `apply_effects`) runs the timer once more.
    #[cfg(not(clash_plant = "held_load_runs_on"))]
    let stands = matches!(
        calib.load_timer_target_loss,
        crate::state::LoadTimerTargetLoss::Client16402HitHoldLag
    ) && (ents.held(&cards.buffs, a, calib.full_stop_buff_is_stun) || knock_holds)
        && !(calib.load_timer_target_loss == crate::state::LoadTimerTargetLoss::Client16402HitHoldLag && ents.load_hold[a] == 3);
    #[cfg(clash_plant = "held_load_runs_on")]
    let stands = false;
    // knockback.UPPERCUT_FLIGHT_HOLD = client16402_reset_from_hit_plus_1: a thrown unit's timer runs on through its flight's hold
    // (Entities::throw_flight), as through a knock ladder.
    let stands = stands && !ents.throw_flight.get(a).copied().unwrap_or(false);
    // combat.PRESS_LOAD_TIMER = client16402_runs_through_cast: the Little Prince's timer runs through his press's cast while he
    // holds a target (Entities::press_load_runs).
    // client16402_runs_unless_stunned: it runs every tick of the cast, whatever his target, unless a hold landed on him in it
    // (Entities::press_stun_ms).
    let cast_runs = ents.press_load_runs.get(a).copied().unwrap_or(false)
        && match calib.press_load_timer {
            crate::state::PressLoadTimer::Client16402RunsThroughCast => ents.target[a].is_some(),
            crate::state::PressLoadTimer::Client16402RunsUnlessStunned | crate::state::PressLoadTimer::Client16402RunsEveryCast => {
                ents.press_stun_ms.get(a).copied().unwrap_or(0) == 0
            }
        };
    stands && !cast_runs
}

/// What unit `a`'s attack progress gains on a tick it runs, ms, scaled to `advance_pct` percent (`attack_step_scaled`).
pub fn attack_advance(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, advance_pct: i32) -> i32 {
    // THE PROGRESS ADVANCE (combat.HIT_SPEED_BUFF = progress_scaled): the counter
    // gains the HitSpeedMultiplier composition of TICK_MS, not TICK_MS -- 65 under
    // Rage, 35 under an Ice Wizard's slow -- and when that is <= 0 the whole step is
    // skipped, so a -100 Freeze holds the cycle exactly where it stands. The LOAD
    // timer is NOT scaled: a flat 50 comes off it every tick.
    // rider.MOUNT_BUFFS_ON_CLOCK = client16635_mount_buffs: an attached rider's clock reads its mount's buffs too (entity.rs
    // `clock_buffed`). Measured on client 16.635 (parity r96, the oracle's il-mg-16635 set: on 308 of 308 ticks where a Ram
    // Rider's rider and Ram both advanced, the rider's advance equalled the Ram's, 126 at 35 and 182 at 50; 17 slowed runs
    // each began the tick after a chill or a Hero Ice Wizard shot on the Ram, the rider untouched). PLANT (regression)
    // rider_mount_buffs_unread: the new arm still reads the rider's own buffs alone.
    #[cfg(not(clash_plant = "rider_mount_buffs_unread"))]
    let mount = calib.mount_buffs_on_clock == MountBuffsOnClock::Client16635MountBuffs;
    #[cfg(clash_plant = "rider_mount_buffs_unread")]
    let mount = false;
    let tick = match calib.hit_speed_buff {
        HitSpeedBuff::ProgressScaled if mount => ents.clock_buffed(&cards.buffs, a, Sel::HitSpeed, calib.tick_ms),
        HitSpeedBuff::ProgressScaled => ents.buffed(&cards.buffs, a, Sel::HitSpeed, calib.tick_ms),
        HitSpeedBuff::None => calib.tick_ms,
    };
    // combat.TOWER_TROOP_BURST: the slot's multiplier on the composed advance, floored (Rage: 65 x 90 % = 58).
    if advance_pct == 100 {
        tick
    } else {
        tick * advance_pct / 100
    }
}

/// THE SHIPPED CYCLE (combat.ATTACK_CYCLE = progress_credit; module doc), the
/// attack pass of one tick for entity `a`:
///
///   load -= 50, clamped at 0
///   no target -> progress 0, not attacking
///   in_range = ATTACK_RANGE_RULE(target)
///   hit_started = progress % HitSpeed > 50
///   attack this tick iff in_range || hit_started
///     else: progress = 0, stop attacking
///   attacking:
///     progress == 0 && !charged (a fresh cycle):
///       LoadTime <= HitSpeed: progress = LoadTime - load; load = LoadTime
///       LoadTime >  HitSpeed: wait while load > HitSpeed (progress stays 0),
///                             else progress = 0, load = 0
///       then progress += 50
///     charged: progress += HitSpeed - progress % HitSpeed, the charge consumed
///     else: progress += 50
///   fire iff progress / HitSpeed grew
///     the fire sets load = LoadTime
///
/// The corpus shows exactly this: on the frame a unit starts attacking a fresh
/// target its progress reads LoadTime + 50 and its load timer LoadTime (1690 of
/// 2024 entries; the rest are spawned units filed under their spawner's card),
/// the first projectile leaves (HitSpeed - LoadTime) / 50 - 1 ticks later (911 of
/// 1004: Musketeer 13, Archers 9, Bomber 3, the princess tower 15, the king 9),
/// and a re-entry within LoadTime of the last hit reads LoadTime + 50 - (load - 50)
/// (113 of 172). `AttackPhase::Windup` = attacking with the swing under way (the
/// target lock, the Path phase's hold), `Cooldown` = attacking on the hit tick
/// (the unit stands; next tick the range gates the next cycle), `Idle` = not
/// attacking. Not modelled: a hit-speed buff (Rage's HitSpeedMultiplier),
/// per-target ranges. The dash's hit is not this cycle's: state.rs `phase_path16402` lands it
/// (combat.DASH_ATTACK). LoadFirstHit (the Sparky) is combat.LOAD_FIRST_HIT's: under
/// load_time_from_deploy_end the load timer leaves the deploy at LoadTime (state.rs
/// `load_first_hit_on_deployed`) and this same entry formula times the first launch from the
/// deploy end. SpecialRange (the Fisherman's hook) is combat.SPECIAL_HOOK's, which runs in
/// place of this step while the special is under way (state.rs `special_step`).
fn attack_step_progress(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, can_act: bool, advance_pct: i32) -> AttackStep {
    let card = cards.get(ents.card[a]);
    // combat.LOST_TARGET_SHOT = client16402_point_first_attack_fires: a lost first attack's swing runs on at the corpse
    // (entity.rs `lost_target`, written under that arm only).
    let target = ents.target[a].filter(|t| ents.is_alive(*t)).or(ents.lost_target[a]);
    // THE PROGRESS ADVANCE (combat.HIT_SPEED_BUFF, `attack_advance`): when it is <= 0 the whole step is skipped, so a -100
    // Freeze holds the cycle exactly where it stands. The LOAD timer is NOT scaled: a flat 50 comes off it every tick.
    let tick = attack_advance(ents, cards, calib, a, advance_pct);
    let hs = card.hit_speed_ms;
    let lt = card.load_time_ms.max(0);
    // combat.LOAD_TIMER_TARGET_LOSS = client15535_stands_after_walk_loss: a unit holding after a walking loss keeps its
    // load timer (entity.rs `load_hold` 2; 2 is written under that arm alone).
    // PLANT (regression) load_hold_unread: the hold is not read; the timer runs on.
    #[cfg(not(clash_plant = "load_hold_unread"))]
    let held = ents.load_hold[a] == 2;
    #[cfg(clash_plant = "load_hold_unread")]
    let held = false;
    let held = held || load_timer_held(ents, cards, calib, a);
    let mut load = if held { ents.attack_load_ms[a] } else { (ents.attack_load_ms[a] - calib.tick_ms).max(0) };
    let phase = ents.attack_phase[a];
    let mut progress = ents.attack_ms[a];
    // combat.LOAD_FIRST_HIT_LEAVE = client15535_windup_refunded: a LoadFirstHit unit leaving its attack before the attack
    // fires (its progress short of HitSpeed) gets the entry's windup back: its load timer reads LoadTime less its
    // progress, floored at 0, so a Sparky charged before the lock is charged again. Measured on client 15.535.29, every
    // Sparky leave before a fire: sp-il-8b9b t880 (progress 3450, load -450 then 0; relocked on t891 with progress 3050),
    // sp-il-04cb t1870 (progress 1500, load 1500). Every other unit's timer runs on.
    #[cfg(not(clash_plant = "load_first_hit_leave_runs_on"))]
    let refund = card.load_first_hit
        && matches!(calib.load_first_hit_leave, LoadFirstHitLeave::Client15535WindupRefunded | LoadFirstHitLeave::Client15535RefundAtDeath)
        && progress > 0
        && progress < card.hit_speed_ms;
    #[cfg(clash_plant = "load_first_hit_leave_runs_on")]
    let refund = false; // PLANT (regression): the leaving Sparky's timer runs on from its entry's reset.
    let refunded = if refund { Some((card.load_time_ms.max(0) - progress).max(0)) } else { None };
    let idle = |load| AttackStep { phase: AttackPhase::Idle, ms: 0, load_ms: refunded.unwrap_or(load), fired_at: None, charge_snapped: false };
    if tick <= 0 {
        // The composed advance is 0: a -100 HitSpeedMultiplier (a freeze). The
        // PROGRESS holds, but the LOAD TIMER does NOT: its decrement, max(load - 50,
        // 0), runs every tick before any of this, held or not (combat.ATTACK_CYCLE).
        // An earlier version held the load timer too, which made a unit frozen
        // mid-cooldown keep its whole remaining reload, so its first hit after the
        // hold came LoadTime / 50 ticks late.
        return AttackStep { phase, ms: progress, load_ms: load, fired_at: None, charge_snapped: false };
    }
    if !can_act {
        // Deploying, stunned, mid-ladder, leaping, under ground, an inactive king:
        // the counters hold (status.STUN_ATTACK_TIMER_MODEL = pause; a landed push
        // already reset the cycle in `apply_effects` under knockback.ATTACK_RESET).
        return AttackStep { phase, ms: progress, load_ms: load, fired_at: None, charge_snapped: false };
    }
    // status.NO_ATTACK_BUFF = client17456_swing_cleared_load_runs (`no_attack_buffed`): under a NO_ATTACK buff the unit
    // starts no swing and the one under way is dropped, as a swing that leaves its target is (Idle, progress 0; a
    // LoadFirstHit unit's windup refunded under combat.LOAD_FIRST_HIT_LEAVE), on every tick it lasts; its target stays and
    // its load timer runs (the decrement above). A reference engine's targeting visit clears the attack under the tag
    // each step, keeps the reference and runs the load countdown.
    if no_attack_buffed(ents, cards, a) {
        return idle(load);
    }
    let Some(t) = target else { return idle(load) };
    if hs <= 0 {
        return idle(load);
    }
    if !swing_goes_on(ents, cards, calib, a, t) {
        return idle(load);
    }
    let cycle_before = progress / hs;
    // charge.CHARGED_HIT_TIMING = client16402_after_a_charged_step: no snap on the tick after the run-up completed (the swing that
    // starts then is plain and spends the charge, state.rs). PLANT (regression) charged_hit_on_completion_tick: it snaps.
    #[cfg(not(clash_plant = "charged_hit_on_completion_tick"))]
    let fresh = calib.charged_hit_timing == ChargedHitTiming::Client16402AfterAChargedStep && ents.charge_fresh.get(a).copied().unwrap_or(false);
    #[cfg(clash_plant = "charged_hit_on_completion_tick")]
    let fresh = false;
    let snap = ents.charged[a]
        && card.charge.is_some()
        && calib.charged_hit_timing == ChargedHitTiming::Client16402AfterAChargedStep
        && !fresh;
    let mut charge_snapped = false;
    // combat.INSTANT_HIT = client16635_rounds_up: a hero's instant hit takes the progress to the next whole HitSpeed on this step,
    // whatever the step's own length (state.rs `set_instant_hit`).
    let instant = ents.instant_hit.get(a).copied().unwrap_or(false);
    if progress == 0 && !snap && !instant {
        if lt <= hs {
            progress = lt - load;
            load = lt;
        } else if load > hs {
            // LoadTime longer than a cycle: the unit stands attacking until its
            // reload is within one cycle.
            return AttackStep { phase: AttackPhase::Windup, ms: 0, load_ms: load, fired_at: None, charge_snapped: false };
        } else {
            load = 0;
        }
        progress += tick;
    } else if snap {
        progress += hs - progress % hs;
        charge_snapped = true;
    } else if instant {
        progress += hs - progress % hs;
    } else {
        progress += tick;
    }
    let fired = progress / hs > cycle_before;
    if fired {
        load = lt;
    }
    AttackStep {
        phase: if fired { AttackPhase::Cooldown } else { AttackPhase::Windup },
        ms: progress,
        load_ms: load,
        fired_at: if fired { Some(t) } else { None },
        charge_snapped,
    }
}

/// THE EARLIER CYCLE (combat.ATTACK_CYCLE = windup_load_time): a LoadTime
/// windup on entering range, the hit, then HitSpeed - LoadTime of cooldown; a
/// charged unit winds up like any other (charge.CHARGED_HIT_TIMING's
/// after_load_time_windup, whatever the key says under this arm). Refuted by the
/// live corpus on every first hit (the key's provenance); kept runnable.
fn attack_step_windup(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, can_act: bool) -> AttackStep {
    let card = cards.get(ents.card[a]);
    // combat.LOST_TARGET_SHOT = client16402_point_first_attack_fires: a lost first attack's swing runs on at the corpse
    // (entity.rs `lost_target`, written under that arm only).
    let target = ents.target[a].filter(|t| ents.is_alive(*t)).or(ents.lost_target[a]);
    let mut phase = ents.attack_phase[a];
    let mut ms = ents.attack_ms[a];
    let load = card.load_time_ms.max(0);
    let cooldown = (card.hit_speed_ms - load).max(0);
    let in_range = |t: EntityId| {
        let ti = t.index as usize;
        in_attack_range(calib, ents.pos[a], attack_reach(ents, card, a), ents.radius[a], ents.pos[ti], ents.radius[ti])
    };
    let out = |phase, ms, fired_at| AttackStep { phase, ms, load_ms: 0, fired_at, charge_snapped: false };
    if !can_act {
        return out(phase, ms, None);
    }
    // status.NO_ATTACK_BUFF (`no_attack_buffed`): no swing starts, the one under way is dropped.
    if no_attack_buffed(ents, cards, a) {
        return out(AttackPhase::Idle, 0, None);
    }
    let tick = calib.tick_ms;
    match phase {
        AttackPhase::Idle => {
            if let Some(t) = target {
                if in_range(t) {
                    phase = AttackPhase::Windup;
                    ms = tick;
                }
            }
        }
        AttackPhase::Windup => {
            if target.is_none() {
                // Target died mid-windup: the swing is lost.
                return out(AttackPhase::Idle, 0, None);
            }
            ms += tick;
        }
        AttackPhase::Cooldown => {
            ms += tick;
            if ms >= cooldown {
                match target {
                    Some(t) if in_range(t) => {
                        phase = AttackPhase::Windup;
                        ms -= cooldown;
                    }
                    _ => return out(AttackPhase::Idle, 0, None),
                }
            }
        }
    }
    if phase == AttackPhase::Windup && ms >= load {
        if let Some(t) = target {
            return out(AttackPhase::Cooldown, ms - load, Some(t));
        }
    }
    out(phase, ms, None)
}

/// Does attacker `a`'s swing at entity `ti` land as its attack selector's MELEE entry (card.rs `AttackSelectDef`)?
/// The entry chosen at the swing's start (entities `attack_seq`, state.rs `select_attack`), unless the target is now
/// in the air and the melee branch takes ground targets only. The one test `fire` and state.rs `phase_attack_for`
/// share, so the hit and the bookkeeping around it never disagree about which entry fired.
#[inline]
pub fn melee_chosen(ents: &Entities, a: usize, ti: usize, sel: crate::card::AttackSelectDef) -> bool {
    ents.attack_seq[a] == 1 && melee_target_ok(ents, ti, sel)
}

/// THE SELECTOR'S GROUND CLAUSE (`target_is_ground`; card.rs `AttackSelectDef::ground_only`): an air target never
/// takes the melee entry. Measured on client 15.535.29: 24 of 24 swings at a Lava Hound and its Pups were shots,
/// one of them with the Hound overhead at 1248. Read by state.rs `select_attack` and by `melee_chosen`.
#[inline]
pub fn melee_target_ok(ents: &Entities, ti: usize, sel: crate::card::AttackSelectDef) -> bool {
    #[cfg(clash_plant = "bayonet_on_air")]
    {
        let _ = (ents, ti, sel);
        return true; // PLANT: the ground clause dropped.
    }
    #[allow(unreachable_code)]
    !(sel.ground_only && ents.in_air(ti))
}

/// THE ATTACK'S REACH for the range gate of the attack cycle: the card's Range, or while an Evo Musketeer aims a snipe
/// (entities `attack_seq` 1 on a card with a snipe; state.rs `snipe_pass`) the snipe entry's CustomRange.
#[inline]
pub fn attack_reach(ents: &Entities, card: &crate::card::CardDef, a: usize) -> i32 {
    match (card.evo.as_ref().and_then(|v| v.snipe), card.evo.as_ref().and_then(|v| v.spear)) {
        (Some(sn), _) if ents.attack_seq[a] == 1 => sn.reach,
        // An Evo Elite Barbarian holding its spear on a target out of melee reach (state.rs `spear_pass`).
        (_, Some(sp)) if ents.attack_seq[a] == 1 => sp.max,
        _ => card.range,
    }
}

/// THE TARGET OF A SHOT WHOSE TARGET IS GONE, put down by a copy (state.rs `scenario_projectile_in_flight`): no entity
/// is ever this one (`Entities::is_alive` reads it as dead), so the shot flies on to its aim, as one whose target died.
pub const GONE_TARGET: EntityId = EntityId { index: u32::MAX, generation: u32::MAX };

/// How an attack of `card` stands to a copy's shot in flight (state.rs `scenario_projectile_in_flight`), by the branch
/// of `fire` its plain attack takes and what its shots carry later: "flies" (one shot, homing or keeping its aim, whose
/// fire makes all of it), or why one is refused: "no_projectile" (a melee or instant hit), "kamikaze" (the firer goes
/// with its shot, so it is never on the board to fire it), "straight" (a straight shot or a fan of them,
/// combat.RANGE_PROJECTILE = straight_to_range or MULTIPLE_PROJECTILES = client_fan: each flies a line from its launch
/// and hits what it passes), "hops" (a chain or a bounce, card.rs `ChainHitDef`, `BounceDef`, `EvoChainDef`: a hop in
/// flight carries the hops and victims behind it, which no shot made fresh has), "form_shot" (an evolution whose count
/// remakes some of its shots after the fire, state.rs `evo_after_fire`: the Evo Musketeer's snipe, the Evo Princess's
/// freezing volley, the Evo Archer's far shot) or "warp_shot" (a hero whose warp remakes its shots, `strike_after_fire`).
pub fn shot_kind(cards: &CardDb, calib: &Calib, card: u16) -> &'static str {
    let c = cards.get(card);
    if c.projectile.is_none() {
        return "no_projectile";
    }
    if c.kamikaze {
        return "kamikaze";
    }
    let custom = calib.custom_first_projectile == CustomFirstProjectile::ClientFirstOfVolley && c.custom_first_projectile.is_some();
    if !custom && c.range_shot.is_some() && (calib.range_projectile == RangeProjectile::StraightToRange || fan_count(calib, c) > 1) {
        return "straight";
    }
    let evo = c.evo.as_ref();
    if c.chain_hit.is_some() || evo.is_some_and(|v| v.bounce.is_some() || v.chain.is_some()) {
        return "hops";
    }
    if evo.is_some_and(|v| v.snipe.is_some() || v.freeze_volley.is_some() || v.far_shot.is_some()) {
        return "form_shot";
    }
    if matches!(c.ability.as_ref().map(|a| &a.effect), Some(crate::card::AbilityEffect::Warp(_))) {
        return "warp_shot";
    }
    "flies"
}

/// DOES UNIT `a`'S ATTACK, STARTING ON THIS TICK, START WITH ITS LOAD TIMER RUN OUT (combat.LOST_TARGET_SHOT_ENTRY =
/// client16635_flag_at_entry)? Read before the attack pass writes the step's timers. A row whose LoadTime is longer than its
/// HitSpeed starts once the timer is within one HitSpeed.
// Ported from crforge core/src/main/java/org/crforge/core/pathfinding/target/AttackTimerAdvance.java @ 1f4243c4aec474199ba83edc329b651686c350c6 (https://github.com/voonhous/crforge), adapted
// (AttackTimerAdvance.advance; Apache-2.0, see THIRD_PARTY_NOTICES.md)
pub fn entry_loaded(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize) -> bool {
    let card = cards.get(ents.card[a]);
    let held = ents.load_hold[a] == 2 || load_timer_held(ents, cards, calib, a);
    let load = if held { ents.attack_load_ms[a] } else { (ents.attack_load_ms[a] - calib.tick_ms).max(0) };
    let left = if card.load_time_ms <= card.hit_speed_ms { 0 } else { card.hit_speed_ms };
    // PLANT (regression) lost_shot_partial_credit: an attack started a tick or two short of its full load counts too.
    let left = left + if cfg!(clash_plant = "lost_shot_partial_credit") { 2 * calib.tick_ms } else { 0 };
    load <= left
}

/// Is unit `a`'s due direct hit at `target` one cancelled for distance, the target more than
/// targeting.LOGIC_CANCEL_HIT_FROM_LONG_DISTANCE_RANGE past its reach on this tick's start positions
/// (combat.HIT_BEYOND_CANCEL_RANGE = no_damage; `fire` voids it)? The hit's hooks ask it: the Evo Knight's guard
/// (status.IDLE_BUFF) and the buffs after hits (status.AFTER_HIT_BUFF_ON_MISS).
pub fn direct_hit_cancelled(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, target: EntityId) -> bool {
    let (card, ti) = (cards.get(ents.card[a]), target.index as usize);
    calib.hit_beyond_cancel_range == HitBeyondCancelRange::NoDamage
        && card.projectile.is_none()
        && !ents.kind[a].is_building()
        && !in_attack_range(calib, ents.pos[a], card.range + calib.cancel_hit_from_long_distance_range, ents.radius[a], ents.pos[ti], ents.radius[ti])
}

/// combat.LAUNCH_BEYOND_CANCEL_RANGE (`fire` has the rule and its evidence): is unit `a`'s due launch at `target` one that is not
/// made, the target more than targeting.LOGIC_CANCEL_HIT_FROM_LONG_DISTANCE_RANGE past its reach?
pub fn launch_cancelled(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, target: EntityId) -> bool {
    let (card, ti) = (cards.get(ents.card[a]), target.index as usize);
    cfg!(not(clash_plant = "launch_beyond_cancel_launched"))
        && calib.launch_beyond_cancel_range != LaunchBeyondCancelRange::Launched
        && card.projectile.is_some()
        && !card.kamikaze
        && card.attack_select.is_none()
        && card.evo.is_none()
        && !ents.kind[a].is_crown_tower()
        && !in_attack_range(
            calib,
            ents.pos[a],
            card.range + calib.cancel_hit_from_long_distance_range,
            ents.radius[a],
            kept_point(ents, calib, a, target).unwrap_or(ents.pos[ti]),
            ents.radius[ti],
        )
}

/// Turn a completed windup into damage: a projectile, or an instant hit.
///
/// `rng` is drawn only for the release delays of a fan (combat.MULTIPLE_PROJECTILES =
/// client_fan), so a battle under the shipped arms consumes nothing from it here.
/// `bolts` are the extra bolts of this attack (combat.MULTIPLE_TARGETS =
/// client_bolts_per_target, state.rs `extra_bolts`), empty under the shipped arm.
/// `tick` is the tick being run: a CheckCollisions shot's creation-tick test reads which of the
/// hits already written this tick Resolve will land (`killed_this_tick`).
#[allow(clippy::too_many_arguments)]
pub fn fire(
    ents: &Entities,
    hash: &SpatialHash,
    cards: &CardDb,
    calib: &Calib,
    a: usize,
    target: EntityId,
    dmg: &mut DamageBuffer,
    fx: &mut EffectBuffer,
    projectiles: &mut Vec<Projectile>,
    scratch: &mut Vec<u32>,
    rng: &mut Rng,
    client_rng: &mut Option<u32>,
    bolts: &[EntityId],
    tick: u32,
) {
    let card = cards.get(ents.card[a]);
    let ti = target.index as usize;
    // combat.LOST_TARGET_SHOT = client172612006_kept_point: where this shot goes (`kept_point`). Its target's live point on
    // every shot but a lost swing's, whose target's slot may hold another unit by now.
    let at = kept_point(ents, calib, a, target).unwrap_or(ents.pos[ti]);
    // combat.LAUNCH_BEYOND_CANCEL_RANGE = not_launched, the projectile half of combat.HIT_BEYOND_CANCEL_RANGE: a projectile
    // attacker's due launch whose target stands more than targeting.LOGIC_CANCEL_HIT_FROM_LONG_DISTANCE_RANGE past its
    // reach (Range + both radii; start-of-tick positions, Attack runs before Move) is not made: no projectile, no extra
    // bolt, nothing it would carry. The cycle (the load timer reset as on a launch) and the target are the caller's and
    // are kept. Measured on client 16.402 (20260920-071744 t1983): a Lava Pup's swing at a Goblin 2,393 past reach ended
    // with no projectile, where 1,259 due launches (seats apart) stood within 633 past. Crown towers
    // (targeting.TOWER_CANCEL_HIT_FROM_LONG_DISTANCE_RANGE), kamikazes, selector cards (their melee entry) and evolved
    // forms launch as before.
    // PLANT (regression) launch_beyond_cancel_launched: the new arm still launches past the cancel range.
    if launch_cancelled(ents, cards, calib, a, target) {
        return;
    }
    // THE ENCHANT BONUS of this attack (`enchant_bonus`): zero for every attacker that carries no enchant and on every
    // attack of one that is not its bonus attack. It rides every hit the attack deals, one Hit per victim.
    let (direct, spark) = enchant_bonus(ents, cards, calib, a);
    // THE ATTACK'S BUFF (card.rs `CardDef::attack_buff`): a projectile carries it to
    // its arrival tick, an instant hit applies it here. The per-pulse amount is the
    // ATTACKER's level-scaled figure, computed once, because the victim does not know
    // the attacker's level.
    let atk_buff = card.attack_buff.map(|b| cards.said(b));
    // THE HERO ELECTRO WIZARD'S SURGE (card.rs `SurgeDef`): an attack of its entry (`attack_seq` 1, set by his button:
    // state.rs `fire_ability`) lands his ZapFreeze for the entry's own time (CustomBuffOnDamageTime) in place of the row's.
    #[cfg(not(clash_plant = "surge_stun_unread"))]
    let atk_buff = match card.ability.as_ref().map(|x| &x.effect) {
        Some(crate::card::AbilityEffect::Surge(sg)) if ents.attack_seq[a] == 1 => atk_buff.map(|b| BuffApply { time_ms: sg.stun_ms, ..b }),
        _ => atk_buff,
    };
    // combat.DIRECT_HIT_BUFF_COUNTDOWN = client15535_landing_tick: the buff an INSTANT hit lands (below: the melee entry,
    // the single-target hit, its extra bolts, the instant splash) is counted down on its landing tick, as one landing in
    // the attacker's turn is; a projectile carries `atk_buff` whole to its arrival.
    // PLANT (regression) direct_hit_buff_full_time: the new arm's instant hit still lands its whole time.
    #[cfg(not(clash_plant = "direct_hit_buff_full_time"))]
    let landing_tick = calib.direct_hit_buff_countdown == DirectHitBuffCountdown::Client15535LandingTick;
    #[cfg(clash_plant = "direct_hit_buff_full_time")]
    let landing_tick = false;
    let direct_buff = atk_buff.map(|b| if landing_tick { BuffApply { time_ms: (b.time_ms - calib.tick_ms).max(0), ..b } } else { b });
    let atk_pulse = match atk_buff {
        None => 0,
        // An unscalable level falls back to the level-1 figure, as before
        // status.BUFF_PULSE_AMOUNT had a second arm; the closure cannot fail.
        Some(b) => cards.buffs[b.buff as usize]
            .pulse_amount(calib.buff_pulse_amount, |m| {
                Ok::<i32, ()>(cards.scaled(ents.card[a], ents.level[a], m).unwrap_or(m))
            })
            .unwrap_or(0),
    };
    // THE CHARGED HIT (card.rs `ChargeDef`; calibration charge.SPECIAL_LEVEL_SCALING):
    // a charged unit's hit is DamageSpecial INSTEAD of Damage -- a replacement, not
    // an addition (DamageSpecial is exactly 2 x Damage on every 2018 charge row, the
    // relation DashDamage has where replacement is unambiguous). Everything else
    // about the hit is the ordinary one: the card's range, its crown-tower percent
    // (100 on all three), no knockback (AttackPushBack is blank on them). The
    // caller (state.rs phase_attack) consumes the charge right after this call.
    let amount = match (ents.charged[a], card.charge) {
        (true, Some(ch)) => {
            // THE EVO BATTLE RAM'S FOLLOW-UP BUMP (card.rs `RamDef::follow_up_special`, the 17.456.261210 content on): a
            // charged hit of its entry 1 (`attack_seq` 1, set by its first landed hit: state.rs `phase_attack`) deals the
            // entry's DamageSpecialOverride in place of the row's DamageSpecial, level-scaled the same way below.
            // PLANT (tests/evo_ram_follow_up.rs) ram_follow_up_damage_unread: entry 1's charged hit deals DamageSpecial.
            #[cfg(not(clash_plant = "ram_follow_up_damage_unread"))]
            let special = match card.evo.as_ref().and_then(|v| v.ram).and_then(|r| r.follow_up_special) {
                Some(f) if ents.attack_seq[a] == 1 => f,
                _ => ch.damage_special,
            };
            #[cfg(clash_plant = "ram_follow_up_damage_unread")]
            let special = ch.damage_special;
            #[cfg(clash_plant = "charge_damage_ignores_level")]
            {
                let _ = calib.charge_special_level_scaling;
                special // PLANT: the level-1 DamageSpecial at every level.
            }
            #[cfg(not(clash_plant = "charge_damage_ignores_level"))]
            match calib.charge_special_level_scaling {
                // A level-1 stat like every other; the level was validated at spawn
                // (state.rs spawn_now scaled hitpoints through the same table).
                ChargeLevelScaling::ScaleSpecialBase => cards.scaled(ents.card[a], ents.level[a], special).expect("level validated at spawn"),
                ChargeLevelScaling::TwiceScaledDamage => ((ents.damage[a] as i64) * (special as i64) / (card.damage.max(1) as i64)) as i32,
            }
        }
        _ => stage_damage(ents, cards, calib, a),
    };
    // THE CARRIER'S OWN BUFF (status.rs `BuffDef::damage_pct`, `char_crown_pct`; the Hero Berserker's rage): the hit
    // is scaled by the strongest DamageMultiplier the attacker carries, and a crown tower takes the buff's own percent
    // of it in place of the card's. Nothing moves for a unit without such a buff.
    // THE EVO ARCHER'S POWER SHOT (card.rs `FarShotDef`): an attack of her far entry (`attack_seq` 1, state.rs
    // `select_attack`) deals her Projectile2's level-scaled Damage in place of her own.
    #[cfg(not(clash_plant = "far_shot_never"))]
    let amount = match card.evo.as_ref().and_then(|v| v.far_shot) {
        Some(fs) if ents.attack_seq[a] == 1 => cards.scaled(ents.card[a], ents.level[a], fs.damage).expect("level validated at spawn"),
        _ => amount,
    };
    // THE HERO ELECTRO WIZARD'S SURGE (card.rs `SurgeDef`): an attack of its entry deals its Damage, level-scaled on his own
    // ladder, in place of his own; its crown share is the surge buff's while that is on (`own_crown_pct`, below).
    #[cfg(not(clash_plant = "surge_damage_unread"))]
    let amount = match card.ability.as_ref().map(|x| &x.effect) {
        Some(crate::card::AbilityEffect::Surge(sg)) if ents.attack_seq[a] == 1 => cards.scaled(ents.card[a], ents.level[a], sg.damage).expect("level validated at spawn"),
        _ => amount,
    };
    let amount = own_damage(ents, cards, calib, a, amount);
    let pct = own_crown_pct(ents, cards, a).unwrap_or(card.crown_tower_damage_percent);
    // THE EVO ELITE BARBARIANS' SPEAR (card.rs `SpearDef`; state.rs `spear_pass`): an attack of the thrown entry
    // (`attack_seq` 1) throws the spear at the target, a homing shot from the spear's start radius at its own speed and
    // level-scaled damage, releasing the card's area as it flies and where it lands (`step_projectiles`). Measured on
    // client 15.535.29 (sp-form-AngryBarbarians-evo-s0): the spear leaves 196-200 ahead of its thrower on the fire tick,
    // steps 600 a tick and takes 284 off a level-11 Knight (111 on the ladder) on its arrival.
    #[cfg(not(clash_plant = "spear_never_thrown"))]
    let throws = card.evo.as_ref().and_then(|v| v.spear).filter(|_| ents.attack_seq[a] == 1);
    #[cfg(clash_plant = "spear_never_thrown")]
    let throws: Option<crate::card::SpearDef> = None; // PLANT (regression): the member strikes in melee on every attack.
    if let Some(sp) = throws {
        let (pos, fresh) = launch_point(ents, calib, sp.start_radius, 0, false, false, a, ents.pos[ti]);
        projectiles.push(Projectile {
            team: ents.team[a],
            pos,
            target,
            aim: ents.pos[ti],
            fixed: false,
            speed: sp.speed * calib.projectile_speed_to_subtiles_per_tick,
            damage: cards.scaled(ents.card[a], ents.level[a], sp.damage).expect("level validated at spawn"),
            crown_pct: sp.crown_pct,
            splash: 0,
            hits_air: card.attacks_air,
            hits_ground: card.attacks_ground,
            frac: Vec2::default(),
            fresh,
            buff: None,
            pulse: 0,
            firer_card: Some(ents.card[a]),
            firer: Some(ents.id_of(a)),
            deflected: false,
            flight_start: None,
            held: false,
            straight: None,
            hook: None,
            bonus: 0,
            bonus_crown: 0,
            carrier: None,
            release: (card.projectile_area.is_some() || card.shot_unit().is_some()).then(|| (ents.card[a], ents.level[a])),
            buff_first: false,
            src_level: ents.level[a],
            enchant: None,
            trail: Some(SpearTrail { card: ents.card[a], level: ents.level[a], steps: 0, next: 0 }),
            chain: None,
            bounce: None,
            pancake: false,
            doom_eta: None,
            push: None,
            ground_ms: 0,
            ground_onset_ms: 0,
            net_guard: false,
            no_deflect: false,
            // the spear is its attack entry's Projectile (the thrown entry, `attack_seq` 1)
            tag: ObjTag::fired(ents.attack_seq[a], false),
        });
        return;
    }
    let splash_r = if card.area_damage_radius > 0 {
        card.area_damage_radius
    } else {
        card.projectile.map(|p| p.radius).unwrap_or(0)
    };
    // THE ATTACK SELECTOR'S MELEE ENTRY (card.rs `AttackSelectDef`; the Three Musketeers' bayonet), chosen for this
    // swing by state.rs `select_attack`: an instant hit of its own damage on the target and no projectile. Measured on
    // client 15.535.29: 314 = 123 x 256 % at level 11 on a Giant, landing on the frame a ranged member of the same
    // LoadTime would shoot. Its crown-tower share is the card's own (100); a bayonet on a crown tower is unmeasured. A
    // melee choice whose target is now flying (a retarget within the swing) fires the projectile: the filter's ground
    // clause cannot hold for it. An enchanted member's bonus attack carries the enchant bonus on this hit as on any
    // direct hit (`enchant_bonus`; a bayonet under an enchant is unmeasured).
    if let Some(sel) = card.attack_select {
        if melee_chosen(ents, a, ti, sel) {
            let amount = cards.scaled(ents.card[a], ents.level[a], sel.melee_damage).expect("level validated at spawn");
            dmg.hits.push(Hit { target, amount: damage_against(ents.kind[ti], amount, pct, calib.crown_rounding) + direct.on(ents.kind[ti]), ignores_hide: false, own: false, shot: false });
            if let Some(b) = direct_buff {
                fx.buffs.push(BuffHit { by_hit: true, src_level: ents.level[a], before_damage: card.attack_buff_first, ..BuffHit::plain(target, b, b.time_ms, atk_pulse) });
            }
            return;
        }
    }
    if let Some(p) = card.projectile {
        // combat.CUSTOM_FIRST_PROJECTILE = client_first_of_volley: the attack's projectile is
        // the card's CustomFirstProjectile row when that is a row of its own (the Princess's
        // PrincessProjectile: 66 at level 1, Radius 2000, Speed 600, air and ground), with
        // ITS damage, splash radius, speed, filters and crown percent. Measured on client
        // 15.535.29 (both sides): her first volley takes 168 off two Goblins about 1,200 apart
        // on one frame. The volley's other MultipleProjectiles - 1 are her Projectile column,
        // the damage-less PrincessProjectileDeco, and are not fired: they would change
        // nothing the simulation computes, and their layout (GroupProjectiles) is unmeasured.
        #[cfg(not(clash_plant = "custom_first_projectile_unread"))]
        let custom: Option<CustomShotDef> = match calib.custom_first_projectile {
            CustomFirstProjectile::ClientFirstOfVolley => card.custom_first_projectile,
            CustomFirstProjectile::NotRead => None,
        };
        #[cfg(clash_plant = "custom_first_projectile_unread")]
        let custom: Option<CustomShotDef> = {
            let _ = calib.custom_first_projectile;
            None // PLANT (regression): the new arm fires the Projectile column, the Princess's decoration.
        };
        // combat.RANGE_PROJECTILE = straight_to_range, and combat.MULTIPLE_PROJECTILES =
        // client_fan: a row with a ProjectileRange fires straight shots (`Straight`).
        // THE HERO MAGIC ARCHER'S POWER SHOT (card.rs `PowerShotDef`): an attack of its entry 1 (`attack_seq`, set by its
        // button: state.rs `fire_ability`) fires the middle arrow, its speed, damage, crown share and straight block in
        // place of the row's own, and its side copies beside it (`power_copies`).
        #[cfg(not(clash_plant = "power_shot_unread"))]
        let power = match card.ability.as_ref().map(|x| &x.effect) {
            Some(crate::card::AbilityEffect::DecoyWarp(d)) if ents.attack_seq[a] == 1 => Some(d.power),
            _ => None,
        };
        #[cfg(clash_plant = "power_shot_unread")]
        let power: Option<crate::card::PowerShotDef> = None; // PLANT: the hero's own arrow on every attack.
        if let (None, Some(rs)) = (custom, power.map(|pw| pw.middle.shot).or(card.range_shot)) {
            let (amount, pct, speed) = match power {
                Some(pw) => {
                    let base = cards.scaled(ents.card[a], ents.level[a], pw.middle.damage).expect("level validated at spawn");
                    (own_damage(ents, cards, calib, a, base), own_crown_pct(ents, cards, a).unwrap_or(pw.middle.crown_pct), pw.middle.speed)
                }
                None => (amount, pct, p.speed),
            };
            let pellets = fan_count(calib, card);
            #[cfg(not(clash_plant = "range_projectile_unread"))]
            let straight_arm = calib.range_projectile == RangeProjectile::StraightToRange;
            #[cfg(clash_plant = "range_projectile_unread")]
            let straight_arm = {
                let _ = calib.range_projectile;
                false // PLANT (regression): the new arm aims a range row's shot at its target, as to_target.
            };
            if straight_arm || pellets > 1 {
                let team = ents.team[a];
                // Start-of-tick positions: Attack runs before Move.
                let (src, tgt) = (ents.pos[a], at);
                // The start point and its timing are combat.PROJECTILE_LAUNCH's; a straight
                // shot's arithmetic is always the client's native one.
                let (pos, fresh) = match calib.projectile_launch {
                    ProjectileLaunch::StartRadiusNextTick => (toward_native(src, tgt, card.projectile_start_radius, team), true),
                    ProjectileLaunch::AttackerCentreSameTick => (src, false),
                };
                // A pingpong row (PingpongVisualTime) throws one shot out and back.
                // combat.PINGPONG_CLOCK = client16635_thrower_hit_speed: the clock in ms at the thrower's composed hit-speed
                // tick read at the throw (`step_straight`). Measured on client 16.635 (parity r96, the oracle's il-mg-16635
                // set: 223 Executioner throws; 202 of 202 unslowed axes lived 31 frames, 21 of 21 thrown at 35 lived 44 and
                // their throwers stepped again on the throw + 45, 1 of 1 at 65 lived 25). PLANT (regression)
                // pingpong_clock_unscaled: the new arm's clock runs at TICK_MS whatever the thrower's buffs.
                #[cfg(not(clash_plant = "pingpong_clock_unscaled"))]
                let pp_rate = ents.buffed(&cards.buffs, a, Sel::HitSpeed, calib.tick_ms).max(1);
                #[cfg(clash_plant = "pingpong_clock_unscaled")]
                let pp_rate = calib.tick_ms;
                let pp_ms = calib.pingpong_clock == PingpongClock::Client16635ThrowerHitSpeed;
                let (period, rate_ms) = match rs.pingpong_ms {
                    Some(ms) if pellets == 1 && pp_ms => (ms.max(1), pp_rate),
                    Some(ms) if pellets == 1 => ((ms / calib.tick_ms.max(1)).max(1), 0),
                    _ => (0, 0),
                };
                let (push, push_all) = rs.knockback.map_or((0, false), |k| (k.distance, k.all));
                // combat.PROJECTILE_COLLISIONS = client_columns: the row's CheckCollisions,
                // ProjectileStartExtraRadius and RandomDelay; under not_read none of them.
                let columns = calib.projectile_collisions == crate::state::ProjectileCollisions::ClientColumns;
                #[cfg(not(clash_plant = "check_collisions_fly_on"))]
                let stop_on_hit = columns && rs.check_collisions;
                #[cfg(clash_plant = "check_collisions_fly_on")]
                let stop_on_hit = {
                    let _ = rs.check_collisions;
                    false // PLANT (regression): the new arm lets a CheckCollisions shot fly on after its hit, as not_read.
                };
                #[cfg(not(clash_plant = "start_extra_radius_unread"))]
                let start_extra = if columns { rs.start_extra } else { 0 };
                #[cfg(clash_plant = "start_extra_radius_unread")]
                let start_extra = {
                    let _ = rs.start_extra;
                    0 // PLANT (regression): the new arm's creation-tick test reaches ProjectileRadius alone.
                };
                // combat.RANDOM_DELAY_STREAM = client15535_battle_stream: a RandomDelay shot's delay is a draw of the client's
                // battle generator (state.rs `client_draw`, which a replay syncs to the capture), one draw a shot in the fan's
                // order and one more before the next shot. Measured on client 15.535.29: every complete Hunter volley, 56 of
                // 56, 19 draws a volley of 10, the even ones the shots' delays (sp-f4-hunterG0 t444: from 4014919791 the
                // first steps 5, 4, 2, 5, 5, 3, 4, 5, 2, 4 ticks after the volley's creation, and 3699668171 after).
                #[cfg(not(clash_plant = "random_delay_engine_stream"))]
                let stream = calib.random_delay_stream == RandomDelayStream::Client15535BattleStream;
                #[cfg(clash_plant = "random_delay_engine_stream")]
                let stream = false; // PLANT (regression): the delays still draw from the engine's own generator.
                // combat.FAN_AIM_TURN = client16635_table_turn: a CheckCollisions fan pellet's aim is turned by the 1024 sine
                // table and scaled by its own length (`fan_aim_table`). Measured on client 16.635 (parity r102, the
                // oracle's il-mg-16635 set): 521 of 521 seen Hunter pellet aims; `fan_aim` gave 5e219b15's +7 pellet
                // (1311, 7410) for the client's (1311, 7405), so it passed an Ice Wizard 801 from its centre on t1290 that
                // the client's hit at 799. PLANT (regression) fan_aim_exact_turn: the new arm still turns exactly.
                #[cfg(not(clash_plant = "fan_aim_exact_turn"))]
                let table_turn = pellets > 1 && rs.check_collisions && calib.fan_aim_turn == crate::state::FanAimTurn::Client16635TableTurn;
                #[cfg(clash_plant = "fan_aim_exact_turn")]
                let table_turn = false;
                for k in 0..pellets {
                    // Each pellet of a fan is aimed at ProjectileRange on its own offset from
                    // the bearing to the target and released 2-5 ticks after its creation
                    // (`FAN_RELEASE_TICKS`); a single shot on the bearing, released at once.
                    // Under combat.PROJECTILE_COLLISIONS = client_columns a RandomDelay row's
                    // shot is released by its own draw instead (`release_hold`).
                    let aim = if table_turn {
                        fan_aim_table(src, tgt, rs.range, fan_offset_deg(k), team)
                    } else {
                        fan_aim(src, tgt, rs.range, fan_offset_deg(k), team)
                    };
                    #[cfg(not(clash_plant = "fan_pellets_unheld"))]
                    let hold = if columns && stream && rs.random_delay_ms > 0 {
                        let tk = calib.tick_ms.max(1);
                        let u = crate::state::client_draw(client_rng, rng, rs.random_delay_ms as u32) as i32;
                        if k + 1 < pellets {
                            crate::state::client_draw(client_rng, rng, 0);
                        }
                        (u + tk - 1) / tk
                    } else if columns {
                        release_hold(rng, rs.random_delay_ms, calib.tick_ms)
                    } else if pellets > 1 {
                        rng.range(FAN_RELEASE_TICKS.0, FAN_RELEASE_TICKS.1) - 1
                    } else {
                        0
                    };
                    #[cfg(clash_plant = "fan_pellets_unheld")]
                    let hold = {
                        let _ = (&rng, FAN_RELEASE_TICKS, release_hold);
                        0 // PLANT (regression): every pellet moves on the tick after its creation.
                    };
                    let mut shot = Projectile {
                        team,
                        pos,
                        target,
                        aim,
                        speed: speed * calib.projectile_speed_to_subtiles_per_tick,
                        damage: amount,
                        crown_pct: pct,
                        splash: 0,
                        hits_air: rs.hits_air,
                        hits_ground: rs.hits_ground,
                        frac: Vec2::default(),
                        fresh,
                        buff: atk_buff,
                        pulse: atk_pulse,
                        firer_card: Some(ents.card[a]),
                        firer: Some(ents.id_of(a)),
                        deflected: false,
                        flight_start: None,
                        held: false,
                        carrier: None,
                        fixed: false,
                        straight: Some(Straight {
                            origin: src,
                            reach: rs.reach,
                            push,
                            push_all,
                            only_enemies: rs.only_enemies,
                            hold,
                            period,
                            start: card.projectile_start_radius,
                            t: 0,
                            hit: Vec::new(),
                            stop_on_hit,
                            // A pingpong throw holds its thrower until it is back (`throwers_out`).
                            thrower: if period > 0 { Some(ents.id_of(a)) } else { None },
                            rate_ms,
                        }),
                        hook: None,
                        release: None,
                        buff_first: card.attack_buff_first,
                        src_level: ents.level[a],
                        enchant: None,
                        bonus: direct.hit,
                        bonus_crown: direct.crown,
                        trail: None,
                        chain: None,
                        bounce: None,
                        pancake: false,
                        doom_eta: None,
                        push: None,
                        ground_ms: 0,
                        ground_onset_ms: 0,
                        net_guard: false,
                        no_deflect: false,
                        tag: ObjTag::fired(ents.attack_seq[a], false),
                    };
                    // THE CREATION TICK'S TEST (a one-way shot born on its launch point): the
                    // launch point against the start-of-tick positions, measured on client
                    // 15.535.29 (a boulder hit 1428 from its launch point on the tick it was
                    // created). A pingpong throw first tests on the next tick, against this
                    // tick's position (`step_straight`).
                    // combat.PROJECTILE_COLLISIONS = client_columns: this test alone reaches
                    // ProjectileRadius + ProjectileStartExtraRadius (`start_extra`), measured on
                    // client 15.535.29 on the Hunter: whole volleys landed on their creation tick on
                    // a Knight 1280-1295 and a Giant 1555 from the launch point, and none on a Knight
                    // 2009 or a Giant 1834 out, so the reach less the victim's radius lies in
                    // 805-1084; 300 + 650 = 950. A CheckCollisions shot that hits here is gone
                    // before it is ever seen. The pellets are tested in creation order, each
                    // after the hits of the ones before it: a pellet whose victim those hits have
                    // killed passes it (`killed_this_tick`) and flies on.
                    if fresh && period == 0 {
                        if let Some(s) = shot.straight.as_mut() {
                            s.reach += start_extra;
                        }
                        let knocks_from = fx.knocks.len();
                        let hit = straight_hits(ents, hash, cards, calib, &mut shot, pos, dmg, fx, scratch, tick);
                        if let Some(s) = shot.straight.as_mut() {
                            s.reach -= start_extra;
                        }
                        // knockback.CREATION_HIT_KNOCK = client16635_at_once: the hit lands inside the firer's own update of the
                        // client's creation-order pass, so a victim created after the firer takes its ladder's first step on this
                        // tick (`ladder_step_now`) and strikes nothing on it (state.rs `phase_attack_for`, Scratch::creation_knocked);
                        // one created before, already updated, as under next_tick. Measured on client 16.635 (parity r94, live15n):
                        // 4 of 4 Bowler creation-tick knocks on younger victims (20261103-190056-A t778, 20261103-202541-A t764 and
                        // t814, 20261103-223536-A t1078) moved the victim on the hit's tick, and the one strike due on it (202541-A
                        // t814) was lost; the engine moved them a tick later and landed it. Every other knockback already steps on
                        // the client's tick. PLANT (regression) creation_knock_next_tick: the new arm still steps it next tick.
                        #[cfg(not(clash_plant = "creation_knock_next_tick"))]
                        let at_once = matches!(calib.creation_hit_knock, CreationHitKnock::Client16635AtOnce | CreationHitKnock::Client16635AtOnceAnyAge);
                        #[cfg(clash_plant = "creation_knock_next_tick")]
                        let at_once = false;
                        // knockback.CREATION_HIT_KNOCK = client16635_at_once_any_age: a victim created before the firer steps on
                        // the hit's tick too (client 16.635, parity r98, the oracle's il-mg-16635 set: 3 of 3 boulder victims older
                        // than the Bowler; 43 of 44 younger ones as client16635_at_once; 211 mid-flight hits a tick after in both).
                        // PLANT (regression) creation_knock_younger_only: the new arm still steps only younger victims at once.
                        #[cfg(not(clash_plant = "creation_knock_younger_only"))]
                        let any_age = calib.creation_hit_knock == CreationHitKnock::Client16635AtOnceAnyAge;
                        #[cfg(clash_plant = "creation_knock_younger_only")]
                        let any_age = false;
                        if at_once {
                            for k in fx.knocks[knocks_from..].iter_mut() {
                                if let crate::spell::Knock::Push { id, now, .. } = k {
                                    if any_age || ents.creation_seq[id.index as usize] > ents.creation_seq[a] {
                                        *now = true;
                                    }
                                }
                            }
                        }
                        if hit && stop_on_hit {
                            continue;
                        }
                    }
                    projectiles.push(shot);
                }
                if let Some(pw) = power {
                    power_copies(ents, cards, calib, a, ti, pw, projectiles);
                }
                return;
            }
        }
        // THE SHOT'S OWN SPLASH (card.rs `ShotSplashDef`): a splash shot that is no straight shot lands its splash on the
        // layers its ROW's AoeToAir / AoeToGround name, not on the ones its attacker targets, and pushes what it hits by the
        // row's Pushback (`Projectile::push`). Seen on client 16.402 (liveplay-20261007-154147-A): a level-12 Wall
        // Breaker's blast, two frames after its last, took all five of an enemy Bats' 81 off them, 122 to 1,510 from its
        // last point, on the frame it took 331 off a Barbarian and a princess tower; the engine's blast reached ground alone
        // (the Wall Breaker's AttacksAir is false, its row's AoeToAir true). The Goblin Rocket Silo's rocket is the one such
        // row that pushes (GoblinRocketSpell, Pushback 1800), read off its row, not measured. Every other splash row names
        // its attacker's own layers. A direct shot keeps its attacker's (its chained hops read them).
        // PLANT (regression) shot_splash_attacker_layers: the splash reaches the attacker's layers, as before.
        #[cfg(not(clash_plant = "shot_splash_attacker_layers"))]
        let (row_air, row_ground) = card.shot_splash.map_or((card.attacks_air, card.attacks_ground), |s| (s.hits_air, s.hits_ground));
        #[cfg(clash_plant = "shot_splash_attacker_layers")]
        let (row_air, row_ground) = (card.attacks_air, card.attacks_ground);
        let (speed, amount, splash_r, hits_air, hits_ground, pct) = match custom {
            Some(cf) => (cf.speed, cards.scaled(ents.card[a], ents.level[a], cf.damage).expect("level validated at spawn"), cf.radius, cf.hits_air, cf.hits_ground, cf.crown_pct),
            None => (p.speed, amount, splash_r, row_air, row_ground, pct),
        };
        // A CustomFirstProjectile is a row of its own (`custom_shot_of` refuses one that pushes).
        let push = card.shot_splash.and_then(|s| s.knockback).filter(|_| custom.is_none()).map(|k| (k.distance, k.all));
        // ProjectileYOffset (`CardDef::projectile_y_offset`): always on a record the hero pass loaded (measured on client
        // 16.402: the Hero Musketeer's shots first appear at 1800 x the aim + 300 x her side's forward, 100 launches over
        // five captures; the base Musketeer's at 450 x the aim), under combat.PROJECTILE_Y_OFFSET on every other.
        let always = cards.is_hero_record(ents.card[a]);
        // THE HERO BOWLER'S NEAR ENTRY (card.rs `SiegeDef::near_start`; state.rs, the swing's entry pick): its shot
        // leaves from its own CustomProjectileStartRadius.
        let start_radius = match cards.siege_of(ents.card[a]) {
            Some(sg) if ents.attack_seq[a] == 2 => sg.near_start,
            _ => card.projectile_start_radius,
        };
        // combat.DIRECT_NON_HOMING_SHOT = client16635_fixed_past_target: a direct shot of a row that is not Homing is born
        // past a nearer target as a homing shot is (`direct_shot_fixed`), and keeps its aim (`fixed`, below).
        let direct_fixed = direct_shot_fixed(calib, card, splash_r, custom.is_some());
        // combat.SIEGE_NEAR_START = client172612006_past_target: the near entry's shell starts its whole radius out, past a nearer
        // target, as a homing shot does, and flies back to it. Measured on client 17.456 (recorded battles, RoyaleSim 0.1.76):
        // 16 of 16 near shells were first seen 1,999 to 2,000 out, 3 of them past their target; the one at an Electro Spirit
        // 1,278 off landed 2 ticks after its launch, where the engine's started on it and landed after 1.
        // PLANT (regression) siege_near_shell_clamped: the new arm's shell still starts no farther than its target.
        #[cfg(not(clash_plant = "siege_near_shell_clamped"))]
        let near_past = calib.siege_near_start == crate::state::SiegeNearStart::Client172612006PastTarget && ents.attack_seq[a] == 2 && cards.siege_of(ents.card[a]).is_some();
        #[cfg(clash_plant = "siege_near_shell_clamped")]
        let near_past = false;
        let (pos, fresh) = launch_point(ents, calib, start_radius, card.projectile_y_offset, always, card.projectile_homing || direct_fixed || near_past, a, at);
        // combat.SPAWN_PROJECTILE = client_spark_fan: a card whose shot releases sparks
        // (`CardDef::spark`, the Firecracker's rocket) fires a CARRIER, aimed at the target's
        // start-of-tick centre and flown there whatever the target does (measured on client
        // 15.535.29: both rockets were aimed at the Knight's centre on the tick before the launch,
        // to the unit, and landed there); `release_sparks` puts the sparks down where it lands.
        #[cfg(not(clash_plant = "sparks_unspawned"))]
        let sparks_arm = calib.spawn_projectile == crate::state::SpawnProjectile::ClientSparkFan;
        #[cfg(clash_plant = "sparks_unspawned")]
        let sparks_arm = {
            let _ = calib.spawn_projectile;
            false // PLANT (regression): the new arm's shot lands and releases nothing, as not_read.
        };
        let carrier = match (sparks_arm, custom, card.spark) {
            (true, None, Some(sp)) => Some(Carrier {
                from: pos,
                card: ents.card[a],
                damage: cards.scaled(ents.card[a], ents.level[a], sp.damage).expect("level validated at spawn"),
                bonus: spark.hit,
                bonus_crown: spark.crown,
            }),
            _ => None,
        };
        // combat.NON_HOMING_AIM = fixed_at_fire: a splash shot of a row that is not Homing keeps the aim it is
        // fired with, its target's start-of-tick position (Attack runs before Move), and `step_projectiles` flies
        // it there, lands it there and splashes there. Measured on client 16.402: every Princess, Bomber and
        // Mortar shot at a moving target kept its end point for the whole flight, and the Princess's area landed
        // on that point, not on her target. The Princess's CustomFirstProjectile row is not Homing either. A
        // direct hit (no splash) keeps its aim only under combat.DIRECT_NON_HOMING_SHOT = client16635_fixed_past_target
        // (`direct_fixed`), and lands on its target wherever it then stands; a spark carrier is left as it was.
        #[cfg(not(clash_plant = "non_homing_shot_follows"))]
        let fixed = (calib.non_homing_aim == crate::state::NonHomingAim::FixedAtFire && !card.projectile_homing && splash_r > 0 && carrier.is_none())
            || (direct_fixed && carrier.is_none());
        #[cfg(clash_plant = "non_homing_shot_follows")]
        let fixed = {
            let _ = calib.non_homing_aim;
            false // PLANT (regression): the new arm's non-homing splash shot follows its target, as follows_target.
        };
        // combat.RANGE_POINT_SHOT = client_range_point: a shot whose row carries a ProjectileRange and no ProjectileRadius
        // (`CardDef::range_point`, the Wall Breakers') is aimed that far from the attacker's own point toward its target
        // (truncated: on the point but for an axis-aligned bearing), fixed, so it lands and splashes there on the tick
        // after the fire. Measured on clients 16.402 and 15.535.29: every Wall Breaker blast on a building on F + 1, 62 of
        // 62, its aim the Wall Breaker's own point.
        // PLANT (regression) range_point_aims_target: the new arm still aims at the target's centre.
        #[cfg(not(clash_plant = "range_point_aims_target"))]
        let point = card.range_point.filter(|_| calib.range_point_shot == crate::state::RangePointShot::ClientRangePoint);
        #[cfg(clash_plant = "range_point_aims_target")]
        let point: Option<i32> = None;
        let aim = point.map_or(at, |r| toward_native(ents.pos[a], at, r, ents.team[a]));
        let fixed = fixed || point.is_some();
        // combat.DEFLECT_ROW_BEHAVIOUR: the NoDeflect of the row the shot flies on, its CustomFirstProjectile's when it
        // flies on that (the Princess's real arrow, which names no flag, where her Projectile column's decoration says
        // NoDeflect).
        // PLANT (regression) no_deflect_from_deco: the shot takes its card's Projectile-column flag on every row.
        #[cfg(not(clash_plant = "no_deflect_from_deco"))]
        let no_deflect = custom.map_or(card.shot_no_deflect, |c| c.no_deflect);
        #[cfg(clash_plant = "no_deflect_from_deco")]
        let no_deflect = card.shot_no_deflect;
        projectiles.push(Projectile {
            team: ents.team[a],
            pos,
            target,
            aim,
            fixed,
            // Every projectile reads time.PROJECTILE_SPEED_TO_SUBTILES_PER_TICK, its
            // own key, NOT the troop key `calib.speed_to_subtiles_per_tick` (the two
            // hold the same value today; see that key's provenance for why they are
            // separate).
            speed: speed * calib.projectile_speed_to_subtiles_per_tick,
            damage: amount,
            crown_pct: pct,
            splash: splash_r,
            hits_air,
            hits_ground,
            frac: Vec2::default(),
            fresh,
            buff: atk_buff,
            pulse: atk_pulse,
            firer_card: Some(ents.card[a]),
            firer: Some(ents.id_of(a)),
            deflected: false,
            flight_start: None,
            held: false,
            straight: None,
            hook: None,
            // A carrier deals nothing itself: its sparks carry the bonus (`Carrier::bonus`).
            bonus: if carrier.is_some() { 0 } else { direct.hit },
            bonus_crown: if carrier.is_some() { 0 } else { direct.crown },
            carrier,
            release: (card.projectile_area.is_some() || card.shot_unit().is_some()).then(|| (ents.card[a], ents.level[a])),
            buff_first: card.attack_buff_first,
            src_level: ents.level[a],
            enchant: None,
            trail: None,
            // THE CHAIN (card.rs `ChainHitDef`): the hops after this target.
            chain: card.chain_hit.map(|c| ChainHop { left: (c.count - 1).clamp(0, 255) as u8, radius: c.radius, hit: vec![target], wait: 0, evo: None }),
            // THE BOUNCE (card.rs `BounceDef`, the Evo Bomber's): the bounces after this landing.
            bounce: card.evo.as_ref().and_then(|v| v.bounce).map(|b| BounceHop { left: b.count, range: b.range, from: pos, hit: Vec::new() }),
            pancake: false,
            doom_eta: None,
            // A carrier lands nothing itself, so it pushes nothing.
            push: push.filter(|_| carrier.is_none()),
            ground_ms: 0,
            ground_onset_ms: 0,
            net_guard: false,
            no_deflect,
            tag: ObjTag::fired(ents.attack_seq[a], custom.is_some()),
        });
        return;
    }
    if splash_r > 0 {
        // SelfAsAoeCenter (Valkyrie): the splash is centred on the ATTACKER.
        // Centring the splash on the TARGET instead is wrong for this family, and
        // silently so: the flag loads into CardDef whether or not it is read.
        // Pinned by mechanics::valkyrie_splash_is_centred_on_the_valkyrie_not_her_target.
        #[cfg(not(clash_plant = "aoe_centre_on_target"))]
        let centre = if card.self_as_aoe_center { ents.pos[a] } else { at };
        #[cfg(clash_plant = "aoe_centre_on_target")]
        let centre = at;
        // combat.HIT_BEYOND_CANCEL_RANGE = no_damage, for a splash centred on the TARGET: when the target stands more
        // than targeting.LOGIC_CANCEL_HIT_FROM_LONG_DISTANCE_RANGE past the attacker's reach (start-of-tick positions),
        // the whole splash is void, as the single-target hit below is. Measured on client 15.535.29
        // (sp-sk-souls-ignore-s0 t405): a Skeleton King's swing completes with a Battle Ram 2,391 past reach, and
        // the Ram keeps its hp. A splash centred on the attacker (the Valkyrie) is unmeasured and left as it was.
        #[cfg(not(clash_plant = "area_hit_beyond_cancel_deals_damage"))]
        let void = !card.self_as_aoe_center
            && calib.hit_beyond_cancel_range == HitBeyondCancelRange::NoDamage
            && !in_attack_range(calib, ents.pos[a], card.range + calib.cancel_hit_from_long_distance_range, ents.radius[a], at, ents.radius[ti]);
        #[cfg(clash_plant = "area_hit_beyond_cancel_deals_damage")]
        let void = false; // PLANT (regression): the far area hit deals its damage, as before r21.
        if !void {
            let from = dmg.hits.len();
            let crown_square = (calib.troop_splash_crown_reach == crate::state::TroopSplashCrownReach::Client16635CrownSquareStrict).then_some(calib.crown_square_half_side);
            splash_passing_sq(ents, hash, ents.team[a], centre, splash_r, card.attacks_air, card.attacks_ground, amount, pct, calib.crown_rounding, dmg, scratch, Some((tick, true, Some(target))), crown_square, calib.splash_building_square());
            add_splash_bonus(ents, calib, &mut dmg.hits[from..], direct, target);
            apply_attack_buff(ents, calib, direct_buff, atk_pulse, (ents.level[a], card.attack_buff_first), target, scratch, fx);
        }
    } else {
        // combat.HIT_BEYOND_CANCEL_RANGE = no_damage: a single-target direct hit whose target stands more than
        // targeting.LOGIC_CANCEL_HIT_FROM_LONG_DISTANCE_RANGE past the attacker's reach (Range + both collision radii
        // under targeting.ATTACK_RANGE_RULE) deals no damage and applies no buff. The attack pass runs before the
        // move, so these are the start-of-tick positions. The cycle and the target are the caller's and are kept.
        // Measured on client 15.535.29: 80 hits up to 1149 past reach dealt their damage, the three from 1507 to
        // 2697 past it dealt none.
        #[cfg(not(clash_plant = "hit_beyond_cancel_deals_damage"))]
        let void = calib.hit_beyond_cancel_range == HitBeyondCancelRange::NoDamage
            && !in_attack_range(calib, ents.pos[a], card.range + calib.cancel_hit_from_long_distance_range, ents.radius[a], at, ents.radius[ti]);
        #[cfg(clash_plant = "hit_beyond_cancel_deals_damage")]
        let void = false; // PLANT (regression): the far hit deals its full damage under the new arm too.
        if !void {
            dmg.hits.push(Hit { target, amount: damage_against(ents.kind[ti], amount, pct, calib.crown_rounding) + direct.on(ents.kind[ti]), ignores_hide: false, own: false, shot: false });
            if let Some(b) = direct_buff {
                fx.buffs.push(BuffHit { by_hit: true, hit_span: true, src_level: ents.level[a], before_damage: card.attack_buff_first, ..BuffHit::plain(target, b, b.time_ms, atk_pulse) });
            }
            // knockback.COMBO_PUSHBACK = client15535_ladder_from_attacker_hit_tick: a combo hit whose entry carries a
            // melee pushback (card.rs `ComboStage::pushback`; the Monk's third, 1800) pushes its target straight away
            // from the attacker's start-of-tick centre along the knockback ladder, the first step on this tick
            // (`push_from` with `now`). Measured on client 15.535.29: both of a level-11 Monk's third hits on a Knight
            // stepped 249 on the hit's tick. Only a troop is pushed (spell.rs `pushable`), and the entry's
            // IsMeleePushbackAll overrides the target's IgnorePushback. The single-target hit alone: no combo row
            // splashes.
            #[cfg(not(clash_plant = "combo_push_next_tick"))]
            let now = true;
            #[cfg(clash_plant = "combo_push_next_tick")]
            let now = false; // PLANT (regression): the push's first step is the next tick's, as a Fireball's.
            // client15535_ladder_armed_at_hit pushes as the measured arm does; Resolve (state.rs `apply_effects`) undoes the
            // victim's walk of the hit's tick.
            if let (ComboPushback::LadderFromAttackerHitTick, Some(c)) = (calib.combo_pushback, card.combo) {
                let stage = c.entry(ents.combo_ix[a]).1;
                if stage.pushback > 0 {
                    let ctx = SpellCtx { ents, hash, cards, calib, steps: &[], tick };
                    push_from(&ctx, ents.team[a], ti, ents.pos[a], &KnockbackDef { distance: stage.pushback, all: stage.pushback_all }, now, fx);
                }
            }
        }
        // combat.MULTIPLE_TARGETS = client_bolts_per_target: every other bolt of the attack is
        // the whole hit again, damage and buff, on its own victim (state.rs `extra_bolts`
        // chose them; under AllTargetsHit a bolt with no other enemy is `target` again).
        for &b in bolts {
            // A bolt padded onto the target itself is that far hit again, and is voided with it
            // (combat.HIT_BEYOND_CANCEL_RANGE); every other bolt's victim was chosen within reach.
            if void && b == target {
                continue;
            }
            let bi = b.index as usize;
            dmg.hits.push(Hit { target: b, amount: damage_against(ents.kind[bi], amount, pct, calib.crown_rounding) + direct.on(ents.kind[bi]), ignores_hide: false, own: false, shot: false });
            if let Some(bf) = direct_buff {
                fx.buffs.push(BuffHit { by_hit: true, hit_span: true, src_level: ents.level[a], before_damage: card.attack_buff_first, ..BuffHit::plain(b, bf, bf.time_ms, atk_pulse) });
            }
        }
    }
}

/// THE DAMAGE OF AN ORDINARY (uncharged) HIT: the entity's scaled Damage or, under
/// calibration combat.VARIABLE_DAMAGE = client16402_attack_progress_stages and on a card
/// that carries the ramp (card.rs `VariableDamageDef`), the stage its attack progress on the
/// current target has reached. Measured on the 16.402 corpus: an Inferno Tower at level 11
/// hits for 43 below 2000 of progress, 158 below 4000 and 847 from there on (Damage,
/// VariableDamage2 and VariableDamage3 at 256 per cent), an Inferno Dragon 35 / 120 / 422.
///
/// THE PROGRESS IS combat.ATTACK_CYCLE's COUNTER, `attack_ms`, which the caller
/// (state.rs `phase_attack`) has already set to this hit's value: a hit does not reset it,
/// so the first hit reads 400 and every later one 400 more. It restarts where that counter
/// restarts: a new target (the post-kill wait zeroes it, a switch resets a swing) and, under
/// the same key, a stun (state.rs `apply_effects`). The old arm is Damage on every hit.
///
/// THE COMBO comes first (combat.ATTACK_COMBO = client15535_sequence_across_targets; card.rs `ComboDef`): a combo
/// row's hit deals the damage of the entry its count has reached (entity.rs `combo_ix`, moved on by state.rs
/// `phase_attack` after the hit), stage 0 the entity's own Damage and the others VariableDamage2 / VariableDamage3
/// scaled like it. Measured on client 15.535.29: a level-11 Monk's hits run 140, 140, 422, 140, ..., and the count
/// runs across targets (his first hit killed a Skeleton, his second and third fell on a Knight as 140 and 422).
fn stage_damage(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize) -> i32 {
    #[cfg(not(clash_plant = "combo_unread"))]
    let combo = calib.attack_combo == AttackCombo::SequenceAcrossTargets;
    #[cfg(clash_plant = "combo_unread")]
    let combo = {
        // PLANT (regression): every Monk hit deals Damage under the new arm too.
        let _ = calib.attack_combo;
        false
    };
    if let Some(c) = cards.get(ents.card[a]).combo.filter(|_| combo) {
        let (s, stage) = c.entry(ents.combo_ix[a]);
        if s == 0 {
            return ents.damage[a];
        }
        // A level-1 stat like Damage; the level was validated at spawn.
        return cards.scaled(ents.card[a], ents.level[a], stage.damage).expect("level validated at spawn");
    }
    // THE EVO INFERNO DRAGON (card.rs `StagesDef`): the entry its hit count has reached (entity.rs `combo_ix`, moved on
    // by state.rs `evo_after_fire` after the hit), in place of its row's VariableDamage ramp; the count runs across
    // targets. Measured on client 15.535.29 (sp-form-InfernoDragon-evo-s0, level 11): hits 400 ms apart read 35, 35,
    // (a third on the Skeleton it kills), 35 on a Knight, then 120 on each of the next four, the fifth hit onward.
    #[cfg(not(clash_plant = "stages_unread"))]
    if let Some(st) = cards.get(ents.card[a]).evo.as_ref().and_then(|v| v.stages) {
        // A level-1 stat like Damage; the level was validated at spawn.
        return cards.scaled(ents.card[a], ents.level[a], st.damages[st.entry(ents.combo_ix[a])]).expect("level validated at spawn");
    }
    #[cfg(not(clash_plant = "variable_damage_first_stage"))]
    let ramps = calib.variable_damage == VariableDamage::AttackProgressStages;
    #[cfg(clash_plant = "variable_damage_first_stage")]
    let ramps = {
        // PLANT (regression): the Inferno deals its first-stage Damage on every hit.
        let _ = calib.variable_damage == VariableDamage::AttackProgressStages;
        false
    };
    let Some(vd) = cards.get(ents.card[a]).variable_damage.filter(|_| ramps) else {
        return ents.damage[a];
    };
    let progress = ents.attack_ms[a];
    let base = if progress < vd.time1_ms {
        return ents.damage[a];
    } else if progress < vd.time1_ms + vd.time2_ms {
        vd.damage2
    } else {
        vd.damage3
    };
    // A level-1 stat like Damage; the level was validated at spawn.
    cards.scaled(ents.card[a], ents.level[a], base).expect("level validated at spawn")
}

/// Does the combo count run (entity.rs `combo_ix`)? Under either combo key's new arm (combat.ATTACK_COMBO,
/// knockback.COMBO_PUSHBACK), so each can be switched on alone; under both old arms the count stays 0 and a battle
/// hashes as it did before the column.
#[inline]
pub fn combo_counts(calib: &Calib) -> bool {
    calib.attack_combo != AttackCombo::NotRead || calib.combo_pushback != ComboPushback::NotRead
}

/// combat.DIRECT_NON_HOMING_SHOT = client16635_fixed_past_target: is a shot of `card` (`splash_r` its splash radius,
/// `custom` whether a CustomFirstProjectile row carries it) a direct shot of a row that is not Homing (no splash, no
/// sparks: the walking Furnace's and its evolution's), born its whole ProjectileStartRadius out past a nearer target
/// (`launch_point`'s unclamped reading) and keeping the aim it is fired with (`Projectile::fixed`)? Measured on client
/// 16.635 (parity r101, the oracle's il-mg-16635 set): 1385 of 1385 Furnace shots born 2000 out along the line to the
/// target's start-of-tick point, past a nearer target too, and 1384 of 1385 landing on the tick their 600 steps from
/// there reach that point, on their target wherever it stood (1074 of 1075 targets alive on that tick took the hit). The
/// engine's old arm landed 111 of them a tick early before their battle's first divergence (62 on a target nearer than
/// the radius, 49 on a target walking at the Furnace). PLANT (regression) direct_shot_follows: the new arm's direct
/// shot is still born no farther than its target and follows it.
fn direct_shot_fixed(calib: &Calib, card: &CardDef, splash_r: i32, custom: bool) -> bool {
    #[cfg(not(clash_plant = "direct_shot_follows"))]
    let on = calib.direct_non_homing_shot == crate::state::DirectNonHomingShot::Client16635FixedPastTarget;
    #[cfg(clash_plant = "direct_shot_follows")]
    let on = {
        let _ = calib.direct_non_homing_shot;
        false
    };
    on && !card.projectile_homing && splash_r == 0 && !custom && card.spark.is_none()
}

/// Where attacker `a`'s shot at entity `ti` is born, and whether its first step is the
/// next tick's (combat.PROJECTILE_LAUNCH): ProjectileStartRadius (`start_radius`, subtiles)
/// from the attacker's centre toward the target, first step the next tick (the live tower
/// arrows: 299-300 from the centre on the launch frame, 600 per tick from the next); the old
/// arm starts it at the centre and steps it at once. `fire` and `launch_hook` both read it.
///
/// combat.PROJECTILE_Y_OFFSET = client_forward_y adds the row's ProjectileYOffset (`y_offset`,
/// subtiles; the King Tower's 400) along the attacker's OWN forward y to that point: Blue +y,
/// Red -y, whatever the bearing to the target. `always` adds it whatever the key says: a record
/// the hero pass loaded (card.rs `CardDb::is_hero_record`; the Hero Musketeer's 300 and her
/// turret's, measured on client 16.402), whose offset was never under the key. Measured on the 16.402 corpus on every king-tower
/// shot's first frame (413 of 413, one seat per battle): the shot sits exactly 400 past the plain
/// point toward the enemy side, and it flies from there. Only this point moves: the bearing is
/// still read from the attacker's centre, and the other launch paths (a straight shot's, a fan's)
/// do not read the column, which no loaded row that sets it fires.
#[allow(clippy::too_many_arguments)]
fn launch_point(ents: &Entities, calib: &Calib, start_radius: i32, y_offset: i32, always: bool, homing: bool, a: usize, at: Vec2) -> (Vec2, bool) {
    match calib.projectile_launch {
        ProjectileLaunch::StartRadiusNextTick => {
            let d = at.sub(ents.pos[a]);
            let len = crate::fixed::isqrt(d.len2()) as i32;
            // combat.LAUNCH_PAST_TARGET = client15535_homing_unclamped: a homing shot starts its whole radius out along the
            // aim, past a nearer target, and flies back to it (client 15.535.29: the Hero Musketeer's near shots 6 of 6 at
            // 1800 x the aim, none on the target; sp-il-04cb t1204, 952 from Skeleton 58, hers appears 1,070 past it and
            // lands on t1206). clamped: never past the target (the engine's).
            #[cfg(not(clash_plant = "launch_clamped_past_target"))]
            let unclamped = homing && calib.launch_past_target == crate::state::LaunchPastTarget::Client15535HomingUnclamped;
            #[cfg(clash_plant = "launch_clamped_past_target")]
            let unclamped = {
                let _ = homing;
                false // PLANT (regression): the new arm's shot still starts no farther than its target.
            };
            let r = if unclamped { start_radius.max(0) } else { start_radius.min(len.max(0)) };
            // combat.ZERO_DISTANCE_LAUNCH = client16635_on_the_point: on the target's own point there is no line to start out on.
            // Ported from crforge core/src/main/java/org/crforge/core/pathfinding/math/FixedMath.java @ 1f4243c4aec474199ba83edc329b651686c350c6 (https://github.com/voonhous/crforge), adapted
            // (FixedMath.normalize; Apache-2.0, see THIRD_PARTY_NOTICES.md)
            let r = if calib.zero_launch_on_point() && at.x / K == ents.pos[a].x / K && at.y / K == ents.pos[a].y / K { 0 } else { r };
            // combat.PROJECTILE_STEP = client_native_truncated: the same point by the
            // client's arithmetic, src + trunc0(v * R / isqrt(v.v)) in NATIVE units
            // (measured on client 15.535.29: 6,695 of 6,813 launches), so the shot sits
            // on the native grid; the old arm truncates in subtiles.
            #[cfg(not(clash_plant = "projectile_start_in_subtiles"))]
            let native = calib.projectile_step == ProjectileStep::ClientNativeTruncated;
            #[cfg(clash_plant = "projectile_start_in_subtiles")]
            let native = false; // PLANT (regression): the new arm's start point is truncated in subtiles.
            let pos = if native {
                toward_native(ents.pos[a], at, r, ents.team[a])
            } else if len > 0 {
                Vec2::new(ents.pos[a].x + ((d.x as i64) * (r as i64) / (len as i64)) as i32, ents.pos[a].y + ((d.y as i64) * (r as i64) / (len as i64)) as i32)
            } else {
                ents.pos[a]
            };
            if (always || calib.projectile_y_offset == ProjectileYOffset::ClientForwardY) && y_offset != 0 {
                #[cfg(not(clash_plant = "projectile_y_offset_arena_frame"))]
                let forward = forward_dy(ents.team[a]);
                #[cfg(clash_plant = "projectile_y_offset_arena_frame")]
                let forward = 1; // PLANT (regression): the offset goes up the arena for both seats, so the Red king's shot is born behind it.
                return (Vec2::new(pos.x, pos.y + forward * y_offset), true);
            }
            (pos, true)
        }
        ProjectileLaunch::AttackerCentreSameTick => (ents.pos[a], false),
    }
}

/// THE POINT A LOST SWING'S SHOT GOES TO (combat.LOST_TARGET_SHOT = client172612006_kept_point; entity.rs
/// `lost_target_point`): the point the target stood on when the swing lost it, for a shooter whose lost target's slot has
/// since been reused. The slot `lost_target` names is a slot, and the client does not re-aim at whoever takes it: measured
/// on client 17.456 (parity r109), a Firecracker's swing outlived her Cannon's slot, the Electro Wizard that took the slot
/// standing 5,700 native from the corpse, and her shot and its recoil both read the corpse's point.
///
/// None for a live target, under every other arm, and before a loss is recorded; the caller then reads the target's own
/// centre, as it always has.
pub fn kept_point(ents: &Entities, calib: &Calib, a: usize, t: EntityId) -> Option<Vec2> {
    #[cfg(not(clash_plant = "lost_target_point_forgotten"))]
    let arm = calib.lost_target_shot == crate::state::LostTargetShot::Client172612006KeptPoint;
    #[cfg(clash_plant = "lost_target_point_forgotten")]
    let arm = {
        let _ = calib;
        false // PLANT (regression): the shot reads the reused slot's point.
    };
    if !arm || ents.lost_target.get(a).copied().flatten() != Some(t) {
        return None;
    }
    ents.lost_target_point.get(a).copied().flatten()
}

/// THE HOOK (calibration combat.SPECIAL_HOOK = client_hook_drag; card.rs `SpecialDef`;
/// state.rs `special_step`): thrower `a` launches its special projectile at `target`, born
/// like any shot (`launch_point`) and flying at the special projectile's Speed (`speed_raw`,
/// converted like every projectile Speed). It deals no damage: its arrival hands (target,
/// thrower) to Resolve (`step_projectiles`), which starts the drag. Measured on client
/// 15.535.29 (5 runs): the hook flies at about 800 a tick and the Knight it lands on loses
/// no hitpoints to it.
pub fn launch_hook(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, target: EntityId, speed_raw: i32, projectiles: &mut Vec<Projectile>) {
    let ti = target.index as usize;
    let thrower = cards.get(ents.card[a]);
    let (pos, fresh) = launch_point(ents, calib, thrower.projectile_start_radius, thrower.projectile_y_offset, cards.is_hero_record(ents.card[a]), false, a, ents.pos[ti]);
    projectiles.push(Projectile {
        team: ents.team[a],
        pos,
        target,
        aim: ents.pos[ti],
        speed: speed_raw * calib.projectile_speed_to_subtiles_per_tick,
        damage: 0,
        crown_pct: PERCENT as i32,
        splash: 0,
        hits_air: false,
        hits_ground: true,
        frac: Vec2::default(),
        fresh,
        buff: None,
        pulse: 0,
        firer_card: Some(ents.card[a]),
        firer: Some(ents.id_of(a)),
        deflected: false,
        flight_start: None,
        held: false,
        straight: None,
        hook: Some(ents.id_of(a)),
        carrier: None,
        fixed: false,
        release: None,
        buff_first: false,
        src_level: ents.level[a],
        enchant: None,
        bonus: 0,
        bonus_crown: 0,
        trail: None,
        chain: None,
        bounce: None,
        pancake: false,
        doom_eta: None,
        push: None,
        ground_ms: 0,
        ground_onset_ms: 0,
        net_guard: false,
        no_deflect: false,
        tag: ObjTag::OTHER,
    });
}

/// Buffer `buff` on everything the hit it rode landed on. `scratch` is the victim
/// list `splash` just filled, so the buff lands on exactly the units the damage did
/// (calibration status.TARGET_BUFF_ON_SPLASH = whole_splash); under
/// `primary_target_only` only `target` takes it. `firer` is the attacker's unified level and whether
/// its row lands the buff before the damage (`BuffHit::src_level`, `before_damage`).
#[allow(clippy::too_many_arguments)]
fn apply_attack_buff(
    ents: &Entities,
    calib: &Calib,
    buff: Option<BuffApply>,
    pulse: i32,
    firer: (i32, bool),
    target: EntityId,
    scratch: &[u32],
    fx: &mut EffectBuffer,
) {
    let Some(b) = buff else { return };
    let (src_level, before_damage) = firer;
    match calib.target_buff_on_splash {
        TargetBuffScope::WholeSplash => {
            for &v in scratch {
                fx.buffs.push(BuffHit { by_hit: true, src_level, before_damage, ..BuffHit::plain(ents.id_of(v as usize), b, b.time_ms, pulse) });
            }
        }
        TargetBuffScope::PrimaryTargetOnly => {
            fx.buffs.push(BuffHit { by_hit: true, src_level, before_damage, ..BuffHit::plain(target, b, b.time_ms, pulse) });
        }
    }
}

/// Every enemy a straight shot `p` at `at` hits now: alive, of the shot's air/ground
/// filters and OnlyEnemies, not hit before (on this leg), with its centre within the
/// shot's ProjectileRadius plus its own radius (measured on client 15.535.29: the Bowler's
/// boulder, the Elite Archer's arrow). Each takes the shot's damage and buff, and a
/// Pushback pushes it radially from `at` (spell.rs `push_from`, knockback.DIRECTION_ROLLING's
/// radial law). Hits and pushes go to the buffers in neighbour order; neither depends on it
/// (the hit set is sorted, the damage summed, and each unit is pushed once by one shot).
/// A shot with `stop_on_hit` also passes a unit the hits already written this tick have killed
/// (`killed_this_tick`, read at `tick`), so the pellets after a kill fly on.
/// Every shot passes a body no hit lands on (`untouchable_now`: a unit under ground, a hidden
/// building) and an attached rider, as a target scan does: none of them is hit, and none joins
/// the shot's hit set, so a shot that stops on its first hit flies on through them.
/// Returns whether anything was hit.
#[allow(clippy::too_many_arguments)]
fn straight_hits(
    ents: &Entities,
    hash: &SpatialHash,
    cards: &CardDb,
    calib: &Calib,
    p: &mut Projectile,
    at: Vec2,
    dmg: &mut DamageBuffer,
    fx: &mut EffectBuffer,
    nb: &mut Vec<u32>,
    tick: u32,
) -> bool {
    let (team, damage, crown_pct, hits_air, hits_ground, buff, pulse) = (p.team, p.damage, p.crown_pct, p.hits_air, p.hits_ground, p.buff, p.pulse);
    let (src_level, before_damage) = (p.src_level, p.buff_first);
    // The Evo Executioner's axe (card.rs `AxeDef`), on a throw of his.
    let axe = p.firer_card.and_then(|c| cards.get(c).evo.as_ref().and_then(|e| e.axe).map(|a| (c, a)));
    // The enchant bonus the shot was fired with (`enchant_bonus`), on each unit it hits.
    let bonus = Bonus { hit: p.bonus, crown: p.bonus_crown };
    // A Firecracker's spark (release_sparks: a one-way straight shot of the Firecracker's card), which the r80 straight-shot arms
    // leave alone: their census measured the Magic Archer's arrows.
    let spark = p.firer_card.is_some_and(|c| cards.get(c).spark.is_some());
    let Some(s) = p.straight.as_mut() else { return false };
    let ctx = SpellCtx { ents, hash, cards, calib, steps: &[], tick };
    // combat.GUARD_LANDING_STRAIGHT_SHOT = client16635_bodiless_passed_over: a Little Prince guard in its charge or its
    // bodiless landing window is passed over without joining the shot's hit set (below). PLANT (regression)
    // straight_shot_meets_landed_guard: the new arm still meets it.
    #[cfg(not(clash_plant = "straight_shot_meets_landed_guard"))]
    let bodiless = calib.guard_landing_straight_shot == crate::state::GuardLandingStraightShot::Client16635BodilessPassedOver;
    #[cfg(clash_plant = "straight_shot_meets_landed_guard")]
    let bodiless = false;
    // What `resolve` drops a hit on (`untouchable_now`), read from the same keys.
    #[cfg(not(clash_plant = "straight_shot_meets_under_ground"))]
    let underground_immune = calib.spawn_pathfind_body == SpawnPathfindBody::Untouchable;
    #[cfg(clash_plant = "straight_shot_meets_under_ground")]
    let underground_immune = false; // PLANT (regression): a straight shot stops on a unit under ground.
    #[cfg(not(clash_plant = "straight_shot_meets_hidden"))]
    let hidden_immune = calib.hide_hidden_immune;
    #[cfg(clash_plant = "straight_shot_meets_hidden")]
    let hidden_immune = false; // PLANT (regression): a straight shot stops on a hidden building.
    // combat.STRAIGHT_SHOT_BUILDING_REACH = client15535_rounded_square: a CheckCollisions shot reaches a building's square,
    // whose corner stands its radius x 1.415 from the centre (the broad phase reaches it).
    // PLANT (regression) pellet_building_circle: the new arm still tests a building's circle.
    // client16402_every_straight_shot: every one-way shot (period 0: the Magic Archer's arrow too; the pingpong axe keeps the
    // circle). Measured on client 16.402 (parity r80, live13): 6 of 6 Magic Archer arrows passing a princess tower 1314..1422
    // from its centre (outside the circle, inside the square's reach) hit it. PLANT (regression) straight_square_pellets_only:
    // the new arm still squares the CheckCollisions shots alone.
    // client16635_sparks_too: a Firecracker's spark as well. Measured on client 16.635 (parity r92, live15n): the five sparks'
    // hit ticks on a building of 11 of 11 rocket landings read off the square, none off the circle. PLANT (regression)
    // spark_building_circle: the new arm still tests a building's circle for a spark.
    #[cfg(not(clash_plant = "pellet_building_circle"))]
    let square = match calib.straight_shot_building_reach {
        StraightShotBuildingReach::Circle => false,
        #[cfg(not(clash_plant = "straight_square_pellets_only"))]
        StraightShotBuildingReach::Client16402EveryStraightShot => s.stop_on_hit || (s.period == 0 && !spark),
        #[cfg(clash_plant = "straight_square_pellets_only")]
        StraightShotBuildingReach::Client16402EveryStraightShot => s.stop_on_hit,
        #[cfg(not(clash_plant = "spark_building_circle"))]
        StraightShotBuildingReach::Client16635SparksToo => s.stop_on_hit || s.period == 0,
        #[cfg(clash_plant = "spark_building_circle")]
        StraightShotBuildingReach::Client16635SparksToo => s.stop_on_hit || (s.period == 0 && !spark),
    };
    #[cfg(clash_plant = "pellet_building_circle")]
    let square = false;
    let broad = if square { hash.max_radius() * 1415 / 1000 + 1 } else { hash.max_radius() };
    hash.neighbours_within(ents, at, s.reach + broad, nb);
    // combat.COLLISION_HITS = client16635_first_unit: a CheckCollisions shot's test ends at its first hit (below), the
    // units in reach taken in creation order. Measured on client 16.635 (parity r102, the oracle's il-mg-16635 set): of 9
    // Hunter pellet tests with two or more enemies in reach (6 creation-tick tests, 3 in flight), each hit one unit: a
    // volley made beside two to three 130-hp Bats or Skeletons lost one pellet a unit (9be03666 t451: 3 pellets for 3,
    // where every_unit_in_reach spends one on all three and its +7 pellet flies on to kill an Ice Wizard on t462 that the
    // client's never meets). The older unit took the hit in 2 of the 3 flight tests; in 7d1fd1b1 t3345 the younger of two
    // Bats deployed together did. PLANT (regression) collision_hits_every_unit: the new arm still hits every unit in reach.
    #[cfg(not(clash_plant = "collision_hits_every_unit"))]
    let first_only = s.stop_on_hit && calib.collision_hits == crate::state::CollisionHits::Client16635FirstUnit;
    #[cfg(clash_plant = "collision_hits_every_unit")]
    let first_only = false;
    if first_only {
        nb.sort_unstable_by_key(|&v| ents.creation_seq[v as usize]);
    }
    let mut any = false;
    for &v in nb.iter() {
        let v = v as usize;
        if !ents.alive[v] || ents.hp[v] <= 0 || (s.only_enemies && ents.team[v] == team) {
            continue;
        }
        if if ents.in_air(v) { !hits_air } else { !hits_ground } {
            continue;
        }
        // rider.TARGETABLE_WHILE_ATTACHED = untargetable_immune: a straight shot passes an attached rider.
        if crate::target::rider_untouchable(calib, ents, v) {
            continue;
        }
        // combat.GUARD_BIRTH_PASS_THROUGH = client16402_passed_over: and a guard on its birth frames.
        if ents.passes_over(v) {
            continue;
        }
        // combat.GUARD_LANDING_STRAIGHT_SHOT = client16635_bodiless_passed_over: and a guard in its charge (`strike_skip`)
        // or its landing's bodiless window (combat.GUARD_LANDING_AREA's, through its arrival + 4: entity.rs
        // `landing_unscanned`), so a shot still over it after the window takes it then. Measured on Live's battles (clients
        // 16.635 and 16.402, parity r102): of 13 landed guards a Bowler took, the first loss fell on the last dash frame + 4
        // (the arrival + 5) in 10 and earlier in none; the engine took 20261103-220452-A's boulder on the last dash frame + 3
        // (t691, the client's t692).
        if bodiless && (ents.strike_skip.get(v).copied().unwrap_or(false) || ents.landing_unscanned(v, tick, false)) {
            continue;
        }
        // movement.SPAWN_PATHFIND_BODY = untouchable and hide.HIDDEN_IMMUNE_TO_DAMAGE: it passes a unit
        // under ground and a hidden building too. A Hunter's pellet that met a tunnelling Miner or an idle
        // Tesla used to stop on it, and `resolve` then dropped the hit, so the pellet was spent on nothing.
        if untouchable_now(ents, v, hidden_immune, underground_immune, false) || stagger_untouchable(calib, ents, v) {
            continue;
        }
        let reached = if square && ents.kind[v].is_building() {
            crate::spell::in_square(at, ents.pos[v], ents.radius[v], s.reach)
        } else {
            in_range_edge(at, ents.pos[v], s.reach, ents.radius[v])
        };
        if !reached {
            continue;
        }
        // combat.PROJECTILE_COLLISIONS = client_columns: a CheckCollisions shot does not collide
        // with a unit this tick's earlier hits have already killed; it flies on past it.
        #[cfg(not(clash_plant = "kill_inside_tick_unread"))]
        if s.stop_on_hit && killed_this_tick(ents, cards, calib, dmg, tick, v) {
            continue;
        }
        #[cfg(clash_plant = "kill_inside_tick_unread")]
        let _ = (tick, killed_this_tick); // PLANT (regression): every pellet in reach stops on a unit killed earlier this tick.
        let id = ents.id_of(v);
        match s.hit.binary_search(&id) {
            Ok(_) => continue,
            Err(k) => s.hit.insert(k, id),
        }
        any = true;
        // THE EVO EXECUTIONER'S AXE (card.rs `AxeDef`): strong on a victim whose edge is within its range of his, from
        // where he stands (from where he threw, once he is gone); its strong hit on the way out pushes the victim away.
        let mut hit_damage = damage;
        if let Some((c, ax)) = axe {
            let (from, r) = match s.thrower.filter(|t| ents.is_alive(*t)) {
                Some(t) => (ents.pos[t.index as usize], ents.radius[t.index as usize]),
                None => (s.origin, cards.get(c).collision_radius),
            };
            #[cfg(not(clash_plant = "axe_strong_by_centre"))]
            let strong = in_range_edge(from, ents.pos[v], ax.strong_range + r, ents.radius[v]);
            #[cfg(clash_plant = "axe_strong_by_centre")]
            let strong = in_range_edge(from, ents.pos[v], ax.strong_range, 0); // PLANT: the range read centre to centre.
            #[cfg(clash_plant = "axe_strong_never")]
            let strong = !strong && false; // PLANT: every hit normal.
            if strong {
                hit_damage = cards.scaled(c, src_level, ax.strong_damage).unwrap_or(ax.strong_damage);
                #[cfg(not(clash_plant = "axe_push_never"))]
                if 2 * s.t <= s.period || cfg!(clash_plant = "axe_push_both_legs") {
                    push_from(&ctx, team, v, from, &KnockbackDef { distance: ax.push, all: false }, false, fx);
                }
            }
        }
        dmg.hits.push(Hit { target: id, amount: damage_against(ents.kind[v], hit_damage, crown_pct, calib.crown_rounding) + bonus.on(ents.kind[v]), ignores_hide: false, own: false, shot: false });
        if let Some(b) = buff {
            fx.buffs.push(BuffHit { by_hit: true, src_level, before_damage, ..BuffHit::plain(id, b, b.time_ms, pulse) });
        }
        #[cfg(not(clash_plant = "range_shot_unpushed"))]
        if s.push > 0 {
            push_from(&ctx, team, v, at, &KnockbackDef { distance: s.push, all: s.push_all }, false, fx);
        }
        #[cfg(clash_plant = "range_shot_unpushed")]
        let _ = (&ctx, s.push_all); // PLANT (regression): a straight shot's Pushback moves nothing.
        // combat.COLLISION_HITS = client16635_first_unit: one unit a test.
        if first_only {
            break;
        }
    }
    any
}

/// THE KILL INSIDE A TICK (calibration combat.PROJECTILE_COLLISIONS = client_columns, read by a
/// `stop_on_hit` shot in `straight_hits`): whether the hits already written against unit `v` this
/// tick take it to 0 hp when `resolve` lands them. The engine buffers a tick's damage for Resolve;
/// the client applies each hit as it happens, so a pellet tested after the ones that killed a unit
/// finds it dead and flies on. Measured on client 15.535.29 on the Hunter, the one volley recorded
/// meeting a victim that fewer than 10 pellets kill (one scene, both sides): a point-blank volley,
/// all 10 pellets within reach of a Knight with 347 hp. The first five in creation order (offsets
/// 0, +7, -7, +14, -14) hit it for 420 on the creation tick and were never seen; the other five
/// (+21, -21, +28, -28, +35) were seen at the launch point on that tick and flew on to their range.
///
/// The sum is `resolve`'s: a hit Resolve drops (on a hidden building, on a unit inside its dash
/// immunity at `tick`) counts nothing, and a unit with a shield is never killed by the tick's hits,
/// because a shield takes the whole sum. Every hit in the buffer counts, whatever wrote it; only
/// pellets killing for pellets is measured. Whether a pellet passes a victim killed this tick by
/// something else, and in which order the client runs the tick's other hits, are unmeasured.
fn killed_this_tick(ents: &Entities, cards: &CardDb, calib: &Calib, dmg: &DamageBuffer, tick: u32, v: usize) -> bool {
    if ents.shield[v] > 0 || ents.dash_immune(v, tick) || stagger_untouchable(calib, ents, v) {
        return false;
    }
    let id = ents.id_of(v);
    let hidden = calib.hide_hidden_immune && ents.hide_shut(v);
    // status.DAMAGE_REDUCTION: each hit as `resolve` lands it.
    let r = damage_reduction_of(ents, cards, calib, tick, v);
    let dealt: i64 = dmg
        .hits
        .iter()
        .filter(|h| h.target == id && h.amount > 0 && (!hidden || h.ignores_hide))
        .map(|h| landed(h, r, calib.damage_reduction) as i64)
        .sum();
    dealt >= ents.hp[v] as i64
}

/// status.IDLE_BUFF: is unit `v`'s idle buff (card.rs `IdleBuffDef`: the Super Knight's shield, the Evo Knight's
/// reduction) on at `tick`? Never under not_read, never on a card without one, never while the unit deploys. Else on
/// from `idle_back` (entity.rs): 0 before the unit's first hit, and after a hit the first tick past the unit's attack
/// plus its BuffWhenNotAttackingTime (state.rs `idle_buff_pass`). Read at the tick's START state: the pass that moves
/// `idle_back` runs after Resolve, so the tick of the unit's own hit still counts as idle.
pub fn idle_on(ents: &Entities, cards: &CardDb, calib: &Calib, tick: u32, v: usize) -> bool {
    if calib.idle_buff == IdleBuffLaw::NotRead || cards.get(ents.card[v]).idle_buff.is_none() {
        return false;
    }
    #[cfg(not(clash_plant = "idle_shield_while_attacking"))]
    let back = ents.idle_back[v];
    #[cfg(clash_plant = "idle_shield_while_attacking")]
    let back = 0; // PLANT (regression): the idle buff never goes off, the unit's attack included.
    // status.IDLE_BUFF = client16402_on_through_deploy: an own idle buff (the Evo Knight's) is on through the deploy too.
    // Measured on client 16.402 (parity r76, live13): 8 of 8 hits on a deploying Evo Knight at 40 %, the engine's whole.
    // PLANT (regression) idle_buff_off_while_deploying: the new arm's own buff is still off while the unit deploys.
    #[cfg(not(clash_plant = "idle_buff_off_while_deploying"))]
    let through = matches!(calib.idle_buff, IdleBuffLaw::Client16402OnThroughDeploy | IdleBuffLaw::Client16635OffWithTheHit) && cards.get(ents.card[v]).idle_buff.is_some_and(|b| b.own.is_some());
    #[cfg(clash_plant = "idle_buff_off_while_deploying")]
    let through = false;
    (ents.deploy_ms[v] <= 0 || through) && tick >= back
}

/// status.DAMAGE_REDUCTION: the DamageReduction unit `v` takes a hit under at `tick`: the strongest of the buffs it
/// carries (its slots, and its own idle buff while that is on, `idle_on`), as every other multiplier column composes
/// (status.rs `compose`: the strongest of a sign applies). 0 under not_read and on a unit carrying none. The one
/// definition `resolve` and `killed_this_tick` read.
pub fn damage_reduction_of(ents: &Entities, cards: &CardDb, calib: &Calib, tick: u32, v: usize) -> i32 {
    if calib.damage_reduction == DamageReductionLaw::NotRead {
        return 0;
    }
    let mut r = ents.buff_slots(v).iter().filter(|s| !s.is_empty()).map(|s| cards.buffs[(s.id - 1) as usize].damage_reduction).max().unwrap_or(0);
    if let Some(own) = cards.get(ents.card[v]).idle_buff.as_ref().and_then(|b| b.own) {
        if idle_on(ents, cards, calib, tick, v) {
            r = r.max(cards.buffs[own as usize].damage_reduction);
        }
    }
    r
}

/// status.DAMAGE_REDUCTION: hit `amount` (> 0) on a unit whose DamageReduction is `r` (1..=100), under `law`. A
/// non-positive amount, and a unit with no reduction, pass unchanged. The shipped truncated_floor_one is
/// max(1, amount * (100 - r) / 100) with the division truncating, as every other percentage buff's is (status.rs
/// `compose`): measured at r = 100 on client 15.535.29 (sweep-SuperKnight, a Knight's 202 and a princess tower's hit
/// each take 1); the Evo Knight's 60, the Monk's 65 and the hero Valkyrie's 15 are datamined, and what the formula
/// gives at them is a hypothesis (202 at 60: 80).
pub fn reduce_hit(amount: i32, r: i32, law: DamageReductionLaw) -> i32 {
    if amount <= 0 || r <= 0 {
        return amount;
    }
    let (a, kept) = (amount as i64, (100 - r.min(100)) as i64);
    match law {
        DamageReductionLaw::NotRead => amount,
        #[cfg(not(clash_plant = "reduction_rounds_up"))]
        DamageReductionLaw::TruncatedFloorOne => (a * kept / 100).max(1) as i32,
        // PLANT (regression): the shipped arm rounds a partial reduction up (202 at 60: 81, not 80); 100 still gives 1.
        #[cfg(clash_plant = "reduction_rounds_up")]
        DamageReductionLaw::TruncatedFloorOne => ((a * kept + 99) / 100).max(1) as i32,
        DamageReductionLaw::TruncatedNoFloor => (a * kept / 100) as i32,
        DamageReductionLaw::CeilFloorOne => ((a * kept + 99) / 100).max(1) as i32,
    }
}

/// What hit `h` takes off a unit whose DamageReduction is `r`: `reduce_hit`, except on the unit's own drain or death
/// (`Hit::own`), which lands whole.
#[inline]
fn landed(h: &Hit, r: i32, law: DamageReductionLaw) -> i32 {
    if h.own {
        h.amount
    } else {
        reduce_hit(h.amount, r, law)
    }
}

/// One tick of a straight shot (`Projectile::straight`), after the move pass. Returns false
/// once it is gone.
///   * A PINGPONG throw: `t` advances; the shot tests the positions it hits against its
///     PREVIOUS frame's position (measured on client 15.535.29 on the Executioner's axe:
///     5 hits, the tightest miss 1519 against 1500), then moves to `pingpong_pos`. Its hit
///     set is cleared as the return leg starts, so it hits a unit once a leg, and it is gone
///     after `t = period`.
///   * A held pellet (`hold` > 0) stands at its launch point and tests there; under combat.HELD_SHOT_TEST =
///     client15535_untested a RandomDelay pellet (`stop_on_hit`) tests nothing while it stands.
///   * A one-way shot steps toward `aim`, the point ProjectileRange out, by
///     combat.PROJECTILE_STEP's law, and is GONE instead of taking the step that would reach
///     it: it is last seen at the last point within ProjectileRange (measured on client
///     15.535.29: 6933-6939 of 7000 for the boulder, 10789-10796 of 11000 for the arrow).
///     Otherwise it moves and tests its new position against the post-move positions.
///   * A shot with `stop_on_hit` (combat.PROJECTILE_COLLISIONS = client_columns on a
///     CheckCollisions row) is gone after any of these tests that hits, and a test passes a
///     unit this tick's earlier hits have killed (`killed_this_tick`, at `tick`).
#[allow(clippy::too_many_arguments)]
fn step_straight(
    ents: &Entities,
    hash: &SpatialHash,
    cards: &CardDb,
    calib: &Calib,
    p: &mut Projectile,
    dmg: &mut DamageBuffer,
    fx: &mut EffectBuffer,
    nb: &mut Vec<u32>,
    tick: u32,
) -> bool {
    // A Firecracker's spark keeps gone_before_aim under every arm (straight_hits' `spark`).
    let spark = p.firer_card.is_some_and(|c| cards.get(c).spark.is_some());
    let Some(s) = p.straight.as_mut() else { return false };
    // combat.PROJECTILE_COLLISIONS = client_columns on a CheckCollisions row: the shot is gone on
    // the tick it hits (measured on client 15.535.29: each of 134 Hunter pellets that hit a Knight
    // or a Giant in 7 runs was last seen the tick before the hit, and every drop is 84 a pellet gone).
    let stop = s.stop_on_hit;
    // combat.PINGPONG_CLOCK = client16635_thrower_hit_speed: `t` and `period` are ms; the throw's clock advances its rate,
    // capped at the period, and it is gone on the step after it reached it; its point is the whole degree t x 180 / period,
    // the apex (90) standing where the step before stood. At rate 50 this is the tick clock's path exactly.
    if s.period > 0 && s.rate_ms > 0 {
        if s.t >= s.period {
            return false;
        }
        let was = s.t;
        s.t = (s.t + s.rate_ms).min(s.period);
        if 2 * s.t > s.period && 2 * was <= s.period {
            s.hit.clear();
        }
        let deg = s.t * 180 / s.period;
        let deg = if deg == 90 { was * 180 / s.period } else { deg };
        let (origin, start) = (s.origin, s.start);
        let prev = p.pos;
        let hit = straight_hits(ents, hash, cards, calib, p, prev, dmg, fx, nb, tick);
        p.pos = pingpong_pos(origin, p.aim, start, deg, 180, p.team);
        return !(hit && stop);
    }
    if s.period > 0 {
        s.t += 1;
        if s.t > s.period {
            return false;
        }
        if 2 * s.t > s.period && 2 * (s.t - 1) <= s.period {
            s.hit.clear();
        }
        let (origin, start, t, period) = (s.origin, s.start, s.t, s.period);
        let prev = p.pos;
        let hit = straight_hits(ents, hash, cards, calib, p, prev, dmg, fx, nb, tick);
        p.pos = pingpong_pos(origin, p.aim, start, t, period, p.team);
        return !(hit && stop);
    }
    if s.hold > 0 {
        s.hold -= 1;
        // combat.HELD_SHOT_TEST = client15535_untested: a RandomDelay pellet (a CheckCollisions row's, `stop_on_hit`)
        // stands untested; it is tested again from its first step. A power shot's side copies test as before.
        // PLANT (regression) held_shot_tested: the new arm still tests the standing pellet.
        #[cfg(not(clash_plant = "held_shot_tested"))]
        if stop && calib.held_shot_test == crate::state::HeldShotTest::Client15535Untested {
            return true;
        }
        let here = p.pos;
        let hit = straight_hits(ents, hash, cards, calib, p, here, dmg, fx, nb, tick);
        return !(hit && stop);
    }
    // A hero Magic Archer's shot tests the segment from its firer to its point before the step that takes it off its launch
    // point (`first_step_segment_hits`). PLANT (regression) first_step_segment_unread: it tests no segment.
    #[cfg(not(clash_plant = "first_step_segment_unread"))]
    if segment_first_step(cards, p) {
        first_step_segment_hits(ents, hash, cards, calib, p, dmg, fx, nb, tick);
    }
    #[cfg(clash_plant = "first_step_segment_unread")]
    let _ = (segment_first_step, first_step_segment_hits);
    let np = projectile_advance(calib.projectile_step, p.pos, p.aim, p.speed, &mut p.frac, p.team);
    if np == p.aim {
        // combat.STRAIGHT_SHOT_RANGE_END = client16402_aim_point_tested: the last step reaches the aim and tests there (a shot
        // that does not stop on a hit). Measured on client 16.402 (parity r80, live13): 9 of 9 crown-tower hits only the last
        // step of a Magic Archer arrow can reach. PLANT (regression) straight_aim_untested: the shot is still gone untested.
        // combat.STRAIGHT_SHOT_RANGE_END = client172612006_spark_aim_tested (recorded 17.456 battles; shipped since RoyaleSim
        // 0.1.72 on the tables of client 16.635 and newer, `Calib::spark_aim_tested`): a Firecracker's spark tests the step
        // that reaches its aim too. A spark flies its 5000 from the landing point at 550 a tick, so its tenth step IS the aim
        // step, and a building it reaches there loses the spark's damage on it. Two buildings of the set take a spark on two
        // consecutive ticks, from two DIFFERENT sparks of one fan (a spark hits a unit once): a side-1 king tower (9,000/29,000)
        // loses 93 on t888 and again on t889, and a king tower loses 93 on t2610 and t2611 and again on t2669 and t2670 (59
        // ticks apart, one shot a 60). With the aim step untested the engine takes the first of each pair alone. The landing
        // reach is NOT the cause (the t888 hit is identical under combat.SPARK_LANDING_REACH = projectile_radius). Under
        // client16402_aim_point_tested, and on the 15.535.29 and 16.402 tables under either arm, a spark is gone on that step
        // untested (PLANT spark_aim_untested, in the helper, keeps it so under the new arm too).
        #[cfg(not(clash_plant = "straight_aim_untested"))]
        let aim_tested = !spark || calib.spark_aim_tested();
        // The plant's shot is gone untested under every arm, as the plant before the spark arm left it.
        #[cfg(clash_plant = "straight_aim_untested")]
        let aim_tested = {
            let _ = spark;
            false
        };
        if !stop && aim_tested {
            p.pos = np;
            let _ = straight_hits(ents, hash, cards, calib, p, np, dmg, fx, nb, tick);
        }
        return false;
    }
    p.pos = np;
    #[cfg(not(clash_plant = "range_shot_ends_on_first_hit"))]
    let hit = straight_hits(ents, hash, cards, calib, p, np, dmg, fx, nb, tick);
    // PLANT (regression): a straight shot ends on the first unit it hits, as a homing shot does.
    #[cfg(clash_plant = "range_shot_ends_on_first_hit")]
    let hit = if straight_hits(ents, hash, cards, calib, p, np, dmg, fx, nb, tick) {
        return false;
    } else {
        false
    };
    !(hit && stop)
}

/// THE FIRERS WHOSE STRAIGHT SHOTS TEST A SEGMENT ON THEIR FIRST STEP (`first_step_segment_hits`), by unit name: the hero
/// Magic Archer, whose three shot rows (its arrow, its power shot's middle and the middle's side copies) carry client
/// 16.635's initial collision check against enemy troops. The check reads the shot's firer, and the side copies have
/// none of their own (the middle makes them, `power_copies`), so only the arrow and the middle test a segment. Kept here,
/// not on `CardDef`, whose Debug is the card fingerprint.
pub const SEGMENT_SHOT_FIRERS: [&str; 1] = ["EliteArcherHero"];

/// Is one-way straight shot `p`, fired by one of `SEGMENT_SHOT_FIRERS` from its start radius, still on its launch point,
/// its first step to come? A power shot's side copy (`power_copies`: made by the middle, from its own point, start 0)
/// never is. Its distance to its aim is then its whole flight's to within half a step: the aim's distance from its
/// firer's centre at launch less `Straight::start`. Each step takes a whole step off it.
fn segment_first_step(cards: &CardDb, p: &Projectile) -> bool {
    let Some(s) = p.straight.as_ref() else { return false };
    if s.period > 0 || s.start <= 0 {
        return false;
    }
    if !p.firer_card.is_some_and(|c| SEGMENT_SHOT_FIRERS.contains(&cards.get(c).unit_name.as_str())) {
        return false;
    }
    let flight = isqrt(s.origin.dist2(p.aim)) - i64::from(s.start);
    isqrt(p.pos.dist2(p.aim)) + i64::from(p.speed) / 2 > flight
}

// Ported from crforge core/src/main/java/org/crforge/core/battle/unit/BattleWorld.java @ f0659dafabfb9d2a4a8d3b22a9d14de306f5e4de (https://github.com/voonhous/crforge), adapted
// (BattleWorld.initialCollisionCheck; Apache-2.0, see THIRD_PARTY_NOTICES.md)
/// THE FIRST STEP'S SEGMENT TEST of a `SEGMENT_SHOT_FIRERS` shot (`step_straight`, before the step that takes it off its
/// launch point, `segment_first_step`): every enemy troop whose circle meets the segment from its live firer's centre to
/// the shot's point (`circle_meets_segment`) takes the shot's hit, once: it joins the shot's hit set, so the steps after
/// pass it. The hit lands as `straight_hits` lands one, a pushback measured from the shot's point; a building or a crown
/// tower is not tested, a troop in its dash immunity is passed without joining the set, and nothing is tested once the
/// firer is gone. Measured on client 16.635 (parity r103, Live's 16.635 battles): a Bat 262 behind a hero Magic Archer's
/// centre died on the arrow's first step (20261103-205701-A t1267), 2,180 from the arrow's launch point, where the engine
/// had passed it by. The oracle's il-mg-16635 set (4 battles with the hero) has no troop within its radius of a segment
/// short of the launch point's reach: its 30 losses on the arrows' launch ticks all lay within that reach.
#[allow(clippy::too_many_arguments)]
fn first_step_segment_hits(
    ents: &Entities,
    hash: &SpatialHash,
    cards: &CardDb,
    calib: &Calib,
    p: &mut Projectile,
    dmg: &mut DamageBuffer,
    fx: &mut EffectBuffer,
    nb: &mut Vec<u32>,
    tick: u32,
) {
    let Some(firer) = p.firer.filter(|f| ents.is_alive(*f)) else { return };
    let (from, to) = (ents.pos[firer.index as usize], p.pos);
    let (team, damage, crown_pct, hits_air, hits_ground, buff, pulse) = (p.team, p.damage, p.crown_pct, p.hits_air, p.hits_ground, p.buff, p.pulse);
    let (src_level, before_damage) = (p.src_level, p.buff_first);
    let bonus = Bonus { hit: p.bonus, crown: p.bonus_crown };
    let Some(s) = p.straight.as_mut() else { return };
    let ctx = SpellCtx { ents, hash, cards, calib, steps: &[], tick };
    // What `straight_hits` passes over, read from the same keys.
    let bodiless = calib.guard_landing_straight_shot == crate::state::GuardLandingStraightShot::Client16635BodilessPassedOver;
    let underground_immune = calib.spawn_pathfind_body == SpawnPathfindBody::Untouchable;
    let hidden_immune = calib.hide_hidden_immune;
    // The broad phase: every centre within half the segment and the largest radius of its middle.
    let mid = Vec2::new(from.x + (to.x - from.x) / 2, from.y + (to.y - from.y) / 2);
    let half = i32::try_from(isqrt(from.dist2(to)) / 2 + 1).unwrap_or(i32::MAX / 2);
    hash.neighbours_within(ents, mid, half.saturating_add(hash.max_radius()), nb);
    for &w in nb.iter() {
        let v = w as usize;
        if !ents.alive[v] || ents.hp[v] <= 0 || ents.kind[v].is_building() || (s.only_enemies && ents.team[v] == team) {
            continue;
        }
        if if ents.in_air(v) { !hits_air } else { !hits_ground } {
            continue;
        }
        if crate::target::rider_untouchable(calib, ents, v) || ents.passes_over(v) || ents.dash_immune(v, tick) {
            continue;
        }
        if bodiless && (ents.strike_skip.get(v).copied().unwrap_or(false) || ents.landing_unscanned(v, tick, false)) {
            continue;
        }
        if untouchable_now(ents, v, hidden_immune, underground_immune, false) || stagger_untouchable(calib, ents, v) {
            continue;
        }
        if !circle_meets_segment(ents.pos[v], ents.radius[v], from, to) {
            continue;
        }
        let id = ents.id_of(v);
        match s.hit.binary_search(&id) {
            Ok(_) => continue,
            Err(k) => s.hit.insert(k, id),
        }
        dmg.hits.push(Hit { target: id, amount: damage_against(ents.kind[v], damage, crown_pct, calib.crown_rounding) + bonus.on(ents.kind[v]), ignores_hide: false, own: false, shot: false });
        if let Some(b) = buff {
            fx.buffs.push(BuffHit { by_hit: true, src_level, before_damage, ..BuffHit::plain(id, b, b.time_ms, pulse) });
        }
        if s.push > 0 {
            push_from(&ctx, team, v, to, &KnockbackDef { distance: s.push, all: s.push_all }, false, fx);
        }
    }
}

// Ported from crforge core/src/main/java/org/crforge/core/pathfinding/index/SegmentTests.java @ f0659dafabfb9d2a4a8d3b22a9d14de306f5e4de (https://github.com/voonhous/crforge), adapted
// (SegmentTests.circleNearSegment; Apache-2.0, see THIRD_PARTY_NOTICES.md)
/// Does the circle of centre `c` and radius `r` meet the segment from `a` to `b` (SUBTILES)? Read in native units: the
/// segment's point nearest the centre, its projection clamped to the segment's ends and each axis truncated toward zero,
/// within the radius of the centre, the edge included.
fn circle_meets_segment(c: Vec2, r: i32, a: Vec2, b: Vec2) -> bool {
    let k = i64::from(K);
    let (ax, ay, bx, by) = (i64::from(a.x) / k, i64::from(a.y) / k, i64::from(b.x) / k, i64::from(b.y) / k);
    let (cx, cy, rn) = (i64::from(c.x) / k, i64::from(c.y) / k, i64::from(r) / k);
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    let (nx, ny) = if len2 == 0 {
        (ax, ay)
    } else {
        let t = (dx * (cx - ax) + dy * (cy - ay)).clamp(0, len2);
        (t * dx / len2 + ax, t * dy / len2 + ay)
    };
    (cx - nx) * (cx - nx) + (cy - ny) * (cy - ny) <= rn * rn
}

/// combat.DEFLECT_RETURN_TOWER_SHARE: DEFLECTED_PRJ_TOWERS_DMG_MUL, the share in percent of its crown-tower damage a shot
/// a Monk's Deflect sent back deals a crown tower (the client tables' globals: 25 in clients 15.535.29, 16.402 and 16.635),
/// read under client16635_tower_quarter (`step_projectiles`). A troop or a building takes it whole
/// (DEFLECTED_PRJ_UNITS_DMG_MUL 100).
pub const DEFLECTED_PRJ_TOWERS_DMG_MUL: i32 = 25;

/// combat.DEFLECT_CATCH = client16635_flight_height: (firer's unit name, ProjectileStartZ, its shot's Gravity) of the
/// firers whose shots a deflect catch measures at their flight height (`flight_height`), from the client 16.635 tables:
/// the PrincessTower building's row (TowerPrincessProjectile), the IceWizard's (ice_wizardProjectile) and the Cannon's
/// (TowerCannonball, no Gravity). Kept here, not on `CardDef`, whose Debug is the card fingerprint. These are the firers
/// measured on the oracle's il-mg-16635 set; every other firer's shot is caught on the ground plane, as under flat_edge.
pub const DEFLECT_FLIGHT_ROWS: [(&str, i32, i32); 3] = [("PrincessTower", 3000, 60), ("IceWizard", 1500, 50), ("Cannon", 2500, 0)];

/// Does unit `id` carry a Deflect (card.rs `AbilityEffect::Deflect`, the Monk's)?
fn carries_deflect(cards: &CardDb, ents: &Entities, id: EntityId) -> bool {
    matches!(cards.get(ents.card[id.index as usize]).ability.as_ref().map(|a| &a.effect), Some(crate::card::AbilityEffect::Deflect { .. }))
}

/// combat.DEFLECT_CATCH = client16635_flight_height: shot `p`'s flight height (native units) at `np`, on its way to `tp`,
/// the arc that fits the client's catches: its firer's ProjectileStartZ (`DEFLECT_FLIGHT_ROWS`) less the share t / total
/// of it (the climb to the ground), plus (t less total) t times Gravity x -500 / 1000, each division truncated, where t and
/// total are whole ticks of flight: the isqrt of the native distance from its flight start (`Projectile::flight_start`) to
/// `np`, and to `tp`, over its speed a tick (total at least 1). None for a shot with no flight start noted for its target,
/// a firer with no row or a hero record.
fn flight_height(cards: &CardDb, p: &Projectile, np: Vec2, tp: Vec2) -> Option<i64> {
    let (start, by) = p.flight_start?;
    let card = p.firer_card?;
    if by != p.target || cards.is_hero_record(card) {
        return None;
    }
    let unit = cards.get(card).unit_name.as_str();
    let &(_, start_z, gravity) = DEFLECT_FLIGHT_ROWS.iter().find(|(name, _, _)| *name == unit)?;
    let k = i64::from(K);
    let speed = (i64::from(p.speed) / k).max(1);
    let native = |a: Vec2, b: Vec2| -> i64 {
        let (dx, dy) = (i64::from(a.x - b.x) / k, i64::from(a.y - b.y) / k);
        isqrt(dx * dx + dy * dy)
    };
    let total = (native(tp, start) / speed).max(1);
    let t = native(np, start) / speed;
    Some(arc_height(i64::from(start_z), i64::from(gravity), t, total))
}

/// THE ARC LAW combat.DEFLECT_CATCH = client16635_flight_height fits (`flight_height`): the height, native units, of a
/// shot that left from height `z0` with its row's Gravity `g`, `t` of its `total` whole ticks of flight in: `z0` less the
/// share t / total of it, plus (t less total) t times g x -500 / 1000, each division truncated (`total` at least 1).
/// Measured on the client's deflect catches for three firers only (`DEFLECT_FLIGHT_ROWS`); the bindings' `progress_json`
/// reads it for every shot, from the table's columns.
pub fn arc_height(z0: i64, g: i64, t: i64, total: i64) -> i64 {
    let total = total.max(1);
    (t - total) * t * (g * -500 / 1000) + -z0 * t / total + z0
}

/// combat.DEFLECT_CATCH: does a deflecting champion's area (radius `r`, SUBTILES, about his point `tp`) reach shot `p`,
/// which this tick's step has brought to `np`? Under flat_edge (`flight` false, the engine's) when its ground point lies
/// within `r` (dist2 at most r2). Under client16635_flight_height on its arrival (`np` its aim) as under flat_edge, else
/// when its point at its flight height (`flight_height`) lies strictly within `r` in native units; a shot with no
/// flight height is measured on the ground plane.
fn deflect_reaches(cards: &CardDb, p: &Projectile, np: Vec2, tp: Vec2, r: i32, flight: bool) -> bool {
    let ground = np.dist2(tp) <= i64::from(r) * i64::from(r);
    if !flight || np == p.aim {
        return ground;
    }
    match flight_height(cards, p, np, tp) {
        Some(z) => {
            let k = i64::from(K);
            let (dx, dy, rn) = (i64::from(np.x - tp.x) / k, i64::from(np.y - tp.y) / k, i64::from(r) / k);
            dx * dx + dy * dy + z * z < rn * rn
        }
        None => ground,
    }
}

/// Advance every projectile; arrivals write into the damage buffer. Each
/// projectile depends only on its own state and the (unchanging during this
/// phase) entity positions, so processing order is irrelevant. A straight shot
/// (`step_straight`) writes its hits as it passes and keeps its own hit set, so no
/// projectile reads another's state. The one exception is a `stop_on_hit` shot
/// (combat.PROJECTILE_COLLISIONS = client_columns), which reads the hits written before
/// it this tick (`killed_this_tick`, at `tick`): the list is in creation order (shots are
/// appended as they are made and `retain_mut` keeps the order), so it reads those of the
/// shots created before it.
#[allow(clippy::too_many_arguments)]
pub fn step_projectiles(
    ents: &Entities,
    hash: &SpatialHash,
    cards: &CardDb,
    calib: &Calib,
    projectiles: &mut Vec<Projectile>,
    dmg: &mut DamageBuffer,
    fx: &mut EffectBuffer,
    areas: &mut Vec<crate::spell::AreaRelease>,
    units: &mut Vec<crate::spell::Release>,
    scratch: &mut Vec<u32>,
    tick: u32,
    deflecting: &[(EntityId, i32)],
    dodging: &[EntityId],
) {
    let rounding = calib.crown_rounding;
    // combat.DEFLECT_CATCH = client16635_flight_height: a deflect catch at the shot's flight height, a splash shot caught
    // too, the caught shot sent back from its own point (`deflect_reaches`, below). PLANT (regression)
    // deflect_catch_on_ground: the new arm still catches on the ground plane, a single-target shot only, back from his
    // centre.
    #[cfg(not(clash_plant = "deflect_catch_on_ground"))]
    let flight = calib.deflect_catch == crate::state::DeflectCatch::Client16635FlightHeight;
    #[cfg(clash_plant = "deflect_catch_on_ground")]
    let flight = {
        let _ = calib.deflect_catch;
        false
    };
    // combat.SPAWN_PROJECTILE = client_spark_fan: the sparks the carriers landing this tick release,
    // appended after every projectile has stepped, so each first steps next tick. In a cell so that the pass's step
    // can be run again on the tick's Evo hops (combat.EVO_CHAIN_HOP_FIRST_STEP, below).
    let released: std::cell::RefCell<Vec<Projectile>> = std::cell::RefCell::new(Vec::new());
    let mut step = |p: &mut Projectile| -> bool {
        if p.fresh {
            // born this tick: its first step is next tick's (combat.PROJECTILE_LAUNCH)
            p.fresh = false;
            return true;
        }
        if p.straight.is_some() {
            let more = step_straight(ents, hash, cards, calib, p, dmg, fx, scratch, tick);
            // THE EVO FIRECRACKER'S SPARK leaves its small fireworks where its flight ends (card.rs `FireworksDef`).
            #[cfg(not(clash_plant = "fireworks_never"))]
            if !more {
                if let Some(card) = p.firer_card.filter(|c| cards.get(*c).evo.as_ref().is_some_and(|v| v.fireworks.is_some())) {
                    areas.push(crate::spell::AreaRelease { team: p.team, card, level: p.src_level, pos: p.pos, target: None, part: Some(crate::card::EVO_SPARK_FIREWORKS) });
                }
            }
            return more;
        }
        // A CHAINED SHOT'S HOP waits on the target it hit (CHAIN_HOP_WAIT_TICKS).
        if let Some(c) = p.chain.as_mut().filter(|c| c.wait > 0) {
            c.wait -= 1;
            return true;
        }
        let alive = ents.is_alive(p.target) && ents.hp[p.target.index as usize] > 0;
        // hide.DRILL_UNDER_SHOT = client15535_dropped: a shot flying at an Evo Goblin Drill building that has gone under is
        // dropped: it no longer follows the building and lands on nothing (client 15.535.29, sp-f4-drill-s0 t1011: the
        // arrow lost its target on the hide tick, the pending 109 went to 0 and no hitpoint moved).
        // PLANT (regression) drill_under_shot_lands: the new arm still lands the shot.
        #[cfg(not(clash_plant = "drill_under_shot_lands"))]
        let alive = alive
            && !(calib.drill_under_shot == crate::state::DrillUnderShot::Client15535Dropped
                && ents.hide[p.target.index as usize] == HideState::Hidden
                && cards.get(ents.card[p.target.index as usize]).evo.as_ref().is_some_and(|v| v.drill.is_some()));
        // hide.TUNNEL_SHOT = client16635_dropped: and so is a shot at a unit gone under ground (a Mighty Miner's lane switch):
        // it flies to where he went under and lands on nothing. Measured on client 16.635 (parity r95, the oracle's il-mg-16635 set:
        // 7 of 7 shots in flight at a switching Miner, a tower's arrow or an Ice Wizard's shot, ended on his dig point with no
        // damage; the engine's landed on him 3-9 ticks after he surfaced). PLANT (regression) tunnel_shot_lands: the new arm
        // still lands it.
        #[cfg(not(clash_plant = "tunnel_shot_lands"))]
        let alive = alive && !(calib.tunnel_shot == crate::state::TunnelShot::Client16635Dropped && ents.underground(p.target.index as usize));
        // A spark carrier flies to the point it was aimed at and never follows its target, and so does a shot
        // that keeps its aim (`Projectile::fixed`, combat.NON_HOMING_AIM = fixed_at_fire).
        #[cfg(not(clash_plant = "carrier_follows_target"))]
        let follows = p.carrier.is_none() && !p.fixed;
        #[cfg(clash_plant = "carrier_follows_target")]
        let follows = !p.fixed; // PLANT (regression): the new arm's carrier follows its target, as a homing shot does.
        if alive && follows {
            p.aim = ents.pos[p.target.index as usize];
        }
        // combat.HOOK_LANDING: where a hook stood at the start of this tick, before its step.
        let start = p.pos;
        // A SPEAR'S TRAIL (`Projectile::trail`; card.rs `SpearDef`): on step n of its flight every trail area due by
        // then (area k on step floor((first + k x every) / TICK_MS)) is released on the point the spear held before
        // this step's move, cast in this Projectile phase as the landing's area is. Measured on client 15.535.29
        // (sp-rage-5000-s0 and sp-rage-4000-s0, own troops walking the spears' lines; the recordings list no area): the
        // first area stands 1800 along the flight (the point before step 4's move, 200 ms). The later areas' spacing
        // (every 160 ms, floor) is the reading that agrees best with the probes' raged ticks (825 of 930 clean ticks
        // against 790 for ceil on sp-rage-4000-s0), not a measurement of their points.
        if let Some(tr) = p.trail.as_mut() {
            tr.steps = tr.steps.saturating_add(1);
            #[cfg(not(clash_plant = "spear_trail_dropped"))]
            if let Some(sp) = cards.get(tr.card).evo.as_ref().and_then(|v| v.spear) {
                let dt = calib.tick_ms.max(1);
                // actions.SUB_TICK_DELAY_ROUNDING = client172612006_made_next_tick (`Calib::made_clock_lag`): the spear is
                // made during the tick, so its trail counts from the tick after. Measured on client 17.456 (parity r115,
                // 5 of 5 spears): its first two areas on steps 4 and 7 (150 and 310 ms), on the points of steps 3 and 6.
                let lag = calib.made_clock_lag() as i32;
                while i32::from(tr.steps) >= (sp.trail_first_ms + sp.trail_every_ms * i32::from(tr.next)) / dt + lag {
                    areas.push(crate::spell::AreaRelease { team: p.team, card: tr.card, level: tr.level, pos: start, target: None, part: None });
                    tr.next = tr.next.saturating_add(1);
                }
            }
        }
        // combat.DEFLECT_ROW_BEHAVIOUR: a shot whose row says NoDeflect (`Projectile::no_deflect`: the Electro Dragon's,
        // the Electro Spirit's, the Fire, Ice and Heal Spirits') passes a deflecting champion's area. It is not caught
        // (below), so it flies to him and lands on its arrival as on anyone, a splash shot splashing round him; where it
        // lands on him nothing goes back; and no flight start is noted for a catch it never meets. Read off the client's
        // rows (projectiles DeflectBehaviour, clients 16.635 and 17.456), not measured: no capture shows a deflecting Monk
        // against one of these shooters.
        // PLANT (regression) no_deflect_unread: every shot at him is caught and sent back, as before.
        #[cfg(not(clash_plant = "no_deflect_unread"))]
        let passes = p.no_deflect;
        #[cfg(clash_plant = "no_deflect_unread")]
        let passes = false;
        // combat.DEFLECT_CATCH = client16635_flight_height: a shot at a champion with a Deflect notes where its flight
        // begins, its point before its first step, and the unit it flies at (`Projectile::flight_start`).
        if flight && alive && !passes && !p.flight_start.is_some_and(|(_, by)| by == p.target) && carries_deflect(cards, ents, p.target) {
            p.flight_start = Some((p.pos, p.target));
        }
        // combat.PROJECTILE_STEP: the aim is the target's position after it moved this tick.
        let np = projectile_advance(calib.projectile_step, p.pos, p.aim, p.speed, &mut p.frac, p.team);
        p.pos = np;
        // A DEFLECT'S AREA (card.rs `AbilityEffect::Deflect::radius`, the Monk's 1500): an enemy single-target shot at a
        // champion whose deflect is active lands on the tick its step brings it within the area's radius of him, not at
        // his centre. Measured on client 15.535.29 (sp-champ-Monk-s0): a Musketeer 5996 away, three shots of three a tick
        // before a flight to his centre would land (t233, t253, t273), their returns a tick earlier too.
        // combat.DEFLECT_CATCH = client16635_flight_height: his area is a sphere standing on the ground. The shot is caught
        // on the tick its point after the step, at its flight height there, lies strictly inside it, or on its arrival
        // (`deflect_reaches`); a splash shot is caught too. Measured on client 16.635 (parity r101, the oracle's
        // il-mg-16635 set: 72 of 72 caught shots in 12 deflect windows, 667 of 667 tick decisions; the ground plane fits
        // 23 of the 72, a tick early on the others: the tower arrows 1,160 to 1,435 from him after a step flew on).
        #[cfg(not(clash_plant = "deflect_catches_at_body"))]
        let caught = alive && !passes && (p.splash == 0 || flight) && !p.deflected && {
            let tp = ents.pos[p.target.index as usize];
            let shot: &Projectile = p;
            deflecting.iter().any(|(id, r)| *id == shot.target && deflect_reaches(cards, shot, np, tp, *r, flight))
        };
        #[cfg(clash_plant = "deflect_catches_at_body")]
        let caught = false; // PLANT (regression): the shot flies to his centre.
        if np != p.aim && !caught {
            return true;
        }
        // combat.DASH_IMMUNE_HITS = client16402_held_to_immunity_end: a shot that was flying at its target when the target's
        // dash began waits on it while it is dash-immune (its first tick out of the immunity is its landing).
        if p.held
            && calib.dash_immune_hits == crate::state::DashImmuneHits::Client16402HeldToImmunityEnd
            && alive
            && ents.dash_immune(p.target.index as usize, tick)
        {
            return true;
        }
        // THE RUNE GIANT'S PROJECTILE deals no damage either. Its landing on a live friend is handed to Resolve
        // (state.rs `apply_effects` puts the enchant on it); one whose friend died in flight lands on nothing (the
        // table's AllowResetTarget is false).
        if let Some(en) = p.enchant {
            #[cfg(not(clash_plant = "projectile_enchant_dropped"))]
            if alive {
                fx.enchants.push((p.target, en));
            }
            #[cfg(clash_plant = "projectile_enchant_dropped")]
            let _ = en; // PLANT: the projectile lands and enchants nobody.
            return false;
        }
        // THE ROYAL CHEF'S PANCAKE (combat.TOWER_TROOP_COOKING) deals no damage either: its landing on a live friend is
        // handed to Resolve (state.rs `apply_effects` levels the friend up); one whose friend died in flight lands on nothing.
        if p.pancake {
            if alive {
                fx.pancakes.push(p.target);
            }
            return false;
        }
        // combat.SPECIAL_HOOK = client_hook_drag: a hook deals no damage. Its landing on a
        // live target is handed to Resolve (state.rs `apply_effects` starts the drag); a hook
        // whose target died in flight lands on nothing.
        if let Some(by) = p.hook {
            if alive {
                fx.hooks.push((p.target, by, start));
            }
            return false;
        }
        if let Some(c) = p.carrier {
            // It lands: it deals nothing itself (the rocket's row has no Damage) and releases its sparks.
            release_sparks(ents, hash, cards, calib, p, c, dmg, fx, scratch, &mut released.borrow_mut(), tick);
            // THE EVO FIRECRACKER'S ROCKET leaves its big fireworks where it lands (card.rs `FireworksDef`).
            #[cfg(not(clash_plant = "fireworks_never"))]
            if cards.get(c.card).evo.as_ref().is_some_and(|v| v.fireworks.is_some()) {
                areas.push(crate::spell::AreaRelease { team: p.team, card: c.card, level: p.src_level, pos: p.aim, target: None, part: Some(crate::card::EVO_FIREWORKS) });
            }
            return false;
        }
        // The enchant bonus the shot was fired with (`enchant_bonus`): on each splash victim, or on the one target.
        let bonus = Bonus { hit: p.bonus, crown: p.bonus_crown };
        // combat.CHAIN_HOP_DEAD_TARGET = client16402_hops_on_from_last_point: a hop (not the fired shot: it has hit one
        // unit before this one) of a plain chain whose target died before it landed goes on from the target's last point.
        // PLANT (regression) dead_hop_ends: the new arm's chain still ends on a dead target.
        // client16635_fired_shot_too: the fired shot goes on as well. PLANT (regression) leap_dies_with_target: it still ends.
        #[cfg(not(clash_plant = "leap_dies_with_target"))]
        let fired_too = calib.chain_hop_dead_target == crate::state::ChainHopDeadTarget::Client16635FiredShotToo;
        #[cfg(clash_plant = "leap_dies_with_target")]
        let fired_too = false;
        #[cfg(not(clash_plant = "dead_hop_ends"))]
        let dead_hop_goes_on = !alive && p.chain.as_ref().is_some_and(|c| c.left > 0 && c.evo.is_none() && (fired_too || c.hit.len() >= 2));
        #[cfg(clash_plant = "dead_hop_ends")]
        let dead_hop_goes_on = false;
        // combat.DEFLECT_CATCH = client16635_flight_height: a splash shot his area caught lands on him alone, as a
        // single-target shot (the branch below), and goes back. Measured on client 16.635 (parity r101, the oracle's
        // il-mg-16635 set: 5 of 5 Ice Wizard shots took 50 of 143 off the deflecting Monk and nothing off the neighbours
        // in their splash, 3 of them inside 1,500, and 143 off the wizard).
        let caught_splash = caught && flight;
        if p.splash > 0 && !caught_splash {
            let from = dmg.hits.len();
            let crown_square = (calib.troop_splash_crown_reach == crate::state::TroopSplashCrownReach::Client16635CrownSquareStrict).then_some(calib.crown_square_half_side);
            splash_passing_sq(ents, hash, p.team, p.aim, p.splash, p.hits_air, p.hits_ground, p.damage, p.crown_pct, rounding, dmg, scratch, Some((tick, true, Some(p.target))), crown_square, calib.splash_building_square());
            // AN EVO BOMBER'S LATER LANDING spares every unit the throw's earlier landings hit (card.rs `BounceDef`).
            #[cfg(not(clash_plant = "bounce_rehits"))]
            if let Some(b) = p.bounce.as_ref().filter(|b| !b.hit.is_empty()) {
                let mut k = from;
                while k < dmg.hits.len() {
                    if b.hit.binary_search(&dmg.hits[k].target).is_ok() {
                        dmg.hits.remove(k);
                    } else {
                        k += 1;
                    }
                }
            }
            add_splash_bonus(ents, calib, &mut dmg.hits[from..], bonus, p.target);
            // THE SHOT'S PUSHBACK (`Projectile::push`, card.rs `ShotSplashDef::knockback`: the Goblin Rocket Silo's rocket):
            // each unit the splash hits is pushed radially from the landing point, as a spell projectile's impact pushes (a
            // Fireball's), its ladder's first step on the next tick. Read off the row, not measured. A unit `resolve` drops the
            // hit on is not pushed either, as a straight shot passes it (`straight_hits`) and a spell's area spares it
            // (spell.rs `eligible`): a member still waiting out its stagger (formation.STAGGER_WAIT: unhittable and
            // immovable), a unit under ground.
            // PLANT (regression) shot_splash_unpushed: the splash pushes nothing, as before.
            // PLANT (regression) shot_splash_pushes_the_spared: the push reaches a unit the hit spares.
            #[cfg(not(clash_plant = "shot_splash_unpushed"))]
            if let Some((distance, all)) = p.push {
                let ctx = SpellCtx { ents, hash, cards, calib, steps: &[], tick };
                let k = KnockbackDef { distance, all };
                for h in &dmg.hits[from..] {
                    let v = h.target.index as usize;
                    #[cfg(not(clash_plant = "shot_splash_pushes_the_spared"))]
                    if stagger_untouchable(calib, ents, v)
                        || untouchable_now(ents, v, calib.hide_hidden_immune, calib.spawn_pathfind_body == SpawnPathfindBody::Untouchable, h.ignores_hide)
                    {
                        continue;
                    }
                    push_from(&ctx, p.team, v, p.aim, &k, false, fx);
                }
            }
            if let Some(f) = p.firer.filter(|_| ice_firer(cards, p.firer_card)) {
                // spawner.ICE_KILL_LAUNCH = client16635_launch_not_a_kill: a kamikaze that launched this tick died by its own
                // launch, not by this shot (`launched_kamikaze`).
                let victims: Vec<EntityId> =
                    dmg.hits[from..].iter().map(|h| h.target).filter(|&v| !launched_kamikaze(ents, cards, calib, &dmg.hits[..from], v)).collect();
                dmg.firers.extend(victims.into_iter().map(|v| (f, v)));
            }
            // hide.SHOT_AT_HIDING_BUILDING = client15535_lands: the splash's hit on the building the shot was fired at
            // passes its hide (`shot_passes_hide`).
            if shot_passes_hide(calib) {
                for h in dmg.hits[from..].iter_mut().filter(|h| h.target == p.target) {
                    h.ignores_hide = true;
                }
            }
            apply_attack_buff(ents, calib, p.buff, p.pulse, (p.src_level, p.buff_first), p.target, scratch, fx);
            // AN EVO BOMBER'S BOUNCE (`Projectile::bounce`, card.rs `BounceDef`): a new bomb on the landing point, aimed
            // `range` on along the line this flight came (from `BounceHop::from`), one bounce fewer; it first steps next
            // tick, as every released shot does.
            #[cfg(not(clash_plant = "bounce_never"))]
            if let Some(b) = p.bounce.as_ref().filter(|b| b.left > 0) {
                let (dx, dy) = (i64::from(p.aim.x - b.from.x), i64::from(p.aim.y - b.from.y));
                let len = isqrt(dx * dx + dy * dy);
                if len > 0 {
                    let r = i64::from(b.range);
                    let next = Vec2::new(p.aim.x + (dx * r / len) as i32, p.aim.y + (dy * r / len) as i32);
                    // The next landing spares this one's victims too.
                    let mut hit = b.hit.clone();
                    for h in &dmg.hits[from..] {
                        if let Err(k) = hit.binary_search(&h.target) {
                            hit.insert(k, h.target);
                        }
                    }
                    let hop = BounceHop { left: b.left - 1, range: b.range, from: p.aim, hit };
                    released.borrow_mut().push(Projectile { pos: p.aim, aim: next, fixed: true, frac: Vec2::default(), fresh: false, bounce: Some(hop), tag: ObjTag::copied(&p.tag), ..p.clone() });
                }
            }
        } else if alive {
            let ti = p.target.index as usize;
            // combat.DASH_IMMUNE_HITS = client16402_last_tick_lands_if_flying_at_dash_start: only a shot marked at its target's
            // dash start (`held`) is a last-tick shot. Measured on client 16.635 (parity r86, live15n 20261103-192522-A): a tower
            // arrow launched into a guard's charge and arriving on its immunity's last tick took nothing; every 16.402 landing
            // there (parity r73/r74) was a shot fired before the dash. _guard_charge_start (parity r87): on the guard's charge
            // alone; r86's earlier first divergences were a Golden Knight's chain and a Boss Bandit's dash.
            // PLANT (regression) last_immune_launch_ignored: the new arms still land a shot launched during the dash.
            // PLANT (regression) guard_launch_rule_every_dash: _guard_charge_start drops a launched shot on every dash.
            #[cfg(not(clash_plant = "last_immune_launch_ignored"))]
            let shot = p.held
                || match calib.dash_immune_hits {
                    crate::state::DashImmuneHits::Client16402LastTickLandsIfFlyingAtDashStart => false,
                    #[cfg(not(clash_plant = "guard_launch_rule_every_dash"))]
                    crate::state::DashImmuneHits::Client16402LastTickLandsIfFlyingAtGuardChargeStart => !cards.is_guard_unit(ents.card[ti]),
                    #[cfg(clash_plant = "guard_launch_rule_every_dash")]
                    crate::state::DashImmuneHits::Client16402LastTickLandsIfFlyingAtGuardChargeStart => false,
                    _ => true,
                };
            #[cfg(clash_plant = "last_immune_launch_ignored")]
            let shot = true;
            let amount = damage_against(ents.kind[ti], p.damage, p.crown_pct, rounding) + bonus.on(ents.kind[ti]);
            // combat.DEFLECT_RETURN_TOWER_SHARE = client16635_tower_quarter: a shot a Monk's Deflect sent back
            // (`deflected`, single-target and homing: the splash branch above never sees one) deals a crown tower
            // DEFLECTED_PRJ_TOWERS_DMG_MUL (25 %) of its crown-tower damage, truncated, before the tick's sum; a troop or a
            // building takes it whole. Measured on client 16.635 (parity r100, the oracle's il-mg-16635 set: 66 of 66
            // returned tower arrows took 43 of their 173 off their tower, 0 against). PLANT (regression)
            // deflect_return_tower_whole: the new arm still deals it whole.
            #[cfg(not(clash_plant = "deflect_return_tower_whole"))]
            let amount = if p.deflected && ents.kind[ti].is_crown_tower() && calib.deflect_return_tower_share == crate::state::DeflectReturnTowerShare::Client16635TowerQuarter {
                amount * DEFLECTED_PRJ_TOWERS_DMG_MUL / 100
            } else {
                amount
            };
            dmg.hits.push(Hit { target: p.target, amount, ignores_hide: shot_passes_hide(calib), own: false, shot });
            if let Some(f) = p.firer.filter(|_| ice_firer(cards, p.firer_card)) {
                dmg.firers.push((f, p.target));
            }
            // A DEFLECT (card.rs `AbilityEffect::Deflect`, the Monk's): an enemy shot landing on a champion whose deflect
            // is active also goes back at its firer, for its full damage, from where he stands; the hit on him stands
            // (his buff's DamageReduction cuts it, combat.rs `reduce_hit`). Measured on client 15.535.29: a level-11
            // Musketeer's 217 took 75 off the deflecting Monk and 217 off the Musketeer six ticks later, three shots of
            // three. A splash shot, a shot that was itself deflected and a shot whose row says NoDeflect (`passes`,
            // combat.DEFLECT_ROW_BEHAVIOUR) go nowhere; a returned shot carries its damage only, not the shot's buff, area
            // or trail (an Evo Elite Barbarian's spear comes back bare); all unmeasured.
            #[cfg(not(clash_plant = "deflect_returns_nothing"))]
            let returns = !p.deflected && !passes && deflecting.iter().any(|(id, _)| *id == p.target);
            #[cfg(clash_plant = "deflect_returns_nothing")]
            let returns = {
                let _ = deflecting;
                false // PLANT (regression): the deflect sends nothing back.
            };
            // combat.DEFLECT_CATCH = client16635_flight_height: the shot goes back from its own point, where his area
            // caught it (on its arrival, its point before this tick's step), not from his centre. Measured on client
            // 16.635 (parity r101, the oracle's il-mg-16635 set: 66 of 66 returned tower arrows landed on the tick a
            // return from that point predicts; from his centre the engine's landed a tick late on 15 caught on the
            // client's tick).
            let back_from = if !flight {
                ents.pos[ti]
            } else if p.pos != p.aim {
                p.pos
            } else {
                start
            };
            if let (true, Some(f)) = (returns, p.firer.filter(|f| ents.is_alive(*f))) {
                let fi = f.index as usize;
                released.borrow_mut().push(Projectile {
                    team: ents.team[ti],
                    pos: back_from,
                    target: f,
                    aim: ents.pos[fi],
                    // A returned shot carries its damage only: no splash (a caught splash shot under
                    // combat.DEFLECT_CATCH = client16635_flight_height; every other caught shot has none).
                    splash: 0,
                    frac: Vec2::default(),
                    fresh: false,
                    buff: None,
                    pulse: 0,
                    firer_card: Some(ents.card[ti]),
                    firer: Some(p.target),
                    deflected: true,
                    flight_start: None,
                    held: false,
                    release: None,
                    enchant: None,
                    trail: None,
                    chain: None,
                    bounce: None,
                    pancake: false,
                    doom_eta: None,
                    push: None,
                    ground_ms: 0,
                    ground_onset_ms: 0,
                    net_guard: false,
                    no_deflect: false,
                    bonus: 0,
                    bonus_crown: 0,
                    // for a reader of its height alone
                    tag: ObjTag {
                        shown: p.tag.shown.zip(p.firer_card).map(|(s, card)| ShotShown {
                            from: back_from,
                            up: 0,
                            aimed: None,
                            caught: Some(CaughtFlight { from: s.from, up: s.up, aim: p.aim, card, seq: p.tag.seq, custom: p.tag.custom }),
                        }),
                        ..ObjTag::OTHER
                    },
                    ..p.clone()
                });
            }
            // THE EVO DART GOBLIN'S DART (card.rs `DartPoisonDef`): its landing starts or stacks the poison on its target.
            #[cfg(not(clash_plant = "dart_poison_never"))]
            if let Some(card) = p.firer_card.filter(|c| cards.get(*c).evo.as_ref().is_some_and(|v| v.dart_poison.is_some())) {
                areas.push(crate::spell::AreaRelease { team: p.team, card, level: p.src_level, pos: p.aim, target: Some(p.target), part: Some(crate::card::EVO_DART_POISON) });
            }
            // A NET'S HIT ON A DODGING UNIT (`Projectile::net_guard`, card.rs `NetDef::dodging_evades`: the client 17.456
            // rows' `ExecuteIfTrue = '!is_dodging_damage'` on the hit's group, on the ActionAirToGround and on each snare):
            // a unit in a dash's flight takes neither the snare nor the window. Read off the row, not measured: no
            // capture shows a net on a dodging unit (the Golden Knight's chain is the case the client's filter names).
            // PLANT (regression) net_guard_unread: a dodging unit takes the net like a standing one.
            #[cfg(not(clash_plant = "net_guard_unread"))]
            let net_evaded = p.net_guard && dodging.contains(&p.target);
            #[cfg(clash_plant = "net_guard_unread")]
            let net_evaded = {
                let _ = (dodging, p.net_guard);
                false // PLANT: the guard is not read; a dodging unit takes the net like a standing one.
            };
            if let Some(b) = p.buff.filter(|_| !net_evaded) {
                // The shot's buff rides its arrival. A row that sets ApplyBuffBeforeDamage (the Mother Witch's) says so
                // on the application, and Resolve lands a death-spawning buff on a unit this same hit kills
                // (status.APPLY_BUFF_BEFORE_DAMAGE, state.rs `apply_effects`).
                fx.buffs.push(BuffHit { by_hit: true, src_level: p.src_level, before_damage: p.buff_first, ..BuffHit::plain(p.target, b, b.time_ms, p.pulse) });
            }
            // A NET'S AIR-TO-GROUND WINDOW (`Projectile::ground_ms`, card.rs `NetDef::ground`: the Evo Hunter's net, whose
            // hit runs an ActionAirToGround): a flier it lands on is a ground unit for the window, as one a Vines catch
            // holds is (`EffectBuffer::grounds`, spells.AIR_TO_GROUND_WINDOW), once its descent has run
            // (`Projectile::ground_onset_ms`, combat.NET_GROUND_ONSET). Measured on client 17.456: a Lava Hound was a ground
            // unit from the landing + 6 and back in the air on the landing + 60.
            // PLANT (regression) net_ground_window_dropped: a netted flier stays in the air.
            #[cfg(not(clash_plant = "net_ground_window_dropped"))]
            if p.ground_ms > 0 && ents.flying[ti] && !net_evaded {
                fx.grounds.push((p.target, p.ground_ms, p.ground_onset_ms));
            }
            #[cfg(clash_plant = "net_ground_window_dropped")]
            let _ = (p.ground_ms, p.ground_onset_ms, ti, net_evaded); // PLANT: the window is never opened.
            // A CHAINED SHOT (`Projectile::chain`, card.rs `ChainHitDef`): it goes on from the target it landed on to
            // the next (`chain_next`), a new shot from that target's point with the same speed, damage and buff, which
            // first steps next tick as every released shot does.
            // AN EVO ELECTRO DRAGON'S CHAIN (card.rs `EvoChainDef`) hops by its own rule (`chain_next_remember`), at once,
            // without end while he lives; its hops past the strong ones are the weak lightning.
            #[cfg(not(clash_plant = "chain_never"))]
            if let Some((c, e, d)) = p.chain.as_ref().filter(|c| c.left > 0).and_then(|c| {
                let d = p.firer_card.and_then(|f| cards.get(f).evo.as_ref().and_then(|v| v.chain))?;
                c.evo.map(|e| (c, e, d))
            }) {
                let towers = e.n.saturating_add(1) < u16::from(d.towers_until);
                let next = chain_next_remember(ents, cards, calib, tick, p.team, ti, c, usize::from(d.remember), towers, d.invisible, p.hits_air, p.hits_ground)
                    .filter(|_| p.firer.is_some_and(|f| ents.is_alive(f)));
                if let Some(next) = next {
                    let keep = c.hit.len().saturating_sub(usize::from(d.remember).saturating_sub(1));
                    let mut hit = c.hit[keep..].to_vec();
                    hit.push(next);
                    let n = e.n.saturating_add(1);
                    // combat.EVO_CHAIN_HOP_WAIT = client16402_every_hop: every hop, the first too, waits on the unit hit.
                    // PLANT (regression) evo_first_hop_unwaited: the new arm's first hop still flies at once.
                    #[cfg(not(clash_plant = "evo_first_hop_unwaited"))]
                    let every = calib.evo_chain_hop_wait == crate::state::EvoChainHopWait::Client16402EveryHop;
                    #[cfg(clash_plant = "evo_first_hop_unwaited")]
                    let every = false;
                    let waits = (n >= 2 && matches!(calib.evo_chain_hop_wait, crate::state::EvoChainHopWait::Client16402EveryHop)) || (n >= 1 && every);
                    let wait = if waits { EVO_CHAIN_HOP_WAIT_TICKS } else { 0 };
                    #[cfg(clash_plant = "evo_hop_at_once")]
                    let wait = 0; // PLANT (regression): the new arm's hops fly at once, as the old one's do.
                    let hop = ChainHop { left: c.left, radius: c.radius, hit, wait, evo: Some(EvoHop { n, shot: e.shot }) };
                    let mut q = Projectile { pos: ents.pos[ti], target: next, aim: ents.pos[next.index as usize], frac: Vec2::default(), fresh: false, chain: Some(hop), tag: ObjTag::copied(&p.tag), ..p.clone() };
                    if n >= u16::from(d.strong) {
                        q.speed = d.weak_speed * calib.projectile_speed_to_subtiles_per_tick;
                        q.damage = p.firer_card.and_then(|f| cards.scaled(f, p.src_level, d.weak_damage).ok()).unwrap_or(d.weak_damage);
                        q.buff = None;
                        q.pulse = 0;
                    }
                    released.borrow_mut().push(q);
                }
            } else if let Some(c) = p.chain.as_ref().filter(|c| c.left > 0) {
                if let Some(next) = chain_next(ents, cards, calib, tick, p.team, ents.pos[ti], c, p.hits_air, p.hits_ground) {
                    let mut hit = c.hit.clone();
                    hit.push(next);
                    #[cfg(not(clash_plant = "chain_hop_no_wait"))]
                    let wait = CHAIN_HOP_WAIT_TICKS;
                    #[cfg(clash_plant = "chain_hop_no_wait")]
                    let wait = 0; // PLANT: the hop steps on the tick after the hit.
                    let hop = ChainHop { left: c.left - 1, radius: c.radius, hit, wait, evo: None };
                    released.borrow_mut().push(Projectile { pos: ents.pos[ti], target: next, aim: ents.pos[next.index as usize], frac: Vec2::default(), fresh: false, chain: Some(hop), tag: ObjTag::copied(&p.tag), ..p.clone() });
                }
            }
        } else if dead_hop_goes_on {
            // A HOP WHOSE TARGET DIED BEFORE IT LANDED (combat.CHAIN_HOP_DEAD_TARGET = client16402_hops_on_from_last_point):
            // it lands on the target's last point (its aim stopped following the target when it died) and goes on from
            // there as a hop from a live target does: the closest enemy it has not hit, the same wait and speed. The dead
            // target is one of the chain's hits (it is in `hit`), so the hop counts.
            // Measured on client 16.402 (parity r68, the ob6 live set's Electro Spirit chains): 5 of 5 went on.
            if let Some(c) = p.chain.as_ref() {
                if let Some(next) = chain_next(ents, cards, calib, tick, p.team, p.aim, c, p.hits_air, p.hits_ground) {
                    let mut hit = c.hit.clone();
                    hit.push(next);
                    // PLANT (regression) dead_hop_uncounted: the dead target's hop does not count toward the chain's hits.
                    #[cfg(not(clash_plant = "dead_hop_uncounted"))]
                    let left = c.left - 1;
                    #[cfg(clash_plant = "dead_hop_uncounted")]
                    let left = c.left;
                    let hop = ChainHop { left, radius: c.radius, hit, wait: CHAIN_HOP_WAIT_TICKS, evo: None };
                    released.borrow_mut().push(Projectile { pos: p.aim, target: next, aim: ents.pos[next.index as usize], frac: Vec2::default(), fresh: false, chain: Some(hop), tag: ObjTag::copied(&p.tag), ..p.clone() });
                }
            }
        }
        // THE AREA THE SHOT LEAVES (CardDef::projectile_area), at the point it landed on: cast in
        // this Projectile phase, so it first acts next tick (state.rs `phase_projectile`).
        #[cfg(not(clash_plant = "projectile_area_dropped"))]
        if let Some((card, level)) = p.release.filter(|(c, _)| cards.get(*c).projectile_area.is_some()) {
            // `CardDef::projectile_area_ahead` along the owner's forward (the Hero Wizard's air form's 1000; 0 on every
            // other card).
            let ahead = cards.get(card).projectile_area_ahead * crate::spell::forward_dy(p.team);
            areas.push(crate::spell::AreaRelease { team: p.team, card, level, pos: Vec2::new(p.aim.x, p.aim.y + ahead), target: Some(p.target), part: None });
        }
        // THE UNIT THE SHOT PUTS DOWN (card.rs `ShotSpawnDef`, `CardDef::shot_unit`: the Evo Mortar's Goblin, the Barbarian
        // Launcher's Barbarian): one, where it landed, released this tick at the firer's level on the unit's ladder
        // (state.rs `phase_projectile`: on this frame, inert on it).
        #[cfg(not(clash_plant = "shot_spawn_dropped"))]
        if let Some((card, level)) = p.release {
            if let Some(ss) = cards.get(card).shot_unit() {
                let lvl = cards.unit_level(card, ss.unit.unit, None, level).expect("the shot's unit's level validated at deploy");
                units.push(crate::spell::Release { team: p.team, unit: ss.unit.unit, level: lvl, pos: p.aim, deploy_ms: Some(ss.deploy_ms), count: 1, source: card });
            }
        }
        // THE EVO PRINCESS'S FREEZING ARROW (card.rs `FreezeVolleyDef`): its area where it landed, standing there (a plain
        // arrow of hers carries no release).
        #[cfg(not(clash_plant = "freeze_area_dropped"))]
        if let Some((card, level)) = p.release.filter(|(c, _)| cards.get(*c).evo.as_ref().is_some_and(|v| v.freeze_volley.is_some())) {
            areas.push(crate::spell::AreaRelease { team: p.team, card, level, pos: p.aim, target: None, part: Some(crate::card::EVO_FREEZE_AREA) });
        }
        #[cfg(clash_plant = "projectile_area_dropped")]
        let _ = &areas; // PLANT: the shot's area is dropped.
        false
    };
    projectiles.retain_mut(&mut step);
    // combat.EVO_CHAIN_HOP_FIRST_STEP = client15535_creation_tick: an Evo Electro Dragon's hop released this tick takes
    // its first step in this same pass -- a first hop within a step of its target lands on its shot's tick, and a later
    // hop's wait counts this tick -- and so does every hop those steps release.
    // PLANT (regression) evo_hop_steps_next_tick: the new arm's hops still first step next tick.
    #[cfg(not(clash_plant = "evo_hop_steps_next_tick"))]
    let same_tick = matches!(
        calib.evo_chain_hop_first_step,
        crate::state::EvoChainHopFirstStep::Client15535CreationTick
    );
    #[cfg(clash_plant = "evo_hop_steps_next_tick")]
    let same_tick = false;
    if same_tick {
        loop {
            let mut hops: Vec<Projectile> = {
                let mut r = released.borrow_mut();
                let (hops, rest): (Vec<Projectile>, Vec<Projectile>) = r.drain(..).partition(|q| q.chain.as_ref().is_some_and(|c| c.evo.is_some()));
                *r = rest;
                hops
            };
            if hops.is_empty() {
                break;
            }
            hops.retain_mut(&mut step);
            projectiles.append(&mut hops);
        }
    }
    projectiles.append(&mut released.borrow_mut());
}

/// combat.SPAWN_PROJECTILE = client_spark_fan: the sparks the carrier `p` releases on the tick it
/// lands (`CardDef::spark`). Measured on client 15.535.29 on the Firecracker (2 landings, 10
/// sparks): SpawnCount straight shots created at the landing point itself (0 off it: SpawnRadius
/// moves nothing), each aimed ProjectileRange (4999-5002) from it at its own offset from the
/// carrier's flight line, launch point to landing point: -32, -16, 0, +16, +32 degrees in creation
/// order (`SPARK_STEP_DEG`). Each steps its Speed (549.0-550.6) from the next tick and is gone on
/// the step that would reach its aim point (last seen 4941-4950 out). On both landings every spark
/// hit the Knight on the landing tick (5 x 64 at level 11, the Knight 209 and 493 from the landing
/// point) and flew on to its range, and none hit it again (5 sparks 786-815 from it on the next
/// tick). So each spark is a straight shot (`Straight`) with the row's ProjectileRadius, filters and
/// damage, tested here at the landing point against the post-move positions, that hits each enemy
/// once and flies on. Whether a spark hits a unit it reaches later on its path is unmeasured: no
/// second enemy came near one.
#[allow(clippy::too_many_arguments)]
fn release_sparks(
    ents: &Entities,
    hash: &SpatialHash,
    cards: &CardDb,
    calib: &Calib,
    p: &Projectile,
    c: Carrier,
    dmg: &mut DamageBuffer,
    fx: &mut EffectBuffer,
    nb: &mut Vec<u32>,
    out: &mut Vec<Projectile>,
    tick: u32,
) {
    let Some(sp) = cards.get(c.card).spark else { return };
    let at = p.aim;
    // A point beyond the landing point on the carrier's flight line: the bearing the fan turns from.
    let ahead = Vec2::new(2 * at.x - c.from.x, 2 * at.y - c.from.y);
    for k in 0..sp.count {
        let deg = (2 * k - (sp.count - 1)) as i64 * SPARK_STEP_DEG / 2;
        let mut spark = Projectile {
            team: p.team,
            pos: at,
            target: p.target,
            aim: fan_aim(at, ahead, sp.range, deg, p.team),
            speed: sp.speed * calib.projectile_speed_to_subtiles_per_tick,
            damage: c.damage,
            crown_pct: sp.crown_pct,
            splash: 0,
            hits_air: sp.hits_air,
            hits_ground: sp.hits_ground,
            frac: Vec2::default(),
            fresh: false,
            buff: None,
            pulse: 0,
            firer_card: p.firer_card,
            firer: p.firer,
            deflected: false,
            flight_start: None,
            held: false,
            carrier: None,
            fixed: false,
            straight: Some(Straight { origin: at, reach: sp.reach, only_enemies: sp.only_enemies, ..Straight::default() }),
            hook: None,
            release: None,
            buff_first: false,
            src_level: p.src_level,
            enchant: None,
            bonus: c.bonus,
            bonus_crown: c.bonus_crown,
            trail: None,
            chain: None,
            bounce: None,
            pancake: false,
            doom_eta: None,
            push: None,
            ground_ms: 0,
            ground_onset_ms: 0,
            net_guard: false,
            no_deflect: false,
            tag: ObjTag::spark_from(&p.tag),
        };
        // combat.SPARK_LANDING_REACH = client16402_start_extra: on the landing tick the spark reaches ProjectileRadius +
        // ProjectileStartExtraRadius about the landing point; in flight, ProjectileRadius.
        #[cfg(not(clash_plant = "spark_landing_reach_narrow"))]
        let wide = calib.spark_landing_reach == crate::state::SparkLandingReach::Client16402StartExtra;
        #[cfg(clash_plant = "spark_landing_reach_narrow")]
        let wide = false; // PLANT (regression): the new arm still tests the landing point with ProjectileRadius alone.
        if wide {
            if let Some(s) = spark.straight.as_mut() {
                s.reach = sp.reach + sp.start_extra;
            }
        }
        straight_hits(ents, hash, cards, calib, &mut spark, at, dmg, fx, nb, tick);
        if let Some(s) = spark.straight.as_mut() {
            s.reach = sp.reach;
        }
        out.push(spark);
    }
}

/// The whole ticks until projectile `p`'s hit resolves, read at the end of a tick: the steps it still
/// takes toward its target as the target stands now (`step_projectiles`' own step, combat.PROJECTILE_STEP's
/// `step`, arriving on the step that reaches it), plus one for a shot whose first step is next tick's
/// (`fresh`). A moving target's count is re-read each tick; for a still target it is the countdown fixed
/// at launch. A shot that keeps its aim (`Projectile::fixed`) counts the steps to that aim.
pub fn ticks_to_land(ents: &Entities, p: &Projectile, step: ProjectileStep) -> i32 {
    let aim = if ents.is_alive(p.target) && !p.fixed { ents.pos[p.target.index as usize] } else { p.aim };
    let (mut pos, mut frac) = (p.pos, p.frac);
    let mut n = i32::from(p.fresh);
    // A shot always lands: either step moves it closer each tick and lands it within one step. The
    // bound only guards a zero speed, which no card ships.
    for _ in 0..100_000 {
        n += 1;
        let np = projectile_advance(step, pos, aim, p.speed, &mut frac, p.team);
        if np == aim {
            break;
        }
        pos = np;
    }
    n
}

/// targeting.DOOMED_ETA = client16635_launch_floor: the ETA shot `p` registers on its target (state.rs `doom_eta_pass`):
/// its native distance to the target, both as they stand now, over its native step per tick, in whole ms rounded down
/// (`d * tick_ms / step`), then rounded up to a whole tick. Measured on client 16.635 (parity r102, the oracle's
/// il-mg-16635 set): a crown tower's arrow (step 600) launched 7,201 to 7,210 from its target registers 600, not the 650
/// of its 13 steps. None for a shot whose target is gone or whose step is 0.
pub fn launch_eta_ms(ents: &Entities, p: &Projectile, tick_ms: i32) -> Option<i32> {
    let step = i64::from(p.speed / K);
    if step <= 0 || !ents.is_alive(p.target) {
        return None;
    }
    let at = ents.pos[p.target.index as usize];
    let dx = native_in_frame(at.x, p.team) - native_in_frame(p.pos.x, p.team);
    let dy = native_in_frame(at.y, p.team) - native_in_frame(p.pos.y, p.team);
    let tick = i64::from(tick_ms.max(1));
    let ms = isqrt(dx * dx + dy * dy) * tick / step;
    let up = if ms % tick == 0 { ms } else { ms - ms % tick + tick };
    Some(i32::try_from(up).unwrap_or(i32::MAX))
}

/// The ETA in ms of shot `p` that the doomed set reads (`shots_in_flight_at`): the one it registered while it still flies
/// at the target it registered on (`Projectile::doom_eta`, set only under targeting.DOOMED_ETA = client16635_launch_floor),
/// otherwise the whole steps it still takes (`ticks_to_land`) times the tick.
pub fn doom_eta_ms(ents: &Entities, p: &Projectile, step: ProjectileStep, tick_ms: i32) -> i32 {
    match p.doom_eta {
        Some((at, ms)) if at == p.target => ms,
        _ => ticks_to_land(ents, p, step) * tick_ms,
    }
}

/// THE DOOMED SET of targeting.DOOMED_TARGET_DROP = projectile_attackers, read from the projectiles in
/// flight at the tick's start (the state the previous tick ended in): a unit is doomed when the summed
/// damage of the shots flying at it, crown-tower arrows included, covers its hitpoints and shield, and
/// the shot of those that lands LAST does so within `limit_ms` (measured on client 15.535.29: 62 of 62
/// drops, 44 of 44 keeps while the lethal damage was 650-750 ms away).
///
/// A STRAIGHT SHOT (`Projectile::straight`, only under combat.RANGE_PROJECTILE = straight_to_range or
/// combat.MULTIPLE_PROJECTILES = client_fan) dooms nothing: it flies to its range point, not to its
/// target, and may miss it. Whether the client counts it is unmeasured. A HOOK (`Projectile::hook`,
/// only under combat.SPECIAL_HOOK = client_hook_drag) deals no damage and is skipped too, so its
/// flight time never stretches the ETA of the shots that do.
/// A SPARK CARRIER (`Projectile::carrier`, only under combat.SPAWN_PROJECTILE = client_spark_fan)
/// deals nothing itself and flies to a fixed point, and is skipped for the same reason; its sparks
/// are straight shots. THE RUNE GIANT'S PROJECTILE (`Projectile::enchant`) deals nothing and flies at a friend, and
/// is skipped too. A shot's enchant bonus (`Projectile::bonus`) is part of what it deals. `homing_only`: see
/// `shots_in_flight_at`.
///
/// targeting.DOOMED_HEAL_BUFF = client16402_max_hp_while_healing (`heal` names the buff table): a target carrying a buff with
/// HealPerSecond > 0 is doomed only when the damage also covers its maximum hitpoints (the 16.402 client's doomed
/// test).
#[allow(clippy::too_many_arguments)]
pub fn doomed_by_shots_in_flight(ents: &Entities, projectiles: &[Projectile], rounding: CrownRounding, tick_ms: i32, limit_ms: i32, step: ProjectileStep, homing_only: Option<&CardDb>, spears: bool, bonus: bool, heal: Option<&[crate::status::BuffDef]>, lethal: Option<(&CardDb, &Calib, u32)>) -> Vec<bool> {
    let cap = ents.capacity();
    let (pending, last_ms) = shots_in_flight_at(ents, projectiles, rounding, tick_ms, step, homing_only, spears, bonus);
    #[cfg(not(clash_plant = "doomed_eta_ignored"))]
    let within = |t: usize| last_ms[t] <= limit_ms;
    #[cfg(clash_plant = "doomed_eta_ignored")]
    let within = |_t: usize| {
        let _ = (limit_ms, &last_ms);
        true // PLANT (regression): damage lands whenever it lands.
    };
    (0..cap)
        .map(|t| {
            pending[t] > 0
                && match lethal {
                    Some((cards, calib, tick)) => lethal_in_flight(ents, cards, calib, tick, t, pending[t], last_ms[t]),
                    None => pending[t] >= (ents.hp[t].max(0) + ents.shield[t].max(0)) as i64,
                }
                && within(t)
                && heal.map_or(true, |tb| pending[t] >= ents.max_hp[t].max(0) as i64 || !ents.buffs_of(tb, t).any(|b| b.heals()))
        })
        .collect()
}

/// Is the summed damage `pending` of the shots in flight at unit `t`, the last of them `last_ms` from landing, lethal to it at the
/// start of `tick` (targeting.DOOMED_LETHAL_TEST = client16635_shield_and_reduction)?
// Ported from crforge core/src/main/java/org/crforge/core/battle/unit/BattleValidatorQueries.java @ 1f4243c4aec474199ba83edc329b651686c350c6 (https://github.com/voonhous/crforge), adapted
// (BattleValidatorQueries.lethal, pendingDamageIsRecent; Apache-2.0, see THIRD_PARTY_NOTICES.md)
fn lethal_in_flight(ents: &Entities, cards: &CardDb, calib: &Calib, tick: u32, t: usize, pending: i64, last_ms: i32) -> bool {
    // The immunity as the last tick's Resolve read it: the timers have not run on this one yet.
    if ents.shield[t] > 0 || ents.dash_immune(t, tick.saturating_sub(1)) || ents.buffs_of(&cards.buffs, t).any(|b| b.unkillable) {
        return false;
    }
    let r = damage_reduction_of(ents, cards, calib, tick, t);
    let dealt = reduce_hit(i32::try_from(pending).unwrap_or(i32::MAX), r, calib.damage_reduction);
    if dealt < ents.hp[t].max(0) {
        return false;
    }
    // A dasher whose stand is over no later than the damage lands is out of its way.
    let stand_left = match cards.get(ents.card[t]).dash {
        Some(d) if d.immune_ms.is_some_and(|ms| ms > 0) && ents.dash_state[t] == crate::entity::DashState::Standing => {
            if calib.dash_stand_clock == crate::state::DashStandClock::Client16635HitSpeedScaled {
                (d.cooldown_ms - ents.dash_stand_ms.get(t).copied().unwrap_or(0)).max(0)
            } else {
                (ents.dash_mark[t] + 1).saturating_sub(tick) as i32 * calib.tick_ms
            }
        }
        _ => 0,
    };
    !(stand_left > 0 && stand_left <= last_ms)
}

/// The two quantities `doomed_by_shots_in_flight` weighs, per slot: the summed damage of the shots in flight at the
/// unit (against its kind, crown-tower arrows and enchant bonuses included; straight shots, hooks, spark carriers and
/// the Rune Giant's projectile skipped, as there), and the ETA in ms of the one of them that lands last (0 when none
/// flies at it).
///
/// targeting.DOOMED_SET_SHOTS = client_homing_only (`homing_only` names the card table): a shot whose firer's card fires a
/// non-homing projectile (`CardDef::projectile_homing` false: a Bomber's bomb, a Princess's arrows) is left out too, as
/// the client's own pending damage leaves it out on both clients; a shot with no firer card counts as before.
///
/// targeting.DOOMED_DROP_SPEAR_MEMBERS = client15535_projectile (`spears`): an Evo Elite Barbarian's spear in flight
/// (`Projectile::trail`) counts as the homing shot it is, though its firer's card (its projectile taken off by the loader)
/// names none (client 15.535.29: its victim's pending damage carried the spear's 284 or 453).
/// `bonus`: whether a shot's enchant bonus counts (targeting.DOOMED_ENCHANT_BONUS; false under client16402_base_damage_only).
#[allow(clippy::too_many_arguments)]
pub fn shots_in_flight_at(ents: &Entities, projectiles: &[Projectile], rounding: CrownRounding, tick_ms: i32, step: ProjectileStep, homing_only: Option<&CardDb>, spears: bool, bonus: bool) -> (Vec<i64>, Vec<i32>) {
    let cap = ents.capacity();
    let mut pending = vec![0i64; cap];
    let mut last_ms = vec![0i32; cap];
    for p in projectiles {
        if p.straight.is_some() || p.hook.is_some() || p.carrier.is_some() || p.enchant.is_some() || !ents.is_alive(p.target) {
            continue;
        }
        if homing_only.is_some_and(|cards| p.firer_card.is_some_and(|c| !cards.get(c).projectile_homing)) && !(spears && p.trail.is_some()) {
            continue;
        }
        let t = p.target.index as usize;
        let extra = if bonus { Bonus { hit: p.bonus, crown: p.bonus_crown }.on(ents.kind[t]) } else { 0 };
        pending[t] += (damage_against(ents.kind[t], p.damage, p.crown_pct, rounding) + extra) as i64;
        // targeting.DOOMED_ETA = client16635_launch_floor: the ETA the shot registered, while it flies at that target.
        last_ms[t] = last_ms[t].max(doom_eta_ms(ents, p, step, tick_ms));
    }
    (pending, last_ms)
}

/// Result of applying the buffer.
#[derive(Clone, Debug, Default)]
pub struct ResolveOut {
    /// Entities whose hp reached 0 this tick, ascending slot order.
    pub deaths: Vec<EntityId>,
    /// Teams whose king tower took damage this tick.
    pub king_hit: [bool; 2],
    /// Units of a card with a first-hit buff (card.rs `EvoDef::first_hit`) that took damage this tick and live on it,
    /// ascending slot order (state.rs `first_hit`).
    pub hurt: Vec<EntityId>,
    /// Units of a card with a shield blast (card.rs `EvoDef::shield_blast`) whose shield this tick's damage took to 0,
    /// ascending slot order (state.rs `shield_blasts`).
    pub shield_broke: Vec<EntityId>,
}

/// Apply every buffered hit in one pass. `sums` is scratch.
///
/// THE ONE CHOKE POINT FOR HIDE IMMUNITY (calibration hide.HIDDEN_IMMUNE_TO_DAMAGE,
/// `hidden_immune`): a hit on a building that is `HideState::Hidden` at resolve
/// time is dropped here, whatever wrote it -- an attack, a projectile, a spell, a
/// rolling Log, death damage -- unless the hit says `ignores_hide` (the lifetime
/// expiry). Dropping at resolve rather than at push time means every writer stays
/// ignorant of hide, and the state that decides is the one Target phase set this
/// tick (the hide pass runs before any damage is written).
///
/// THE SAME CHOKE POINT FOR THE DASH (calibration combat.DASH_ATTACK = client_dash;
/// entity.rs `dash_immune`): a hit on a unit that is dashing, or whose dash ended within
/// its DashImmuneToDamageTime, is dropped on the Resolve phase of `tick`, not deferred.
/// Measured on client 15.535.29 with tower arrows only; every writer is dropped alike.
///
/// AND FOR AN ATTACHED RIDER (`riders_immune`: target.rs `riders_immune`, rider.TARGETABLE_WHILE_ATTACHED =
/// untargetable_immune; entity.rs `attached`): a hit written on one is dropped, whatever wrote it (a melee
/// splash, a death blow), so the rule does not rest on every writer asking first.
#[allow(clippy::too_many_arguments)]
pub fn resolve(
    ents: &mut Entities,
    cards: &CardDb,
    calib: &Calib,
    dmg: &mut DamageBuffer,
    sums: &mut Vec<i64>,
    hidden_immune: bool,
    underground_immune: bool,
    riders_immune: bool,
    tick: u32,
) -> ResolveOut {
    #[cfg(clash_plant = "hidden_takes_damage")]
    let hidden_immune = {
        // PLANT (regression): the choke point never consults the hide state.
        let _ = hidden_immune;
        false
    };
    let cap = ents.capacity();
    sums.clear();
    sums.resize(cap, 0);
    // combat.SHIELD_TICK_SUM = client16402_each_hit: a shielded unit's hits meet its shield one by one (`shield_left`, -1
    // unread), the breaking hit absorbed whole, the later ones on hitpoints (`overflow`). Measured on client 16.402 (parity
    // r74): 3 of 3 first losses with two hits on the breaking tick were the later hit.
    // PLANT (regression) shield_takes_the_tick_sum: the new arm still sums the tick first.
    #[cfg(not(clash_plant = "shield_takes_the_tick_sum"))]
    let each_hit = calib.shield_tick_sum == crate::state::ShieldTickSum::Client16402EachHit;
    #[cfg(clash_plant = "shield_takes_the_tick_sum")]
    let each_hit = false;
    let (mut shield_left, mut overflow) = if each_hit { (vec![-1i64; cap], vec![0i64; cap]) } else { (Vec::new(), Vec::new()) };
    // spawner.FIRST_STEP_DYING_CONTACT = client16635_hit_order: every hit that lands, with its place in the tick's order
    // (`DamageBuffer::place`), its victim and its amount, for `lethal_hits`.
    let ordered = calib.holds_the_dead();
    let mut landing = std::mem::take(&mut dmg.landing);
    landing.clear();
    let mut hits = std::mem::take(&mut dmg.hits);
    let mut areas = std::mem::take(&mut dmg.areas);
    if ordered {
        areas_of(&hits, &dmg.parts, |id| ents.is_alive(id) && ents.kind[id.index as usize].is_crown_tower(), &mut areas);
    }
    for (k, h) in hits.drain(..).enumerate() {
        if !ents.is_alive(h.target) || h.amount <= 0 {
            continue;
        }
        // movement.SPAWN_PATHFIND_BODY = untouchable (the caller passes it): a unit under ground takes no
        // hit, whatever wrote it -- a splash, a death's damage, an area (entity.rs `underground`). And a
        // hidden building takes none but a hit that ignores the hide (`untouchable_now`).
        if untouchable_now(ents, h.target.index as usize, hidden_immune, underground_immune, h.ignores_hide) || stagger_untouchable(calib, ents, h.target.index as usize) {
            continue;
        }
        // combat.DASH_IMMUNE_HITS = client16402_projectile_lands_on_last_immune_tick: a projectile's hit (`Hit::shot`) on the
        // immunity's last tick lands. Measured on client 16.402 (parity r74): 5 of 5 on the last dash frame + 3 landed, the
        // engine's 0; melee there and every earlier hit dropped on both.
        // PLANT (regression) last_immune_shot_dropped: the new arm still drops it.
        #[cfg(not(clash_plant = "last_immune_shot_dropped"))]
        let last_lands = h.shot
            && matches!(
                calib.dash_immune_hits,
                crate::state::DashImmuneHits::Client16402ProjectileLandsOnLastImmuneTick
                    | crate::state::DashImmuneHits::Client16402LastTickLandsIfFlyingAtDashStart
                    | crate::state::DashImmuneHits::Client16402LastTickLandsIfFlyingAtGuardChargeStart
            )
            && !ents.dash_immune(h.target.index as usize, tick + 1);
        #[cfg(clash_plant = "last_immune_shot_dropped")]
        let last_lands = false;
        #[cfg(not(clash_plant = "dash_not_immune"))]
        if ents.dash_immune(h.target.index as usize, tick) && !last_lands {
            continue;
        }
        #[cfg(clash_plant = "dash_not_immune")]
        let _ = tick; // PLANT: a dashing unit takes every hit.
        if riders_immune && ents.attached(h.target.index as usize) {
            continue;
        }
        // NO_DAMAGE stops the hits of others, not a unit's own (`Hit::own`: its lifetime drain, its expiry, its
        // kamikaze): measured on client 15.535.29, the Hero Goblins' flag, NO_DAMAGE, drains its LifeTime 1.28 a tick
        // (sp-form-Goblins-hero-s0).
        #[cfg(not(clash_plant = "no_damage_blocks_drain"))]
        let others = !h.own;
        #[cfg(clash_plant = "no_damage_blocks_drain")]
        let others = true; // PLANT: NO_DAMAGE stops the unit's own drain too.
        // NO_DAMAGE (card.rs `CardDef::no_damage`, the Evo Skeleton Army's Spectral): no hit lands on it. Measured on client
        // 15.535.29 (sp-esa-spectrals-s0): two Spectrals 1025 and 1319 from a Zap's centre kept their 2 hp.
        #[cfg(not(clash_plant = "spectral_takes_damage"))]
        if others && cards.get(ents.card[h.target.index as usize]).no_damage {
            continue;
        }
        // NO_DAMAGE ON A BUFF (status.rs `BuffDef::no_damage`, the Evo Minion Horde's ghost): no hit lands on its carrier
        // while the buff lasts. The table's word; the scene shows a hit minion untouched for a while after (open).
        #[cfg(not(clash_plant = "ghost_takes_damage"))]
        if others && ents.buffs_of(&cards.buffs, h.target.index as usize).any(|b| b.no_damage) {
            continue;
        }
        // status.DAMAGE_REDUCTION: each hit is scaled on its own, before the tick's sum meets the shield.
        let r = damage_reduction_of(ents, cards, calib, tick, h.target.index as usize);
        let t = h.target.index as usize;
        let amount = landed(&h, r, calib.damage_reduction) as i64;
        if ordered {
            landing.push((dmg.place(k, areas[k], h.own, ents.creation_seq[t]), t, amount));
        }
        if each_hit && ents.shield[t] > 0 {
            if shield_left[t] < 0 {
                shield_left[t] = ents.shield[t] as i64;
            }
            if shield_left[t] > 0 {
                shield_left[t] = (shield_left[t] - amount).max(0);
            } else {
                overflow[t] += amount;
            }
            continue;
        }
        sums[t] += amount;
    }
    dmg.hits = hits; // emptied, its room kept
    dmg.areas = areas;
    dmg.parts.clear();
    // The hitpoints and the shield of each unit whose hits can take it to 0, before they do.
    let mut before: Vec<(usize, i32, i32)> = Vec::new();
    for &(_, t, _) in &landing {
        let hp = i64::from(ents.hp[t]);
        if (sums[t] >= hp || (each_hit && overflow[t] >= hp)) && !before.iter().any(|b| b.0 == t) {
            before.push((t, ents.hp[t], ents.shield[t]));
        }
    }
    let mut out = ResolveOut::default();
    if each_hit {
        for i in 0..cap {
            if shield_left[i] < 0 || !ents.alive[i] {
                continue;
            }
            if ents.kind[i] == EntityKind::KingTower {
                out.king_hit[ents.team[i] as usize] = true;
            }
            ents.shield[i] = shield_left[i] as i32;
            if ents.shield[i] == 0 && (cards.get(ents.card[i]).evo.as_ref().is_some_and(|v| v.shield_blast.is_some()) || every_break(calib)) {
                out.shield_broke.push(ents.id_of(i));
            }
            if overflow[i] > 0 {
                ents.hp[i] = (ents.hp[i] as i64 - overflow[i]).max(i32::MIN as i64) as i32;
                unkillable_floor(ents, cards, i);
            }
            if ents.hp[i] > 0 && cards.get(ents.card[i]).evo.as_ref().is_some_and(|v| v.first_hit.is_some()) {
                out.hurt.push(ents.id_of(i));
            }
        }
    }
    for (i, &s) in sums.iter().enumerate() {
        if s <= 0 || !ents.alive[i] {
            continue;
        }
        if ents.kind[i] == EntityKind::KingTower {
            out.king_hit[ents.team[i] as usize] = true;
        }
        if ents.shield[i] > 0 {
            ents.shield[i] = (ents.shield[i] as i64 - s).max(0) as i32;
            if ents.shield[i] == 0 && (cards.get(ents.card[i]).evo.as_ref().is_some_and(|v| v.shield_blast.is_some()) || every_break(calib)) {
                out.shield_broke.push(ents.id_of(i));
            }
        } else {
            ents.hp[i] = (ents.hp[i] as i64 - s).max(i32::MIN as i64) as i32;
            unkillable_floor(ents, cards, i);
        }
        if ents.hp[i] > 0 && cards.get(ents.card[i]).evo.as_ref().is_some_and(|v| v.first_hit.is_some()) {
            out.hurt.push(ents.id_of(i));
        }
    }
    // Every live entity at or below zero dies, however it got there.
    for i in 0..cap {
        if ents.alive[i] && ents.hp[i] <= 0 {
            out.deaths.push(ents.id_of(i));
        }
    }
    dmg.lethal.clear();
    if !before.is_empty() && !out.deaths.is_empty() {
        dmg.lethal = lethal_hits(&mut landing, &out.deaths, &before);
    }
    dmg.landing = landing;
    out
}

/// THE LETHAL HIT OF EACH OF THE TICK'S DEAD (`DamageBuffer::lethal`): `landed` sorted into the tick's order and counted from 1,
/// each unit of `deaths` is killed by the first hit that leaves it nothing, its shield taking whole every hit up to the one
/// that breaks it (combat.SHIELD_TICK_SUM = client16402_each_hit). `before`: (a slot, its hitpoints, its shield) before the tick's
/// hits, for every unit they can have killed. A unit no hit of the tick took to 0 is left out.
fn lethal_hits(landed: &mut [LandedHit], deaths: &[EntityId], before: &[(usize, i32, i32)]) -> Vec<(EntityId, u32, i32)> {
    landed.sort_unstable_by_key(|h| h.0);
    let mut out = Vec::new();
    for id in deaths {
        let i = id.index as usize;
        let Some(&(_, hp, shield)) = before.iter().find(|b| b.0 == i) else { continue };
        let (mut hp, mut shield) = (i64::from(hp), i64::from(shield));
        for (k, (_, _, amount)) in landed.iter().enumerate().filter(|(_, h)| h.1 == i) {
            if shield > 0 {
                shield = (shield - amount).max(0);
                continue;
            }
            if hp - amount <= 0 {
                // (its own drain kills a building before anything else of the tick: place 0)
                let place = if landed[k].0 .0 == HitPart::Drains { 0 } else { k as u32 + 1 };
                out.push((*id, place, hp.max(1) as i32));
                break;
            }
            hp -= amount;
        }
    }
    out
}

/// Hit `amount` of attacker `a` through the DamageMultiplier of the buffs it carries (status.rs `BuffDef::damage_pct`,
/// raw per cent, 0 = blank): amount x the strongest / 100, truncated as every percentage buff's is (status.rs
/// `compose`), on the level-scaled figure. Measured on client 15.535.29 (sp-form-Berserker-hero-s0): 102 x 164 / 100 =
/// 167, 10 hits of 10; on the level-1 figure it would be 166 or 168. Unchanged for a unit that carries none.
///
/// status.DAMAGE_MULTIPLIER_LAST_TICK = client172612006_off: a buff on its last tick (one tick of its time left in the Attack
/// phase) scales nothing any more, its other columns still on. Measured on client 17.456: 2 of 2 hits of a raged Hero
/// Berserker on her rage's last tick, her clock still gaining 150, dealt her plain 163, where the tick before it and every
/// other raged hit dealt 267. Her rage is the only buff the engine runs with a positive DamageMultiplier. PLANT
/// (tests/hero_berserker.rs) damage_multiplier_to_the_end: the new arm still scales that hit.
pub fn own_damage(ents: &Entities, cards: &CardDb, calib: &Calib, a: usize, amount: i32) -> i32 {
    #[cfg(not(clash_plant = "damage_multiplier_to_the_end"))]
    let spent = if calib.damage_multiplier_last_tick == crate::state::DamageMultiplierLastTick::Client172612006Off { calib.tick_ms } else { 0 };
    #[cfg(clash_plant = "damage_multiplier_to_the_end")]
    let spent = {
        let _ = calib.damage_multiplier_last_tick;
        0
    };
    #[cfg(not(clash_plant = "own_damage_multiplier_ignored"))]
    let m = ents.buff_slots(a).iter().filter(|s| !s.is_empty() && s.ms > spent).map(|s| cards.buffs[(s.id - 1) as usize].damage_pct).max().unwrap_or(0);
    #[cfg(clash_plant = "own_damage_multiplier_ignored")]
    let m = {
        let _ = (ents, cards, a, spent);
        0 // PLANT (regression): the carrier's DamageMultiplier is not read.
    };
    // A NEGATIVE DamageMultiplier (card.rs `RawBuff::convert_opts`: -100 alone, the Hero Tombstone's stand-still hold)
    // leaves its carrier's hits nothing. Unmeasured: no scene has the held monster hit.
    #[cfg(not(clash_plant = "own_damage_multiplier_ignored"))]
    if ents.buff_slots(a).iter().any(|s| !s.is_empty() && cards.buffs[(s.id - 1) as usize].damage_pct < 0) {
        return 0;
    }
    if m <= 0 {
        return amount;
    }
    ((amount as i64) * (m as i64) / 100) as i32
}

/// The CharacterCrownTowerDamagePercent of a buff attacker `a` carries (status.rs `BuffDef::char_crown_pct`), the
/// lowest if several: its hit's share on a crown tower in place of its card's. None for a unit that carries none.
fn own_crown_pct(ents: &Entities, cards: &CardDb, a: usize) -> Option<i32> {
    ents.buff_slots(a).iter().filter(|s| !s.is_empty()).map(|s| cards.buffs[(s.id - 1) as usize].char_crown_pct).filter(|p| *p > 0).min()
}

/// GameTagsToSet UNKILLABLE (status.rs `BuffDef::unkillable`; the Hero Berserker's rage): unit `i`, carrying such a
/// buff, keeps at least 1 hitpoint whatever a hit took (`resolve`). Measured on client 15.535.29
/// (sp-form-Berserker-hero-s0): a Musketeer's 217 on the raged hero's 43 leaves it at 1 through the rest of the buff;
/// it dies after. Every other unit is untouched.
fn unkillable_floor(ents: &mut Entities, cards: &CardDb, i: usize) {
    #[cfg(not(clash_plant = "unkillable_not_read"))]
    if ents.hp[i] < 1 && ents.buff_slots(i).iter().any(|s| !s.is_empty() && cards.buffs[(s.id - 1) as usize].unkillable) {
        ents.hp[i] = 1;
    }
    #[cfg(clash_plant = "unkillable_not_read")]
    let _ = (ents, cards, i); // PLANT (regression): the tag is not read; the carrier dies as any unit.
}

/// hide.SHOT_AT_HIDING_BUILDING = client15535_lands: a shot's hit on the building it was fired at passes that building's
/// hide (it was up when the shot left: a hidden building is no one's target). Measured on client 15.535.29: 2 of 2 shots
/// fired at a Tesla while it was up landed after it went under (state.rs `ShotAtHidingBuilding`).
#[inline]
fn shot_passes_hide(calib: &Calib) -> bool {
    #[cfg(not(clash_plant = "hiding_shot_dropped"))]
    return calib.shot_at_hiding_building == crate::state::ShotAtHidingBuilding::Client15535Lands;
    #[cfg(clash_plant = "hiding_shot_dropped")]
    {
        let _ = calib;
        false // PLANT (regression): the new arm drops the shot on the hidden building, as the old one does.
    }
}

/// A BODY NO HIT LANDS ON, now: unit `v` is under ground under movement.SPAWN_PATHFIND_BODY =
/// untouchable (`underground_immune`; entity.rs `underground`), or it is a building hidden by its own
/// hide under hide.HIDDEN_IMMUNE_TO_DAMAGE (`hidden_immune`; `HideState::Hidden`) and the hit does not
/// ignore the hide (`ignores_hide`: the lifetime expiry). The one test `resolve`
/// drops a hit by, and the one a straight shot passes a unit by (`straight_hits`).
#[inline]
/// formation.STAGGER_WAIT = client16402_untargetable_immovable_unhittable: a member still waiting out its deploy stagger
/// (entity.rs `stagger_ms`) takes no hit, beside `untouchable_now`'s immunities on every path that lands one.
pub fn stagger_untouchable(calib: &Calib, ents: &Entities, v: usize) -> bool {
    // PLANT (regression) staggered_member_hit: the new arm still lets hits land on a waiting member.
    #[cfg(not(clash_plant = "staggered_member_hit"))]
    let on = calib.formation_stagger_wait == crate::state::StaggerWait::Client16402Unhittable;
    #[cfg(clash_plant = "staggered_member_hit")]
    let on = false;
    on && ents.stagger_ms[v] > 0
}

pub fn untouchable_now(ents: &Entities, v: usize, hidden_immune: bool, underground_immune: bool, ignores_hide: bool) -> bool {
    (underground_immune && ents.underground(v)) || (hidden_immune && !ignores_hide && ents.hide_shut(v))
}

/// combat.SHIELD_BREAK_RESETS_ATTACK = client16402_variable_rows_restart: every shield's break is recorded in `shield_broke`
/// (state.rs `shield_break_resets`), not only a shield blast's card's (state.rs `shield_blasts` keeps its blasts to those).
#[inline]
fn every_break(calib: &Calib) -> bool {
    let _ = calib;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crown_tower_reduction_follows_the_registry_rounding() {
        // Floor (159 at 35% -> 55) is one candidate of calibration
        // combat.CROWN_TOWER_DAMAGE_ROUNDING, not the engine's default; the test
        // pins all three so the key is what decides.
        use CrownRounding::*;
        assert_eq!(damage_against(EntityKind::PrincessTower, 159, 35, Floor), 55); // 55.65
        assert_eq!(damage_against(EntityKind::PrincessTower, 159, 35, RoundHalfUp), 56);
        assert_eq!(damage_against(EntityKind::PrincessTower, 159, 35, CeilKeptShare), 56);
        assert_eq!(damage_against(EntityKind::PrincessTower, 151, 33, RoundHalfUp), 50); // 49.83
        assert_eq!(damage_against(EntityKind::PrincessTower, 151, 33, Floor), 49);
        assert_eq!(damage_against(EntityKind::KingTower, 140, 35, Floor), 49); // exact: all agree
        assert_eq!(damage_against(EntityKind::KingTower, 140, 35, CeilKeptShare), 49);
        assert_eq!(damage_against(EntityKind::Troop, 159, 35, CeilKeptShare), 159);
        assert_eq!(damage_against(EntityKind::Building, 159, 35, CeilKeptShare), 159, "Cannon and Tesla take full damage");
        // The spec's Supercell points under ceil_kept_share: Fireball 688 at 30% -> 207
        // (floor 206); Zap 192 at 30% -> 58 (floor 57).
        assert_eq!(damage_against(EntityKind::PrincessTower, 688, 30, CeilKeptShare), 207);
        assert_eq!(damage_against(EntityKind::PrincessTower, 688, 30, Floor), 206);
        assert_eq!(damage_against(EntityKind::PrincessTower, 192, 30, CeilKeptShare), 58);
    }

    #[test]
    fn the_hits_of_a_tick_land_by_part_then_by_turn_then_as_written() {
        let mut d = DamageBuffer::default();
        let hit = |d: &mut DamageBuffer, own: bool| {
            d.hits.push(Hit { target: GONE_TARGET, amount: 1, ignores_hide: false, shot: false, own });
            d.hits.len() - 1
        };
        let waited = hit(&mut d, false);
        d.begin_part(HitPart::Pulses);
        let (pulse, drain) = (hit(&mut d, false), hit(&mut d, true));
        d.begin_part(HitPart::Attacks);
        d.begin_turn(9);
        let (late, later) = (hit(&mut d, false), hit(&mut d, false));
        d.begin_turn(7); // strikes nobody
        d.begin_turn(4);
        let early = hit(&mut d, false);
        d.begin_part(HitPart::Shots);
        let shot = hit(&mut d, false);
        let mut order = [waited, pulse, drain, late, later, early, shot];
        order.sort_by_key(|&k| d.place(k, k as u32, d.hits[k].own, 5));
        assert_eq!(order, [drain, waited, early, late, later, pulse, shot]);
    }

    /// Plant: area_lands_by_slot.
    #[test]
    fn the_shares_of_one_area_land_by_their_victims_creation() {
        let id = |index: u32| EntityId { index, generation: 0 };
        let hit = |t: u32, amount: i32, shot: bool| Hit { target: id(t), amount, ignores_hide: false, shot, own: false };
        // an area of 100 on slots 3, 4 and 6 (a tower, 4, takes 30), the next one of 100 on 3 and 5, an area of 70 on 1, a shot
        let hits = [hit(3, 100, false), hit(4, 30, false), hit(6, 100, false), hit(3, 100, false), hit(5, 100, false), hit(1, 70, false), hit(2, 70, true)];
        let mut areas = Vec::new();
        areas_of(&hits, &[(0, HitPart::Shots, 0)], |t| t.index == 4, &mut areas);
        assert_eq!(areas, [0, 0, 0, 3, 3, 5, 6]);
        areas_of(&hits, &[(0, HitPart::Attacks, 1), (2, HitPart::Attacks, 2)], |t| t.index == 4, &mut areas);
        assert_eq!(areas, [0, 0, 2, 2, 2, 5, 6], "two attackers' areas: the second's shares begin with its turn");
        // the unit in slot 6 was made before the one in slot 3
        let mut d = DamageBuffer::default();
        d.begin_part(HitPart::Shots);
        assert!(d.place(2, 0, false, 10) < d.place(0, 0, false, 20) && d.place(0, 0, false, 20) < d.place(3, 3, false, 5));
    }

    #[test]
    fn a_unit_dies_of_the_first_hit_that_leaves_it_nothing_its_shield_taking_the_breaking_hit_whole() {
        let id = |index: u32| EntityId { index, generation: 0 };
        let at = |k: usize| (HitPart::Shots, false, 0, k as u32, 0, k);
        // unit 0: 100 hitpoints; unit 1: 50 and a shield of 30; unit 2 dies of no hit
        let mut landed = [(at(3), 0, 60), (at(1), 0, 60), (at(0), 1, 200), (at(2), 1, 50)];
        let out = lethal_hits(&mut landed, &[id(0), id(1), id(2)], &[(0, 100, 0), (1, 50, 30)]);
        assert_eq!(out, [(id(0), 4, 40), (id(1), 3, 50)]);
    }

    #[test]
    fn a_pingpong_throw_stands_on_its_previous_point_on_the_apex_tick() {
        // Capture 20260920-082459 t3068: the Executioner's axe (period 30, start 600, range 7000) stands on the same
        // point on t = 14 and 15 and never reaches its apex; a Skeleton 1504 from that point is not hit.
        let k = crate::fixed::SUBTILE_PER_MILLITILE;
        let (o, apex) = (Vec2::new(4480 * k, 8442 * k), Vec2::new(2939 * k, 15271 * k));
        let at = |t| pingpong_pos(o, apex, 600 * k, t, 30, Team::Blue);
        assert_eq!(at(15), at(14), "the apex tick moved past the tick before");
        assert_ne!(at(14), at(13), "vacuous: the throw is not moving");
        assert_ne!(at(15), apex, "the throw reached its apex");
    }
}
