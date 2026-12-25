//! The stats gear gives, each in one unit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Only what is not zero is listed.
pub type Stats = BTreeMap<GearStat, f64>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GearStat {
    // Flat points.
    AttackDamage,
    AbilityPower,
    Health,
    Mana,
    Armor,
    MagicResist,
    /// 0.6 attack damage or 1 ability power per point, whichever the owner has more of from items.
    AdaptiveForce,
    Lethality,
    MagicPen,
    MoveSpeed,
    AttackRange,
    // Haste points: a cooldown is multiplied by 100 / (100 + haste).
    AbilityHaste,
    BasicHaste,
    UltimateHaste,
    ItemHaste,
    SummonerHaste,
    TrinketHaste,
    // Fractions.
    /// Bonus attack speed, which multiplies the champion's attack speed ratio.
    AttackSpeed,
    CritChance,
    /// Added to the multiplier of a critical strike.
    CritDamage,
    MoveSpeedPercent,
    ArmorPenPercent,
    MagicPenPercent,
    LifeSteal,
    Omnivamp,
    /// Heals from physical damage only.
    PhysicalVamp,
    HealShieldPower,
    /// Healing and shields received, from anyone.
    HealingReceived,
    Tenacity,
    SlowResist,
    /// Share of the base regeneration added.
    BaseHealthRegenPercent,
    BaseManaRegenPercent,
    // Rates.
    HealthPerSecond,
    ManaPerSecond,
    GoldPer10,
    // Only as factors of formulas and costs.
    /// The mana the owner has at that moment.
    CurrentMana,
    /// The mana the owner lacks at that moment.
    MissingMana,
    /// Share added to what abilities cost (1.0 doubles it).
    ManaCostPercent,
    /// Share faster that the cooldowns of basic abilities run, on top of haste.
    BasicCooldownRate,
}
