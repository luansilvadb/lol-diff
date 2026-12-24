//! A value as the player reads it: "150 to 200 melee / 120 to 160 ranged (by level)".

use super::amount::{Amount, Span, Stat, Term, Value};
use super::words::Words;

/// Two decimals at most, one from 10 up: the files hold 32-bit numbers (0.45 reads as
/// 0.44999998807907104) and factors such as 0.667, which the game shows as 20 and not 20.01.
fn number(n: f64, words: &Words) -> String {
    let scale = if n.abs() < 10.0 { 100.0 } else { 10.0 };
    let rounded = (n * scale).round() / scale;
    let text = format!("{rounded:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    text.replace('.', words.decimal)
}

// A percent sign follows both ends of a range, another unit only the last.
fn span(span: Span, unit: &str, words: &Words) -> String {
    let from = number(span.from, words);
    let to = number(span.to, words);
    if from == to {
        return format!("{from}{unit}");
    }
    let first = if unit == "%" { unit } else { "" };
    format!("{from}{first} {} {to}{unit}", words.to)
}

fn term(term: &Term, percent: bool, words: &Words) -> String {
    // Critical strike chance is a share from 0 to 1: the ratio is what 100% of it gives.
    if term.stat == Stat::CritChance {
        let most = span(term.ratio, if percent { "%" } else { "" }, words);
        return (words.up_to_by)(&most, &(words.stat)(term.stat, term.scope));
    }
    let ratio = Span { from: term.ratio.from * 100.0, to: term.ratio.to * 100.0 };
    if percent {
        // A percentage that grows with a stat: how much each hundred points of it add.
        let each = span(ratio, "%", words);
        format!("{each} {} {}", words.per_hundred, (words.stat)(term.stat, term.scope))
    } else {
        format!("{} {}", span(ratio, "%", words), (words.of_stat)(term.stat, term.scope))
    }
}

fn amount(value: &Amount, unit: &str, words: &Words) -> String {
    let percent = value.percent || unit == "%";
    let unit = if percent { "%" } else { unit };
    let terms: Vec<String> = value.terms.iter().map(|t| term(t, percent, words)).collect();
    let flat = span(value.flat, unit, words);
    match (terms.is_empty(), value.flat.is_zero()) {
        (true, _) => flat,
        // Set apart from the words around it: "(100% of base Attack Damage) bonus damage".
        (false, true) => format!("({})", terms.join(" + ")),
        (false, false) => format!("{flat} (+ {})", terms.join(" + ")),
    }
}

fn grows(value: &Amount) -> bool {
    value.flat.grows() || value.terms.iter().any(|term| term.ratio.grows())
}

/// `unit` is what the text writes right after the value ("%", "s" or nothing).
pub(super) fn value(value: &Value, unit: &str, words: &Words) -> String {
    let melee = amount(&value.melee, unit, words);
    let ranged = amount(value.ranged(), unit, words);
    let text = if melee == ranged { melee } else { format!("{melee} {} / {ranged} {}", words.melee, words.ranged) };
    let by_level = grows(&value.melee) || grows(value.ranged());
    if by_level {
        format!("{text} ({})", words.by_level)
    } else {
        text
    }
}
