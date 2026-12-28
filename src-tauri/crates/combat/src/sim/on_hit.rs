//! On-hit effects applied by something other than a basic attack. Each time counts as a hit for the
//! effects that count hits.

use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::Ledger;
use super::step::Step;
use super::sure::Blows;
use crate::outcome::Source;

/// Applies `share` of the on-hit effects of `i`, `on[k]` times on enemy `k`. Returns the hits.
pub(crate) fn apply<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    on: &[f64; MAX_SIDE],
    share: f64,
    blow: Blow,
) -> [f64; MAX_SIDE] {
    if share <= 0.0 {
        return [0.0; MAX_SIDE];
    }
    let shared = on.map(|times| times * share);
    for (source, hit) in &step.roster.units[i].offense.on_hit {
        let by = Source::Effect(usize::from(*source));
        step.volley(i, std::slice::from_ref(hit), &shared, blow, by);
    }
    // Weaker effects are still a hit, and a share above one is that many hits.
    on.map(|times| times * share.max(1.0))
}

/// Notes `hits` of slot `c`, applied by `blows` of it. What goes off by itself does so once the counting is over, so its
/// hits count in the next step.
pub(crate) fn note<L: Ledger>(
    step: &mut Step<L>,
    (i, c): (usize, usize),
    events: Option<&mut Events>,
    hits: [f64; MAX_SIDE],
    blows: Blows,
) {
    let slot = match events {
        Some(events) if step.roster.units[i].casts[c].trigger.is_none() => {
            return events.strike(c, &hits, blows);
        }
        Some(events) => &mut events.alone,
        None => &mut step.board.memory[i].struck,
    };
    for (slot, hits) in slot.iter_mut().zip(hits) {
        *slot += hits;
    }
}
