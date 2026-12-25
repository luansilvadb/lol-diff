//! What items, runes, stat shards and summoner spells do in numbers, read from the game's own
//! files by `gamedata-gear`, so a fight can be run without reading any text. Fractions are 0..1
//! (0.25 is 25%), times are seconds, distances are game units.
//!
//! It reuses the kits' `Formula`, `Hit`, `Control`, `Boost` and `State`. Where a formula needs
//! something `kit::Stat` cannot name it uses `Factor::Stacks`: the name of a `GearStat` variant is
//! that stat of the owner, any other name is a count the fight keeps.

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
pub use piece::Piece;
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
