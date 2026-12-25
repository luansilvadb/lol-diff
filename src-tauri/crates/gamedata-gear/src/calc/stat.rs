//! The game's stat numbers. A stat `kit::Stat` cannot name becomes a count with the name of the
//! `GearStat`.

use gamedata::kit::{Factor, Formula, Scope, Stat};
use serde_json::Value as Json;

use super::algebra;

fn scope(node: &Json) -> Scope {
    match node.get("mStatFormula").and_then(Json::as_u64) {
        Some(1) => Scope::Base,
        Some(2) => Scope::Bonus,
        _ => Scope::Total,
    }
}

/// The part's stat: `mStat` left out is ability power.
pub fn unit(node: &Json) -> Result<Formula, String> {
    let id = node.get("mStat").and_then(Json::as_u64).unwrap_or(0);
    // The hashed flag says the stat is the target's.
    let target = node.get("{a8cb9c14}").and_then(Json::as_bool).unwrap_or(false);
    let stat = match id {
        0 => Stat::AbilityPower,
        1 => Stat::Armor,
        2 => Stat::AttackDamage,
        4 => Stat::AttackSpeed,
        6 => Stat::MagicResist,
        7 => Stat::MoveSpeed,
        8 => Stat::CritChance,
        9 => Stat::CritDamage,
        10 => Stat::CooldownMultiplier,
        12 => Stat::Health,
        13 => Stat::CurrentHealth,
        14 => Stat::CurrentHealthFraction,
        15 => Stat::MissingHealth,
        16 => Stat::MissingHealthFraction,
        18 => Stat::LifeSteal,
        29 => Stat::Lethality,
        31 => Stat::AttackRange,
        34 => return Ok(algebra::factor(Factor::Stacks("HealShieldPower".to_string()))),
        other => return Err(format!("unknown stat {other}")),
    };
    Ok(algebra::stat(stat, scope(node), target))
}

pub fn mana(node: &Json) -> Formula {
    algebra::stat(Stat::Mana, scope(node), false)
}
