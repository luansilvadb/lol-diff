//! The sums the wiki markup writes outside templates ("150*0.8").
//!
//! The TypeScript finds them with `(?<![\w.])\d[\d.]*(?:[*/]\d[\d.]*)+(?![\w.])`. The regex
//! crate has no lookaround, and a plain match checked afterwards would not back off to a shorter
//! expression as the original does ("1*2*3a" computes "1*2"), so the text is scanned by hand.

use super::math::{calc, format_value};

fn is_word_or_dot(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'.'
}

// Past the digits and dots from `at` on.
fn number_end(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(|b| b.is_ascii_digit() || *b == b'.') {
        at += 1;
    }
    at
}

// Where the longest expression starting at `start` ends: a number, then one or more `*n` or
// `/n`, with neither a word character nor a dot right before or after.
fn expression_end(bytes: &[u8], start: usize) -> Option<usize> {
    if !bytes[start].is_ascii_digit() || (start > 0 && is_word_or_dot(bytes[start - 1])) {
        return None;
    }
    let mut at = number_end(bytes, start);
    let mut end = None;
    while matches!(bytes.get(at), Some(b'*' | b'/')) && bytes.get(at + 1).is_some_and(u8::is_ascii_digit) {
        at = number_end(bytes, at + 1);
        if !bytes.get(at).copied().is_some_and(is_word_or_dot) {
            end = Some(at);
        }
    }
    end
}

pub(super) fn compute(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut at) = (0, 0);
    while at < text.len() {
        // Both ends are next to ASCII digits, so they are character boundaries.
        let Some(end) = expression_end(text.as_bytes(), at) else {
            at += 1;
            continue;
        };
        out.push_str(&text[copied..at]);
        let expression = &text[at..end];
        out.push_str(&calc(expression).map_or_else(|| expression.to_string(), format_value));
        (copied, at) = (end, end);
    }
    out.push_str(&text[copied..]);
    out
}
