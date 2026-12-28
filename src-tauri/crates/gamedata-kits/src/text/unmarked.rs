//! Controls the words give to every enemy but the one the champion singled out.

use gamedata::kit::ControlKind;
use lazy_regex::regex;

use super::control_kind::kind;
use super::tokens::{Tag, Tooltip};
use super::words::lower;

/// The controls of "Knocks Back all non-Challenged enemies": whoever is fought is the marked one, so
/// only those beside it get them.
pub fn to_the_unmarked(tooltip: &Tooltip) -> Vec<ControlKind> {
    let mut found = Vec::new();
    for sentence in &tooltip.sentences {
        for span in sentence.spans.iter().filter(|span| span.tag == Tag::Status) {
            let after = lower(sentence, span.range.end..sentence.text.len());
            let whom = regex!(r"^\s*all non-([a-z]+) (?:enemies|champions|targets)\b").captures(&after);
            let mark = whom.and_then(|whom| whom.get(1)).map(|mark| mark.as_str());
            // "non-champion" and "non-epic" sort units, not the enemies of a fight.
            if mark.is_some_and(|mark| !matches!(mark, "champion" | "epic")) {
                found.extend(kind(lower(sentence, span.range.clone()).trim_start()));
            }
        }
    }
    found
}
