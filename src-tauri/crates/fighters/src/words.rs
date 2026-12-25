//! The same stat under its names in the champion sheets, the gear sheets and the simulator.

use combat::{Bonus, BoostStat as Fight, DamageType, Filter};
use gamedata::gear::{DamageFilter, GearStat};
use gamedata::kit::{BoostStat, HitKind, Trigger};

use crate::context::Casts;

/// A champion's bonus during a fight.
pub(crate) fn boost(stat: BoostStat) -> Option<Fight> {
    use BoostStat as S;
    Some(match stat {
        S::AttackSpeed => Fight::AttackSpeed,
        S::MoveSpeed => Fight::MoveSpeed,
        S::FlatMoveSpeed => Fight::FlatMoveSpeed,
        S::Armor => Fight::Armor,
        S::MagicResist => Fight::MagicResist,
        S::DamageReduction => Fight::DamageReduction,
        S::AttackDamage => Fight::AttackDamage,
        S::AbilityPower => Fight::AbilityPower,
        S::AttackRange => Fight::AttackRange,
        S::Health => Fight::Health,
        S::CritChance => Fight::CritChance,
        S::CritDamage => Fight::CritDamage,
        S::ArmorPenPercent => Fight::ArmorPen,
        S::MagicPenPercent => Fight::MagicPen,
        S::Lethality => Fight::Lethality,
        S::MagicPen => Fight::MagicPenFlat,
        S::LifeSteal => Fight::LifeSteal,
        S::Omnivamp => Fight::Omnivamp,
        S::Tenacity => Fight::Tenacity,
        S::SlowResist => Fight::SlowResist,
        S::AbilityHaste => Fight::AbilityHaste,
        S::Damage => Fight::Damage,
        S::HealingReceived => Fight::HealingReceived,
        // Damage of one kind only, and points off each hit, have no word there.
        _ => return None,
    })
}

/// The same bonus as a stat the champion always has.
pub(crate) fn lasting(stat: BoostStat) -> Option<GearStat> {
    use BoostStat as S;
    Some(match stat {
        S::AttackSpeed => GearStat::AttackSpeed,
        S::MoveSpeed => GearStat::MoveSpeedPercent,
        S::FlatMoveSpeed => GearStat::MoveSpeed,
        S::Armor => GearStat::Armor,
        S::MagicResist => GearStat::MagicResist,
        S::AttackDamage => GearStat::AttackDamage,
        S::AbilityPower => GearStat::AbilityPower,
        S::AttackRange => GearStat::AttackRange,
        S::Health => GearStat::Health,
        S::CritChance => GearStat::CritChance,
        S::CritDamage => GearStat::CritDamage,
        S::ArmorPenPercent => GearStat::ArmorPenPercent,
        S::MagicPenPercent => GearStat::MagicPenPercent,
        S::Lethality => GearStat::Lethality,
        S::MagicPen => GearStat::MagicPen,
        S::LifeSteal => GearStat::LifeSteal,
        S::Omnivamp => GearStat::Omnivamp,
        S::Tenacity => GearStat::Tenacity,
        S::SlowResist => GearStat::SlowResist,
        S::AbilityHaste => GearStat::AbilityHaste,
        S::HealingReceived => GearStat::HealingReceived,
        _ => return None,
    })
}

/// An item's or rune's stat during a fight, and how many of its units one of the sheet's is.
pub(crate) fn grant(stat: GearStat, physical: bool) -> Option<(Fight, f64)> {
    use GearStat as G;
    let same = |stat| Some((stat, 1.0));
    match stat {
        G::AttackDamage => same(Fight::AttackDamage),
        G::AbilityPower => same(Fight::AbilityPower),
        G::AdaptiveForce if physical => Some((Fight::AttackDamage, crate::stats::ADAPTIVE_ATTACK_DAMAGE)),
        G::AdaptiveForce => same(Fight::AbilityPower),
        G::Health => same(Fight::Health),
        G::Armor => same(Fight::Armor),
        G::MagicResist => same(Fight::MagicResist),
        G::Lethality => same(Fight::Lethality),
        G::MagicPen => same(Fight::MagicPenFlat),
        G::MoveSpeed => same(Fight::FlatMoveSpeed),
        G::MoveSpeedPercent => same(Fight::MoveSpeed),
        G::AttackRange => same(Fight::AttackRange),
        G::AbilityHaste => same(Fight::AbilityHaste),
        // Cooldowns that run 30% faster are those of 30 more haste.
        G::BasicCooldownRate => Some((Fight::AbilityHaste, 100.0)),
        G::AttackSpeed => same(Fight::AttackSpeed),
        G::CritChance => same(Fight::CritChance),
        G::CritDamage => same(Fight::CritDamage),
        G::ArmorPenPercent => same(Fight::ArmorPen),
        G::MagicPenPercent => same(Fight::MagicPen),
        G::LifeSteal => same(Fight::LifeSteal),
        G::Omnivamp | G::PhysicalVamp => same(Fight::Omnivamp),
        G::HealShieldPower => same(Fight::HealShieldPower),
        G::HealingReceived => same(Fight::HealingReceived),
        G::Tenacity => same(Fight::Tenacity),
        G::SlowResist => same(Fight::SlowResist),
        _ => None,
    }
}

