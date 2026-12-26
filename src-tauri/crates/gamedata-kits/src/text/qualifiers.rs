//! What the words after a number make of it: a share of someone's health, of attack damage, of
//! ability power or of the damage dealt; or a bonus stat, which is no hit at all.

use gamedata::kit::{Formula, HitKind, Scope, Stat, StatRef};
use lazy_regex::regex;

use crate::formula::{algebra, Calculated};

/// A percentage shown before these words becomes that share of the stat.
fn share(value: Formula, stat: Stat, scope: Scope, target: bool) -> Formula {
    let unit = algebra::stat(StatRef { stat, scope, target }, vec![0.01]);
    algebra::mul(value, unit)
}

fn health(value: &Calculated, after: &str, kind: HitKind) -> Option<Option<Formula>> {
    let pattern = regex!(
        r"^\s*%?\s*(?:of\s+)?(?:(his|her|their|its|your|(?:the (?:\w+ )?)?(?:target's|enemy's)|that)\s+)?(?:of\s+)?(max|maximum|missing|current|bonus)?[\s-]*health\b"
    );
    let found = pattern.captures(after)?;
    let owner = found.get(1).map(|m| m.as_str());
    let which = found.get(2).map(|m| m.as_str());
    if owner.is_none() && which.is_none() {
        return None;
    }
    let damage = !matches!(kind, HitKind::Heal | HitKind::Shield);
    let percent = value.percent || after.trim_start().starts_with('%');
    // "Gains 200 max Health" is a bonus, not a share.
    if !percent && !damage {
        return Some(None);
    }
    let (stat, scope) = match which {
        Some("missing") => (Stat::MissingHealth, Scope::Total),
        Some("current") => (Stat::CurrentHealth, Scope::Total),
        Some("bonus") => (Stat::Health, Scope::Bonus),
        _ => (Stat::Health, Scope::Total),
    };
    let target = match owner {
        Some("his" | "her" | "your") => false,
        Some(other) if other == "that" || other.ends_with("target's") || other.ends_with("enemy's") => true,
        _ => damage,
    };
    Some(Some(share(value.formula.clone(), stat, scope, target)))
}

/// What a tagged number turns out to be.
pub enum Amount {
    Of(Formula),
    /// A bonus stat or a change to another number: no hit of its own.
    NotAHit,
    /// A percentage of something the sheet cannot name, which must never pass for a flat number.
    UnnamedShare,
}

impl From<Option<Formula>> for Amount {
    fn from(found: Option<Formula>) -> Self {
        found.map_or(Self::NotAHit, Self::Of)
    }
}

// A share of attack damage or of ability power, None when the number is no share of either.
fn power(value: &Calculated, after: &str, span: &str, shown: bool) -> Option<Amount> {
    let pattern = regex!(
        r"^\s*%?\s*(?:of\s+)?(?:(?:his|her|its|their|your)\s+)?(?:(bonus|total|base|ally)\s+)?(ad|attack damage|ap|ability power)\b"
    );
    let found = pattern.captures(after)?;
    let part = found.get(1).map(|m| m.as_str());
    if !shown && part != Some("ally") {
        return None;
    }
    // "110% AD physical damage" hits; "gains 20% Attack Damage" does not.
    if !span.contains("damage ") && !span.ends_with("damage") {
        return Some(Amount::NotAHit);
    }
    let scope = match part {
        Some("bonus") => Scope::Bonus,
        Some("base") => Scope::Base,
        _ => Scope::Total,
    };
    let ap = matches!(found.get(2).map(|m| m.as_str()), Some("ap" | "ability power"));
    let stat = if ap { Stat::AbilityPower } else { Stat::AttackDamage };
    Some(Amount::Of(share(value.formula.clone(), stat, scope, false)))
}

/// `after` is the lowercase text after the marker, `span` the whole tagged text.
pub fn amount(value: &Calculated, after: &str, span: &str, kind: HitKind) -> Amount {
    if let Some(of_health) = health(value, after, kind) {
        return of_health.into();
    }
    if regex!(r"^\s*%\s*(?:less|reduced|increased|more|bonus damage|damage reduction)\b").is_match(after) {
        return Amount::NotAHit;
    }
    // "Critically strikes for 160% damage" is 160% of attack damage.
    let damage = !matches!(kind, HitKind::Heal | HitKind::Shield);
    let shown = value.percent || after.trim_start().starts_with('%');
    if damage && shown && regex!(r"^\s*%?\s*damage\b").is_match(after) {
        return Amount::Of(share(value.formula.clone(), Stat::AttackDamage, Scope::Total, false));
    }
    if let Some(of_power) = power(value, after, span, shown) {
        return of_power;
    }
    let dealt = regex!(
        r"^\s*%?\s*(?:of\s+)?(?:the\s+)?(?:(?:physical |magic |post-mitigation )?damage (?:dealt|done|(?:he|she|they|it) deals?|(?:dealt )?as\b)|damage dealt)"
    );
    if dealt.is_match(after) {
        return Amount::Of(share(value.formula.clone(), Stat::DamageDealt, Scope::Total, false));
    }
    let bonus = regex!(
        r"^\s*%?\s*(?:bonus\s+)?(?:attack damage\b|ability power\b|armor\b|magic resist|life steal\b|lifesteal\b|omnivamp\b|critical strike|lethality\b|tenacity\b|attack range\b|move speed\b|movement speed\b|attack speed\b|mana\b|energy\b|gold\b)"
    );
    if bonus.is_match(after) {
        Amount::NotAHit
    } else if shown {
        Amount::UnnamedShare
    } else {
        Amount::Of(value.formula.clone())
    }
}
