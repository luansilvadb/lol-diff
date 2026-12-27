//! The stats by the names the game's texts give them.

use gamedata::gear::GearStat;

/// The name, the stat, and whether the sheets keep it as a share. A name that begins another one
/// comes after it.
const STATS: [(&str, GearStat, bool); 16] = [
    ("ability power", GearStat::AbilityPower, false),
    ("attack damage", GearStat::AttackDamage, false),
    ("adaptive force", GearStat::AdaptiveForce, false),
    ("armor penetration", GearStat::ArmorPenPercent, true),
    ("magic penetration", GearStat::MagicPenPercent, true),
    ("armor", GearStat::Armor, false),
    ("magic resist", GearStat::MagicResist, false),
    ("max health", GearStat::Health, false),
    ("health", GearStat::Health, false),
    ("ability haste", GearStat::AbilityHaste, false),
    ("attack speed", GearStat::AttackSpeed, true),
    ("critical strike chance", GearStat::CritChance, true),
    ("omnivamp", GearStat::Omnivamp, true),
    ("life steal", GearStat::LifeSteal, true),
    ("lethality", GearStat::Lethality, false),
    ("tenacity", GearStat::Tenacity, true),
];

/// The stat `words` starts with. A percentage of a stat kept in points is a share of itself, which
/// is another thing and not read here.
pub fn stat(words: &str, percent: bool) -> Option<GearStat> {
    let words = words.trim_start().to_lowercase();
    if words.starts_with("move speed") {
        return Some(if percent { GearStat::MoveSpeedPercent } else { GearStat::MoveSpeed });
    }
    let (_, stat, share) = STATS.iter().find(|(name, ..)| words.starts_with(name))?;
    (*share || !percent).then_some(*stat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_name_wins_and_a_share_of_points_is_not_read() {
        assert_eq!(stat("Armor Penetration per hit", true), Some(GearStat::ArmorPenPercent));
        assert_eq!(stat("Armor and Magic Resist", false), Some(GearStat::Armor));
        assert_eq!(stat("Armor", true), None);
        assert_eq!(stat(" Move Speed", true), Some(GearStat::MoveSpeedPercent));
        assert_eq!(stat("charges", false), None);
    }
}
