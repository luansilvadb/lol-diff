//! What sets a lasting effect off, what it then deals and when an amplifier counts.

use super::{DamageType, Formula, Tag};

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
    /// The holder has been fighting for this many seconds, from the first blow it gave or took.
    AfterSeconds(f64),
    /// The holder's share of health is below this.
    OwnerBelow(f64),
    OwnerAbove(f64),
    /// The target is closer than this many units.
    CloserThan(f64),
    /// The target is slowed or immobilized.
    TargetImpaired,
    /// No one of the target's team who still fights is within this many units of it.
    TargetAlone(f64),
    /// Two enemies or more are within this many units of the holder.
    Surrounded(f64),
    /// The holder's stacks are at their most.
    StacksFull,
    /// Someone else of the holder's team who still fights is within this many units. What it then
    /// gives to one ally goes to one of those.
    AllyWithin(f64),
    /// The target carries the tag, whoever put it.
    Tagged {
        tag: Tag,
    },
    /// Grows from `least` (0..1 of the whole) at `from` to all of it at `to`.
    Ramp {
        by: RampBy,
        from: f64,
        to: f64,
        least: f64,
    },
}

/// What a ramping condition reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum RampBy {
    /// Shares of maximum health.
    OwnerHealth,
    TargetHealth,
    /// The target's maximum health minus its base health.
    TargetBonusHealth,
    /// The target's maximum health minus the holder's.
    HealthDifference,
    Distance,
    CombatSeconds,
}

/// Which damage an `Effect::Empower` raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Filter {
    Physical,
    Magic,
    /// Magic and true damage.
    MagicAndTrue,
    Attacks,
    Abilities,
    /// The abilities in the mask: the ultimate alone, or the basic ones.
    Of(u16),
    /// Critical strikes.
    Crits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Against {
    All,
    Attacks,
    /// Only the extra damage of critical strikes and the base hit they replace.
    Criticals,
    Physical,
    Magic,
    MagicAndTrue,
    Abilities,
}
