//! A control's numbers: from the words around it, else from the data value named after it.

use std::ops::Range;

use gamedata::kit::{ControlKind, Formula};
use lazy_regex::regex;

use super::tokens::{Sentence, Tag, Tooltip};
use super::words::{number, seconds_after};
use crate::formula::{algebra, Context};

fn named_data(ctx: &Context, words: &[&str], endings: &[&str]) -> Option<Formula> {
    let names: Vec<&str> = ctx.family.iter().flat_map(|s| s.data_names()).collect();
    let matches = |name: &&&str| {
        let name = name.to_ascii_lowercase();
        let name = name.trim_end_matches("tooltiponly").trim_end_matches("tooltip");
        words.iter().any(|w| name.contains(w)) && endings.iter().any(|e| name.ends_with(e))
    };
    let found = names.iter().find(matches)?;
    ctx.data(found).filter(|f| !f.terms.is_empty())
}

fn data_words(kind: ControlKind) -> &'static [&'static str] {
    use ControlKind::*;
    match kind {
        Stun => &["stun"],
        Root => &["root", "snare"],
        KnockUp | KnockBack => &["knockup", "knockback", "airborne", "cc"],
        Pull => &["pull"],
        Slow => &["slow"],
        Silence => &["silence"],
        Suppress => &["suppress", "grab"],
        Charm => &["charm"],
        Fear => &["fear", "flee"],
        Taunt => &["taunt"],
        Sleep => &["sleep"],
        Drowsy => &["drowsy"],
        Ground => &["ground"],
        Blind => &["blind"],
        Polymorph => &["polymorph", "poly"],
        Disarm => &["disarm"],
        Berserk => &["berserk"],
    }
}

/// The duration and, where it grows, the longest.
pub fn duration(
    ctx: &Context,
    tooltip: &Tooltip,
    sentence: &Sentence,
    span: &Range<usize>,
    kind: ControlKind,
) -> (Option<Formula>, Option<Formula>) {
    let next = sentence.spans.iter().filter(|s| s.tag == Tag::Status && s.range.start > span.end);
    let end = next.map(|s| s.range.start).min().unwrap_or(sentence.text.len());
    let after = sentence.text.get(span.start..end).unwrap_or_default();
    let two =
        regex!(r"(?i)for (?:between )?(@[^@]+@|\d+(?:\.\d+)?)\s*(?:to|and|-)\s*(@[^@]+@|\d+(?:\.\d+)?)\s*seconds?");
    if let Some(found) = two.captures(after) {
        let read = |i| found.get(i).and_then(|m| number(ctx, m.as_str()));
        return (read(1), read(2));
    }
    let timed = seconds_after(ctx, sentence, "for|additional|lasting|lasts", span.start).filter(|(at, _)| *at < end);
    if let Some((at, seconds)) = timed {
        let up_to = sentence.text.get(at..).is_some_and(|t| t.starts_with("for up to"));
        let words = data_words(kind);
        let least = up_to.then(|| named_data(ctx, words, &["minduration"])).flatten();
        return match least {
            Some(least) => (Some(least), Some(seconds)),
            None => (Some(seconds), None),
        };
    }
    // "A 1.5-second Stun".
    let worded = regex!(r"(?i)(@[^@]+@|\d+(?:\.\d+)?)[- ]seconds? $");
    let before = sentence.text.get(..span.start).unwrap_or_default();
    if let Some(seconds) = worded.captures(before).and_then(|c| number(ctx, c.get(1)?.as_str())) {
        return (Some(seconds), None);
    }
    let endings = ["duration", "durationmax", "time", "length"];
    let data = named_data(ctx, data_words(kind), &endings)
        .or_else(|| named_data(ctx, &["ccduration"], &["ccduration"]))
        .or_else(|| zone(ctx, kind, &sentence.text))
        .or_else(|| {
            let whole = kind == ControlKind::Slow && sentence.text.contains("over the duration");
            whole.then(|| named_data(ctx, &["debuffduration"], &["debuffduration"])).flatten()
        });
    // "The Stun duration increases, up to @Max@ seconds."
    let growing = tooltip.sentences.iter().map(|s| s.text.as_str());
    let mut growing = growing.filter(|s| s.to_lowercase().contains("duration increases"));
    let up_to = regex!(r"(?i)\bup to (@[^@]+@|\d+(?:\.\d+)?) seconds");
    let longest = growing.find_map(|s| number(ctx, up_to.captures(s)?.get(1)?.as_str()));
    (data, longest)
}

// A slow or a grounding that a placed area gives lasts as long as the area.
fn zone(ctx: &Context, kind: ControlKind, sentence: &str) -> Option<Formula> {
    let placed = regex!(r"(?i)\b(?:cloud|trail|pillar|crater|field|area|zone|puddle|adhesive|patch|fissure|wall)\b");
    if !matches!(kind, ControlKind::Slow | ControlKind::Ground) || !placed.is_match(sentence) {
        return None;
    }
    let areas =
        ["cloudduration", "trailduration", "pillarduration", "craterduration", "fieldduration", "debuffduration"];
    let slots = ["qduration", "wduration", "eduration", "rduration"];
    named_data(ctx, &areas, &areas).or_else(|| named_data(ctx, &slots, &slots))
}

// The tooltip shows percentages; a data value may hold the fraction, and either may be negative.
fn fraction(value: Formula) -> Option<Formula> {
    let largest = value.terms.iter().flat_map(|t| &t.coef).fold(0.0f64, |m, c| if c.abs() > m.abs() { *c } else { m });
    if largest == 0.0 {
        return None;
    }
    let scale = if largest.abs() > 1.5 { 0.01 } else { 1.0 };
    Some(algebra::scale(value, scale * largest.signum()))
}

/// How much a slow takes, 0..1.
pub fn strength(ctx: &Context, sentence: &Sentence, span: &Range<usize>) -> Option<Formula> {
    let after = sentence.text.get(span.start..).unwrap_or_default();
    let by = regex!(r"(?i)^[^.]{0,60}?\bby (?:up to )?(@[^@]+@|\d+(?:\.\d+)?)\s*%?");
    let per = regex!(r"(?i)^[^.]{0,60}?\bby \d+% per\b[^.]*?\bup to (@[^@]+@|\d+(?:\.\d+)?)");
    let found = per.captures(after).or_else(|| by.captures(after));
    let shown = found.and_then(|c| number(ctx, c.get(1)?.as_str()));
    let named = || named_data(ctx, &["slow"], &["amount", "percent", "percentage", "potency", "slow", "strength"]);
    fraction(shown.or_else(named)?)
}
