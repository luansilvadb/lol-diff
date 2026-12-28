//! Healing that lasts all fight and follows the damage behind it (`Rule::Heals`), and what a cast
//! keeps of the damage taken to give back.

use super::{Counted, Formula};

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Heals {
    /// Heals `share` of all the damage of the abilities, and of nothing else.
    Abilities { share: f64 },
    /// Heals `share` of the damage the stacks of `Effect::Stored` deal while held, as it was
    /// before resistances.
    Stacks { share: f64 },
    /// While what `applied` set off burns an enemy, for `seconds` each time, heals `each` a
    /// second for the first one and `further` of it for each other.
    Burning {
        applied: Counted,
        seconds: f64,
        each: Formula,
        further: f64,
    },
}

/// For `seconds` after the cast, `first` of the damage taken in the first `first_seconds` and
/// `share` of the rest is kept, `most` at most (0 for no limit); at the end `back` of what was kept
/// comes back as health. What the key itself costs over time is kept at the same shares, beside
/// `most`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct GivesBack {
    pub seconds: f64,
    pub first: f64,
    pub first_seconds: f64,
    pub share: f64,
    pub most: f64,
    pub back: f64,
}
