//! What an item or rune has piled up over the match.

use gamedata::gear::{Effect as Does, GearStat, Growth};
use gamedata::kit::Formula;

use crate::counters;
use crate::stats::{How, Rule};

/// The stat rules `units` of `growth` give, and the levels gained once it is full.
pub(crate) fn grown<'a>(growth: &'a Growth, units: f64, rules: &mut Vec<Rule<'a>>) -> u8 {
    let units = growth.max.map_or(units, |max| units.min(max)).max(0.0);
    let mut levels = 0;
    for does in growth.per_unit.iter().filter(|_| units > 0.0) {
        rules.extend(rule(does, units));
    }
    if growth.max.is_some_and(|max| units >= max) {
        for does in &growth.at_max {
            if let Does::LevelUp { levels: more } = does {
                levels += more;
            }
            rules.extend(rule(does, 1.0));
        }
    }
    levels
}

fn rule(does: &Does, times: f64) -> Option<Rule<'_>> {
    let add = |to: GearStat, amount, cap| Some(Rule { to, how: How::Add { amount, rank: 1, times, cap } });
    match does {
        Does::Grant(grant) => add(grant.stat, &grant.amount, grant.cap.as_ref()),
        Does::Convert(convert) => add(convert.to, &convert.amount, None),
        Does::Boost(boost) => add(crate::words::lasting(boost.stat)?, &boost.amount as &Formula, None),
        _ => None,
    }
}

/// Units a rune has by this minute.
pub(crate) fn counted_units(growth: &Growth, minute: f64) -> f64 {
    let units = counters::rune_units(growth, minute);
    growth.max.map_or(units, |max| units.min(max))
}
