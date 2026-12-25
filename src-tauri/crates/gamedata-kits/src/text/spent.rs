//! Tagged health that is no heal of the champion's: what it pays, or what a unit it summons has.

use gamedata::kit::HitKind;
use lazy_regex::regex;

use super::tokens::Sentence;
use super::words::{clause_before, lower};

/// The number at `at` is a cost or the health of something placed.
pub fn no_hit(sentence: &Sentence, at: usize, kind: HitKind) -> bool {
    if kind != HitKind::Heal {
        return false;
    }
    let clause = clause_before(sentence, at);
    let paid =
        regex!(r"\b(?:lose|loses|losing|costs?|costing|spends?|spending|sacrific\w+|expends?)\b").is_match(&clause);
    let whole = lower(sentence, 0..sentence.text.len());
    let restored = regex!(r"\b(?:heal\w*|restor\w+|regain\w*|recover\w*|regenerat\w+)\b").is_match(&whole);
    let after = lower(sentence, at..sentence.text.len());
    let owned = clause.trim_end().ends_with("with") && regex!(r"^@[^@]+@ (?:max )?health\b").is_match(&after);
    paid || owned && !restored
}
