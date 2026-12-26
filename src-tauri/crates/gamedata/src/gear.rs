//! What items, runes, stat shards and summoner spells do in numbers, read from the game's own
//! files by `gamedata-gear`, so a fight can be run without reading any text. Fractions are 0..1
//! (0.25 is 25%), times are seconds, distances are game units.
//!
//! It reuses the kits' `Formula`, `Hit`, `Control`, `Boost` and `State`. Where a formula needs
//! something `kit::Stat` cannot name it uses `Factor::Stacks`: the name of a `GearStat` variant is
//! that stat of the owner (`Stat` itself names base, bonus and total), any other name is a count
//! that a growth, a `Store` or a `Gauge` of the same sheet fills.
//!
//! # What sets off what
//!
//! - A basic attack that lands is an attack and a hit: `Attack`, `NthAttack`, `AttackAfterCast`,
//!   `Energized`, `Hit` and `NthHit` pieces go off, and `CriticalStrike` ones too when it crits.
//!   `OpeningAttack` goes off on the first one of a fight only. On-hit damage travels with it.
//! - A champion's ability that damages is a hit: `AbilityHit`, `Hit` and `NthHit`, and
//!   `UltimateHit` for the ultimate. `Cast` and `UltimateCast` need no hit.
//! - Damage a piece deals (on-hit, burn, proc, reflected or around the owner, item active or
//!   summoner spell) is neither an attack nor an ability hit: it sets off no `Attack`, `Hit`,
//!   `NthHit` or `AbilityHit` piece, nor the piece that dealt it (Electrocute is the one that
//!   also counts item and summoner spell damage, once per cast). It does count, by its own kind,
//!   for `Damage`, `PhysicalDamage`, `MagicDamage` (magic or true), the `...Taken` triggers and
//!   `HealthDealt`: a magic on-hit or an aura sets off what magic damage sets off. (The game
//!   lets item actives set off a few ability effects too, which the sheets leave out.)
//! - `Takedown` is a kill or assist on a champion damaged in the last 3 s. `Kill` is any unit the
//!   owner kills, champions included; `UnitKill` only minions and monsters.
//! - `DamageDealtOrTaken` and other lasting effects start their duration over when set off
//!   again; only a `Stacking` adds up.
//! - What `Impair` or `Controlled` sets off and gives no seconds lasts as long as that control;
//!   under `Controlled`, seconds count from the control's end.
//! - A `Delayed` effect lands once; `Timing::Every` lands each interval, the first one after one.
//! - Effects of a piece apply in order, so a `Gauge` fills its count for the ones after it and an
//!   `Empty` spends it after they used it.
//! - What a hit or a damage taken sets up (`Mark`, `Expose`, `Mitigate`, `Crit`) covers that very
//!   instance too.
//! - A `Splash`, `Area` or `Allies` piece without a radius reaches what the game picks with no
//!   figure of its own (a cone, the nearest enemies): count those standing close to the target.
//! - `Splash` conditions speak of the piece's primary target. Where a sheet repeats damage on the
//!   target and also splashes it (Luden's Echo), each enemy splashed takes one repeat away.
//! - A `Restore` that is a share of the mana restores the same share of energy.
//! - `HealingReceived` covers shields, and `HealShieldPower` the owner's own heals too.
//! - The owner's part of an `OwnerAndAlly` or `Allies` piece is there with nobody else around. Where
//!   the game asks for an ally before anything happens, `Piece::with_ally` says so; `Support` and
//!   `AllyDamage` say as much by themselves.
//!
//! # What does not add up
//!
//! - Pieces of one sheet with the same name are one effect: they share its stacks. A cooldown
//!   holds together the pieces that carry it, those the same event sets off acting at once; a
//!   piece of that name without a cooldown is not held by it.
//! - Across items, a passive or active of one name works once per champion however many items
//!   carry it, and its copies share the cooldown: count the strongest. Different names add up.
//!   `ItemSheet::limits` is what stops most such pairs from being bought at all.
//! - Across owners, `Piece::shared` says what a unit gets of a piece it already has from someone
//!   else's copy: a part of a second heal or shield, nothing of a second aura or mark. It only
//!   starts the first one over; the stacks of a `Stacking` are one pile, whoever adds to it.
//!   Without it, what two owners do adds up.
//! - `Grievous` and slows do not add up: the strongest one applies.
//! - Percent penetration and percent reduction of different effects multiply.

mod effect;
mod effect_parts;
mod growth;
mod piece;
mod sheet;
mod stats;
mod trigger;

pub use effect::Effect;
pub use effect_parts::{
    Amplify, Convert, DamageFilter, Grant, Mitigate, Multiply, Ramp, RampBy, Refund, Refunded, Shred, Stacking,
};
pub use growth::{Growth, GrowthEvent, Source, Utility, UtilityKind};
pub use piece::{Piece, Shared};
pub use sheet::{Category, ItemSheet, Limit, RuneSheet, ShardSheet, SpellSheet};
pub use stats::{GearStat, Stats};
pub use trigger::{Condition, On, Trigger};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gear {
    /// The game's patch the files are from: "16.24".
    pub patch: String,
    pub items: Vec<ItemSheet>,
    pub runes: Vec<RuneSheet>,
    pub shards: Vec<ShardSheet>,
    pub spells: Vec<SpellSheet>,
}
