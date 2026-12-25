//! The words a tooltip marks as crowd control, and whether they apply one or only mention it.

use std::ops::Range;

use gamedata::kit::ControlKind;
use lazy_regex::regex;

use super::tokens::Sentence;
use super::words::{clause_before, lower};

/// `word` is the marked text with a little of what follows, lowercase.
pub fn kind(word: &str) -> Option<ControlKind> {
    use ControlKind::*;
    if word.starts_with("knock") {
        let back = regex!(r"^knock\w*\s+(?:\w+\s+){0,2}?(?:back|away|aside)\b").is_match(word);
        return Some(if back { KnockBack } else { KnockUp });
    }
    let kinds = [
        ("airborne", KnockUp),
        ("stun", Stun),
        ("root", Root),
        ("snar", Root),
        ("slow", Slow),
        ("silenc", Silence),
        ("suppress", Suppress),
        ("charm", Charm),
        ("fear", Fear),
        ("flee", Fear),
        ("terrif", Fear),
        ("taunt", Taunt),
        ("asleep", Sleep),
        ("sleep", Sleep),
        ("drows", Drowsy),
        ("ground", Ground),
        ("blind", Blind),
        ("polymorph", Polymorph),
        ("disarm", Disarm),
        ("berserk", Berserk),
        ("pull", Pull),
        ("drag", Pull),
        ("push", KnockBack),
    ];
    kinds.iter().find(|(start, _)| word.starts_with(start)).map(|(_, kind)| *kind)
}

/// "Slowed enemies take more", "if the target is Stunned", "removes slows": mentions, not uses.
pub fn mention(sentence: &Sentence, span: &Range<usize>) -> bool {
    // "Magic Resist" is a stat, not a unit resisting what follows.
    let before = clause_before(sentence, span.start).replace("magic resist", "");
    let after = lower(sentence, span.end..sentence.text.len());
    let word = lower(sentence, span.clone());
    let whole = lower(sentence, 0..sentence.text.len());
    let adjective = word.ends_with("ed")
        && regex!(r"^\s*(?:or \w+ )?(?:enemy|enemies|target|targets|champions?|units?|victims?)\b").is_match(&after);
    let subject_to =
        regex!(r"\b(?:against|already|cannot be|immune to|immunity to|ignor(?:es?|ing)|removes?|cleanses?|resists?|while|near)\b[^,]*$")
            .is_match(&before);
    let opening = regex!(r"^\s*(?:if|when|whenever|attacks against)\b").is_match(&whole)
        && whole.find(',').is_some_and(|comma| span.start < comma);
    let resist = regex!(r"^\s*(?:resist|resistance|immunity)\b").is_match(&after);
    // "Slowed by Frost Shot" points at another ability's control.
    let original = sentence.text.get(span.end..).unwrap_or_default();
    let elsewhere = regex!(r"^\s*by [A-Z][a-z]+(?: [A-Z][a-z]+)+").is_match(original);
    let self_inflicted = regex!(r"^\s*afterwards,? [^,.]*\bis\s*$").is_match(&lower(sentence, 0..span.start));
    adjective || subject_to || opening || resist || elsewhere || self_inflicted
}
