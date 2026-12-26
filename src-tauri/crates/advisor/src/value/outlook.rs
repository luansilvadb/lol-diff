//! What each stretch of the match counts for, told to whoever weighs something other than items:
//! runes, spells and abilities are judged by the very clock the purchases are.

use super::clock::{trimmed, weight, CUTOFF, HORIZON, SCENE_CUTOFF};
use crate::lane::Lane;
use crate::stage::{scene_weights, Situation};

/// Looks a minute: the first levels go by in less than one.
const LOOKS: usize = 4;

/// A stretch of the match seen from now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Span {
    /// The minute that stands for it.
    pub minute: f64,
    /// Share of the whole value: all spans add up to 1.
    pub weight: f64,
    /// Fights of each kind a minute, already times `weight`.
    pub scenes: [f64; 3],
}

/// The match ahead cut at these minutes, which come in order. What comes before the first cut
/// belongs to the first span, and what comes after the last one to the last; a span that counts
/// for nothing is left out.
pub fn outlook(lane: Lane, now: f64, situation: &Situation, cuts: &[f64]) -> Vec<Span> {
    let last = cuts.len().saturating_sub(2);
    let mut spans = vec![Span::default(); last + 1];
    let ahead = |look: usize| (look as f64 + 0.5) / LOOKS as f64;
    let least = CUTOFF * weight(now, ahead(0));
    let looks = (0..HORIZON * LOOKS).map(|look| (now + ahead(look), weight(now, ahead(look))));
    let mut total = 0.0;
    for (minute, weight) in looks.take_while(|(_, weight)| *weight >= least) {
        let at = cuts.iter().rposition(|&cut| cut <= minute).unwrap_or(0);
        let Some(span) = spans.get_mut(at.min(last)) else {
            continue;
        };
        span.minute += weight * minute;
        span.weight += weight;
        let often = scene_weights(lane, now, situation, minute);
        for (sum, often) in span.scenes.iter_mut().zip(often) {
            *sum += weight * often;
        }
        total += weight;
    }
    spans.retain(|span| span.weight > 0.0);
    for span in &mut spans {
        span.minute /= span.weight;
        span.weight /= total;
        span.scenes = trimmed(span.scenes.map(|often| often / total), SCENE_CUTOFF);
    }
    spans
}