/// Adds a bonus to those a stack gives. False when a stack cannot give it.
pub(crate) fn stack(bonus: &mut Bonus, stat: Fight, amount: f64) -> bool {
    let field = match stat {
        Fight::AttackDamage => &mut bonus.attack_damage,
        Fight::AbilityPower => &mut bonus.ability_power,
        Fight::AttackSpeed => &mut bonus.attack_speed,
        Fight::MoveSpeed => &mut bonus.move_speed,
        Fight::Armor => &mut bonus.armor,
        Fight::MagicResist => &mut bonus.magic_resist,
        Fight::DamageReduction => &mut bonus.damage_reduction,
        Fight::Damage => &mut bonus.damage_share,
        Fight::Health => &mut bonus.health,
        Fight::FlatMoveSpeed => &mut bonus.flat_move_speed,
        Fight::Lethality => &mut bonus.lethality,
        Fight::ArmorPen => &mut bonus.armor_pen,
        Fight::MagicPen => &mut bonus.magic_pen,
        Fight::MagicPenFlat => &mut bonus.magic_pen_flat,
        Fight::CritChance => &mut bonus.crit_chance,
        Fight::CritDamage => &mut bonus.crit_damage,
        Fight::LifeSteal => &mut bonus.life_steal,
        Fight::Omnivamp => &mut bonus.omnivamp,
        Fight::AbilityHaste => &mut bonus.ability_haste,
        Fight::Tenacity => &mut bonus.tenacity,
        Fight::SlowResist => &mut bonus.slow_resist,
        Fight::HealShieldPower => &mut bonus.heal_shield_power,
        Fight::HealingReceived => &mut bonus.healing_received,
        Fight::AttackRange => return false,
    };
    *field += amount;
    true
}

pub(crate) fn damage(kind: HitKind) -> Option<DamageType> {
    match kind {
        HitKind::Physical => Some(DamageType::Physical),
        HitKind::Magic => Some(DamageType::Magic),
        HitKind::True => Some(DamageType::True),
        HitKind::Heal | HitKind::Shield => None,
    }
}

/// `None` for all damage.
pub(crate) fn filter(of: DamageFilter, casts: &Casts) -> Option<Filter> {
    Some(match of {
        DamageFilter::All => return None,
        DamageFilter::Physical => Filter::Physical,
        DamageFilter::Magic => Filter::Magic,
        DamageFilter::MagicAndTrue => Filter::MagicAndTrue,
        DamageFilter::Attacks => Filter::Attacks,
        DamageFilter::Abilities => Filter::Abilities,
        DamageFilter::Ultimate => Filter::Of(casts.of(gamedata::kit::Slot::R)),
        DamageFilter::Crits => Filter::Crits,
    })
}

/// Which events of the simulator the sheet's triggers are.
pub(crate) fn counted(casts: &Casts, triggers: &[Trigger]) -> combat::Counted {
    let mut out = combat::Counted::default();
    for trigger in triggers {
        match trigger {
            Trigger::Attack => out.attacks = true,
            Trigger::Cast(slot) | Trigger::Hit(slot) => out.abilities |= casts.of(*slot),
            Trigger::AnyCast => out.abilities |= casts.own(),
            Trigger::AbilityHit => out.abilities |= casts.damaging,
            Trigger::Takedown | Trigger::Attacked => {}
        }
    }
    out
}
