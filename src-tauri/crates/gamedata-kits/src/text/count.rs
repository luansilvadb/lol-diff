//! How many times one target takes a hit that the tooltip describes once ("each bolt deals").

use std::ops::Range;

use gamedata::kit::{Formula, When};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{lower, number};
use crate::formula::{algebra, Context};

// The number as it stands without any item: shots that grow with crit start here.
fn counted(ctx: &Context, tooltip: &Tooltip) -> Option<Formula> {
    let many = regex!(
        r"(?i)(\b(?:two|three|four|five|six|seven|eight)\b|@[^@]+@|\b\d+\b)\s+(?:\w+\s+){0,2}?(?:shots|bolts|missiles|spheres|orbs|daggers|blades|arrows|slashes|strikes|bullets|feathers|pellets|rockets|waves|times)\b"
    );
    let found = tooltip.sentences.iter().find_map(|s| many.captures(&s.text))?;
    let word = found.get(1)?.as_str();
    let words = ["two", "three", "four", "five", "six", "seven", "eight"];
    if let Some(at) = words.iter().position(|w| w.eq_ignore_ascii_case(word)) {
        return Some(algebra::constant(at as f64 + 2.0));
    }
    let many = number(ctx, word)?;
    (1.0..=100.0).contains(&many.value(1, 1, &|_| 0.0)).then_some(many)
}

// The words around this span only, so that one "each" does not count for its neighbours.
fn around(sentence: &Sentence, span: &Range<usize>) -> (String, String) {
    let previous = sentence.spans.iter().map(|s| s.range.end).filter(|e| *e <= span.start).max();
    let next = sentence.spans.iter().map(|s| s.range.start).filter(|s| *s >= span.end).min();
    let before = lower(sentence, previous.unwrap_or(0)..span.start);
    (before, lower(sentence, span.start..next.unwrap_or(sentence.text.len())))
}

const ONCE: (f64, Option<Formula>) = (1.0, None);

/// The count of the hit of `span`, in sentence `index`. One that grows with the rank does not fit
/// a plain number: it comes back as a formula to multiply the hit by.
pub fn of(
    ctx: &Context,
    tooltip: &Tooltip,
    index: usize,
    span: &Range<usize>,
    standing: When,
) -> (f64, Option<Formula>) {
    let Some(sentence) = tooltip.sentences.get(index) else {
        return ONCE;
    };
    let whole = lower(sentence, 0..sentence.text.len());
    let first_only = |text: &str| regex!(r"only (?:take|takes|be|deal)[^.]{0,30}(?:first|once)").is_match(text);
    let following = tooltip.sentences.get(index + 1).map(|s| s.text.to_lowercase()).unwrap_or_default();
    if standing == When::Total || first_only(&whole) || first_only(&following) {
        return ONCE;
    }
    let (before, after) = around(sentence, span);
    let past_first =
        regex!(r"\bper (?:bolt|shot|missile|orb|sphere|arrow|dagger) (?:past|beyond|after) the first").is_match(&after);
    let each = regex!(
        r"\beach (?:dealing|deals|of which)|\beach (?:shot|bolt|missile|sphere|orb|dagger|blade|arrow|slash|strike|bullet|feather|pellet|rocket|wave)\b|\bper (?:shot|bullet|wave)\b"
    );
    if !past_first && !each.is_match(&before) && !each.is_match(&after) {
        return ONCE;
    }
    let Some(mut many) = counted(ctx, tooltip) else {
        return ONCE;
    };
    if past_first {
        many = algebra::add(many, algebra::constant(-1.0));
    }
    match algebra::by_rank(&many) {
        Some(ranks) if ranks.len() > 1 => (1.0, Some(many)),
        _ => (many.value(1, 1, &|_| 0.0).max(1.0), None),
    }
}
