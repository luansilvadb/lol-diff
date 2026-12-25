//! When a hit lands: at once, with the next attack, with each attack, per stack or over time.

use std::ops::Range;

use gamedata::kit::Timing;
use lazy_regex::regex;

use super::tokens::Sentence;
use super::words::{lower, seconds_after};
use crate::formula::Context;

fn every(ctx: &Context, sentence: &Sentence, from: usize, interval: f64) -> Timing {
    let lasting = seconds_after(ctx, sentence, "for|over|lasts|lasting", from);
    let seconds = lasting.or_else(|| seconds_after(ctx, sentence, "for|over|lasts|lasting", 0));
    Timing::Every { interval, seconds: seconds.map(|(_, s)| s) }
}

pub fn of(ctx: &Context, sentence: &Sentence, span: &Range<usize>) -> Timing {
    // The words that belong to this hit: up to where another one is added to it.
    let rest = lower(sentence, span.start..sentence.text.len());
    let joined = regex!(r"\bplus\b|\bfollowed by\b|\bthen\b|\band an additional\b").find(&rest);
    let joined = joined.map(|found| span.start + found.start());
    let next = sentence.spans.iter().map(|s| s.range.start).filter(|s| *s >= span.end).min();
    let end = [joined, next].into_iter().flatten().min();
    let after = lower(sentence, span.start..end.unwrap_or(sentence.text.len()));
    let shared = lower(sentence, span.start..joined.unwrap_or(sentence.text.len()));
    let followed = regex!(r"\bfollowed by\b|\bthen\b").find(&rest).map(|found| span.start + found.start());
    let rate = lower(sentence, span.start..followed.unwrap_or(sentence.text.len()));
    let before = lower(sentence, 0..span.start);

    if regex!(r"\b(?:per|each|every) second\b").is_match(&rate) || regex!(r"\beach second\b").is_match(&before) {
        return every(ctx, sentence, span.start, 1.0);
    }
    if let Some(found) = regex!(r"\b(?:every|per) (\d+(?:\.\d+)?) seconds\b").captures(&after) {
        if let Some(interval) = found.get(1).and_then(|m| m.as_str().parse().ok()) {
            return every(ctx, sentence, span.start, interval);
        }
    }
    let over =
        seconds_after(ctx, sentence, "over", span.start).filter(|(at, _)| end.is_none_or(|end| *at < end)).or_else(
            || seconds_after(ctx, sentence, "over", 0).filter(|(at, _)| *at + 60 > span.start && *at < span.start),
        );
    if let Some((_, seconds)) = over {
        return Timing::Over(seconds);
    }
    if regex!(r"\b(?:per|for each) (?:additional )?(?:stack|spear|feather|mark)\b").is_match(&shared) {
        return Timing::PerStack;
    }
    if regex!(r"\bnext (?:\S+ )?(?:empowered )?(?:basic )?attacks?\b|\b(?:his|her|their) first attack\b")
        .is_match(&before)
        && !regex!(r"\battacks or abilities\b").is_match(&before)
        || regex!(r"\bon (?:his|her|their|its) next attack\b").is_match(&after)
    {
        return Timing::NextAttack;
    }
    if regex!(r"\b(?:attacks (?:deal|apply|now|also|additionally|gain)|(?:his|her|their|its) (?:basic )?attacks\b)")
        .is_match(&before)
    {
        return Timing::PerAttack;
    }
    Timing::Instant
}
