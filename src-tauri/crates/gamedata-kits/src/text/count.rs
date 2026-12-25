//! How many times one target takes a hit that the tooltip describes once ("each bolt deals").

use std::ops::Range;

use gamedata::kit::{Formula, Timing, When};
use lazy_regex::regex;

use super::repeats;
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

/// What the count needs to know of the hit it counts.
pub struct Counted<'a> {
    pub index: usize,
    pub span: &'a Range<usize>,
    pub standing: When,
    pub timing: &'a Timing,
    pub source: &'a str,
}

// A count that grows with the rank does not fit a plain number: it comes back as a formula to
// multiply the hit by.
fn plain(many: Formula) -> (f64, Option<Formula>) {
    match algebra::by_rank(&many) {
        Some(ranks) if ranks.len() > 1 => (1.0, Some(many)),
        _ => (many.value(1, 1, &|_| 0.0).max(1.0), None),
    }
}

// The hits of "his next 3 Attacks" land once on each of them.
fn empowered_attacks(ctx: &Context, tooltip: &Tooltip, index: usize) -> Option<Formula> {
    let here = tooltip.sentences.get(index)?;
    let before = index.checked_sub(1).and_then(|i| tooltip.sentences.get(i));
    let follows = regex!(r"^\s*(?:These|The) (?:empowered )?Attacks\b").is_match(here.text.trim_start());
    repeats::next_attacks(ctx, &here.text).or_else(|| repeats::next_attacks(ctx, &before.filter(|_| follows)?.text))
}

/// How many times the hit lands on one target.
pub fn of(ctx: &Context, tooltip: &Tooltip, hit: Counted) -> (f64, Option<Formula>) {
    let Counted { index, span, standing, timing, source } = hit;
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
    if matches!(timing, Timing::Every { .. } | Timing::PerStack) {
        return ONCE;
    }
    // "The first bounce to hit each enemy": the ones after it are their own hit.
    let ahead = tooltip.sentences.get(index).map(|s| lower(s, 0..span.start)).unwrap_or_default();
    if regex!(r"\bthe first (?:bounce|hit|missile|strike|shot|wave)\b").is_match(&ahead) {
        return ONCE;
    }
    if let Some(many) = sentence.text.get(..span.start).and_then(|ahead| repeats::next_either(ctx, ahead)) {
        return plain(many);
    }
    if matches!(timing, Timing::NextAttack) {
        if let Some(many) = empowered_attacks(ctx, tooltip, index) {
            return plain(many);
        }
    }
    let each = regex!(
        r"\beach (?:dealing|deals|of which)|\beach (?:shot|bolt|missile|sphere|orb|dagger|blade|arrow|slash|strike|bullet|feather|pellet|rocket|wave)\b|\bper (?:shot|bullet|wave)\b"
    );
    // "Throws two daggers, dealing X damage each": a written few, or the rest of a volley.
    let few = regex!(r"\b(?:throws|tosses|launches|fires|hurls) (?:two|three|2|3) \w+").is_match(&whole)
        || regex!(r"\bsubsequent (?:hits|missiles|shots)\b").is_match(&before);
    let thrown = few && after.contains("damage each");
    if !past_first && !thrown && !each.is_match(&before) && !each.is_match(&after) {
        return repeats::said(ctx, tooltip, sentence, span, source).map_or(ONCE, plain);
    }
    let Some(mut many) = counted(ctx, tooltip) else {
        return repeats::said(ctx, tooltip, sentence, span, source).map_or(ONCE, plain);
    };
    if past_first || regex!(r"\bsubsequent (?:hits|missiles|shots)\b").is_match(&before) {
        many = algebra::add(many, algebra::constant(-1.0));
    }
    plain(many)
}
