//! Which matches a figure may be fitted to, and which are kept hidden to try it on.

use std::collections::BTreeSet;

use crate::draw::Draw;

/// Matches by their place in the list. The ten of a match, at whatever minute, are always on the
/// same side.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Halves {
    pub fit: BTreeSet<u32>,
    pub hidden: BTreeSet<u32>,
}

/// Deals `count` of the matches, or all of them, in two halves. The same seed always deals the
/// same.
pub fn fold(games: usize, count: Option<usize>, seed: u64) -> Halves {
    let mut order = Draw::new(seed).shuffled(games).into_iter();
    let count = count.unwrap_or(games).min(games);
    let mut half = |size: usize| order.by_ref().take(size).map(|at| at as u32).collect();
    Halves {
        fit: half(count / 2),
        hidden: half(count - count / 2),
    }
}
