//! A share of one of the owner's own stats, as an amount the simulator can follow.

use combat::{BoostStat, Term};
use gamedata::gear::GearStat;
use gamedata::kit::Scope;

/// The stat it raises and by how much; `None` for a stat that cannot be read during a fight.
pub(crate) fn share_of(stat: GearStat, scope: Scope, share: f64) -> Option<(BoostStat, combat::Formula)> {
    use combat::Stat;
    let (raises, reads) = match stat {
        GearStat::AttackDamage => (BoostStat::AttackDamage, Stat::AttackDamage),
        GearStat::AbilityPower => (BoostStat::AbilityPower, Stat::AbilityPower),
        GearStat::Armor => (BoostStat::Armor, Stat::Armor),
        GearStat::MagicResist => (BoostStat::MagicResist, Stat::MagicResist),
        GearStat::Health => (BoostStat::Health, Stat::Health),
        GearStat::MoveSpeed => (BoostStat::FlatMoveSpeed, Stat::MoveSpeed),
        _ => return None,
    };
    let term = Term { coef: share, stat: reads, scope: super::stat::scope(scope), target: false, times: None };
    Some((raises, combat::Formula { terms: vec![term], ..Default::default() }))
}
