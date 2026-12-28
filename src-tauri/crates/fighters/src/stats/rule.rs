//! Stats worked out from other stats: conversions, multipliers and figures that scale.

use combat::Stats;
use gamedata::gear::GearStat;
use gamedata::kit::{Factor, Formula, Scope};

use super::Bag;
use crate::context::Who;
use crate::formula::own;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule<'a> {
    pub to: GearStat,
    pub how: How<'a>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum How<'a> {
    /// Adds `amount`, `times` over, `cap` at most.
    Add { amount: &'a Formula, rank: u8, times: f64, cap: Option<&'a Formula> },
    /// Adds `amount` for each of the stacks a key farms.
    Farmed { amount: &'a Formula, rank: u8 },
    /// Adds a share of what the stat already is.
    Share { scope: Scope, share: f64 },
}

/// How a champion's critical strikes differ from everyone's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CritRule {
    pub chance: f64,
    pub damage: f64,
    /// What each whole point of chance (100%) past the first gives.
    pub excess_attack_damage: f64,
    pub excess_life_steal: f64,
    /// See `combat::Stats::even_crits`.
    pub even: bool,
}

impl Default for CritRule {
    fn default() -> Self {
        Self { chance: 1.0, damage: 1.0, excess_attack_damage: 0.0, excess_life_steal: 0.0, even: false }
    }
}

/// Attacks that never come faster than `cap` a second.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pace {
    pub cap: f64,
    /// What each whole point (100%) of bonus attack speed past it gives.
    pub excess_attack_damage: f64,
}

/// A formula over the stats as they stand while the fighter is being put together.
pub(super) fn value(who: &Who, stats: &Stats, bag: &Bag, formula: &Formula, rank: u8) -> f64 {
    let value = formula.value(rank, who.level, &|factor| match factor {
        // Nothing of the kind is known outside a fight.
        Factor::Stat(of) if of.target => 0.0,
        Factor::Stat(of) => own(stats, of),
        Factor::Stacks(name) if name == "BaseManaRegenPercent" => bag.get(GearStat::BaseManaRegenPercent),
        Factor::Stacks(name) if name == "HealShieldPower" => bag.get(GearStat::HealShieldPower),
        Factor::Stacks(name) => who.stacks.with(name, stats, bag.get(GearStat::BasicHaste)).unwrap_or(0.0),
        Factor::Part(_) => 1.0,
    });
    if value.is_finite() {
        value
    } else {
        0.0
    }
}
