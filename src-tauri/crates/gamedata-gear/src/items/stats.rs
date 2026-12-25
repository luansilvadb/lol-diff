//! The flat attributes of an item record.

use gamedata::gear::{GearStat, Stats};
use gamedata::kit::Unresolved;
use serde_json::Value as Json;

#[rustfmt::skip]
const FIELDS: [(&str, GearStat); 25] = [
    ("mFlatPhysicalDamageMod", GearStat::AttackDamage),
    ("mFlatMagicDamageMod", GearStat::AbilityPower),
    ("mFlatHPPoolMod", GearStat::Health),
    ("flatMPPoolMod", GearStat::Mana),
    ("mFlatArmorMod", GearStat::Armor),
    ("mFlatSpellBlockMod", GearStat::MagicResist),
    ("mPercentAttackSpeedMod", GearStat::AttackSpeed),
    ("mFlatCritChanceMod", GearStat::CritChance),
    ("mFlatCritDamageMod", GearStat::CritDamage),
    ("mPercentMovementSpeedMod", GearStat::MoveSpeedPercent),
    ("mFlatMovementSpeedMod", GearStat::MoveSpeed),
    ("mAbilityHasteMod", GearStat::AbilityHaste),
    ("PhysicalLethality", GearStat::Lethality),
    ("mPercentArmorPenetrationMod", GearStat::ArmorPenPercent),
    ("mFlatMagicPenetrationMod", GearStat::MagicPen),
    ("mPercentMagicPenetrationMod", GearStat::MagicPenPercent),
    ("mPercentLifeStealMod", GearStat::LifeSteal),
    ("PercentOmnivampMod", GearStat::Omnivamp),
    ("mPercentHealingAmountMod", GearStat::HealShieldPower),
    ("mPercentTenacityItemMod", GearStat::Tenacity),
    ("mPercentSlowResistMod", GearStat::SlowResist),
    ("mPercentBaseHPRegenMod", GearStat::BaseHealthRegenPercent),
    ("percentBaseMPRegenMod", GearStat::BaseManaRegenPercent),
    ("mFlatHPRegenMod", GearStat::HealthPerSecond),
    ("flatMPRegenMod", GearStat::ManaPerSecond),
];

// The record spells stats in several ways; these are the shapes a new one would take.
fn looks_like_a_stat(field: &str) -> bool {
    (field.ends_with("Mod") && field != "sellBackModifier") || field.ends_with("Lethality")
}

/// The attributes, with fractions in 0..1. A stat-like field nobody wrote down is listed.
pub fn read(node: &Json) -> (Stats, Vec<Unresolved>) {
    let mut stats = Stats::new();
    let mut unknown = Vec::new();
    for (field, value) in node.as_object().into_iter().flatten() {
        let Some(number) = value.as_f64() else { continue };
        match FIELDS.iter().find(|(name, _)| name == field) {
            Some((_, stat)) => {
                stats.insert(*stat, (number * 1e4).round() / 1e4);
            }
            None if looks_like_a_stat(field) && number != 0.0 => {
                let why = format!("an attribute field this reader does not know, {number}");
                unknown.push(Unresolved { what: field.clone(), why });
            }
            None => {}
        }
    }
    (stats, unknown)
}
