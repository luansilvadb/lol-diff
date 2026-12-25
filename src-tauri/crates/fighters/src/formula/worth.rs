use combat::{Formula, Scope, Stat, Stats, Term};

/// Share of its health a fighter lacks when nobody says when in the fight it is.
const LACKING: f64 = 0.4;

/// What an amount comes to for `own` stats against a `target`, before resistances. A rough size
/// in the middle of a fight, for comparing; the simulator works out its own.
pub fn worth(amount: &Formula, own: &Stats, target: &Stats) -> f64 {
    let read = |(stat, scope, theirs): (Stat, Scope, bool)| value(if theirs { target } else { own }, stat, scope);
    let term = |t: &Term| t.coef * read((t.stat, t.scope, t.target)) * t.times.map_or(1.0, read);
    let sum = amount.flat + amount.terms.iter().map(term).sum::<f64>();
    sum.max(amount.floor.unwrap_or(f64::MIN)).min(amount.ceiling.unwrap_or(f64::MAX))
}

fn value(of: &Stats, stat: Stat, scope: Scope) -> f64 {
    let split = |base: f64, total: f64| match scope {
        Scope::Total => total,
        Scope::Base => base,
        Scope::Bonus => total - base,
    };
    match stat {
        Stat::AttackDamage => split(of.base_attack_damage, of.base_attack_damage + of.bonus_attack_damage),
        Stat::AbilityPower => of.ability_power,
        Stat::Health => split(of.base_health, of.health),
        Stat::CurrentHealth => of.health * (1.0 - LACKING),
        Stat::MissingHealth => of.health * LACKING,
        Stat::Armor => split(of.base_armor, of.armor),
        Stat::MagicResist => split(of.base_magic_resist, of.magic_resist),
        Stat::Mana => split(of.base_mana, of.mana),
        Stat::MoveSpeed => split(of.base_move_speed, of.move_speed),
        Stat::CritChance => of.crit_chance,
        Stat::CritDamage => of.crit_damage,
        Stat::CurrentHealthFraction => 1.0 - LACKING,
        Stat::MissingHealthFraction => LACKING,
        Stat::AttackSpeed if scope == Scope::Bonus => of.bonus_attack_speed,
        Stat::AttackSpeed => of.attack_speed,
        Stat::Lethality => of.lethality,
        Stat::AttackRange => of.attack_range,
        Stat::LifeSteal => of.life_steal,
        Stat::CooldownMultiplier => 100.0 / (100.0 + of.ability_haste.max(0.0)),
        Stat::DamageDealt => 0.0,
    }
}
