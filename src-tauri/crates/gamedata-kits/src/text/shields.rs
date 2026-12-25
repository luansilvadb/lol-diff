//! How long a shield stands: said next to it, or kept among the data values.

use gamedata::kit::{Hit, HitKind};
use lazy_regex::regex;

use super::lasting;
use super::tokens::{Sentence, Tooltip};
use super::words::{markers, seconds_after};
use crate::formula::Context;

/// Gives each shield of `hits` its seconds, where the game tells them. One that lasts until something
/// happens keeps none.
pub fn time(ctx: &Context, tooltip: &Tooltip, hits: &mut [Hit]) {
    for hit in hits.iter_mut().filter(|hit| hit.kind == HitKind::Shield) {
        let said = tooltip.sentences.iter().find_map(|sentence| Some((sentence, place(sentence, &hit.source)?)));
        let stays = regex!(r"(?i)\buntil\b|\bnot taking damage\b|\bwithout taking damage\b");
        let until = said.is_some_and(|(sentence, _)| stays.is_match(&sentence.text));
        let next =
            said.filter(|_| !until).and_then(|(sentence, end)| seconds_after(ctx, sentence, "for|lasts|lasting", end));
        // "Diana creates three spheres for @ShieldDuration@ seconds" comes before what it is about.
        hit.seconds = next.map(|(_, seconds)| seconds).or_else(|| (!until).then(|| lasting::shield(ctx)).flatten());
    }
}

/// Where the number of the shield ends in a sentence that has it.
fn place(sentence: &Sentence, source: &str) -> Option<usize> {
    markers(sentence).into_iter().find(|marker| marker.name == source).map(|marker| marker.range.end)
}
