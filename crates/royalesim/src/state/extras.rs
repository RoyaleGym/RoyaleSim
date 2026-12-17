//! THE VALUES OF THE OPT-IN EXPORT (py.rs `Battle.state_json(extra=True)`), each a READ of the battle as it stands between
//! ticks: nothing here writes, and no rule of the battle reads any of it.
//!
//! ONE PLACE FOR EACH VALUE. A row kind is one `row!` block: its struct, the list of its column names and its writer are
//! the same lines, so a column cannot be written under another's name. The doc line of a field is the column's meaning.
//!
//! "NOTHING" is 0 for a count, a clock, a code or a flag, -1 for a uid, an index or a point (0 is a real one), null for a
//! name and [] for a list. A CODE indexes its own list of names (ABILITY_PHASES, HELD_STATES ...), and no code is ever
//! renumbered: a new one goes at the end. COLUMNS ARE APPEND-ONLY, as ENTITY_EXTRA_FIELDS is.
//!
//! A CLOCK IN TICKS counts the tick its event happens on: 1 is the next tick. A clock in MS is the engine's own, which
//! falls by tick_ms (50) on a tick that runs it; it stands on a tick that does not (a stun, a freeze), and the value does
//! not guess how long the hold will last.
//!
//! BOTH SIDES ALIKE: no value depends on who reads it. What an opponent could not know is listed in docs/api.md.
use super::*;
use crate::card::{AbilityAction, AbilityEffect, SpellHit};
use crate::spell::SpellMotion;
use crate::status::BuffApply;
use std::fmt::Write as _;

mod heights;
pub use heights::FlightRow;

/// WHERE AN ABILITY'S RUN IS, by code (`UnitExtras::ability_phase`): none; seeks (pressed, waiting for a target or a mark);
/// aims (it has one, or a wait of its own runs, and goes next); moves (its dash, warp, throw, roll or charge is under way);
/// acts (its effect is on: blows, a lift, a siege, a deflect, a taunt, a buff); recovers (it comes down, walks back or
/// rests after it).
pub const ABILITY_PHASES: [&str; 6] = ["none", "seeks", "aims", "moves", "acts", "recovers"];
const SEEKS: i64 = 1;
const AIMS: i64 = 2;
const MOVES: i64 = 3;
const ACTS: i64 = 4;
const RECOVERS: i64 = 5;
/// HELD_STATES' inside.
const HELD_INSIDE: i64 = 3;

/// HOW A UNIT IS HELD BY ANOTHER, by code (`UnitExtras::held_state`): none; taken (picked, still walking); drawn (held, or
/// pulled in); inside (in an Evo Goblin Cage, or carried by an Evo Giant Snowball's ball); let_go (a broken cage let it
/// go, and it stands this long).
pub const HELD_STATES: [&str; 5] = ["none", "taken", "drawn", "inside", "let_go"];

/// WHAT A GOBLIN HUT'S CONTROLLER DOES, by code (`UnitExtras::spawner_state`): none (every other unit, whatever it spawns);
/// first_look (its clock runs to its first look for an enemy); asleep (no clock: the first enemy in its reach makes a
/// wave at once); awake (its clock runs to the next wave, which comes if an enemy is in reach then).
pub const SPAWNER_STATES: [&str; 4] = ["none", "first_look", "asleep", "awake"];

/// A HIDING BUILDING'S STATE, by code (`UnitExtras::hide_state`; entity.rs `HideState`): up (also every building that
/// does not hide), hidden, rising.
pub const HIDE_STATES: [&str; 3] = ["up", "hidden", "rising"];

/// WHAT KIND OF FLIGHT A SHOT IS, by code (`ShotExtras::kind`): homing (it follows its target); fixed (it lands on the point
/// it was fired at); straight (it flies a line and hits what it passes); pingpong (straight out and back); carrier (it
/// lands on its point and lets sparks go there); chain (homing, then on to the next target); bounce (it lands, hits and
/// goes on ahead); spear (a thrown spear, whose trail does damage); hook (it deals nothing and drags); net (it deals nothing
/// and holds); enchant (a Rune Giant's, to a friend); pancake (a Royal Chef's, to a friend).
pub const PROJECTILE_KINDS: [&str; 12] = ["homing", "fixed", "straight", "pingpong", "carrier", "chain", "bounce", "spear", "hook", "net", "enchant", "pancake"];

/// THE KINDS OF `areas` ROWS, by code (`AreaExtras::kind`). What the engine runs without a spell object: ring (an Evo
/// Tesla's), pulse (an Evo Electro Giant's), wind (an Evo Baby Dragon's), taunt (a Hero Knight's), split (the 16.402 and
/// 16.635 Earthquake's second area, which the game draws nothing for), poison (an Evo Dart Goblin's cloud), tether
/// (Goblinstein's), pull (a Barbarian King's), souls (a Skeleton King's summoning circle), mark (the point a Goblin
/// Machine's rocket is aimed at), blow (a death's or a landing's blow that is due). And WHAT IS COMING DOWN AND HAS NO BODY
/// YET: throw (a Hero Balloon's trooper in the air), spirit (an Evo Furnace's spirit in the air), ghost (an Evo Lumberjack's),
/// cube (a Hero Ice Wizard's), guard (a Little Prince's), scheduled (a pressed flag's units), queued (a unit that appears
/// on the next tick).
pub const AREA_KINDS: [&str; 18] = [
    "ring", "pulse", "wind", "taunt", "split", "poison", "tether", "pull", "souls", "mark", "blow", "throw", "spirit", "ghost", "cube", "guard", "scheduled", "queued",
];

/// THE TIEBREAK, by code (the frame's `tiebreak`): none; no_plays (overtime ended level: no play is taken any more, the
/// board clears); drains (the crown towers lose hitpoints each tick until one falls).
pub const TIEBREAK_STATES: [&str; 3] = ["none", "no_plays", "drains"];

/// The place of `kind` in AREA_KINDS.
fn area_kind(kind: &str) -> i64 {
    AREA_KINDS.iter().position(|k| *k == kind).map_or(-1, |k| k as i64)
}

/// One value of a row as JSON text.
trait Cell {
    fn cell(&self, o: &mut String);
}
impl Cell for i64 {
    fn cell(&self, o: &mut String) {
        let _ = write!(o, "{self}");
    }
}
impl Cell for Option<i64> {
    fn cell(&self, o: &mut String) {
        match self {
            Some(v) => v.cell(o),
            None => o.push_str("null"),
        }
    }
}
impl Cell for Option<String> {
    fn cell(&self, o: &mut String) {
        match self {
            Some(s) => o.push_str(&Value::from(s.as_str()).to_string()),
            None => o.push_str("null"),
        }
    }
}
impl<T: RowText> Cell for Vec<T> {
    fn cell(&self, o: &mut String) {
        rows_text(self, o);
    }
}

/// A row that writes its values, in the order of its names, comma-separated and with no bracket.
pub trait RowText {
    fn values(&self, o: &mut String);
}

/// `rows` as a JSON list of lists.
pub fn rows_text<T: RowText>(rows: &[T], o: &mut String) {
    o.push('[');
    for (k, r) in rows.iter().enumerate() {
        o.push_str(if k > 0 { ",[" } else { "[" });
        r.values(o);
        o.push(']');
    }
    o.push(']');
}

