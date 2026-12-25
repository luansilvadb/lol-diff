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
    /// The value, one less: a multiplier of 3 adds 2.
    Beyond(At, Name),
    /// A percentage the records hold in points, as a share: 25 is 0.25.
    Percent(At, Name),
    /// One divided by the value: "1 for every 30".
    Inverse(At, Name),
    /// One value divided by another: shots over seconds.
    Ratio(At, Name, Name),
    /// How many charges the ability holds.
    Charges(At),
    /// The flight time of a spell's missile.
    Flight(Name),
    /// How long the champion stands still to cast that key or spell of its own, as its record says.
    Cast(At),
    /// The first cast time and so many of the second: a key cast again and again.
    Casts(At, u8, At),
    /// How long the key is channeled.
    Channel(At),
    /// The cooldown the record of a spell holds: a passive's has no key to be read from.
    Wait(Name),
    /// So many times the value ("every 100", for the third time).
    Multiple(At, Name, u8),
    /// A count the tooltip writes in words ("every third attack").
    Said(u8),
    /// A number the champion's own files do not hold (a script's, a summon's own), in hundredths.
    /// No patch moves it: only where there is no name to point at.
    Hundredths(u8),
    /// How far the key, or a spell of the champion's, reaches, as its record says.
    Reach(At),
    /// How wide the key, or a spell of the champion's, is: the radius of ground, the width of a line.
    Width(At),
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
