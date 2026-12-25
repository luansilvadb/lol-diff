//! A passive is never cast, so its damage needs a trigger: the attacks when the sentence gives it
//! to them, otherwise it is held back as conditional and said so.

use gamedata::kit::{Hit, HitKind, Timing, Unresolved, When};
use lazy_regex::regex;

use super::tokens::Tooltip;

fn on_attacks(tooltip: &Tooltip, source: &str) -> bool {
    let marker = format!("@{source}@");
    let sentence = tooltip.sentences.iter().find(|s| s.text.contains(&marker));
    let Some((before, _)) = sentence.and_then(|s| s.text.split_once(&marker)) else {
        return false;
    };
    regex!(r"(?i)\battacks?\b").is_match(before)
}

pub fn trigger(tooltip: &Tooltip, hits: &mut [Hit]) -> Vec<Unresolved> {
    let mut missing = Vec::new();
    for hit in hits {
        let damage = !matches!(hit.kind, HitKind::Heal | HitKind::Shield);
        if !damage || hit.when != When::Always || hit.timing != Timing::Instant {
            continue;
        }
        if on_attacks(tooltip, &hit.source) {
            hit.timing = Timing::PerAttack;
        } else {
            hit.when = When::IfCondition;
            let why = format!("nothing says when {} lands; held as conditional", hit.source);
            missing.push(Unresolved { what: "trigger".to_string(), why });
        }
    }
    missing
}
