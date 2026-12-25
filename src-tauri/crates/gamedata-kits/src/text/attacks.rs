//! Whether an empowered attack's damage comes on top of the attack or in its place, and whether it
//! waits for the attack to land. Only a hit that holds the attack damage itself can stand for the
//! attack, unless the words say "instead".

use gamedata::kit::{Factor, Hit, HitKind, Scope, Stat, Timing, When};
use lazy_regex::regex;

use super::tokens::Tooltip;

fn holds_attack(hit: &Hit) -> bool {
    hit.formula.terms.iter().any(|t| {
        let own = matches!(t.factors.as_slice(), [Factor::Stat(s)]
            if s.stat == Stat::AttackDamage && s.scope == Scope::Total && !s.target);
        own && t.coef.iter().any(|c| *c >= 0.9)
    })
}

// The words that go with the number, not the whole sentence: "gains bonus range" is another thing.
fn around<'a>(tooltip: &'a Tooltip, source: &str) -> Option<(&'a str, String)> {
    let marker = format!("@{source}@");
    let sentence = tooltip.sentences.iter().find(|s| s.text.contains(&marker))?;
    let (before, after) = sentence.text.split_once(&marker)?;
    let before = before.rsplit([',', '.', ';']).next().unwrap_or_default();
    let after = after.split([',', '.', ';']).next().unwrap_or_default();
    Some((sentence.text.as_str(), format!("{before} {after}").to_lowercase()))
}

pub fn read(tooltip: &Tooltip, hits: &mut [Hit]) {
    let cannot = tooltip.rules.to_lowercase().contains("cannot critically");
    for hit in hits {
        // "When Lulu Attacks, Pix fires 3 bolts": somebody shoots beside the attack. Whether it does
        // so at each one may only be known later.
        let beside = regex!(r"(?i)\b(?:when|after)\b[^,.]*\battacks?,[^.]*\bfires?\b");
        hit.on_attack = around(tooltip, &hit.source).is_some_and(|(sentence, _)| beside.is_match(sentence));
        let empowered = matches!(hit.timing, Timing::NextAttack | Timing::PerAttack);
        if !empowered || matches!(hit.kind, HitKind::Heal | HitKind::Shield) {
            continue;
        }
        let Some((sentence, clause)) = around(tooltip, &hit.source) else { continue };
        let added = regex!(r"\b(?:bonus|additional|extra|plus)\b|\bon-?hit\b").is_match(&clause);
        let instead = regex!(r"(?i)\binstead\b").is_match(sentence);
        // What lands on others around takes no attack's place.
        hit.replaces_attack = hit.when != When::IfCondition && !added && (holds_attack(hit) || instead);
        // An attack can crit, however the ability dresses it up.
        hit.crit |= hit.replaces_attack && hit.kind == HitKind::Physical && !cannot;
    }
}
