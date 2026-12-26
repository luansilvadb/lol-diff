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

// Whether one landing is all there is, whatever is counted near the hit.
fn once(tooltip: &Tooltip, sentence: &Sentence, hit: &Counted) -> bool {
    let first_only = |of: &Sentence| {
        regex!(r"only (?:take|takes|be|deal)[^.]{0,30}(?:first|once)").is_match(&lower(of, 0..of.text.len()))
    };
    let ahead = lower(sentence, 0..hit.span.start);
    hit.standing == When::Total
        || matches!(hit.timing, Timing::Every { .. } | Timing::PerStack)
        || first_only(sentence)
        || tooltip.sentences.get(hit.index + 1).is_some_and(first_only)
        // "The first bounce to hit each enemy": the ones after it are their own hit.
        || regex!(r"\bthe first (?:bounce|hit|missile|strike|shot|wave)\b").is_match(&ahead)
}

// The shots of a volley, where each of them deals the hit.
fn volley(ctx: &Context, tooltip: &Tooltip, sentence: &Sentence, span: &Range<usize>) -> Option<Formula> {
    let whole = lower(sentence, 0..sentence.text.len());
    let (before, after) = around(sentence, span);
    let past_first =
        regex!(r"\bper (?:bolt|shot|missile|orb|sphere|arrow|dagger) (?:past|beyond|after) the first").is_match(&after);
    let subsequent = regex!(r"\bsubsequent (?:hits|missiles|shots)\b").is_match(&before);
    // "Throws two daggers, dealing X damage each": a written few, or the rest of a volley.
    let few = subsequent || regex!(r"\b(?:throws|tosses|launches|fires|hurls) (?:two|three|2|3) \w+").is_match(&whole);
    let thrown = few && after.contains("damage each");
    let each = regex!(
        r"\beach (?:dealing|deals|of which)|\beach (?:shot|bolt|missile|sphere|orb|dagger|blade|arrow|slash|strike|bullet|feather|pellet|rocket|wave)\b|\bper (?:shot|bullet|wave)\b"
    );
    if !(past_first || thrown || each.is_match(&before) || each.is_match(&after)) {
        return None;
    }
    let many = counted(ctx, tooltip)?;
    Some(if past_first || subsequent { algebra::add(many, algebra::constant(-1.0)) } else { many })
}

/// How many times the hit lands on one target.
pub fn of(ctx: &Context, tooltip: &Tooltip, hit: Counted) -> (f64, Option<Formula>) {
    let Some(sentence) = tooltip.sentences.get(hit.index) else { return ONCE };
    if once(tooltip, sentence, &hit) {
        return ONCE;
    }
    let ahead = sentence.text.get(..hit.span.start).unwrap_or_default();
    let next_attack = matches!(hit.timing, Timing::NextAttack);
    let many = repeats::next_either(ctx, ahead)
        .or_else(|| next_attack.then(|| empowered_attacks(ctx, tooltip, hit.index)).flatten())
        .or_else(|| volley(ctx, tooltip, sentence, hit.span))
        .or_else(|| repeats::said(ctx, tooltip, sentence, hit.span, hit.source));
    many.map_or(ONCE, plain)
}
