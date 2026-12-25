//! A sheet's damage with the stats of a champion in the middle of a match: far outside what an
//! ability deals, the reading is wrong.

use gamedata::kit::{Ability, Factor, Hit, HitKind, Mechanic, Scope, Stat, StatRef, Timing, When};

const LEVEL: u8 = 13;
const LEAST: f64 = 15.0;
const MOST: f64 = 3500.0;
/// Seconds a sustained ability is counted for here.
const HELD: f64 = 10.0;
/// Of whatever is counted.
const SOME: f64 = 3.0;

fn stat(found: &StatRef) -> f64 {
    let (total, base) = match found.stat {
        Stat::AbilityPower => (200.0, 0.0),
        Stat::AttackDamage => (200.0, 90.0),
        Stat::Armor => (100.0, 60.0),
        Stat::MagicResist => (70.0, 40.0),
        Stat::Health => (2200.0, 1400.0),
        Stat::CurrentHealth => (1320.0, 0.0),
        Stat::MissingHealth => (880.0, 0.0),
        Stat::CurrentHealthFraction => (0.6, 0.0),
        Stat::MissingHealthFraction => (0.4, 0.0),
        Stat::Mana => (1200.0, 700.0),
        Stat::AttackSpeed => return if found.scope == Scope::Bonus { 0.6 } else { 1.1 },
        Stat::MoveSpeed => (400.0, 340.0),
        Stat::CritChance => (0.25, 0.0),
        Stat::CritDamage => (2.0, 0.0),
        Stat::Lethality => (10.0, 0.0),
        Stat::AttackRange => (550.0, 550.0),
        Stat::LifeSteal => (0.0, 0.0),
        Stat::CooldownMultiplier => (0.85, 0.0),
        Stat::DamageDealt => (300.0, 0.0),
    };
    match found.scope {
        Scope::Total => total,
        Scope::Base => base,
        Scope::Bonus => total - base,
    }
}

/// How many of what a counter counts there are: a few, or all of it where that is less.
fn stacks(mechanics: &[Mechanic], name: &str) -> f64 {
    let most = mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Counter { name: of, max, .. } if of == name => *max,
        _ => None,
    });
    most.map_or(SOME, |most| f64::from(most).min(SOME))
}

/// What a hit adds up to over its whole course, at the ability's last rank.
fn worth(ability: &Ability, mechanics: &[Mechanic], hit: &Hit) -> f64 {
    let factor = |f: &Factor| match f {
        Factor::Stat(found) => stat(found),
        Factor::Stacks(name) => stacks(mechanics, name),
        Factor::Part(_) => SOME,
    };
    let once = hit.formula.value(ability.ranks, LEVEL, &factor) * hit.count;
    match &hit.timing {
        Timing::Every { interval, seconds: Some(seconds) } => {
            // The game writes 9999 for "as long as it is held".
            let lasting = seconds.value(ability.ranks, LEVEL, &factor).min(HELD);
            once * (lasting / interval.max(0.1)).max(1.0)
        }
        _ => once,
    }
}

pub fn check(ability: &Ability, mechanics: &[Mechanic]) -> Option<String> {
    let damage = |h: &&Hit| !matches!(h.kind, HitKind::Heal | HitKind::Shield) && h.when == When::Always;
    let hits: Vec<&Hit> = ability.hits.iter().filter(damage).collect();
    if hits.is_empty() {
        return None;
    }
    let total: f64 = hits.iter().map(|h| worth(ability, mechanics, h)).sum();
    (!(LEAST..=MOST).contains(&total)).then(|| format!("{total:.0} damage is implausible"))
}
