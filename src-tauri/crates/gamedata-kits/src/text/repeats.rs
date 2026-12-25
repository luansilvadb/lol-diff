//! Hits one target takes more than once, when no "each" says it: "3 times", "twice", "deals the
//! damage again", an amount named "per tick" beside the number of ticks, the next few attacks.

use std::ops::Range;

use gamedata::kit::{Empowered, Formula};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{lower, number, seconds_after};
use crate::formula::{algebra, Context};

/// A count written as a figure, a marker or a word, when it is a plain one of 2 to 40.
pub fn counted(ctx: &Context, word: &str) -> Option<Formula> {
    let words = ["two", "three", "four", "five", "six", "seven", "eight"];
    let many = match words.iter().position(|w| w.eq_ignore_ascii_case(word)) {
        Some(at) => algebra::constant(at as f64 + 2.0),
        None => number(ctx, word)?,
    };
    let values = algebra::by_rank(&many)?;
    values.iter().all(|v| (1.5..=40.0).contains(v)).then_some(many)
}

/// "next 3 Attacks", "next two attacks".
pub fn next_attacks(ctx: &Context, text: &str) -> Option<Formula> {
    let pattern = regex!(r"(?i)\bnext (\d+|@[^@]+@|two|three|four|five) (?:empowered )?(?:basic )?(?:attacks|hits)\b");
    let found = pattern.captures(text)?;
    let either = text[found.get(0)?.end()..].trim_start().to_ascii_lowercase().starts_with("or abilit");
    if either {
        return None;
    }
    counted(ctx, found.get(1)?.as_str())
}

/// "Next 3 Attacks or Abilities": each of them takes the hit, whichever it is.
pub fn next_either(ctx: &Context, text: &str) -> Option<Formula> {
    let pattern = regex!(r"(?i)\bnext (\d+|@[^@]+@|two|three|four|five) (?:attacks|hits) or abilities\b");
    counted(ctx, pattern.captures(text)?.get(1)?.as_str())
}

/// The attacks the ability empowers, and how long they wait.
pub fn empowered(ctx: &Context, tooltip: &Tooltip) -> Option<Empowered> {
    let (sentence, attacks) =
        tooltip.sentences.iter().filter(|s| !s.upgraded).find_map(|s| Some((s, next_attacks(ctx, &s.text)?)))?;
    let attacks = algebra::by_rank(&attacks)?.first().copied()?.round() as u8;
    let said = seconds_after(ctx, sentence, "for|lasts|lasting", 0).map(|(_, s)| s);
    let named = || ctx.data("BuffDuration");
    let seconds = said.or_else(named).and_then(|f| algebra::by_rank(&f)?.first().copied());
    Some(Empowered { attacks, seconds })
}

// "deals @DamagePerTick@ … per tick": the data value that counts the ticks.
fn per_unit(ctx: &Context, source: &str, after: &str, whole: &str) -> Option<Formula> {
    let unit = r"(tick|wave|strike|missile|bullet|shot|bounce|orb|sphere|blade|rocket|slash|arrow|bolt|dagger|spin)";
    let in_name = regex!(
        r"(?:per|one)(tick|wave|strike|missile|bullet|shot|bounce|orb|sphere|blade|rocket|slash|arrow|bolt|dagger|spin)"
    );
    let after_it = regex!(
        r"^\s*%?\s*(?:physical |magic |true )?(?:damage )?per (tick|wave|strike|missile|bullet|shot|bounce|orb|sphere|blade|rocket|slash|arrow|bolt|dagger|spin)\b"
    );
    // A count the game's script words ("@f2@ times") is one of its data values.
    let scripted = regex!(r"@f\d+(?:\.\d+)?@ times\b").is_match(whole);
    let name = source.to_ascii_lowercase();
    let spread = regex!(r"\bover (?:@[^@]+@|\d+(?:\.\d+)?) seconds?\b").is_match(whole);
    let found = in_name.captures(&name).filter(|_| !spread).or_else(|| after_it.captures(after));
    let unit = match found.and_then(|c| c.get(1)) {
        Some(found) => found.as_str().to_string(),
        None if scripted => unit.to_string(),
        None => return None,
    };
    let counting =
        lazy_regex::Regex::new(&format!(r"^(?:num|numberof|total)?{unit}(?:e?s)?(?:count|tooltip)?$")).ok()?;
    let mut names = ctx.family.iter().flat_map(|s| s.data_names());
    let found = names.find(|name| counting.is_match(&name.to_ascii_lowercase()))?;
    let value = ctx.data(found)?;
    let plain = algebra::by_rank(&value)?;
    plain.iter().all(|v| (1.5..=40.0).contains(v)).then_some(value)
}

/// How many times the hit of `span` lands, beyond what "each" says.
pub fn said(
    ctx: &Context,
    tooltip: &Tooltip,
    sentence: &Sentence,
    span: &Range<usize>,
    source: &str,
) -> Option<Formula> {
    let previous = sentence.spans.iter().map(|s| s.range.end).filter(|e| *e <= span.start).max();
    let next = sentence.spans.iter().map(|s| s.range.start).filter(|s| *s >= span.end).min();
    let before = lower(sentence, previous.unwrap_or(0)..span.start);
    let own = lower(sentence, span.start..next.unwrap_or(sentence.text.len()));
    let whole = lower(sentence, 0..sentence.text.len());
    let near = format!("{before} {own}");
    let counting =
        regex!(r"\btwice\b").is_match(&near) && !regex!(r"\btwice,\s*(?:dealing|granting|gaining)\b").is_match(&near);
    if counting && !regex!(r"\b(?:cast|recast)\w*\b[^.]{0,20}\btwice\b").is_match(&whole) {
        return Some(algebra::constant(2.0));
    }
    let again =
        regex!(r"\bthen deals? (?:the )?(?:same )?(?:damage|it) again\b|\bagain on (?:the|its) (?:way back|return)\b");
    let once = tooltip.sentences.iter().any(|s| regex!(r"(?i)\bonly (?:be )?(?:hit|damaged) once\b").is_match(&s.text));
    if again.is_match(&lower(sentence, span.start..sentence.text.len())) || whole.contains("boomerang") && !once {
        return Some(algebra::constant(2.0));
    }
    let times = regex!(r"(?:^|[^.]{0,60}?\s)(\d+|@[^@]+@|two|three|four|five|six|seven) times\b");
    let written = sentence.text.get(span.start..next.unwrap_or(sentence.text.len())).unwrap_or_default();
    let capped = regex!(r"\bup to (?:\d+|@[^@]+@|two|three|four|five) times\b").is_match(&own);
    let found = times.captures(written).filter(|_| !capped).and_then(|c| counted(ctx, c.get(1)?.as_str()));
    let after = lower(sentence, span.start..sentence.text.len());
    let after = after.split_once('@').and_then(|(_, rest)| rest.split_once('@')).map_or("", |(_, rest)| rest);
    // "The first bounce … Subsequent bounces": the first lands once, the others once each after it.
    if regex!(r"\bfirst (?:bounce|hit|missile|strike|shot|wave)\b").is_match(&before) {
        return found;
    }
    let many = found.or_else(|| per_unit(ctx, source, after, &whole));
    let rest = regex!(r"^\s*subsequent (?:bounce|hit|missile|strike|shot|wave)s?\b").is_match(&before);
    many.map(|m| if rest { algebra::add(m, algebra::constant(-1.0)) } else { m })
}
