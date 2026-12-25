//! Who a sentence is about. A sheet is about a duel: what falls on enemies other than the one
//! fought, on minions, on the champion itself or on a unit it summons must not pass for the
//! champion's effect on its opponent.

use std::ops::Range;

use lazy_regex::regex;

use super::tokens::Sentence;
use super::words::lower;

/// The words at `span` are about enemies other than the one being fought.
pub fn bystanders(sentence: &Sentence, span: &Range<usize>) -> bool {
    let before = lower(sentence, 0..span.start);
    let after = lower(sentence, span.end..sentence.text.len());
    let opening = regex!(r"^\s*(?:all )?other(?: nearby| surrounding)? (?:enemies|units|targets)\b").is_match(&before);
    let beyond = regex!(
        r"\b(?:(?:enemies|targets|units)(?: hit)? after the first|(?:target|it|enemy) collides with|not (?:her|his|their) (?:prey|target)|other(?: nearby| surrounding)? enemies)\b[^,.]*$"
    );
    let shared =
        regex!(r"\bto (?:the target|(?:her|his|their|its) target|it|them) and\b|\b(?:the|her|his) target and other\b")
            .is_match(&before);
    let elsewhere = regex!(
        r"^[^.,]{0,40}?\b(?:to (?:all )?other(?: nearby| surrounding)? (?:enemies|units|targets)|to enemies surrounding (?:her|his|the|their) (?:main )?target|(?:enemies|targets) (?:hit )?after the first)\b"
    );
    !shared && (opening || beyond.is_match(&before) || elsewhere.is_match(&after))
}

/// Minions and monsters only: "Fearing nearby minions".
pub fn non_champions(sentence: &Sentence, span: &Range<usize>) -> bool {
    let after = lower(sentence, span.end..sentence.text.len());
    let before = lower(sentence, 0..span.start);
    regex!(r"^\s*(?:all )?(?:nearby |surrounding )?(?:enemy |lane )?(?:minions|monsters)\b").is_match(&after)
        || regex!(r"^\s*(?:enemy )?(?:minions|monsters)\b").is_match(&before)
}

/// "Slowing herself": the champion pays it.
pub fn self_inflicted(sentence: &Sentence, span: &Range<usize>) -> bool {
    let after = lower(sentence, span.end..sentence.text.len());
    let word = lower(sentence, span.clone());
    let before = lower(sentence, 0..span.start);
    regex!(r"^\s*(?:herself|himself|itself|themself|themselves)\b").is_match(&after)
        || regex!(r"\b(?:herself|himself|itself|themself|themselves)\b|\bself-").is_match(&word)
        || before.ends_with("self-")
}

/// The clause speaks of a unit the champion summons: its bonus is not the champion's.
pub fn summoned(clause: &str) -> bool {
    regex!(
        r"(?:^|[.:]\s*|\benraged, )(?:(?:his|her|the|while) )?(?:spiderlings?|turrets?|plants?|voidlings?|daisy|tibbers|maiden|mist walkers?|ghouls?|soldiers?|tentacles?|packmates?|hounds?|broodlings?)(?:'s)?\b[^,.]{0,40}\b(?:gains?|gaining|have|has)\b"
    )
    .is_match(clause)
}

/// A state the words give to someone else ("puts them into stasis").
pub fn someone_else(sentence: &Sentence, at: usize) -> bool {
    let before = lower(sentence, 0..at);
    let after = lower(sentence, at..sentence.text.len());
    let given = regex!(
        r"\b(?:them|enemies|units|ally|allies|oathsworn|tentacles|packmates|hounds|champions? hit|targets? hit)\b[^,.]{0,30}$"
    );
    let outside = regex!(r"^\w+ to (?:enemies|units|champions) outside\b");
    if regex!(r"\b(?:ally|allied) champions\b").is_match(&before) {
        return false;
    }
    given.is_match(&before) && !regex!(r"\b(?:attacking|hitting|damaging) (?:them|enemies)\b").is_match(&before)
        || outside.is_match(&after)
}
