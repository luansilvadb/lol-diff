//! Temporary changes of attributes that a use puts on allies or enemies.

use super::amount::Amount;
use crate::input::{Bonus, BoostStat, Shared, Tag};

/// What a modifier changes on whom it sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModStat {
    /// A stat of `Bonus`.
    Stat(BoostStat),
    ArmorCut,
    MagicCut,
    ArmorStrip,
    MagicStrip,
    ShieldBreak,
    /// Nothing by itself: others read whether it is there.
    Tag(Tag),
}

#[derive(Clone, Debug)]
pub(crate) struct Mod {
    pub stat: ModStat,
    pub value: Amount,
    pub seconds: f64,
    /// Lasts longer than any fight does: a part of it is there in that part of the fights, instead
    /// of all of it for that part of the time.
    pub whole: bool,
    /// -1 when an enemy's stat is taken away instead of given.
    pub sign: f64,
    /// The group that shares it, and who puts it.
    pub shared: Option<(Shared, usize)>,
    /// Added up with the others of its group instead of by itself.
    pub pooled: bool,
}

/// Adds `size` of `stat` to `bonus`. Attack range is not part of it: see the view.
pub(crate) fn apply(bonus: &mut Bonus, stat: BoostStat, size: f64) {
    let slot = match stat {
        BoostStat::AttackDamage => &mut bonus.attack_damage,
        BoostStat::AbilityPower => &mut bonus.ability_power,
        BoostStat::AttackSpeed => &mut bonus.attack_speed,
        BoostStat::MoveSpeed => &mut bonus.move_speed,
        BoostStat::Armor => &mut bonus.armor,
        BoostStat::MagicResist => &mut bonus.magic_resist,
        BoostStat::DamageReduction => &mut bonus.damage_reduction,
        BoostStat::Damage => &mut bonus.damage_share,
        BoostStat::AttackRange => return,
        BoostStat::Health => &mut bonus.health,
        BoostStat::FlatMoveSpeed => &mut bonus.flat_move_speed,
        BoostStat::Lethality => &mut bonus.lethality,
        BoostStat::ArmorPen => &mut bonus.armor_pen,
        BoostStat::MagicPen => &mut bonus.magic_pen,
        BoostStat::MagicPenFlat => &mut bonus.magic_pen_flat,
        BoostStat::CritChance => &mut bonus.crit_chance,
        BoostStat::CritDamage => &mut bonus.crit_damage,
        BoostStat::LifeSteal => &mut bonus.life_steal,
        BoostStat::Omnivamp => &mut bonus.omnivamp,
        BoostStat::AbilityHaste => &mut bonus.ability_haste,
        BoostStat::Tenacity => &mut bonus.tenacity,
        BoostStat::SlowResist => &mut bonus.slow_resist,
        BoostStat::HealShieldPower => &mut bonus.heal_shield_power,
        BoostStat::HealingReceived => &mut bonus.healing_received,
    };
    *slot += size;
}
