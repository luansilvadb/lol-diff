//! Bonuses the ability gives the champion or an ally, for how long.

use gamedata::kit::{Boost, BoostStat, Formula, Scope, Stat, StatRef};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{clause_before, lower, markers, seconds_after};
use crate::formula::{self, algebra, Calculated, Context};

fn stats_named(after: &str) -> Vec<BoostStat> {
    let head = regex!(r"^\s*%?\s*(?:bonus |decaying |of bonus |total )*");
    let rest = &after[head.find(after).map_or(0, |m| m.end())..];
    let named = [
        ("move speed", BoostStat::MoveSpeed),
        ("movement speed", BoostStat::MoveSpeed),
        ("attack speed", BoostStat::AttackSpeed),
        ("armor and magic resist", BoostStat::Armor),
        ("armor", BoostStat::Armor),
        ("magic resist", BoostStat::MagicResist),
        ("attack damage", BoostStat::AttackDamage),
        ("ad", BoostStat::AttackDamage),
        ("ability power", BoostStat::AbilityPower),
        ("attack range", BoostStat::AttackRange),
        ("damage reduction", BoostStat::DamageReduction),
        ("reduced damage", BoostStat::DamageReduction),
        ("less damage", BoostStat::DamageReduction),
    ];
    let ends = |word: &str| rest.strip_prefix(word).is_some_and(|r| !r.starts_with(char::is_alphabetic));
    let Some((word, stat)) = named.into_iter().find(|(word, _)| ends(word)) else {
        return Vec::new();
    };
    if word.contains("and magic") {
        vec![stat, BoostStat::MagicResist]
    } else {
        vec![stat]
    }
}

/// The amount in the unit the stat takes.
fn amount(value: &Calculated, stat: BoostStat, percent: bool) -> (BoostStat, Formula) {
    let shown = value.formula.clone();
    match stat {
        BoostStat::MoveSpeed if !percent => (BoostStat::FlatMoveSpeed, shown),
        BoostStat::MoveSpeed | BoostStat::AttackSpeed | BoostStat::DamageReduction => {
            (stat, algebra::scale(shown, 0.01))
        }
        // "20% Attack Damage" is a share of what the champion has.
        BoostStat::AttackDamage if percent => {
            let own = StatRef { stat: Stat::AttackDamage, scope: Scope::Total, target: false };
            (stat, algebra::mul(shown, algebra::stat(own, vec![0.01])))
        }
        other => (other, shown),
    }
}

fn gives(sentence: &Sentence, at: usize) -> bool {
    let whole = lower(sentence, 0..at);
    let taking = regex!(r"\b(?:takes|taking|receives|receiving|reduces? (?:incoming )?damage (?:taken )?by)\b");
    let giving = regex!(r"\b(?:gains?|gaining|grants?|granting|gives?|giving|with|has|bonus)\b|\bgain\b");
    let losing = regex!(r"\b(?:loses?|losing|reduces their|shred|steals?)\b");
    let clause = clause_before(sentence, at);
    // A shield that softens what hits it.
    let blocking = regex!(r"\b(?:projectiles|missiles)\b[^.]*$").is_match(&whole);
    (giving.is_match(&whole) || taking.is_match(&whole) || blocking) && !losing.is_match(&clause)
}

pub fn read(ctx: &Context, tooltip: &Tooltip) -> Vec<Boost> {
    let mut boosts: Vec<Boost> = Vec::new();
    let mut last = None;
    for sentence in tooltip.sentences.iter().filter(|s| !s.upgraded) {
        let whole = lower(sentence, 0..sentence.text.len());
        let own = regex!(r"\b(?:himself|herself|themselves|themself|itself)\b").is_match(&whole);
        let others = regex!(r"\b(?:ally|allies|allied|grants? the target|grants? them)\b").is_match(&whole);
        let ally = others && !own;
        let timed = seconds_after(ctx, sentence, "for|over|lasts|lasting", 0).map(|(_, s)| s);
        let lasting = timed.or_else(|| whole.contains("same duration").then(|| last.clone()).flatten());
        last = lasting.clone().or(last);
        for marker in markers(sentence) {
            let after = lower(sentence, marker.range.end..sentence.text.len());
            let reduced = regex!(r"\breduces? (?:incoming )?damage (?:taken )?by\s*$")
                .is_match(&clause_before(sentence, marker.range.start));
            let named = if reduced { vec![BoostStat::DamageReduction] } else { stats_named(&after) };
            if named.is_empty() || !gives(sentence, marker.range.start) {
                continue;
            }
            let Ok(value) = formula::shown(ctx, marker.name) else {
                continue;
            };
            let percent = value.percent || after.trim_start().starts_with('%');
            for stat in named {
                let (stat, amount) = amount(&value, stat, percent);
                let boost = Boost { stat, amount, duration: lasting.clone(), ally, conditional: false };
                if !boost.amount.terms.is_empty()
                    && !boosts.iter().any(|b| b.stat == boost.stat && b.amount == boost.amount)
                {
                    boosts.push(boost);
                }
            }
        }
    }
    boosts
}
