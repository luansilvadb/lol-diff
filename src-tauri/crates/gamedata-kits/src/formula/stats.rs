//! The game's stat numbers. The file says `mStat` (which one; left out for ability power) and
//! `mStatFormula` (total, base or bonus). Ids were read off the tooltips that use them; a new one
//! leaves its formula unresolved rather than guessed.

use gamedata::kit::{Formula, Scope, Stat, StatRef};
use serde_json::Value as Json;

use super::algebra;

/// The formula of one unit of the stat a part names; `{a8cb9c14}` marks the target's stat.
pub fn unit(node: &Json) -> Result<Formula, String> {
    let id = node.get("mStat").and_then(Json::as_u64).unwrap_or(0);
    let target = node.get("{a8cb9c14}").and_then(Json::as_bool).unwrap_or(false);
    let mut scope = match node.get("mStatFormula").and_then(Json::as_u64).unwrap_or(0) {
        0 => Scope::Total,
        1 => Scope::Base,
        2 => Scope::Bonus,
        other => return Err(format!("unknown stat formula {other}")),
    };
    let stat = match id {
        0 => Stat::AbilityPower,
        1 => Stat::Armor,
        2 => Stat::AttackDamage,
        4 => {
            // The game's charge times and speeds read this as the bonus even without saying so.
            scope = Scope::Bonus;
            Stat::AttackSpeed
        }
        6 => Stat::MagicResist,
        7 => Stat::MoveSpeed,
        8 => Stat::CritChance,
        9 => Stat::CritDamage,
        // Negative cooldown reduction: what haste takes off, as a number below zero.
        10 => {
            return Ok(algebra::add(algebra::stat(owner(Stat::CooldownMultiplier), vec![1.0]), algebra::constant(-1.0)))
        }
        12 => Stat::Health,
        13 => Stat::CurrentHealth,
        14 => Stat::CurrentHealthFraction,
        15 => Stat::MissingHealth,
        16 => Stat::MissingHealthFraction,
        18 => Stat::LifeSteal,
        29 => Stat::Lethality,
        31 => Stat::AttackRange,
        other => return Err(format!("unknown stat {other}")),
    };
    Ok(algebra::stat(StatRef { stat, scope, target }, vec![1.0]))
}

pub fn owner(stat: Stat) -> StatRef {
    StatRef { stat, scope: Scope::Total, target: false }
}
