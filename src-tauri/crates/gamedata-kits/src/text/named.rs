//! Which stat a number is about, from the words after it ("40% Attack Speed") or before it
//! ("increasing his maximum Health by 300"), and the amount in the unit that stat takes.

use gamedata::kit::{BoostStat, Formula, Scope, Stat, StatRef};
use lazy_regex::regex;

use crate::formula::{algebra, Calculated};

// Longer names first: "armor penetration" is not armor.
const NAMED: [(&str, BoostStat); 26] = [
    ("armor penetration", BoostStat::ArmorPenPercent),
    ("magic penetration", BoostStat::MagicPenPercent),
    ("lethality", BoostStat::Lethality),
    ("armor and magic resistance", BoostStat::Armor),
    ("armor and magic resist", BoostStat::Armor),
    ("armor", BoostStat::Armor),
    ("magic resistance", BoostStat::MagicResist),
    ("magic resist", BoostStat::MagicResist),
    ("move speed", BoostStat::MoveSpeed),
    ("movement speed", BoostStat::MoveSpeed),
    ("attack speed", BoostStat::AttackSpeed),
    ("attack damage", BoostStat::AttackDamage),
    ("ad", BoostStat::AttackDamage),
    ("ability power", BoostStat::AbilityPower),
    ("attack range", BoostStat::AttackRange),
    ("damage reduction", BoostStat::DamageReduction),
    ("reduced damage", BoostStat::DamageReduction),
    ("less damage", BoostStat::DamageReduction),
    ("life steal", BoostStat::LifeSteal),
    ("lifesteal", BoostStat::LifeSteal),
    ("omnivamp", BoostStat::Omnivamp),
    ("critical strike chance", BoostStat::CritChance),
    ("tenacity", BoostStat::Tenacity),
    ("slow resist", BoostStat::SlowResist),
    ("ability haste", BoostStat::AbilityHaste),
    ("health", BoostStat::Health),
];

fn stats(word: &str, stat: BoostStat) -> Vec<BoostStat> {
    if word.contains("and magic") {
        vec![stat, BoostStat::MagicResist]
    } else {
        vec![stat]
    }
}

// The stats named right after the number.
fn after(after: &str) -> Vec<BoostStat> {
    let head = regex!(r"^\s*%?\s*(?:bonus |decaying |of bonus |total |maximum |max )*");
    let rest = &after[head.find(after).map_or(0, |m| m.end())..];
    let ends = |word: &str| rest.strip_prefix(word).is_some_and(|r| !r.starts_with(char::is_alphabetic));
    let found = NAMED.into_iter().find(|(word, _)| ends(word));
    // Health is a bonus only when called one: most health written after a number is a heal or
    // what damage is measured in.
    let health = regex!(r"^\s*%?\s*(?:of )?(?:bonus|maximum|max) health\b").is_match(after)
        && !regex!(r"health (?:(?:\S+ )?(?:physical |magic |true )?damage|shield|every|per)\b").is_match(after);
    let found = found.filter(|(_, stat)| *stat != BoostStat::Health || health);
    found.map_or_else(Vec::new, |(word, stat)| stats(word, stat))
}

// The stats of "increasing his maximum Health by", `before` ending where the number starts.
fn before(before: &str) -> Vec<BoostStat> {
    let pattern = regex!(
        r"\b(?:increas\w+|gains?|gaining|grants?)\b[^.]{0,80}?\b(maximum health|max health|armor and magic resist(?:ance)?|armor|magic resist(?:ance)?|attack speed|move speed|movement speed|attack damage|ability power|attack range|armor penetration|magic penetration) by (?:an additional )?$"
    );
    let found = pattern.captures(before).and_then(|c| c.get(1)).map(|m| m.as_str());
    let Some(word) = found else { return Vec::new() };
    let short = word.trim_start_matches("maximum ").trim_start_matches("max ");
    NAMED.into_iter().find(|(name, _)| *name == short).map_or_else(Vec::new, |(name, stat)| stats(name, stat))
}

/// The stats a number is a bonus of. `before` and `after` are the words around it, `clause` the last
/// clause of `before`.
pub fn near(before: &str, after: &str, clause: &str) -> Vec<BoostStat> {
    let reduced = regex!(r"\breduc(?:es?|ing) (?:incoming )?damage (?:taken )?by\s*$").is_match(before);
    let mut found = if reduced { vec![BoostStat::DamageReduction] } else { self::after(after) };
    if found.is_empty() {
        found = self::before(before);
    }
    // Health is a bonus only when gained: not healed, not a ratio, not part of a damage.
    let gained = regex!(r"\b(?:gain\w*|grant\w*|giv\w+|increas\w+|consum\w+|with)\b").is_match(clause)
        && !regex!(
            r"\b(?:heal\w*|restor\w+|regain\w*|recover\w*|regenerat\w+|for every|for each|damage is increased)\b"
        )
        .is_match(clause);
    found.retain(|stat| *stat != BoostStat::Health || gained);
    found
}

// "30% Armor" is a share of what the champion has.
fn of_own(shown: Formula, stat: Stat, scope: Scope) -> Formula {
    let own = StatRef { stat, scope, target: false };
    algebra::mul(shown, algebra::stat(own, vec![0.01]))
}

/// The amount in the unit the stat takes; `bonus` when the words name the bonus part of a stat.
pub fn amount(value: &Calculated, stat: BoostStat, percent: bool, bonus: bool) -> (BoostStat, Formula) {
    use BoostStat::*;
    let shown = value.formula.clone();
    let scope = if bonus { Scope::Bonus } else { Scope::Total };
    let own = match stat {
        AttackDamage => Some(Stat::AttackDamage),
        AbilityPower => Some(Stat::AbilityPower),
        Armor => Some(Stat::Armor),
        MagicResist => Some(Stat::MagicResist),
        Health => Some(Stat::Health),
        _ => None,
    };
    match stat {
        MoveSpeed if !percent => (FlatMoveSpeed, shown),
        MagicPenPercent if !percent => (MagicPen, shown),
        MoveSpeed | AttackSpeed | DamageReduction | LifeSteal | Omnivamp | CritChance | CritDamage
        | ArmorPenPercent | MagicPenPercent | Tenacity | SlowResist | Damage => (stat, algebra::scale(shown, 0.01)),
        _ => match own {
            Some(own) if percent => (stat, of_own(shown, own, scope)),
            _ => (stat, shown),
        },
    }
}
