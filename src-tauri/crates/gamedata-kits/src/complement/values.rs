//! What a piece names. Names of the game's records, never numbers of their own, except counts the
//! tooltip writes in words.

use gamedata::kit::BoostStat;

/// Where a name is looked up: "P", "Q", "W", "E", "R" for a key's own ability, else a spell.
pub type At = &'static str;
/// A data value or formula, as a tooltip would name it ("Damage*100").
pub type Name = &'static str;

#[derive(Clone, Copy, Debug)]
pub enum Num {
    /// A data value or formula of the records.
    Of(At, Name),
    /// The same, one past: "4 stacks, then the next attack" is every 5th.
    Past(At, Name),
    /// What the value leaves of one: a reduction of 0.25 leaves 0.75.
    Rest(At, Name),
    /// One divided by the value: "1 for every 30".
    Inverse(At, Name),
    /// One value divided by another: shots over seconds.
    Ratio(At, Name, Name),
    /// How many charges the ability holds.
    Charges(At),
    /// The flight time of a spell's missile.
    Flight(Name),
    /// A count the tooltip writes in words ("every third attack").
    Said(u8),
}

/// A hit the automatic reading put on an ability, by the name of its value.
#[derive(Clone, Copy, Debug)]
pub struct Take(pub At, pub Name);

/// A bonus read from a value, shown in percent for speeds, reductions and shares, `less` what the
/// champion already has of it.
#[derive(Clone, Copy, Debug)]
pub struct Gain {
    pub at: At,
    pub stat: BoostStat,
    pub value: Name,
    pub less: Option<Name>,
}
