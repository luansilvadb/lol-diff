//! Which typical champion takes an unknown seat in each of the line-ups that are averaged.
//!
//! Trying every combination would multiply without end: nine unknown seats of five champions are
//! two million fights. Instead there are a few line-ups, and in each one every unknown seat takes
//! another part of its lane's cast, a different way round for each seat: every champion is met
//! about as often as its share says, against changing company.

use crate::typical::Extra;

/// Line-ups averaged when somebody is unknown. The cost of a question grows with it and with
/// nothing else.
pub(crate) const LINEUPS: usize = 5;

/// How far into its part of the cast each seat looks: steps of the golden ratio leave no two
/// seats looking at the same places.
const GOLDEN: f64 = 0.618_033_988_749_895;

/// How far through its builds a champion goes the `times`th time it takes a seat, 0 to 1.
pub(super) fn turn(seat: usize, times: usize) -> f64 {
    (0.5 + (seat + times) as f64 * GOLDEN).fract()
}

/// The champions of `cast` for `count` line-ups of the seat numbered `seat`, as evenly as their
/// shares allow. `count` is a prime, so that every seat goes through all the parts.
pub(crate) fn draws(cast: &[Extra], seat: usize, count: usize) -> Vec<Option<&str>> {
    let count = count.max(1);
    let total: f64 = cast.iter().map(|extra| extra.share).sum();
    let step = 1 + seat % (count - 1).max(1);
    let within = (0.5 + seat as f64 * GOLDEN).fract();
    let pick = |lineup: usize| {
        let turn = (lineup * step + seat) % count;
        let target = (turn as f64 + within) / count as f64 * total;
        let mut sum = 0.0;
        let found = cast.iter().find(|extra| {
            sum += extra.share;
            sum >= target
        });
        found.or(cast.last()).map(|extra| extra.champion.as_str())
    };
    (0..count).map(pick).collect()
}
