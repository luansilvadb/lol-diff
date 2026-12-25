//! What the tooltip announces and the sheet lacks: said out loud, never a silent zero.

use gamedata::kit::{Hit, HitKind, Unresolved};
use lazy_regex::regex;

use super::tokens::{Sentence, Tag, Tooltip};

fn says(tooltip: &Tooltip, tags: &[Tag], verbs: fn(&str) -> bool) -> bool {
    let named = |s: &Sentence| s.spans.iter().any(|span| tags.contains(&span.tag));
    tooltip.sentences.iter().any(|s| named(s) && verbs(&s.text.to_lowercase()))
}

fn deals(text: &str) -> bool {
    regex!(r"\b(?:deals?|dealing|take|takes|taking)\b").is_match(text) && !text.contains("reduc")
}

fn heals(text: &str) -> bool {
    regex!(r"\b(?:heals?|healing|restores?|restoring)\b").is_match(text)
}

fn shields(text: &str) -> bool {
    regex!(r"\b(?:gains?|gaining|grants?|granting|shields?|shielding)\b").is_match(text)
}

/// Things the tooltip does that the sheet's numbers cannot express by themselves.
fn mechanic(tooltip: &Tooltip) -> Option<&'static str> {
    let text = tooltip.sentences.iter().map(|s| s.text.to_lowercase()).collect::<Vec<_>>().join(" ");
    let found = |pattern: &lazy_regex::Regex| pattern.is_match(&text);
    let nth = regex!(
        r"\bevery (?:third|fourth|fifth|\d+(?:rd|th)|@[^@]+@(?:rd|th)) (?:consecutive )?(?:basic )?(?:attack|hit|shot|cast|ability)"
    );
    if found(nth) {
        return Some("something happens every Nth hit");
    }
    let several = regex!(
        r"\b(?:recast|cast) (?:this ability )?(?:up to )?(?:twice|thrice|(?:two|three|four|\d+|@[^@]+@) (?:additional |more )?times)\b"
    );
    if found(several) {
        return Some("one cast of the button is several");
    }
    if found(regex!(r"\b(?:stacks up to|stacking up to|per stack|for each stack)\b")) {
        return Some("it builds stacks");
    }
    None
}

pub fn read(tooltip: &Tooltip, hits: &[Hit]) -> Vec<Unresolved> {
    let has = |kinds: &[HitKind]| hits.iter().any(|h| kinds.contains(&h.kind));
    let mut found = Vec::new();
    let mut lacking = |what: &str, why: &str| found.push(Unresolved { what: what.to_string(), why: why.to_string() });
    let damage = [HitKind::Physical, HitKind::Magic, HitKind::True];
    if says(tooltip, &[Tag::Physical, Tag::Magic, Tag::True], deals) && !has(&damage) {
        lacking("damage", "the tooltip deals damage but no number was read");
    }
    if says(tooltip, &[Tag::Healing], heals) && !has(&[HitKind::Heal]) {
        lacking("healing", "the tooltip heals but no number was read");
    }
    if says(tooltip, &[Tag::Shield], shields) && !has(&[HitKind::Shield]) {
        lacking("shield", "the tooltip shields but no number was read");
    }
    if let Some(why) = mechanic(tooltip) {
        lacking("mechanic", why);
    }
    found
}
