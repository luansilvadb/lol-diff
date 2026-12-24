//! Numbers, sums and level formulas of the wiki markup.

use lazy_regex::{regex, Captures};

use crate::js::{self, number_to_string, parse_number};

pub(super) fn format_value(n: f64) -> String {
    number_to_string(js::round(n * 100.0) / 100.0)
}

/// "150*0.8" -> 120: products and quotients of plain numbers (None for anything else).
pub(super) fn calc(expr: &str) -> Option<f64> {
    let number = |part: &str| {
        let part = js::trim(part);
        (!part.is_empty()).then(|| parse_number(part)).filter(|n| !n.is_nan())
    };
    let operators = expr.chars().filter(|c| matches!(c, '*' | '/'));
    let mut parts = expr.split(['*', '/']);
    let mut value = number(parts.next()?)?;
    for (operator, part) in operators.zip(parts) {
        let n = number(part)?;
        value = if operator == '*' { value * n } else { value / n };
    }
    Some(value)
}

// "a–b", or `whole` when either end is not a number.
fn span(a: &str, b: &str, whole: &str) -> String {
    match (calc(a), calc(b)) {
        (Some(from), Some(to)) => format!("{}–{}", format_value(from), format_value(to)),
        _ => whole.to_string(),
    }
}

/// "a + (b-a)/17*(x-1) for 18" -> "a–b".
pub(super) fn replace_linear(text: &str) -> String {
    regex!(r"([0-9.*/]+)[\s\x{FEFF}--\x{85}]*\+[\s\x{FEFF}--\x{85}]*\(([0-9.*/]+)[\s\x{FEFF}--\x{85}]*-[\s\x{FEFF}--\x{85}]*[0-9.*/]+\)[\s\x{FEFF}--\x{85}]*/[\s\x{FEFF}--\x{85}]*[0-9.]+[\s\x{FEFF}--\x{85}]*\*[\s\x{FEFF}--\x{85}]*\(x-1\)(?:[\s\x{FEFF}--\x{85}]+for[\s\x{FEFF}--\x{85}]+[0-9]+)?")
        .replace_all(text, |c: &Captures| span(&c[1], &c[2], &c[0]))
        .into_owned()
}

/// A value that grows with the level, written as a formula or as "a to b for n": "a–b".
pub(super) fn range(value: &str) -> String {
    let text = replace_linear(js::trim(value));
    let ends = regex!(
        r"^([^\n\r\x{2028}\x{2029}]+?)[\s\x{FEFF}--\x{85}]+to[\s\x{FEFF}--\x{85}]+([^\n\r\x{2028}\x{2029}]+?)(?:[\s\x{FEFF}--\x{85}]+(?:for|by)[\s\x{FEFF}--\x{85}]+[0-9.]+)?$"
    );
    if let Some(c) = ends.captures(&text) {
        return span(&c[1], &c[2], &text);
    }
    let levels = regex!(r"[\s\x{FEFF}--\x{85}]+for[\s\x{FEFF}--\x{85}]+[0-9]+$");
    match calc(&levels.replace(&text, "")) {
        Some(n) => format_value(n),
        None => text,
    }
}
