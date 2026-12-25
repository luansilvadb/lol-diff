//! What sets a lasting effect off, what it then deals and when an amplifier counts.

use super::{DamageType, Formula};

/// Which events count towards an effect: basic attacks, casts of the abilities in the mask
/// (bit `n` is `abilities[n]`), or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd)]
pub struct Counted {
    pub attacks: bool,
    pub abilities: u16,
}

impl Counted {
    pub const ATTACKS: Self = Self {
        attacks: true,
        abilities: 0,
    };
    pub const CASTS: Self = Self {
        attacks: false,
        abilities: u16::MAX,
    };
    pub const ANY: Self = Self {
        attacks: true,
        abilities: u16::MAX,
    };

    /// The casts of one ability.
    pub fn ability(index: usize) -> Self {
        Self {
            attacks: false,
            abilities: 1u16.checked_shl(index as u32).unwrap_or(0),
        }
    }
}

/// One instance of damage an effect deals.
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Strike {
    pub kind: DamageType,
    pub damage: Formula,
    /// Scales with critical strikes by the attack's average multiplier.
    pub crit: bool,
}

impl Strike {
    pub fn new(kind: DamageType, damage: Formula) -> Self {
        Self {
            kind,
            damage,
            crit: false,
        }
    }
}

/// When an `Amplify` counts. Each one ramps in over a short band instead of switching on.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Condition {
    Always,
    /// The target's share of health is below this.
    TargetBelow(f64),
    TargetAbove(f64),
    /// The target is farther than this many units.
    FartherThan(f64),
    /// The fight has lasted this many seconds.
    AfterSeconds(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Against {
    All,
    Attacks,
    /// Only the extra damage of critical strikes and the base hit they replace.
    Criticals,
}
