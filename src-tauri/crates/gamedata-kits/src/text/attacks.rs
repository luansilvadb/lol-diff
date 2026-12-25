//! Whether an empowered attack's damage comes on top of the attack or in its place: the tooltip
//! says "bonus" or "additional" when it comes on top.

use gamedata::kit::{Hit, HitKind, Timing};
use lazy_regex::regex;

use super::tokens::Tooltip;

pub fn read(tooltip: &Tooltip, hits: &mut [Hit]) {
    for hit in hits {
        let empowered = matches!(hit.timing, Timing::NextAttack | Timing::PerAttack);
        if !empowered || matches!(hit.kind, HitKind::Heal | HitKind::Shield) {
            continue;
        }
        let marker = format!("@{}", hit.source);
        let sentence = tooltip.sentences.iter().find(|s| s.text.contains(&marker));
        let Some(sentence) = sentence else { continue };
        let text = sentence.text.to_lowercase();
        hit.replaces_attack = !regex!(r"\b(?:bonus|additional|extra|plus)\b").is_match(&text);
    }
}
