//! The numbers of a tagged span, and the words around each of them.

use std::ops::Range;

use lazy_regex::regex;

use super::tokens::Sentence;
use super::words::{floor_boundary, lower, markers, Marker};

/// The numbers of a span: those inside it, or the one just before it.
pub fn numbers<'a>(sentence: &'a Sentence, span: &Range<usize>) -> Vec<Marker<'a>> {
    let all = markers(sentence);
    let inside: Vec<_> = all.iter().filter(|m| span.contains(&m.range.start)).cloned().collect();
    if !inside.is_empty() {
        return inside;
    }
    let free = |m: &Marker| !sentence.spans.iter().any(|s| s.range.contains(&m.range.start));
    let close = all.into_iter().rfind(|m| m.range.end <= span.start && span.start - m.range.end <= 3 && free(m));
    close.into_iter().collect()
}

// The words that follow the number `i`, up to the next one or a little past the tag.
pub fn following(sentence: &Sentence, found: &[Marker], i: usize, span_end: usize) -> String {
    let next = found.get(i + 1).map_or((span_end + 40).min(sentence.text.len()), |m| m.range.start);
    let start = found.get(i).map_or(span_end, |m| m.range.end);
    sentence.text.get(start..floor_boundary(sentence, next)).unwrap_or_default().to_lowercase()
}

/// Whether the words `between` two numbers of a span make the second the same hit at its best.
pub fn second_is_best(sentence: &Sentence, span: &Range<usize>, between: &str) -> bool {
    match between.trim().trim_start_matches('%').trim() {
        // "@Min@ to @Max@".
        "to" | "-" => true,
        // "between @Min@ and @Max@": one hit, somewhere in that range.
        "and" => lower(sentence, 0..span.end).contains("between"),
        // "… per Fury (max: @X@)": the cap is another number, not more of the first.
        _ => between.to_lowercase().contains("(max"),
    }
}

// The game names what is only about others, or what the champion pays, after them.
pub fn not_against_champions(name: &str) -> bool {
    let value = name.rsplit(':').next().unwrap_or(name);
    let others = regex!(r"(?i)nonchamp|minion|monster|structure|healthcost|healthlost");
    others.is_match(value) && !regex!(r"(?i)champion").is_match(&value.replace("NonChampion", ""))
}

// "@A@% to @B@% max Health": both ends are a share of what is named after the second.
pub fn shared_words(sentence: &Sentence, end: usize, span_end: usize) -> Option<String> {
    let ahead = sentence.text.get(end..floor_boundary(sentence, span_end + 80))?.to_lowercase();
    let range = regex!(r"^\s*%?\s*(?:to|-)\s*@[^@]+@").find(&ahead)?;
    ahead.get(range.end()..).map(str::to_string)
}