macro_rules! row {
    ($(#[$sm:meta])* $S:ident; $(#[$nm:meta])* $N:ident: $n:literal; $($(#[$m:meta])* $f:ident: $t:ty),+ $(,)?) => {
        $(#[$sm])*
        #[derive(Clone, Debug, Default, PartialEq, Eq)]
        pub struct $S {
            $($(#[$m])* pub $f: $t),+
        }
        $(#[$nm])*
        pub const $N: [&str; $n] = [$(stringify!($f)),+];
        impl RowText for $S {
            fn values(&self, o: &mut String) {
                let mut first = true;
                $(
                    if !std::mem::take(&mut first) {
                        o.push(',');
                    }
                    self.$f.cell(o);
                )+
            }
        }
    };
}

row! {
    /// ONE BUFF OF `UnitExtras::buff_rows`, beside the pair `buffs` gives at the same place.
    BuffRow;
    /// The values of one `buff_rows` entry, in order.
    BUFF_ROW_FIELDS: 4;
    /// The name of the card table's row this application came from, never joined with another's. A battle loaded from a save
    /// made before RoyaleSim 0.1.73 reads the joined name (as `buffs`) for a buff that was on at the save, until it is
    /// applied again.
    row: Option<String>,
    /// Ms left, as `buffs`; 0 for a buff with no clock, which lasts until something takes it off (a unit's own idle buff, a
    /// captive's, a unit waiting under its tomb). Near 999,999 stands for as long as its source lasts: the freeze of a Hero
    /// Ice Wizard's cube (it ends with the cube) and an Evo Skeleton Army's Spectral.
    ms: i64,
    /// Ms until its next pulse of damage or healing (its tick is ceil(pulse_ms / tick_ms) ticks off), 0 when it does not
    /// pulse. A pulse past the buff's end does not come.
    pulse_ms: i64,
    /// What that pulse does to a troop: hitpoints taken, or given when negative. 0 when it does not pulse. A building and a
    /// crown tower take the row's own share of it.
    pulse: i64,
}

row! {
    /// THE ENTITY COLUMNS OF RoyaleSim 0.1.73, after spawn_speed_pct. A unit that is stunned, frozen or deploying keeps the
    /// value it has ("stands" below), since the clock behind it does not run. A dead unit has no row.
    UnitExtras;
    /// Their names, in order (py.rs ENTITY_EXTRA_FIELDS ends in them).
    UNIT_EXTRA_FIELDS: 47;
    /// Ms until it is gone by its own clock alone, if nothing else touches it: a building's or a troop's LifeTime (which
    /// drains its hitpoints, so every hit shortens it), a Skeleton Barrel's drain once it has reached its target, the end
    /// of an ice cube, a decoy, a flag or a tomb's monster. Its deploy time still to run is in it. It is gone on the
    /// (life_ms / tick_ms)-th next tick. 0 when it has none.
    life_ms: i64,
    /// THE GAME'S TWO ATTACK COUNTERS, RAW (entity.rs). The progress counter: it grows by `attack_step_ms` on a tick it
    /// attacks, runs on across hits, and a hit falls where it passes a multiple of `hit_speed_ms`; 0 when it is not
    /// attacking. Stands while it is held.
    attack_ms: i64,
    /// The load timer: set to `load_time_ms` by every hit and every start of an attack, and down by tick_ms a tick to 0. A
    /// new attack starts at progress `load_time_ms` less what is left of it.
    attack_load_ms: i64,
    /// Its record's HitSpeed as it stands now (an evolution's, a siege's, a lifted Hero Wizard's own): one whole cycle of
    /// `attack_ms`. Buffs do not change it. 0 for a unit that does not attack.
    hit_speed_ms: i64,
    /// Its record's LoadTime, as `hit_speed_ms`.
    load_time_ms: i64,
    /// What `attack_ms` gains on a tick it runs: tick_ms through its buffs, its mount's buffs (a rider) and a Dagger
    /// Duchess's burst. 0 when frozen, and for a unit that does not attack.
    attack_step_ms: i64,
    /// Ticks until the swing under way hits (a blow lands, a shot leaves), if it keeps its target and nothing holds it; 0
    /// with no swing under way and when its target is gone (a swing goes on if it takes another at once). Stands while it is
    /// held; with `attack_step_ms` 0 it is read at tick_ms a tick. It goes by the attack step of now, as if it lasted: under
    /// a strong slow it can be far longer than the slow itself (with a step of 2 ms, a unit 399 ms short of its hit reads
    /// about 200). To tell, compare it with `ms` of the slowing entry in `buff_rows`.
    hit_ticks: i64,
    /// One BUFF_ROW_FIELDS entry per entry of `buffs`, in the same order.
    buff_rows: Vec<BuffRow>,
    /// Ms until it next puts a unit or a wave down, by whichever of its clocks comes first: a spawner's, a Goblin Hut's,
    /// an Evo Witch's waves, an Evo Furnace's quick spawn, the Goblins of an Evo Goblin Drill's dig. While it deploys, its
    /// deploy is in it. At the clock's plain rate: `spawn_speed_pct` is the share of tick_ms it takes a tick. 0 when no
    /// clock runs (it spawns nothing, a hut is asleep, its limit is spent). Beside `spawn_ms`, which keeps its zeros.
    next_unit_ms: i64,
    /// SPAWNER_STATES: what a Goblin Hut's clock is for. 0 for every other unit.
    spawner_state: i64,
    /// Ms until its next elixir payout (an Elixir Collector), its deploy in it; at least 1 while a due payout waits for room
    /// in its owner's bar. At the clock's plain rate, as `next_unit_ms`. 0 for a unit that pays nothing.
    payout_ms: i64,
    /// Ticks a hero or a champion is still held by the cast of its own ability (its `stun_ticks` counts them too). A stun that
    /// lands during the cast and outlasts it is counted in. 0 out of a cast.
    cast_ticks: i64,
    /// Ticks until a pressed ability takes effect. While the press waits for a unit that deploys or is held, the whole wait,
    /// standing. 0 with no press pending.
    effect_ticks: i64,
    /// ABILITY_PHASES: where its ability's run is, from its effect on. 0 before it and after it.
    ability_phase: i64,
    /// Ticks until that phase ends (or the whole run, where the phase is its last), where a clock ends it; 0 where an event
    /// does (a target found, a dash landed).
    ability_phase_ticks: i64,
    /// What its run still has to do: the dashes of a chain, the blows of a spin or a tether, the copies of a Skeleton King's
    /// circle, the units of a flag. 0 for a run that counts nothing.
    ability_left: i64,
    /// AN INFERNO'S DAMAGE STAGE, 1 to 3 (an Evo Inferno Dragon's, 1 to 4): what its next hit deals if it came now. 0 for a
    /// unit without stages. For an Evo Inferno Dragon `charge` shows the plain dragon's ramp, which its damage does not
    /// follow; this does.
    stage: i64,
    /// What is left to the next stage: ms of `attack_ms` for an Inferno (it runs by `attack_step_ms`), hits for an Evo Inferno Dragon. 0 at the last.
    stage_left: i64,
    /// HIDE_STATES.
    hide_state: i64,
    /// Ms of that state's clock: up, until it goes under if it finds no target (a Tesla); hidden, how long a Tesla going
    /// under can still be hit, and until an Evo Goblin Drill is up again; rising, until it is up. 0 with no clock.
    hide_ms: i64,
    /// AN ENCHANT ON IT (a Rune Giant's): the giant that gave it, -1 with no enchant or once the giant is gone.
    enchant_uid: i64,
    /// The attacks it has made since it took the enchant.
    enchant_count: i64,
    /// How many attacks off its next bonus is: 1, the next attack carries it. 0 with no enchant.
    enchant_next: i64,
    /// Ms the enchant has left once its giver is gone; 0 while the giver lives, and with no enchant.
    enchant_ms: i64,
    /// The aimed shots an Evo Musketeer has left.
    snipes_left: i64,
    /// Ms a flier caught by the Vines or a net is still held down, counted from the catch (status bit `grounded` says when it
    /// is a ground unit).
    grounded_ms: i64,
    /// The souls a Skeleton King holds (his circle raises that many more).
    souls: i64,
    /// The daggers a Dagger Duchess tower has in hand.
    charges: i64,
    /// Ms of rest until her next dagger; it runs only on a tick she does not attack. 0 with all in hand.
    recharge_ms: i64,
    /// What a unit's quest has counted: a Hero Mini P.E.K.K.A.'s filled bars, the enemy plays a Barbarian King has seen.
    quest_count: i64,
    /// Ms until a Hero Mini P.E.K.K.A.'s bar is full again, if he lands no hit (each hit fills it further). 0 once it stops.
    quest_ms: i64,
    /// WHO HOLDS IT: the Evo Goblin Cage, the Fisherman or the Barbarian King; -1 when nobody does, and for a unit in an Evo
    /// Giant Snowball's ball, which is a spell.
    held_by_uid: i64,
    /// HELD_STATES.
    held_state: i64,
    /// Ticks until that state ends, where a clock ends it: the grab, the end of a Barbarian King's pull or of a ball's ride,
    /// the last tick it stands after a cage broke. In a ball it runs to the ride's end in both its states, drawn and inside. 0
    /// for a hook's drag and inside a cage, which end on an event.
    held_ticks: i64,
    /// The step it takes on a tick it walks now, subtiles: its speed through its buffs and its charge. 0 for a building and
    /// for a unit that cannot walk.
    speed: i64,
    /// The whole deploy time it came out with, ms; 0 once deployed.
    deploy_total_ms: i64,
    /// Ticks until a unit on a leap, a dash, a throw, a pull or a falling Royal Hog lands; 0 for a unit on none. A dash at a
    /// walking target ends where it meets it, so it is an estimate there.
    land_ticks: i64,
    /// Where it lands, subtiles; -1 where nothing fixes the point.
    land_x: i64,
    /// Its y.
    land_y: i64,
    /// The Hero Knight whose taunt turns it on him, -1 for none and for a unit no taunt turns: one that targets only
    /// buildings or cannot strike him. A crown tower it turns only while he is in its reach.
    taunted_by_uid: i64,
    /// Ticks the taunt still holds it.
    taunt_ticks: i64,
    /// Ms until a Ronin's counter is ready again; 0 when it is.
    parry_ms: i64,
    /// Ms of the unit's own second clock, where it has one: until an Evo Elite Barbarian holds its spear again, an Evo
    /// Hunter's net or a Goblin Machine's rocket is ready, an Evo Electro Giant's next pulse, an Evo Giant's next rage
    /// area, the hook a loading Fisherman throws, a Rune Giant's next look or launch, a Royal Chef's pancake at the
    /// present rate. 0 when it is ready and for every other unit. An Evo Elite Barbarian's runs by `attack_step_ms`, and
    /// a Fisherman's stands while he cannot act.
    special_ms: i64,
    /// How many attacks off a unit's special one is (1: the next attack is it): an Evo Mega Knight's uppercut, an Evo
    /// Princess's freezing volley, the last blow of a Monk's combo. 0 for every other unit.
    special_count: i64,
    /// The ticks to come on which no enemy may take it as a target (a unit a death or an action just made, a formation's
    /// late member); 0 when one may on the next tick.
    untargetable_ticks: i64,
    /// HEIGHT (state/extras/heights.rs), native units, 0 on the ground: a flier's FlyingHeight, less while something holds it down, and
    /// what a leap, a dash, a throw or a lift puts under any unit. Below 0 for a knocked
    /// ground unit's last steps. A unit a Barbarian King pulls keeps its own height.
    z: i64,
    /// What `z` gains over the next tick by the same law.
    vz: i64,
}

row! {
    /// THE COLUMNS OF A PROJECTILE after PROJECTILE_FIELDS.
    ShotExtras;
    /// Their names, in order.
    PROJECTILE_EXTRA_FIELDS: 18;
    /// Its stable id, unique in the battle across shots and spell objects; 0 for one put down since the last tick.
    uid: i64,
    /// The unit that fired it, kept after it is gone; -1 for a shot with no firer.
    firer_uid: i64,
    /// The shot it was made from (a chain's last hop, a spark's rocket), 0 for none.
    parent_uid: i64,
    /// The level it was fired at.
    level: i64,
    /// PROJECTILE_KINDS.
    kind: i64,
    /// What it deals to the unit it flies at, as launched: a crown tower's share taken, an enchant's bonus added. The
    /// target's own shield and damage reduction are not in it. 0 for one that deals nothing (a hook, a net, an enchant),
    /// and for a straight shot whose target is gone.
    damage: i64,
    /// What it deals to each troop or building it hits (with `splash`, everything in its area; a straight shot, everything
    /// it passes; a carrier, each spark).
    unit_damage: i64,
    /// What it deals to each crown tower it hits.
    crown_damage: i64,
    /// How far from its line a straight shot reaches a unit's edge, subtiles; 0 for every other (`splash` is its area).
    reach: i64,
    /// Its step a tick, subtiles; 0 for a pingpong throw, which runs on a clock.
    speed: i64,
    /// The steps it has taken.
    ticks_flown: i64,
    /// Ticks until it lands, its waits included; for a straight shot, until it is gone.
    ticks_left: i64,
    /// 1 when `ticks_left` is fixed: it flies to a point, or at a building or a tower. 0 for a homing shot at a troop:
    /// `ticks_left` is to where the troop stands now, so it is right when the troop stands still and moves with it.
    exact: i64,
    /// The hops or bounces it has left after this flight. 255 stands for endless: an Evo Electro Dragon's chain, which does not
    /// count down. It reads 0 once he fires a new shot, and that chain ends where the hop in flight lands.
    hops_left: i64,
    /// The buff it hangs where it lands, by its row's name; null for none.
    buff_row: Option<String>,
    /// For how long, ms.
    buff_ms: i64,
    /// HEIGHT (state/extras/heights.rs), native units, 0 on the ground: from where it left, on its arc, to its target's height or
    /// the ground. null on the 15.535 and 16.402 card tables, which do not say how their shots fly.
    z: Option<i64>,
    /// What `z` gains over the next tick by the same law.
    vz: Option<i64>,
}

row! {
    /// ONE ARROW OF A VOLLEY in the air (`SpellExtras::arrows`).
    ArrowRow;
    /// The values of one `arrows` entry, in order.
    ARROW_FIELDS: 7;
    /// Where it is, subtiles.
    x: i64,
    /// Its y.
    y: i64,
    /// Where it lands.
    aim_x: i64,
    /// Its y.
    aim_y: i64,
    /// Ticks until it lands.
    ticks_left: i64,
    /// HEIGHT (state/extras/heights.rs), native units, 0 on the ground: as a projectile's.
    z: Option<i64>,
    /// What `z` gains over the next tick by the same law.
    vz: Option<i64>,
}

row! {
    /// THE COLUMNS OF A SPELL OBJECT after SPELL_FIELDS.
    SpellExtras;
    /// Their names, in order.
    SPELL_EXTRA_FIELDS: 16;
    /// Its stable id, as a projectile's.
    uid: i64,
    /// The unit an area rides on (a hero's storm, a unit's own area), where the engine keeps it; -1 elsewhere.
    owner_uid: i64,
    /// Ticks until the object is gone: a flight's or a roll's arrival, an area's life, a fuse. 0 when no clock ends it.
    left_ticks: i64,
    /// Ticks until it next does something: a flight lands or lets its units go, an area applies its hit, a strike falls, a
    /// Graveyard puts its next Skeleton down, a bottle breaks. 1 for a roll, which hits what it passes on every tick. 0 when
    /// nothing more comes. The freeze round a Hero Ice Wizard's cube reads near 20,000: it has no next effect.
    effect_ticks: i64,
    /// The radius its hit reaches, subtiles (to a unit's edge); 0 for a roll and for an object that hits nothing.
    radius: i64,
    /// A roll's box: half its width, subtiles; 0 elsewhere.
    half_w: i64,
    /// And half its depth.
    half_h: i64,
    /// What one hit of it takes off a troop or a building; 0 when its damage is its buff's (`pulse`).
    damage: i64,
    /// What one hit of it takes off a crown tower.
    crown_damage: i64,
    /// What one pulse of the buff it hangs takes off a troop, or gives it when negative; 0 when it does not pulse.
    pulse: i64,
    /// What it still has to do: strikes, units to put down, arrows in the air. 0 for every other object.
    hits_left: i64,
    /// The buff it hangs, by its row's name; null for none.
    buff_row: Option<String>,
    /// For how long one application hangs it, ms. 999,999, that freeze's, stands for as long as the cube lasts.
    buff_ms: i64,
    /// Every arrow of a volley in the air, ARROW_FIELDS each; [] for every other object. The plain row gives the first
    /// one's point alone.
    arrows: Vec<ArrowRow>,
    /// HEIGHT (state/extras/heights.rs), native units, 0 on the ground: of a flight (a volley: its first arrow's) and of a roll;
    /// 0 for an area and for a bomb or a blow that stands where it lands.
    z: Option<i64>,
    /// What `z` gains over the next tick by the same law.
    vz: Option<i64>,
}

row! {
    /// ONE ROW OF THE FRAME'S `areas`.
    AreaExtras;
    /// Its values, in order.
    AREA_FIELDS: 16;
    /// AREA_KINDS.
    kind: i64,
    /// The unit it belongs to, -1 for none or once that is gone.
    owner_uid: i64,
    /// Whose it is.
    team: i64,
    /// The card it comes from, as a spell row's card_id; -1 for a card outside the catalogue.
    card_id: i64,
    /// Where it is, subtiles: a circle's centre, a tether's end at the Doctor, a thrown trooper's point in the air.
    x: i64,
    /// Its y.
    y: i64,
    /// Where it goes: a throw's landing point, a tether's other end; its own point for everything that stands still.
    aim_x: i64,
    /// Its y.
    aim_y: i64,
    /// Its radius, subtiles; 0 for none.
    radius: i64,
    /// Half its sides, for the wind's rectangle (a tether: half its width, and 0); 0 elsewhere.
    half_w: i64,
    /// The other half side.
    half_h: i64,
    /// Ticks until it ends, or until what is coming down lands. A throw at a walking troop: to where that stands now.
    left_ticks: i64,
    /// What stands there then: an index into `unit_types_json()`, -1 for nothing.
    becomes: i64,
    /// How many of them; 0 for nothing.
    count: i64,
    /// HEIGHT (state/extras/heights.rs), native units, 0 on the ground: of a thrown trooper and of a furnace's spirit; 0 for every
    /// other kind.
    z: i64,
    /// What `z` gains over the next tick by the same law.
    vz: i64,
}

row! {
    /// ONE BUTTON'S WINDOW (a player's `ability_windows`), beside its row in `abilities`.
    ButtonWindow;
    /// Its values, in order.
    ABILITY_WINDOW_FIELDS: 2;
    /// Ticks to run before a press is taken, where a clock holds the button (a champion's charge coming back, a warp's
    /// wait); 0 when none does.
    opens_ticks: i64,
    /// Ticks for which a press is still taken, where the button closes (a Hero Tombstone's, once its tomb is gone, a Hero
    /// Goblins' flag); 0 when it does not.
    closes_ticks: i64,
}

/// A buff with no clock is hung for a time no battle lasts (i32::MAX / 4 ms): from here on a time left is none.
const NO_CLOCK_MS: i32 = i32::MAX / 8;
/// An area that something else ends is given a life of 999999 ms: from here on a life is none.
const NO_LIFE_MS: i64 = 900_000;

impl BattleState {
    fn dt(&self) -> i32 {
        self.cfg.calib.tick_ms.max(1)
    }

    /// Ticks until tick number `at` has run: 1 when it is the next one, 0 when it is past.
    fn ticks_to(&self, at: u32) -> i64 {
        (i64::from(at) - i64::from(self.tick) + 1).max(0)
    }

    /// The ticks `ms` of a plain clock take.
    fn ticks_of(&self, ms: i32) -> i64 {
        up(i64::from(ms), i64::from(self.dt()))
    }

    fn uid_or_none(&self, id: Option<EntityId>) -> i64 {
        id.and_then(|id| self.entity(id)).map_or(-1, |e| e.uid())
    }

    /// The newest living hero or champion of `team` on record `card`: whose run a board entry without its user's id is.
    fn user_of(&self, team: Team, card: u16) -> Option<EntityId> {
        self.hero_units.iter().rev().map(|u| u.id).find(|id| self.ents.is_alive(*id) && self.ents.card[id.index as usize] == card && self.ents.team[id.index as usize] == team)
    }

    /// The row's name and time of a buff an object hangs.
    fn buff_said(&self, b: Option<BuffApply>) -> (Option<String>, i64) {
        match b.filter(|b| (b.buff as usize) < self.cfg.cards.buffs.len()) {
            Some(b) => (self.cfg.cards.buff_row_name(b.buff, b.row).map(str::to_string), i64::from(b.time_ms)),
            None => (None, 0),
        }
    }

    /// THE COLUMNS OF THE LIVE ENTITY `id` (`UnitExtras`); None for an id that is not alive.
    pub fn unit_extras(&self, id: EntityId) -> Option<UnitExtras> {
        if !self.ents.is_alive(id) {
            return None;
        }
        let i = id.index as usize;
        let e = &self.ents;
        let c = self.cfg.cards.get(e.card[i]);
        let dt = self.dt();
        let (attack_step, burst) = self.attack_rate(i);
        let (next_unit_ms, spawner_state) = self.next_unit(i);
        let (ability_phase, ability_phase_ticks, ability_left) = self.ability_run(i);
        let casting = self.hero_units.iter().any(|u| u.id == id && u.casting) && e.stun_ms[i] > 0;
        let pressed = self.scheduled.iter().find_map(|s| match s.action {
            ScheduledAction::Ability { hero, .. } if hero == id => Some(s.ms),
            _ => None,
        });
        let (stage, stage_left) = self.stage(i);
        let (enchant_uid, enchant_count, enchant_next, enchant_ms) = self.enchant_read(i);
        let (quest_count, quest_ms) = self.quest_read(id);
        let (held_by_uid, held_state, held_ticks) = self.held_read(id);
        let (land_ticks, land) = self.landing(id);
        let taunt = self.taunt_hold(id);
        let (special_ms, special_count) = self.special_read(i);
        let (z, vz) = self.unit_heights(i);
        // PLANTS (tests/export_extras.rs) ability_run_unread, holder_unread, landing_unread: the board is not read.
        let (ability_phase, ability_phase_ticks, ability_left) = if cfg!(clash_plant = "ability_run_unread") { (0, 0, 0) } else { (ability_phase, ability_phase_ticks, ability_left) };
        let (held_by_uid, held_state, held_ticks) = if cfg!(clash_plant = "holder_unread") { (-1, 0, 0) } else { (held_by_uid, held_state, held_ticks) };
        let (land_ticks, land) = if cfg!(clash_plant = "landing_unread") { (0, None) } else { (land_ticks, land) };
        // PLANTS (tests/export_extras.rs) special_unread: a unit's second clock, its special attack and a taunt are not read;
        // counters_unread: nor are its shots, souls, daggers and bars.
        let (special_ms, special_count, taunt) = if cfg!(clash_plant = "special_unread") { (0, 0, None) } else { (special_ms, special_count, taunt) };
        let counted = !cfg!(clash_plant = "counters_unread");
        let held = !cfg!(clash_plant = "hold_clocks_unread");
        Some(UnitExtras {
            life_ms: self.life_ticks(i) * i64::from(dt),
            attack_ms: i64::from(e.attack_ms[i]),
            attack_load_ms: i64::from(e.attack_load_ms[i]),
            hit_speed_ms: i64::from(c.hit_speed_ms.max(0)),
            load_time_ms: if c.hit_speed_ms > 0 { i64::from(c.load_time_ms.max(0)) } else { 0 },
            attack_step_ms: i64::from(attack_step),
            hit_ticks: self.hit_ticks(i, attack_step),
            buff_rows: self.buff_rows(i),
            next_unit_ms,
            spawner_state,
            payout_ms: self.payout_ms(i),
            // PLANT (tests/export_extras.rs) cast_unread: a hero's own cast is not told from a stun.
            cast_ticks: if casting && !cfg!(clash_plant = "cast_unread") { self.ticks_of(e.stun_ms[i]) } else { 0 },
            effect_ticks: pressed.map_or(0, |ms| self.ticks_of(ms).max(1)),
            ability_phase,
            ability_phase_ticks,
            ability_left,
            stage,
            stage_left,
            hide_state: e.hide[i] as i64,
            // PLANT (tests/export_extras.rs) hide_clock_unread: the clock is a tick behind.
            hide_ms: if c.hide.is_some() { i64::from(e.hide_ms[i]) + if cfg!(clash_plant = "hide_clock_unread") { i64::from(dt) } else { 0 } } else { self.dig_ms(i) },
            enchant_uid,
            enchant_count,
            enchant_next,
            enchant_ms,
            snipes_left: self.evo.snipers.iter().find(|s| s.0 == id && counted).map_or(0, |s| i64::from(s.1)),
            // PLANT (tests/export_extras.rs) hold_clocks_unread: a net's, a counter's and a deploy's clocks are not read.
            grounded_ms: if held { i64::from(e.grounded_ms[i]) } else { 0 },
            souls: self.warps.souls.iter().find(|k| k.id == id && counted).map_or(0, |k| i64::from(k.souls) + k.landing.iter().filter(|t| **t < self.tick).count() as i64),
            charges: burst.filter(|_| counted).map_or(0, |b| b.0),
            recharge_ms: burst.map_or(0, |b| b.1),
            quest_count: if counted { quest_count } else { 0 },
            quest_ms: if counted { quest_ms } else { 0 },
            held_by_uid,
            held_state,
            held_ticks,
            speed: i64::from(self.effective_speed(i)),
            deploy_total_ms: if e.deploy_ms[i] > 0 { i64::from(self.read_tags.of(i, id.generation).0.max(e.deploy_ms[i])) } else { 0 },
            land_ticks,
            land_x: land.map_or(-1, |p| i64::from(p.x)),
            land_y: land.map_or(-1, |p| i64::from(p.y)),
            taunted_by_uid: self.uid_or_none(taunt.map(|t| t.0)),
            taunt_ticks: taunt.map_or(0, |t| i64::from(t.1)),
            parry_ms: if held { i64::from(e.parry_ms[i]) } else { 0 },
            special_ms,
            special_count,
            untargetable_ticks: self.untargetable_ticks(i),
            z,
            vz,
        })
    }

    /// `UnitExtras::buff_rows`: the slots `buffs` lists, then the unit's own idle buff, as there.
    fn buff_rows(&self, i: usize) -> Vec<BuffRow> {
        let cards = &self.cfg.cards;
        let mut out: Vec<BuffRow> = self
            .ents
            .buff_slots(i)
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| {
                // a buff without effect on crown towers never pulses on one (`buff_pulse_pass`)
                let idle = self.ents.kind[i].is_crown_tower() && cards.buffs.get(s.id as usize - 1).is_some_and(|b| b.no_effect_to_crown_towers);
                let pulses = s.pulse_amount != 0 && !idle;
                // PLANT (tests/export_extras.rs) no_clock_buff_shown: a buff with no clock shows the time it was hung for.
                let clock = s.ms < NO_CLOCK_MS || cfg!(clash_plant = "no_clock_buff_shown");
                BuffRow {
                    row: cards.buff_row_name(s.id - 1, s.row).map(str::to_string),
                    ms: if clock { i64::from(s.ms) } else { 0 },
                    // PLANT (tests/export_extras.rs) pulse_clock_unread: every pulse is said to be due.
                    pulse_ms: if pulses { i64::from(if cfg!(clash_plant = "pulse_clock_unread") { 1 } else { s.pulse_ms.max(1) }) } else { 0 },
                    pulse: if pulses { i64::from(s.pulse_amount) } else { 0 },
                }
            })
            .collect();
        if let Some(own) = self.idle_buff_shown(i) {
            out.push(BuffRow { row: cards.buff_row_name(own, 0).map(str::to_string), ms: 0, pulse_ms: 0, pulse: 0 });
        }
        out
    }

    /// What entity `i`'s attack clock gains a tick (`UnitExtras::attack_step_ms`; combat.rs `attack_advance`), and a Dagger
    /// Duchess's (daggers in hand, ms of rest to the next), as `burst_prepare` reads her without writing.
    fn attack_rate(&self, i: usize) -> (i32, Option<(i64, i64)>) {
        let (e, c) = (&self.ents, &self.cfg.calib);
        let card = self.cfg.cards.get(e.card[i]);
        if card.hit_speed_ms <= 0 {
            return (0, None);
        }
        let mut pct = 100;
        let mut burst = None;
        if let (true, Some(b)) = (c.tower_troop_burst == TowerTroopBurst::Client16402BurstAttack, card.burst.as_ref()) {
            let st = e.burst[i].unwrap_or(crate::entity::BurstState { charges: b.max_charges, recharge_ms: 0, depleted: false, rest: false });
            let fresh = e.attack_ms[i] == 0 || st.rest;
            pct = b.slot_pct(st.charges, st.depleted && !(fresh && st.charges >= 2));
            burst = Some((i64::from(st.charges), if st.charges < b.max_charges { i64::from(b.recharge_ms - st.recharge_ms) } else { 0 }));
        }
        (combat::attack_advance(e, &self.cfg.cards, c, i, pct).max(0), burst)
    }

    /// `UnitExtras::hit_ticks`, by the attack step's own arithmetic (combat.rs `attack_step_progress`).
    fn hit_ticks(&self, i: usize, step: i32) -> i64 {
        let (e, c) = (&self.ents, &self.cfg.calib);
        let card = self.cfg.cards.get(e.card[i]);
        let (hs, lt, dt) = (i64::from(card.hit_speed_ms), i64::from(card.load_time_ms.max(0)), i64::from(self.dt()));
        let target = e.target[i].filter(|t| e.is_alive(*t)).or(e.lost_target[i]);
        // the Goblin Drill's building swings at a building and never hits (spawner.FIXED_RING_FACING)
        let never = target::fixed_ring_attacker(c, card);
        let rests = e.burst[i].is_some_and(|b| b.rest);
        if hs <= 0 || e.attack_phase[i] == AttackPhase::Idle || target.is_none() || never || rests {
            return 0;
        }
        // PLANT (tests/export_extras.rs) hit_ticks_plain_rate: the swing is read at tick_ms a tick whatever the buffs.
        let step = if step > 0 && !cfg!(clash_plant = "hit_ticks_plain_rate") { i64::from(step) } else { dt };
        let ms = i64::from(e.attack_ms[i]);
        if c.attack_cycle == AttackCycle::WindupLoadTime {
            return up(if e.attack_phase[i] == AttackPhase::Windup { lt - ms } else { hs - ms }, dt).max(1);
        }
        // LoadTime longer than a cycle: it stands at 0 until its load timer is within one cycle, then swings a whole one
        if ms == 0 && lt > hs {
            return up(i64::from(e.attack_load_ms[i]) - hs, dt).max(1) - 1 + up(hs, step);
        }
        // a thrower stands at its throw's value until the throw is back, and takes its next step the tick after
        let me = e.id_of(i);
        let out = self.projectiles.iter().position(|p| p.straight.as_ref().is_some_and(|s| s.thrower == Some(me))).map_or(0, |k| self.shot_ticks(k).0);
        out + up(hs - ms.rem_euclid(hs), step).max(1)
    }

    /// Ticks until entity `i` is gone by its own clocks alone (`UnitExtras::life_ms`), 0 for none: the Status phase's drain
    /// and expiry (`phase_status`), run forward from the hitpoints, the remainder and the deploy time as they stand.
    fn life_ticks(&self, i: usize) -> i64 {
        let (e, c, dt) = (&self.ents, &self.cfg.calib, self.dt());
        let (id, card) = (e.id_of(i), self.cfg.cards.get(e.card[i]));
        let (hp, shield) = (i64::from(e.hp[i]), i64::from(e.shield[i].max(0)));
        let mut best = 0i64;
        let mut ends = |t: i64| {
            if t > 0 && (best == 0 || t < best) {
                best = t;
            }
        };
        // The Status phase runs before the deploy countdown (after it under the legacy order): the first drain is the tick
        // after the deploy's last.
        let deploy = self.ticks_of(e.deploy_ms[i]);
        let before = if deploy > 0 && self.tick_order() == TickOrder::LegacyMoveBeforeAttack { deploy - 1 } else { deploy };
        let stun = self.ticks_of(e.stun_ms[i]);
        let drain_stun = if c.stun_pauses_building_lifetime { stun } else { 0 };
        let wait = if deploy > 0 && c.stun_pauses_deploy { before + stun } else { before.max(drain_stun) };
        let decay = if card.untargetable { LifetimeDecay::ExpiryHit } else { self.lifetime_decay_of(i) };
        match (decay, self.lifetime_ms.get(i).copied().flatten()) {
            (_, None) => {}
            (LifetimeDecay::ExpiryHit, Some(left)) => ends(drain_stun + self.ticks_of(left).max(1)),
            (LifetimeDecay::LinearDrain, Some(_)) => {
                let rate = i64::from(self.lifetime_drain_per_tick(i).unwrap_or(0));
                let acc = i64::from(self.lifetime_acc.get(i).copied().unwrap_or(0));
                // PLANT (tests/export_extras.rs) life_remainder_unread: the drain's carried remainder is left out.
                let acc = if cfg!(clash_plant = "life_remainder_unread") { 0 } else { acc };
                let drill = self.evo.drills.iter().find(|r| r.id == id).zip(card.evo.as_ref().and_then(|v| v.drill));
                if rate > 0 {
                    ends(match drill {
                        Some((r, d)) => wait + self.drill_life(r, &d, i, acc, rate, wait),
                        None if shield > 0 => wait + drain_ticks(hp, shield, acc, rate),
                        None => wait + up(hp * 100 - acc, rate).max(1),
                    });
                }
            }
        }
        // A delayed kamikaze past its first fire (`kamikaze_drain`).
        let from = e.kamikaze_from[i];
        if from != 0 && self.kamikaze_time() != KamikazeTime::NotTaken {
            let time = i64::from(card.kamikaze_time_ms.max(1));
            let a = (i64::from(e.max_hp[i]) * i64::from(dt) / time).max(1);
            let drained = up(hp + shield, a).max(1);
            let expires = i64::from(from) - 1 + time / i64::from(dt) - i64::from(self.tick) + 1;
            ends(if self.kamikaze_time() == KamikazeTime::FlatDrainThenExpire { drained.min(expires.max(1)) } else { drained });
        }
        // The ends the boards hold.
        for r in &self.warps.ices {
            if let IcePhase::Standing { cube: Some(c), kill, .. } = r.phase {
                if c == id {
                    ends(self.ticks_to(kill));
                }
            }
        }
        for r in &self.warps.magic {
            if let Some(AbilityEffect::DecoyWarp(d)) = self.effect_of(r.card) {
                if d.decoy == e.card[i] && e.team[i] == r.team && e.spawn_tick[i] == r.made {
                    ends(self.ticks_to(r.made + (d.decoy_life_ms / dt) as u32));
                }
            }
        }
        for r in self.warps.flags.iter().filter(|r| r.id == id) {
            if let Some(AbilityEffect::FlagSpawns(f)) = self.effect_of(r.form) {
                ends(self.ticks_to(r.trigger.map_or(r.made + (f.window_ms / dt) as u32 + (f.fade_ms / dt) as u32, |t| t + (f.kill_ms / dt) as u32)));
            }
        }
        for r in &self.warps.tombs {
            let Some(AbilityEffect::TombMonster(t)) = self.effect_of(r.form) else { continue };
            match (r.pressed, r.tomb_gone) {
                (Some(p), _) if r.tomb == id => ends(self.ticks_to(p + crate::card::TOMB_KILL_TICKS)),
                (None, Some(g)) if r.monster == id => ends(self.ticks_to(g + ((t.window_ms + t.fade_ms) / dt) as u32)),
                _ => {}
            }
        }
        best
    }

    fn effect_of(&self, card: u16) -> Option<&AbilityEffect> {
        self.cfg.cards.get(card).ability.as_ref().map(|a| &a.effect)
    }

    /// The drain of an Evo Goblin Drill's building after `wait` ticks, whose digs stop it (card.rs `DrillDef`):
    /// `phase_status`' drain and `drill_pass`' lines, tick by tick.
    fn drill_life(&self, r: &DrillRun, d: &crate::card::DrillDef, i: usize, mut acc: i64, rate: i64, wait: i64) -> i64 {
        let hold = (d.hide_ms / self.dt()) as u32 + crate::card::DRILL_RISE_TICKS;
        let (max, mut hp) = (i64::from(self.ents.max_hp[i].max(1)), i64::from(self.ents.hp[i]));
        let mut run = r.clone();
        for n in 1..=100_000i64 {
            let tick = self.tick + (wait + n - 1) as u32;
            if !run.after(tick, hold) {
                acc += rate;
                hp -= acc / 100;
                acc %= 100;
                if hp <= 0 {
                    return n;
                }
            }
            let under = run.under_at > 0 && tick < run.under_at + hold;
            if let Some(line) = d.thresholds.get(usize::from(run.next)).filter(|_| !under) {
                if hp * 100 / max <= i64::from(*line) {
                    run.under_at = tick;
                    run.next += 1;
                }
            }
        }
        0
    }

    /// Ms until an Evo Goblin Drill that is under ground is up again (`drill_pass`); 0 for every other entity.
    fn dig_ms(&self, i: usize) -> i64 {
        let (id, dt) = (self.ents.id_of(i), self.dt());
        if self.ents.hide[i] != HideState::Hidden {
            return 0;
        }
        let run = self.evo.drills.iter().find(|r| r.id == id && r.under_at > 0);
        let Some((r, d)) = run.zip(self.cfg.cards.get(self.ents.card[i]).evo.as_ref().and_then(|v| v.drill)) else { return 0 };
        let rise = if self.cfg.calib.drill_rise_targetable == DrillRiseTargetable::Client15535TargetableOnRise { 0 } else { crate::card::DRILL_RISE_TICKS };
        self.ticks_to(r.under_at + (d.hide_ms / dt) as u32 + rise) * i64::from(dt)
    }

    /// `UnitExtras::next_unit_ms` and `spawner_state`.
    fn next_unit(&self, i: usize) -> (i64, i64) {
        let (e, dt) = (&self.ents, self.dt());
        let (id, card) = (e.id_of(i), self.cfg.cards.get(e.card[i]));
        let ms = |ticks: i64| ticks * i64::from(dt);
        // A Goblin Hut's controller (`life_state_pass`): its first look comes the tick after its delay is spent.
        if let Some(ls) = card.life_state {
            let left = |v: i32| ms(self.ticks_of(v) + 1);
            let (state, v) = match e.life_state[i] {
                0 => (1, left(ls.action_delay_ms)),
                1 => (1, left(e.life_ms[i])),
                2 => (2, 0),
                _ => (3, i64::from(e.life_ms[i].max(1))),
            };
            // PLANT (tests/export_extras.rs) hut_clock_unread: a Goblin Hut reads no clock, as spawn_ms does.
            return (if cfg!(clash_plant = "hut_clock_unread") { 0 } else { v }, state);
        }
        let deploy = i64::from(e.deploy_ms[i].max(0));
        let mut best = 0i64;
        let mut comes = |v: i64| {
            if v > 0 && (best == 0 || v < best) {
                best = v;
            }
        };
        let furnace = self.evo.furnaces.iter().find(|r| r.id == id);
        let drill = self.evo.drills.iter().find(|r| r.id == id);
        if let Some(sp) = self.spawner_of(i) {
            let spent = self.leaves_at_limit(&sp) && sp.limit.is_some_and(|l| i64::from(e.spawn_waves[i]) >= i64::from(l));
            let quick = furnace.is_some_and(|r| r.quick);
            // a hold on the clock that has an end: an Evo Goblin Drill's dig, an Evo Furnace's walk
            let dig = drill.filter(|r| r.under_at > 0).map_or(0, |r| self.ticks_to(r.under_at + crate::card::DRILL_SPAWNER_HOLD_TICKS));
            let hold = ms(dig + furnace.map_or(0, |r| self.ticks_to(r.hold_until)));
            match (sp.below_hp_pct, self.evo.spawn_gates.iter().find(|g| g.0 == id)) {
                _ if spent || quick => {}
                // its clock waits for its unit's health line
                (Some(_), None) => {}
                (Some(_), Some((_, from))) => comes(ms((self.ticks_to(*from) - 1).max(0)) + i64::from(e.spawn_ms[i].max(1))),
                (None, _) if deploy > 0 => comes(deploy + (i64::from(self.spawn_clock_at_deploy(i, &sp)) - i64::from(dt)).max(0)),
                (None, _) => comes(hold + i64::from(e.spawn_ms[i].max(1))),
            }
        }
        // An Evo Witch's waves (`witch_wave_pass`): her ms clock, or her due tick under the older arm.
        if let Some((_, left)) = self.evo.witch_wave_ms.iter().find(|w| w.0 == id) {
            comes(i64::from((*left).max(1)));
        }
        if let Some((_, at)) = self.evo.witch_waves.iter().find(|w| w.0 == id) {
            comes(ms(self.ticks_to(*at).max(1)));
        }
        // An Evo Furnace's quick spawn (`furnace_pass`): a spirit in the air lands, one on its way up flies first.
        if let Some((r, f)) = furnace.zip(card.evo.as_ref().and_then(|v| v.furnace)) {
            let fly = crate::card::FURNACE_SPIRIT_FLIGHT_TICKS;
            r.landings.iter().for_each(|(t, _)| comes(ms(self.ticks_to(*t))));
            r.launches.iter().for_each(|(t, _)| comes(ms(self.ticks_to(*t + fly))));
            if r.quick {
                comes(ms(self.ticks_to(r.next.max(self.tick) + (f.launch_ms / dt) as u32 + fly)));
            }
        }
        // The Goblins of an Evo Goblin Drill's dig (`drill_pass`).
        if let Some(r) = drill.filter(|r| r.wave_at > 0) {
            comes(ms(self.ticks_to(r.wave_at)));
        }
        (best, 0)
    }

    /// The time the spawn clock of entity `i`, which still deploys, is loaded with at its deploy's end (`spawner_activate`).
    fn spawn_clock_at_deploy(&self, i: usize, sp: &SpawnerDef) -> i32 {
        let (c, deploy) = (&self.cfg.calib, self.cfg.cards.get(self.ents.card[i]).deploy_time_ms);
        if sp.source == SpawnerSource::ActionInterval {
            return match c.interval_start_origin {
                IntervalStart::PlacementCounter => {
                    let last = i64::from(self.tick) + self.ticks_of(self.ents.deploy_ms[i]) - 1;
                    let lived = (last - i64::from(self.ents.spawn_tick[i])).max(0) as i32;
                    (sp.start_time_ms.unwrap_or(0) - lived * self.dt()).max(0)
                }
                IntervalStart::ActivationDeployTime => deploy,
            };
        }
        match (sp.start_time_ms, c.spawner_first_wave) {
            (Some(t), _) => match c.spawner_start_time_origin {
                StartTimeOrigin::FromActivation => t,
                StartTimeOrigin::FromPlacement => (t - deploy).max(0),
            },
            (None, FirstWave::AfterStartTimeOrImmediately) => 0,
            (None, FirstWave::AfterOnePause) => sp.pause_time_ms,
        }
    }

    /// `UnitExtras::payout_ms` (`mana_pass`: the clock is loaded at the deploy's end and runs from that tick).
    fn payout_ms(&self, i: usize) -> i64 {
        let Some((_, every)) = self.cfg.cards.get(self.ents.card[i]).mana.and_then(|m| m.collect) else { return 0 };
        if self.ents.deploy_ms[i] > 0 {
            return i64::from(self.ents.deploy_ms[i]) + i64::from(every - self.dt()).max(0);
        }
        // PLANT (tests/export_extras.rs) payout_unread: the whole period in place of what is left of it.
        if cfg!(clash_plant = "payout_unread") {
            return i64::from(every);
        }
        i64::from(self.ents.mana_ms[i].max(1))
    }

    /// THE RUN OF ENTITY `i`'S ABILITY: (ability_phase, ability_phase_ticks, ability_left), read off the boards the runs
    /// live on, each clock as the pass that ends it reads it.
    fn ability_run(&self, i: usize) -> (i64, i64, i64) {
        // a Mighty Miner on his way under ground to the other lane, where he comes up on an event
        if self.ents.underground(i) && matches!(self.effect_of(self.ents.card[i]), Some(AbilityEffect::LaneSwitch(_))) {
            return (MOVES, 0, 0);
        }
        let (e, dt) = (&self.ents, self.dt());
        let id = e.id_of(i);
        let (team, card) = (e.team[i], e.card[i]);
        let n = |ms: i32| (ms / dt).max(0) as u32;
        if let Some(r) = self.chains.iter().find(|r| r.id == id) {
            let phase = match r.phase {
                ChainPhase::Seek => SEEKS,
                ChainPhase::Aim | ChainPhase::Poise => AIMS,
                ChainPhase::Dash => MOVES,
                ChainPhase::Landed => ACTS,
            };
            return (phase, 0, i64::from(r.left.max(0)));
        }
        if let (Some(r), Some(AbilityEffect::SpinChain { every_ms, spin_ms, .. })) = (self.spins.iter().find(|r| r.id == id), self.effect_of(card)) {
            let (every, blows) = (n(*every_ms).max(1), (spin_ms / every_ms.max(&1)).max(0) as u32);
            let left = i64::from(blows.saturating_sub(r.blows));
            return match r.began {
                None => (SEEKS, 0, left),
                Some(b) => (ACTS, self.ticks_to(b + every * blows.saturating_sub(1)).max(1), left),
            };
        }
        if let Some(l) = self.lifts.iter().find(|l| l.id == id) {
            if let Some(AbilityEffect::GroundToAir { transition_ms, total_ms, .. }) = self.effect_of(l.ground) {
                // `lift_pass`: the descent's first tick, and the tick the run is dropped on
                let (down, over) = if self.lift_late() { (l.fired + n(*total_ms) - 1, l.fired + n(total_ms + transition_ms) - 1) } else { (l.fired + n(total_ms - transition_ms), l.fired + n(*total_ms)) };
                return if self.tick <= down { (ACTS, self.ticks_to(down), 0) } else { (RECOVERS, self.ticks_to(over).max(1), 0) };
            }
        }
        if let Some(r) = self.throws.iter().find(|r| r.hero == id) {
            return if r.flying {
                (MOVES, 0, 0)
            } else if r.appear_at == 0 {
                (SEEKS, self.ticks_to(r.seek_at), 0)
            } else {
                (AIMS, self.ticks_to(r.appear_at), 0)
            };
        }
        if let (Some(r), Some(AbilityEffect::Slap(d))) = (self.slaps.runs.iter().find(|r| r.id == id), self.effect_of(card)) {
            return match r.phase {
                0 => (SEEKS, 0, 0),
                1 => (AIMS, self.ticks_to(r.mark + n(d.push_delay_ms)).max(1), 0),
                2 => (MOVES, self.slap_landings().iter().find(|l| Some(l.0) == r.target).map_or(0, |l| self.ticks_to(l.1)), 0),
                _ => (RECOVERS, 0, 0),
            };
        }
        if let Some(r) = self.warps.runs.iter().find(|r| r.id == id) {
            return (if r.back { RECOVERS } else { MOVES }, 0, 0);
        }
        if let Some(b) = self.warps.backs.iter().find(|b| b.id == id) {
            return (ACTS, self.ticks_to(b.due).max(1), 0);
        }
        if let Some(r) = self.warps.magic.iter().find(|r| r.id == id) {
            match self.effect_of(r.card) {
                Some(AbilityEffect::WarpBack(w)) if self.ticks_to(r.made + n(w.warp_delay_ms)) > 0 => return (AIMS, self.ticks_to(r.made + n(w.warp_delay_ms)), 0),
                Some(AbilityEffect::DecoyWarp(d)) => {
                    let warp = self.ticks_to(r.made + n(d.warp_delay_ms));
                    if warp > 0 {
                        return (AIMS, warp, 0);
                    }
                    let over = self.ticks_to(r.made + n(d.power_ms).max(n(d.decoy_life_ms)));
                    if over > 0 {
                        return (ACTS, over, 0);
                    }
                }
                _ => {}
            }
        }
        if let Some(r) = self.warps.sieges.iter().find(|r| r.id == id) {
            if let Some(AbilityEffect::Siege(sg)) = self.effect_of(r.form) {
                return (ACTS, self.ticks_to(r.made + n(sg.buff.time_ms) + u32::from(self.siege_after_attack())).max(1), 0);
            }
        }
        if let Some(r) = self.warps.surges.iter().find(|r| r.id == id) {
            if let Some(AbilityEffect::Surge(sg)) = self.effect_of(r.form) {
                return match r.ended {
                    None => (ACTS, self.ticks_to(r.made + n(sg.buff.time_ms) + 1).max(1), 0),
                    Some(t) => (RECOVERS, self.ticks_to(r.hold_until.max(t + n(sg.root.time_ms))).max(1), 0),
                };
            }
        }
        if let Some(r) = self.warps.rerolls.iter().find(|r| r.id == id) {
            if let Some(AbilityEffect::ReRoll(rr)) = self.effect_of(r.card) {
                let back = r.made + n(rr.spawn_delay_ms).max(1);
                let Some(crate::card::SpellDef { shape: SpellShape::Rolling { speed, range, .. }, .. }) = self.cfg.cards.get(rr.log).spell else { return (AIMS, self.ticks_to(back), 0) };
                let step = (speed * self.cfg.calib.projectile_speed_to_subtiles_per_tick).max(1);
                let len = (range - crate::card::REROLL_ROLL_SHORT_STEPS * step).max(0);
                return if self.tick <= back { (AIMS, self.ticks_to(back), 0) } else { (MOVES, self.ticks_to(back + 1 + (len as u32).div_ceil(step as u32)).max(1), 0) };
            }
        }
        if let Some(r) = self.warps.dismounts.iter().find(|r| r.id == id) {
            if let Some(AbilityEffect::Dismount(d)) = self.effect_of(r.card) {
                let hops = self.ticks_to(r.made + n(d.hop_ms).max(1) * d.hops.max(0) as u32);
                if hops > 0 {
                    return (MOVES, hops, 0);
                }
            }
        }
        if let Some(r) = self.warps.lanes.iter().find(|r| r.id == id) {
            return (AIMS, self.ticks_to(r.made + 1).max(1), 0);
        }
        if let Some(r) = self.warps.soul_runs.iter().find(|r| r.id == id) {
            if let Some(AbilityEffect::SoulSummon(sd)) = self.effect_of(r.card) {
                let (left, last) = souls_left(r, sd, dt);
                return (ACTS, self.ticks_to(last), left);
            }
        }
        if let Some(r) = self.warps.ices.iter().find(|r| r.hero == id) {
            return match r.phase {
                IcePhase::Pending => (SEEKS, 0, 0),
                IcePhase::Fired { cube, .. } => (AIMS, self.ticks_to(cube), 0),
                IcePhase::Standing { kill, .. } => (ACTS, self.ticks_to(kill).max(1), 0),
            };
        }
        if let Some(r) = self.warps.tethers.iter().find(|r| r.doctor == id) {
            if let Some(AbilityEffect::Tether(tt)) = self.effect_of(r.card) {
                let (left, over) = self.tether_left(r, tt);
                return (ACTS, over, left);
            }
        }
        // The Little Prince until his guard is out, then the guard itself to the end of its charge.
        for r in &self.warps.guards {
            let Some(AbilityEffect::Guard(g)) = self.effect_of(r.card) else { continue };
            match (r.guard, r.arrived) {
                (None, _) if self.user_of(r.team, r.card) == Some(id) => return (AIMS, self.ticks_to(r.made + n(g.spawn_delay_ms) + self.cfg.calib.made_clock_lag()), 0),
                (Some(gid), None) if gid == id => return (MOVES, 0, 0),
                (Some(gid), Some(a)) if gid == id && self.ticks_to(a + crate::card::GUARD_LANDING_TICKS) > 0 => return (RECOVERS, self.ticks_to(a + crate::card::GUARD_LANDING_TICKS), 0),
                _ => {}
            }
        }
        if let Some((r, t)) = self.warps.flags.iter().find(|r| r.id == id).and_then(|r| r.trigger.map(|t| (r, t))) {
            if let Some(AbilityEffect::FlagSpawns(f)) = self.effect_of(r.form) {
                let left = f.spawns.iter().filter(|s| self.ticks_to(t + n(s.delay_ms)) > 0).count() as i64;
                return (ACTS, self.ticks_to(t + n(f.kill_ms)), left);
            }
        }
        if let Some(p) = self.warps.tombs.iter().find(|r| r.monster == id).and_then(|r| r.pressed) {
            return (MOVES, self.ticks_to(p + crate::card::TOMB_KILL_TICKS), 0);
        }
        for r in self.warps.pulls.iter().filter(|r| r.team == team && r.card == card) {
            if let (Some(AbilityEffect::ArcPull(d)), true) = (self.effect_of(r.card), self.user_of(r.team, r.card) == Some(id)) {
                let (_, start, _, landing) = self.pull_times(d, r.made);
                if self.ticks_to(landing) > 0 {
                    return if self.ticks_to(start) > 0 { (AIMS, self.ticks_to(start), 0) } else { (ACTS, self.ticks_to(landing), 0) };
                }
            }
        }
        if let Some((_, until)) = self.deflects.iter().find(|(d, until)| *d == id && *until > self.tick) {
            return (ACTS, i64::from(until - self.tick), 0);
        }
        if let Some(r) = self.warps.strikes.iter().find(|r| r.id == id && r.until > self.tick) {
            return (ACTS, i64::from(r.until - self.tick), 0);
        }
        if let (Some(r), Some(t)) = (self.taunts.areas.iter().find(|r| r.by == id), taunt_of(&self.cfg.cards, card)) {
            let end = r.made + (whole_ticks_ms(t.life_ms, dt) / dt) as u32;
            if end > self.tick {
                return (ACTS, i64::from(end - self.tick), 0);
            }
        }
        // An area of its button that rides on it (the Hero Ice Golem's storm).
        if let Some(AbilityEffect::Areas { .. }) = self.effect_of(card) {
            let storm = self.spells.iter().position(|s| s.card == card && matches!(&s.motion, SpellMotion::Attached { parent, .. } if *parent == id));
            if let Some(k) = storm {
                return (ACTS, self.spell_timing(k).and_then(|t| t.left).map_or(0, i64::from), 0);
            }
        }
        // A buff its button put on it.
        let own: Vec<u16> = match self.effect_of(card) {
            Some(AbilityEffect::SelfBuff { buff }) => vec![buff.buff],
            Some(AbilityEffect::SquadCloak(sq)) => vec![sq.buff.buff],
            Some(AbilityEffect::ActionGroup { steps }) => steps.iter().filter_map(|s| if let AbilityAction::OwnBuff(b) = s.action { Some(b.buff) } else { None }).collect(),
            _ => Vec::new(),
        };
        let ms = e.buff_slots(i).iter().filter(|s| !s.is_empty() && own.contains(&(s.id - 1))).map(|s| s.ms).max().unwrap_or(0);
        if ms > 0 {
            return (ACTS, self.ticks_of(ms), 0);
        }
        (0, 0, 0)
    }

    /// The blows a tether has left and the ticks until it is gone (`tether_pass`).
    fn tether_left(&self, r: &TetherRun, tt: &crate::card::TetherDef) -> (i64, i64) {
        let dt = self.dt();
        let (every, dur) = ((tt.every_ms / dt).max(1) as u32, (tt.duration_ms / dt).max(0) as u32);
        let left = (0..dur.div_ceil(every)).filter(|k| self.ticks_to(r.first + k * every) > 0).count() as i64;
        (left, self.ticks_to(r.first + dur))
    }

    /// `UnitExtras::stage` and `stage_left` (combat.rs `attack_damage`).
    fn stage(&self, i: usize) -> (i64, i64) {
        let card = self.cfg.cards.get(self.ents.card[i]);
        // PLANT (tests/export_extras.rs) stage_by_ramp: an Evo Inferno Dragon reads the plain dragon's ramp.
        if let Some(st) = card.evo.as_ref().and_then(|v| v.stages).filter(|_| !cfg!(clash_plant = "stage_by_ramp")) {
            let count = self.ents.combo_ix[i];
            let k = st.entry(count);
            return (k as i64 + 1, st.below.get(k).map_or(0, |b| i64::from(*b) - i64::from(count)));
        }
        let Some(vd) = card.variable_damage else { return (0, 0) };
        let p = i64::from(self.ents.attack_ms[i]);
        let (a, b) = (i64::from(vd.time1_ms), i64::from(vd.time1_ms + vd.time2_ms));
        if p < a {
            (1, a - p)
        } else if p < b {
            (2, b - p)
        } else {
            (3, 0)
        }
    }

    /// The enchant columns (`enchant_bonus`, `tick_enchant_finish`).
    fn enchant_read(&self, i: usize) -> (i64, i64, i64, i64) {
        let Some(s) = self.ents.enchant[i] else { return (-1, 0, 0, 0) };
        let Some(d) = self.cfg.cards.get(s.card).enchant.as_ref() else { return (-1, 0, 0, 0) };
        // an attack counts first and pays where the count is then a multiple of the period
        let period = i64::from(d.period.max(1));
        // PLANT (tests/export_extras.rs) enchant_next_off: the bonus is said for the attack after it.
        let next = period - i64::from(s.count) % period + i64::from(cfg!(clash_plant = "enchant_next_off"));
        // the timer is loaded on the first tick after the giver's death: until then it has the whole time and that tick
        let ms = if s.finish_ms >= 0 {
            s.finish_ms
        } else if self.ents.is_alive(s.source) {
            0
        } else {
            d.finish_ms + self.dt()
        };
        (self.uid_or_none(Some(s.source)), i64::from(s.count), next, i64::from(ms))
    }

    fn quest_read(&self, id: EntityId) -> (i64, i64) {
        let Some(q) = self.quests.iter().find(|q| q.id == id) else {
            return (self.warps.rages.iter().find(|r| r.id == id).map_or(0, |r| i64::from(r.count)), 0);
        };
        let count = i64::from(q.stack);
        match self.effect_of(self.ents.card[id.index as usize]) {
            Some(AbilityEffect::LevelUp { quest, .. }) if !q.stopped => {
                let first = q.born + (quest.start_delay_ms / self.dt()) as u32 + 1;
                let wait = i64::from(first.saturating_sub(self.tick));
                (count, (wait + self.ticks_of(quest.interval_ms - q.filled_ms).max(1)) * i64::from(self.dt()))
            }
            _ => (count, 0),
        }
    }

    /// Who holds unit `id`, how, and for how long (`cage_pass`, `step_hook_drags`, `pull_pass`, spell.rs `capture_roll`).
    fn held_read(&self, id: EntityId) -> (i64, i64, i64) {
        let dt = self.dt();
        if let Some(r) = self.evo.cages.iter().find(|r| r.captive == Some(id) && self.ents.is_alive(r.cage)) {
            let by = self.uid_or_none(Some(r.cage));
            if self.tick <= r.grab {
                return (by, 1, self.ticks_to(r.grab));
            }
            let Some(cd) = self.cfg.cards.get(self.ents.card[r.cage.index as usize]).evo.as_ref().and_then(|v| v.cage) else { return (by, 2, 0) };
            let late = u32::from(self.cfg.calib.cage_captive_shots == CageCaptiveShots::Client15535BeforeShotsHiddenAfterSnap);
            let left = self.ticks_to(r.grab + (cd.pause_ms / dt) as u32 + crate::card::CAPTURE_DRAG_PER_10000.len() as u32 + 1 + late);
            return if left > 0 { (by, 2, left) } else { (by, 3, 0) };
        }
        if let Some((_, last)) = self.evo.freed.iter().find(|f| f.0 == id && f.1 >= self.tick) {
            return (-1, 4, self.ticks_to(*last));
        }
        if let Some(by) = self.ents.hooked_by[id.index as usize] {
            return (self.uid_or_none(Some(by)), 2, 0);
        }
        for r in self.warps.pulls.iter().filter(|r| r.victims.iter().any(|v| v.id == id)) {
            let Some(AbilityEffect::ArcPull(d)) = self.effect_of(r.card) else { continue };
            let (_, start, _, landing) = self.pull_times(d, r.made);
            let by = self.uid_or_none(self.user_of(r.team, r.card));
            if self.ticks_to(start) > 0 {
                return (by, 1, self.ticks_to(start));
            }
            if self.ticks_to(landing) > 0 {
                return (by, 2, self.ticks_to(landing));
            }
        }
        for s in &self.spells {
            if let SpellMotion::CaptureRoll { age, captives, .. } = &s.motion {
                if let Some(c) = captives.iter().find(|c| c.id == id) {
                    return (-1, if c.joined { 3 } else { 2 }, self.capture_left(s, *age));
                }
            }
        }
        (-1, 0, 0)
    }

    /// Ticks until a capturing ball lets its captives go and is gone (spell.rs `capture_roll`): the update after its last
    /// step.
    fn capture_left(&self, s: &Spell, age: u32) -> i64 {
        match spell::shape_of(self.cfg.cards.get(s.card)).and_then(|d| spell::shape_at(&d.shape, s.depth)) {
            Some(SpellShape::CaptureRoll(d)) => {
                let last = (d.roll_len.max(0) as u32).div_ceil(d.roll_speed.max(1) as u32);
                i64::from((last + 1).saturating_sub(age)).max(1)
            }
            _ => 0,
        }
    }

    /// Where and when unit `id` lands (`UnitExtras::land_ticks`).
    fn landing(&self, id: EntityId) -> (i64, Option<Vec2>) {
        let i = id.index as usize;
        if let Some((n, at)) = self.leap_landing(i) {
            return (i64::from(n), Some(at));
        }
        if let Some((_, at, p)) = self.slap_landings().into_iter().find(|l| l.0 == id) {
            return (self.ticks_to(at), Some(p));
        }
        for r in &self.warps.pulls {
            let Some(AbilityEffect::ArcPull(d)) = self.effect_of(r.card) else { continue };
            let (_, start, _, landing) = self.pull_times(d, r.made);
            if let Some(v) = r.victims.iter().find(|v| v.id == id).filter(|_| self.ticks_to(start) == 0 && self.ticks_to(landing) > 0) {
                return (self.ticks_to(landing), Some(v.to));
            }
        }
        if let Some(at) = self.falls.iter().find(|f| f.id == id).and_then(|f| f.land_at) {
            return (self.ticks_to(at), None);
        }
        (0, None)
    }

    /// `UnitExtras::special_ms` and `special_count`.
    fn special_read(&self, i: usize) -> (i64, i64) {
        let (e, c, dt) = (&self.ents, &self.cfg.calib, self.dt());
        let (id, card) = (e.id_of(i), self.cfg.cards.get(e.card[i]));
        let evo = card.evo.as_ref();
        let mut ms = 0i64;
        if card.special.is_some() {
            ms = i64::from(e.special_ms[i]);
        } else if let Some(s) = self.evo.spears.iter().find(|s| s.0 == id) {
            ms = i64::from(s.1);
        } else if let Some(r) = self.evo.nets.iter().find(|r| r.id == id) {
            ms = r.throw_at.map_or(i64::from(r.ready_at.saturating_sub(self.tick)), |t| self.ticks_to(t)) * i64::from(dt);
        } else if let Some(r) = self.evo.rockets.iter().find(|r| r.id == id) {
            // its load runs from ROCKET_START_TICKS after it is made, its cooldown from its last launch
            let wait = i64::from((e.spawn_tick[i] + ROCKET_START_TICKS).saturating_sub(self.tick)) * i64::from(dt);
            let cool = if r.cd_ms >= 0 { i64::from((ROCKET_COOLDOWN_MS - r.cd_ms).max(0)) } else { 0 };
            ms = (wait + i64::from((ROCKET_LOAD_MS - r.load_ms).max(0))).max(cool);
        } else if let Some(p) = self.evo.pulse_clocks.iter().find(|p| p.0 == id) {
            ms = i64::from(p.1.max(1));
        } else if let Some(r) = self.evo.rage_areas.iter().find(|r| r.id == id) {
            ms = i64::from(r.left_ms.max(1)) + (self.ticks_to(r.from) - 1).max(0) * i64::from(dt);
        } else if card.enchant.is_some() {
            ms = i64::from(e.enchant_ms[i].max(0));
        } else if let Some(cc) = self.cfg.cards.chef_cooking.as_ref().filter(|_| e.kind[i].is_crown_tower()) {
            let (towers, k) = (self.chef_towers(e.team[i]), self.chef[e.team[i] as usize]);
            if towers.contains(&i) && k.full_at.is_none() && k.throw.is_none() {
                let idle = towers.iter().filter(|&&j| e.attack_phase[j] == AttackPhase::Idle).count() as i32;
                let rate = i64::from((cc.contribution_baseline + cc.contribution_idle * idle) * dt / 1000).max(1);
                let start = (i64::from(cc.start_cooking_delay_ms / dt) - i64::from(self.tick)).max(0);
                ms = (start + up(i64::from(cc.contribution_needed - k.meter), rate).max(1)) * i64::from(dt);
            }
        }
        // how many attacks off the special one is, the count moved as each attack moves it
        let mut count = 0i64;
        if let Some(u) = evo.and_then(|v| v.uppercut) {
            let every = u.every.max(1);
            let mut n = self.evo.uppercut_counts.iter().find(|m| m.0 == id).map_or(0, |m| m.1);
            loop {
                n = (n + 1) % every;
                count += 1;
                if n == 0 {
                    break;
                }
            }
        } else if let Some(f) = evo.and_then(|v| v.freeze_volley) {
            let fired = i64::from(self.evo.volleys.iter().find(|v| v.0 == id).map_or(0, |v| v.1));
            let every = i64::from(f.every.max(1));
            count = (every - fired % every) % every + 1;
        } else if let Some(co) = card.combo.as_ref().filter(|_| combat::combo_counts(c)) {
            let len = i64::from(co.len.max(1));
            count = len - i64::from(e.combo_ix[i]) % len;
        }
        (ms, count)
    }

    /// `UnitExtras::untargetable_ticks` (entity.rs `acquirable_from`, `stagger_ms`).
    fn untargetable_ticks(&self, i: usize) -> i64 {
        let born = if self.ents.acquire_delayed(i, self.tick) { i64::from(self.ents.acquirable_from[i].saturating_sub(self.tick)) } else { 0 };
        let wait = if self.cfg.calib.formation_stagger_wait.waits() && self.ents.stagger_ms[i] > 0 { self.ticks_of(self.ents.stagger_ms[i]) } else { 0 };
        born.max(wait)
    }

    /// Shot `k`'s ticks until it lands (or, straight, is gone), and whether they are fixed (`ShotExtras`).
    fn shot_ticks(&self, k: usize) -> (i64, bool) {
        let p = &self.projectiles[k];
        // PLANT (tests/export_extras.rs) shot_ticks_short: the step that lands it is left out.
        let steps = i64::from(self.shot_steps_left(k).unwrap_or(0)) - i64::from(cfg!(clash_plant = "shot_ticks_short"));
        if let Some(s) = &p.straight {
            return if s.period > 0 { (up(i64::from(s.period - s.t), i64::from(s.rate_ms.max(1))) + 1, true) } else { (i64::from(s.hold.max(0)) + steps, true) };
        }
        let still = p.fixed || p.carrier.is_some() || !self.ents.is_alive(p.target) || self.ents.kind[p.target.index as usize].is_building();
        (steps + p.chain.as_ref().map_or(0, |c| i64::from(c.wait)), still)
    }

    /// `ShotExtras::kind`.
    fn shot_kind_code(&self, p: &Projectile) -> i64 {
        let net = p.damage == 0 && p.tag.other_row && p.buff.is_some() && p.firer_card.is_some_and(|c| self.cfg.cards.get(c).evo.as_ref().is_some_and(|v| v.net.is_some()));
        let name = if p.pancake {
            "pancake"
        } else if p.enchant.is_some() {
            "enchant"
        } else if p.hook.is_some() {
            "hook"
        } else if net {
            "net"
        } else if p.trail.is_some() {
            "spear"
        } else if p.chain.is_some() {
            "chain"
        } else if p.bounce.is_some() {
            "bounce"
        } else if p.carrier.is_some() {
            "carrier"
        } else if let Some(s) = &p.straight {
            if s.period > 0 { "pingpong" } else { "straight" }
        } else if p.fixed {
            "fixed"
        } else {
            "homing"
        };
        PROJECTILE_KINDS.iter().position(|k| *k == name).map_or(0, |k| k as i64)
    }

    /// THE COLUMNS OF SHOT `k` (`projectiles()` order), `f` its row's height columns; None past the list.
    pub fn shot_extras(&self, k: usize, f: &FlightRow) -> Option<ShotExtras> {
        let p = self.projectiles.get(k)?;
        // a carrier's sparks deal its damage
        let (base, bonus, bonus_crown) = p.carrier.as_ref().map_or((p.damage, p.bonus, p.bonus_crown), |c| (c.damage, c.bonus, c.bonus_crown));
        let deals = base > 0 || bonus > 0;
        let unit_damage = if deals { base + bonus } else { 0 };
        let crown_damage = if deals { combat::damage_against(EntityKind::PrincessTower, base, p.crown_pct, self.cfg.calib.crown_rounding) + bonus_crown } else { 0 };
        let target = Some(p.target).filter(|t| self.ents.is_alive(*t)).map(|t| self.ents.kind[t.index as usize]);
        let (ticks_left, exact) = self.shot_ticks(k);
        let (buff_row, buff_ms) = self.buff_said(p.buff);
        let (_, z, vz) = self.shot_heights(p, f);
        let known = !f.absent;
        Some(ShotExtras {
            uid: i64::from(p.tag.uid),
            firer_uid: if p.tag.uid != 0 { p.tag.firer_uid.map_or(-1, i64::from) } else { self.uid_or_none(p.firer) },
            parent_uid: p.tag.parent_uid.map_or(0, i64::from),
            // PLANT (tests/export_extras.rs) shot_level_unread: no shot says its level.
            level: if cfg!(clash_plant = "shot_level_unread") { 0 } else { i64::from(if p.src_level > 0 { p.src_level } else { p.firer.filter(|f| self.ents.holds(*f)).map_or(0, |f| self.ents.level[f.index as usize]) }) },
            kind: self.shot_kind_code(p),
            // PLANT (tests/export_extras.rs) shot_damage_no_tower_share: a crown tower's share is left out.
            damage: match target {
                Some(t) if t.is_crown_tower() && !cfg!(clash_plant = "shot_damage_no_tower_share") => i64::from(crown_damage),
                None if p.straight.is_some() => 0,
                _ => i64::from(unit_damage),
            },
            unit_damage: i64::from(unit_damage),
            crown_damage: i64::from(crown_damage),
            // PLANT (tests/export_extras.rs) shot_reach_off: a tile more than it reaches.
            reach: p.straight.as_ref().map_or(0, |s| i64::from(s.reach + if cfg!(clash_plant = "shot_reach_off") { 18_000 } else { 0 })),
            speed: if p.straight.as_ref().is_some_and(|s| s.period > 0) { 0 } else { i64::from(p.speed) },
            ticks_flown: i64::from(p.tag.flown),
            ticks_left,
            exact: i64::from(exact),
            // PLANT (tests/export_extras.rs) hops_unread: every hop is said to be the last.
            hops_left: p.chain.as_ref().filter(|_| !cfg!(clash_plant = "hops_unread")).map(|c| i64::from(c.left)).or(p.bounce.as_ref().map(|b| i64::from(b.left))).unwrap_or(0),
            buff_row,
            buff_ms,
            z: known.then_some(z),
            vz: known.then_some(vz),
        })
    }

    /// THE COLUMNS OF SPELL OBJECT `k` (`spells()` order), `f` its row's height columns; None past the list.
    pub fn spell_extras(&self, k: usize, f: &FlightRow) -> Option<SpellExtras> {
        let s = self.spells.get(k)?;
        let (cards, c) = (&self.cfg.cards, &self.cfg.calib);
        let t = self.spell_timing(k).unwrap_or_default();
        let shape = spell::shape_of(cards.get(s.card)).and_then(|d| spell::shape_at(&d.shape, s.depth));
        let area = if let SpellMotion::Attached { part, .. } = &s.motion { spell::attached_def(cards, s.card, *part) } else { None };
        // a bottle's figures are its area's, made where it breaks
        let hit = area.map(|a| a.hit).or_else(|| {
            let mut sh = shape?;
            while let SpellShape::Fuse { then, .. } = sh {
                sh = then;
            }
            sh.hit().copied()
        });
        let scaled = |v: i32| cards.scaled(s.card, s.level, v).unwrap_or(v);
        let damage = match (shape, area) {
            (Some(SpellShape::Fuse { .. }), None) => hit.map_or(0, |h| if h.damage > 0 { scaled(h.damage) } else { 0 }),
            _ => s.damage,
        };
        // the Evo Cannon's bombs and a hit with a crown tower figure of its own deal a tower that, every other a percent
        let barrage = cards.get(s.card).evo.as_ref().and_then(|v| v.barrage.as_ref()).filter(|_| area.is_none());
        let crown = match (barrage, hit) {
            (_, Some(h)) if h.no_effect_to_crown_towers => 0,
            (Some(b), _) => scaled(b.crown_damage),
            (None, Some(SpellHit { tower_damage: Some(v), .. })) => scaled(v),
            (None, Some(h)) if damage > 0 => combat::damage_against(EntityKind::PrincessTower, damage, h.crown_pct, c.crown_rounding),
            _ => 0,
        };
        let (half_w, half_h) = match (&s.motion, shape) {
            (SpellMotion::Airborne { .. } | SpellMotion::Rolling { .. }, Some(SpellShape::Rolling { half_width, half_depth, .. })) => (*half_width, *half_depth),
            _ => (0, 0),
        };
        let radius = match (shape, area) {
            (Some(SpellShape::Boost(b)), None) => b.radius,
            _ if half_w > 0 => 0,
            _ => hit.map_or(0, |h| h.radius),
        };
        let ((z, vz), each) = self.spell_heights(s, f);
        // what flies or rolls needs its row's columns, an area none
        let known = !f.absent || !matches!(s.motion, SpellMotion::Flight { .. } | SpellMotion::Airborne { .. } | SpellMotion::Volley { .. } | SpellMotion::Rolling { .. } | SpellMotion::CaptureRoll { .. });
        let arrows: Vec<ArrowRow> = match (&s.motion, shape) {
            // PLANT (tests/export_extras.rs) arrows_unlisted: the first arrow alone.
            (SpellMotion::Volley { arrows, delay_ms, .. }, Some(SpellShape::Projectile { speed, .. })) => arrows[..if cfg!(clash_plant = "arrows_unlisted") { arrows.len().min(1) } else { arrows.len() }]
                .iter()
                .zip(each)
                .map(|(a, (z, vz))| ArrowRow {
                    x: i64::from(a.pos.x),
                    y: i64::from(a.pos.y),
                    aim_x: i64::from(a.aim.x),
                    aim_y: i64::from(a.aim.y),
                    ticks_left: self.ticks_of(*delay_ms) + i64::from(steps_to(c.projectile_step, a.pos, a.aim, speed * c.projectile_speed_to_subtiles_per_tick, a.frac, s.team)),
                    z: known.then_some(z),
                    vz: known.then_some(vz),
                })
                .collect(),
            _ => Vec::new(),
        };
        // PLANT (tests/export_extras.rs) strikes_unread: what a strike leaves to come is not read.
        let hits_left = match (&s.motion, shape) {
            _ if cfg!(clash_plant = "strikes_unread") => 0,
            (SpellMotion::Strikes { k, .. }, Some(SpellShape::Strikes(d))) => d.gaps_ms.len() as i64 - i64::from(*k),
            (SpellMotion::Scheduled { fired, .. }, Some(SpellShape::ScheduledArea { schedule, .. })) => schedule.len() as i64 - i64::from(fired.count_ones()),
            (SpellMotion::Volley { arrows, .. }, _) => arrows.len() as i64,
            _ => 0,
        };
        let (left_ticks, effect_ticks) = match &s.motion {
            SpellMotion::CaptureRoll { age, .. } => {
                let left = self.capture_left(s, *age);
                (left, if *age < crate::card::CAPTURE_DELAY_TICKS { i64::from(crate::card::CAPTURE_DELAY_TICKS - age) } else { left })
            }
            // an Evo Giant Snowball on its way: its flight, then its ball's clocks from the ball's first point
            SpellMotion::Flight { pos, aim, frac, .. } if matches!(shape, Some(SpellShape::CaptureRoll(_))) => {
                let speed = if let Some(SpellShape::CaptureRoll(d)) = shape { d.flight_speed * c.projectile_speed_to_subtiles_per_tick } else { 1 };
                let air = i64::from(steps_to(c.projectile_step, *pos, *aim, speed, *frac, s.team));
                (air + self.capture_left(s, 0), air + i64::from(crate::card::CAPTURE_DELAY_TICKS))
            }
            SpellMotion::Rolling { .. } | SpellMotion::Area { .. } => (t.left.map_or(0, i64::from), 1),
            // PLANT (tests/export_extras.rs) spell_effect_unread: an object's next effect is said for its end.
            _ if cfg!(clash_plant = "spell_effect_unread") => (t.left.map_or(0, i64::from), t.left.map_or(0, i64::from)),
            _ => (t.left.map_or(0, i64::from), t.effect.map_or(0, i64::from)),
        };
        // a life no battle lasts is no clock: the object goes with its unit (the freeze round a Hero Ice Wizard's cube)
        let left_ticks = if left_ticks * i64::from(self.dt()) < NO_LIFE_MS {
            left_ticks
        } else {
            // the unit it rides on
            let on = if let SpellMotion::Attached { parent, .. } = &s.motion { Some(*parent).filter(|p| self.ents.is_alive(*p)) } else { None };
            on.map_or(0, |p| self.life_ticks(p.index as usize))
        };
        let (buff_row, buff_ms) = self.buff_said(hit.and_then(|h| h.buff.or(h.buff2)));
        Some(SpellExtras {
            uid: i64::from(s.uid),
            owner_uid: if let SpellMotion::Attached { parent, .. } = &s.motion { self.uid_or_none(Some(*parent)) } else { -1 },
            left_ticks,
            effect_ticks,
            // PLANTS (tests/export_extras.rs) spell_radius_off: a tile more than it hits; roll_box_square: as deep as it is wide.
            radius: i64::from(radius + if cfg!(clash_plant = "spell_radius_off") { 18_000 } else { 0 }),
            half_w: i64::from(half_w),
            half_h: i64::from(if cfg!(clash_plant = "roll_box_square") { half_w } else { half_h }),
            damage: i64::from(damage),
            crown_damage: i64::from(crown),
            pulse: i64::from(s.pulse),
            hits_left,
            buff_row,
            buff_ms,
            arrows,
            z: known.then_some(z),
            vz: known.then_some(vz),
        })
    }

    /// Ms until `team`'s next empty hand slot fills (`refill_hands`); 0 when the next one fills at once.
    pub fn refill_ms(&self, team: Team) -> i32 {
        // PLANT (tests/export_extras.rs) refill_unread: the slot is said to fill at once.
        if cfg!(clash_plant = "refill_unread") {
            return 0;
        }
        self.players[team as usize].refill_ms.max(0)
    }

    /// The windows of `team`'s ability buttons, in button order (`button_verdict`).
    pub fn button_windows(&self, team: Team) -> Vec<ButtonWindow> {
        let dt = self.dt();
        let n = |ms: i32| (ms / dt).max(0) as u32;
        let p = &self.players[team as usize];
        (0..p.heroes.len() + p.champions.len())
            .filter_map(|k| {
                let (_, form) = self.button_form(team, k)?;
                let Some(u) = self.newest_hero(team, form).map(|h| self.hero_units[h]) else { return Some(ButtonWindow::default()) };
                let born = self.ents.spawn_tick[u.id.index as usize];
                let press = self.cfg.calib.flag_press_window;
                let (mut from, mut until) = (u.recharge_at, 0u32);
                match self.effect_of(form) {
                    _ if u.spent => {}
                    Some(AbilityEffect::Warp(w)) => {
                        let marked = self.warps.marks.iter().find(|m| m.hero == u.id).and_then(|m| m.wait_until).unwrap_or(0);
                        from = from.max(born + n(w.available_after_ms)).max(marked);
                    }
                    Some(AbilityEffect::TombMonster(t)) => {
                        if let Some(g) = self.warps.tombs.iter().find(|r| r.monster == u.id).and_then(|r| r.tomb_gone) {
                            until = g + n(t.window_ms + if press == FlagPressWindow::Client16402ThroughFadeWithTomb { t.fade_ms } else { 0 });
                        }
                    }
                    Some(AbilityEffect::FlagSpawns(f)) => {
                        let fade = matches!(press, FlagPressWindow::Client16402ThroughFade | FlagPressWindow::Client16402ThroughFadeWithTomb);
                        until = born + n(f.window_ms + if fade { f.fade_ms } else { 0 });
                    }
                    _ => {}
                }
                Some(ButtonWindow { opens_ticks: i64::from(from.saturating_sub(self.tick)), closes_ticks: i64::from(until.saturating_sub(self.tick)) })
            })
            .collect()
    }

    /// TIEBREAK_STATES, as the next tick runs (`tiebreak_frozen`, `tiebreak_drain`).
    pub fn tiebreak_state(&self) -> usize {
        let c = &self.cfg.calib;
        // PLANT (tests/export_extras.rs) tiebreak_unread: a level battle reads as any other.
        if !self.tiebreak_frozen() || cfg!(clash_plant = "tiebreak_unread") {
            return 0;
        }
        let start = (i64::from(c.regular_time_s) + i64::from(c.overtime_s)) * 1000 + TIEBREAK_DRAIN_START_MS;
        1 + usize::from(self.elapsed_ms(self.tick) >= start)
    }

    /// THE FRAME'S `areas` (AREA_KINDS). `card_id` and `becomes` are CardDb indices here; the binding maps them to its
    /// catalogue's ids and to unit types.
    pub fn area_extras(&self) -> Vec<AreaExtras> {
        let (cards, dt) = (&self.cfg.cards, self.dt());
        let n = |ms: i32| (ms / dt).max(0) as u32;
        let row = |kind: &str, owner: Option<EntityId>, team: Team, card: u16, at: Vec2, left: i64| AreaExtras {
            kind: area_kind(kind),
            owner_uid: self.uid_or_none(owner),
            team: team as i64,
            card_id: i64::from(card),
            x: i64::from(at.x),
            y: i64::from(at.y),
            aim_x: i64::from(at.x),
            aim_y: i64::from(at.y),
            left_ticks: left,
            becomes: -1,
            ..AreaExtras::default()
        };
        let comes = |r: AreaExtras, unit: u16, count: i64| AreaExtras { becomes: i64::from(unit), count, ..r };
        let aimed = |r: AreaExtras, aim: Vec2| AreaExtras { aim_x: i64::from(aim.x), aim_y: i64::from(aim.y), ..r };
        let mut out: Vec<AreaExtras> = self
            .reader_areas()
            .into_iter()
            .map(|a| AreaExtras {
                radius: a.radius.map_or(0, i64::from),
                half_w: a.half.map_or(0, |h| i64::from(h.0)),
                half_h: a.half.map_or(0, |h| i64::from(h.1)),
                ..row(a.kind, Some(a.owner), a.team, a.card, a.at, i64::from(a.left_ticks))
            })
            .collect();
        for (k, s) in self.spells.iter().enumerate().filter(|(_, s)| !spell::shown_to_readers(cards, s)) {
            let shape = spell::shape_of(cards.get(s.card)).and_then(|d| spell::shape_at(&d.shape, s.depth));
            if let (Some(SpellShape::HiddenSplit(h)), SpellMotion::Pulsing(p)) = (shape, &s.motion) {
                let left = self.spell_timing(k).and_then(|t| t.left).map_or(0, i64::from);
                out.push(AreaExtras { radius: i64::from(h.hit.radius), ..row("split", None, s.team, s.card, p.pos, left) });
            }
        }
        for r in &self.evo.poisons {
            let Some(d) = cards.get(r.card).evo.as_ref().and_then(|v| v.dart_poison) else { continue };
            for h in r.hits.iter().filter(|h| self.ticks_to(h.due) > 0) {
                out.push(AreaExtras { radius: i64::from(d.radius), ..row("poison", None, r.team, r.card, h.pos, self.ticks_to(h.due)) });
            }
        }
        for r in self.warps.tethers.iter().filter(|r| self.ents.is_alive(r.doctor)) {
            let Some(AbilityEffect::Tether(tt)) = self.effect_of(r.card) else { continue };
            let di = r.doctor.index as usize;
            let Some(far) = r.anchor.or_else(|| self.ents.is_alive(r.monster).then(|| self.ents.pos[r.monster.index as usize])) else { continue };
            let left = self.tether_left(r, tt).1;
            if left > 0 {
                out.push(AreaExtras { half_w: i64::from(tt.width), ..aimed(row("tether", Some(r.doctor), self.ents.team[di], self.ents.card[di], self.ents.pos[di], left), far) });
            }
        }
        for r in &self.warps.pulls {
            let Some(AbilityEffect::ArcPull(d)) = self.effect_of(r.card) else { continue };
            let left = self.ticks_to(self.pull_times(d, r.made).3);
            if left > 0 {
                out.push(AreaExtras { radius: i64::from(d.radius), ..row("pull", self.user_of(r.team, r.card), r.team, r.card, r.at, left) });
            }
        }
        for r in &self.warps.soul_runs {
            let Some(AbilityEffect::SoulSummon(sd)) = self.effect_of(r.card) else { continue };
            let (left, last) = souls_left(r, sd, dt);
            let at = if self.ents.is_alive(r.id) { self.ents.pos[r.id.index as usize] } else { r.at };
            out.push(comes(AreaExtras { radius: i64::from(sd.area_radius), ..row("souls", Some(r.id), r.team, r.card, at, self.ticks_to(last)) }, sd.unit, left));
        }
        for r in self.evo.rockets.iter().filter(|r| r.up && self.ents.is_alive(r.id)) {
            let i = r.id.index as usize;
            let left = match r.lands {
                Some(l) => self.ticks_to(l),
                None => self.ticks_of(ROCKET_DELAY_MS - r.timer_ms) + 1 + i64::from(self.rocket_flight(i, r.aim).1),
            };
            if left > 0 {
                let radius = i64::from(ROCKET_RADIUS * crate::fixed::SUBTILE_PER_MILLITILE);
                out.push(AreaExtras { radius, ..row("mark", Some(r.id), self.ents.team[i], self.ents.card[i], r.aim, left) });
            }
        }
        for b in &self.warps.blows {
            out.push(AreaExtras { card_id: -1, radius: i64::from(b.radius), ..row("blow", None, b.team, 0, b.pos, 1) });
        }
        for b in &self.throw_blows {
            let radius = cards.get(b.unit).spawn_area_effect.as_ref().and_then(|d| d.shape.hit()).map_or(0, |h| h.radius);
            out.push(AreaExtras { radius: i64::from(radius), ..row("blow", None, b.team, b.unit, b.at, self.ticks_to(b.due)) });
        }
        for r in self.throws.iter().filter(|r| r.appear_at != 0) {
            let Some(AbilityEffect::Throw { unit, speeds, .. }) = self.effect_of(r.card) else { continue };
            let hero = self.ents.is_alive(r.hero).then(|| self.ents.pos[r.hero.index as usize]);
            let at = if r.flying { r.pos } else { hero.unwrap_or(r.pos) };
            let aim = r.target.filter(|t| self.ents.is_alive(*t)).map_or(if r.flying { r.aim } else { at }, |t| self.ents.pos[t.index as usize]);
            let left = if r.flying { 0 } else { self.ticks_to(r.appear_at) } + self.throw_steps(r, speeds, at, aim);
            let (z, vz) = self.trooper_heights(r, speeds, at, aim);
            out.push(AreaExtras { z, vz, ..comes(aimed(row("throw", Some(r.hero), r.team, r.card, at, left), aim), *unit, 1) });
        }
        for r in &self.evo.furnaces {
            let Some(f) = cards.get(r.card).evo.as_ref().and_then(|v| v.furnace) else { continue };
            for (t, p) in &r.landings {
                let (z, vz) = self.spirit_heights(self.ticks_to(*t));
                out.push(AreaExtras { z, vz, ..comes(row("spirit", Some(r.id), r.team, r.card, *p, self.ticks_to(*t)), f.spirit, 1) });
            }
        }
        for r in self.evo.rage_ghosts.iter().filter(|r| r.ghost.is_none()) {
            let Some(rg) = cards.get(r.card).evo.as_ref().and_then(|v| v.rage_ghost) else { continue };
            let left = self.ticks_to(r.made + crate::card::RAGE_GHOST_APPEAR_TICKS);
            if left > 0 {
                out.push(comes(row("ghost", None, r.team, r.card, r.pos, left), rg.ghost.unit, 1));
            }
        }
        for r in &self.warps.ices {
            if let (IcePhase::Fired { at, cube, .. }, Some(d)) = (r.phase, self.ice_def(r.form)) {
                out.push(comes(row("cube", Some(r.hero), r.team, r.form, at, self.ticks_to(cube)), d.unit, 1));
            }
        }
        for r in self.warps.guards.iter().filter(|r| r.guard.is_none()) {
            let Some(AbilityEffect::Guard(g)) = self.effect_of(r.card) else { continue };
            let at = guard_point(r.team, r.from, if self.guard_birth_behind() { crate::card::GUARD_BIRTH_BEHIND } else { crate::card::GUARD_SPAWN_OFFSET });
            let left = self.ticks_to(r.made + n(g.spawn_delay_ms) + self.cfg.calib.made_clock_lag());
            if left > 0 {
                out.push(comes(row("guard", self.user_of(r.team, r.card), r.team, r.card, at, left), g.unit, 1));
            }
        }
        for r in self.warps.flags.iter().filter(|r| self.ents.is_alive(r.id)) {
            let (Some(AbilityEffect::FlagSpawns(f)), Some(t)) = (self.effect_of(r.form), r.trigger) else { continue };
            let i = r.id.index as usize;
            for s in f.spawns.iter().filter(|s| self.ticks_to(t + n(s.delay_ms)) > 0) {
                let p = self.scheduled_point(self.ents.team[i], self.ents.pos[i], crate::card::SpawnOffset::MirroredToWall { dx: s.dx, dy: s.dy }, false);
                out.push(comes(row("scheduled", Some(r.id), self.ents.team[i], r.form, p, self.ticks_to(t + n(s.delay_ms))), s.unit, 1));
            }
        }
        for p in &self.spawn_queue {
            let source = if p.source == NO_CARD { p.card } else { p.source };
            let r = row("queued", p.owner, p.team, source, p.pos, 1);
            out.push(if cards.get(p.card).kind == CardKind::Spell { r } else { comes(r, p.card, 1) });
        }
        // PLANTS (tests/export_extras.rs) area_shape_unread: no area says how far it reaches; area_owner_unread: nor whose it is.
        for r in out.iter_mut() {
            if cfg!(clash_plant = "area_shape_unread") {
                (r.radius, r.half_w, r.half_h) = (0, 0, 0);
            }
            if cfg!(clash_plant = "area_owner_unread") {
                (r.owner_uid, r.card_id) = (-1, 0);
            }
        }
        // PLANT (tests/export_extras.rs) area_unlisted: what is coming down is not listed.
        if cfg!(clash_plant = "area_unlisted") {
            out.retain(|r| r.becomes < 0);
        }
        out
    }

    /// The steps a Hero Balloon's throw takes from `at` to `aim` (`throw_pass`): its speed steps up as it moves.
    fn throw_steps(&self, r: &ThrowRun, speeds: &[i32], at: Vec2, aim: Vec2) -> i64 {
        let (mut p, mut frac) = (at, r.frac);
        let mult = self.cfg.calib.projectile_speed_to_subtiles_per_tick;
        for n in 1..=10_000u32 {
            let block = ((r.moves + n - 1) / THROW_SPEED_BLOCK_TICKS) as usize;
            let speed = speeds.get(block).or(speeds.last()).copied().unwrap_or(1) * mult;
            p = combat::projectile_advance(self.cfg.calib.projectile_step, p, aim, speed.max(1), &mut frac, r.team);
            if p == aim {
                return i64::from(n);
            }
        }
        10_000
    }
}

/// A Skeleton King's circle: the copies it still puts down, and the tick the last of them comes (`soul_pass`).
fn souls_left(r: &SoulRun, sd: &crate::card::SoulSummonDef, dt: i32) -> (i64, u32) {
    // a copy due at its area's end or later never comes
    let fits = if sd.every_ms > 0 { up(i64::from(sd.life_ms - sd.first_ms), i64::from(sd.every_ms)) as i32 } else { r.count };
    let end = r.count.min(fits);
    (i64::from((end - r.done).max(0)), r.made + ((sd.first_ms + (end - 1).max(0) * sd.every_ms) / dt).max(0) as u32)
}

/// The ticks a drain of `rate` hundredths a tick, `acc` carried, takes through `shield` and then `hp`: a tick's whole
/// hitpoints meet the shield first, and the tick that breaks it spares the hitpoints (combat.rs `resolve`).
fn drain_ticks(mut hp: i64, mut shield: i64, mut acc: i64, rate: i64) -> i64 {
    for n in 1..=1_000_000i64 {
        acc += rate;
        let whole = acc / 100;
        acc %= 100;
        if shield > 0 {
            shield = (shield - whole).max(0);
        } else {
            hp -= whole;
        }
        if hp <= 0 {
            return n;
        }
    }
    0
}

/// `v` / `d` rounded up; 0 for a `v` of 0 or below.
fn up(v: i64, d: i64) -> i64 {
    if v <= 0 {
        0
    } else {
        (v + d - 1) / d
    }
}
