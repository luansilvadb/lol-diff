use gamedata::kit::{Factor, Formula, Scope, Stat, StatRef};

/// Whether the simulator has to read it during the fight: it changes, or it is someone else's.
pub(super) fn moves(of: &StatRef) -> bool {
    use Stat::*;
    let changes = matches!(
        of.stat,
        AbilityPower
            | AttackDamage
            | CurrentHealth
            | MissingHealth
            | CurrentHealthFraction
            | MissingHealthFraction
            | DamageDealt
    );
    of.target || changes
}

/// Whether it goes with the health someone has left.
pub(super) fn follows_health(of: &StatRef) -> bool {
    use Stat::*;
    matches!(of.stat, CurrentHealth | MissingHealth | CurrentHealthFraction | MissingHealthFraction)
}

/// Whether any of it does, of the fighter's own.
pub(crate) fn goes_with_health(formula: &Formula) -> bool {
    let factors = formula.terms.iter().flat_map(|term| &term.factors);
    factors.into_iter().any(|factor| match factor {
        Factor::Stat(of) => !of.target && follows_health(of),
        Factor::Part(part) => goes_with_health(part),
        Factor::Stacks(_) => false,
    })
}

pub(super) fn stat(of: Stat) -> combat::Stat {
    use combat::Stat as To;
    match of {
        Stat::AbilityPower => To::AbilityPower,
        Stat::AttackDamage => To::AttackDamage,
        Stat::Armor => To::Armor,
        Stat::MagicResist => To::MagicResist,
        Stat::Health => To::Health,
        Stat::CurrentHealth => To::CurrentHealth,
        Stat::MissingHealth => To::MissingHealth,
        Stat::CurrentHealthFraction => To::CurrentHealthFraction,
        Stat::MissingHealthFraction => To::MissingHealthFraction,
        Stat::Mana => To::Mana,
        Stat::AttackSpeed => To::AttackSpeed,
        Stat::MoveSpeed => To::MoveSpeed,
        Stat::CritChance => To::CritChance,
        Stat::CritDamage => To::CritDamage,
        Stat::Lethality => To::Lethality,
        Stat::AttackRange => To::AttackRange,
        Stat::LifeSteal => To::LifeSteal,
        Stat::CooldownMultiplier => To::CooldownMultiplier,
        Stat::DamageDealt => To::DamageDealt,
    }
}

pub(super) fn scope(of: Scope) -> combat::Scope {
    match of {
        Scope::Total => combat::Scope::Total,
        Scope::Base => combat::Scope::Base,
        Scope::Bonus => combat::Scope::Bonus,
    }
}
