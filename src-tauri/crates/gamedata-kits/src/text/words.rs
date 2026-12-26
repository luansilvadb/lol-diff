//! Looking around inside a sentence: its markers, the words near a span and the numbers they give.

use std::ops::Range;

use gamedata::kit::Formula;
use lazy_regex::regex;

use super::tokens::Sentence;
use crate::formula::{self, algebra, Context};

#[derive(Clone, Debug)]
pub struct Marker<'a> {
    pub range: Range<usize>,
    pub name: &'a str,
}

pub fn markers(sentence: &Sentence) -> Vec<Marker<'_>> {
    let found = regex!(r"@([^@<>]+)@").captures_iter(&sentence.text);
    found.filter_map(|c| Some(Marker { range: c.get(0)?.range(), name: c.get(1)?.as_str() })).collect()
}

pub fn lower(sentence: &Sentence, range: Range<usize>) -> String {
    sentence.text.get(range).unwrap_or_default().to_lowercase()
}

/// The nearest character boundary at or before `at`. The standard library only has its own from
/// Rust 1.91 on.
pub fn floor_boundary(sentence: &Sentence, at: usize) -> usize {
    (0..=at.min(sentence.text.len())).rev().find(|i| sentence.text.is_char_boundary(*i)).unwrap_or(0)
}

/// The words between the last comma-like break before `at` and `at`.
pub fn clause_before(sentence: &Sentence, at: usize) -> String {
    let head = lower(sentence, 0..at);
    let cut = head.rfind([',', ';', ':', '(']).map_or(0, |i| i + 1);
    head[cut..].to_string()
}

/// A number written as such or as a marker, at the start of `text`.
pub fn number(ctx: &Context, text: &str) -> Option<Formula> {
    let found = regex!(r"^\s*(?:@([^@]+)@|(\d+(?:\.\d+)?))").captures(text)?;
    match (found.get(1), found.get(2)) {
        (Some(name), _) => formula::shown(ctx, name.as_str()).ok().map(|c| c.formula),
        (None, Some(literal)) => literal.as_str().parse().ok().map(algebra::constant),
        _ => None,
    }
}

/// The seconds named after one of `leads` ("for ", "over "), with the byte where the lead starts.
pub fn seconds_after(ctx: &Context, sentence: &Sentence, leads: &str, from: usize) -> Option<(usize, Formula)> {
    let pattern = regex!(
        r"(?i)\b(for|over|every|additional|after|lasts|lasting)\s+(?:the next\s+|an additional\s+|up to\s+|between\s+|a\s+)?(@[^@]+@|\d+(?:\.\d+)?)\s*(?:-second|seconds?\b|s\b)"
    );
    let mut matches = pattern.captures_iter(sentence.text.get(from..)?);
    matches.find_map(|c| {
        let lead = c.get(1)?.as_str().to_lowercase();
        if !leads.split('|').any(|l| l == lead) {
            return None;
        }
        Some((from + c.get(0)?.start(), number(ctx, c.get(2)?.as_str())?))
    })
}
