//! How a group differs from others like it, with the doubt of both: the ones it is compared with
//! are drawn from the same matches, and are not certain either.

use std::collections::BTreeMap;

use super::score::{spread, Score};

/// A figure of somebody in a fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sample<K> {
    pub game: u32,
    /// What it is only compared within: a lane, or a champion with as many items.
    pub key: K,
    pub figure: f64,
    /// Whether it is one of the group.
    pub has: bool,
}

/// Fewer to compare with than this say nothing.
const LEAST: usize = 5;

/// The mean of the group over the mean of the others with the same key, each key counting for as
/// many of the group as it has. `None` when there is nobody to compare with.
pub(super) fn against<K: Ord + Copy>(all: &[Sample<K>]) -> Option<Score> {
    // By key: sum and count of the group, then of the others.
    let mut sums: BTreeMap<K, [(f64, usize); 2]> = BTreeMap::new();
    for one in all {
        let sum = &mut sums.entry(one.key).or_default()[usize::from(!one.has)];
        *sum = (sum.0 + one.figure, sum.1 + 1);
    }
    sums.retain(|_, [group, others]| group.1 > 0 && others.1 >= LEAST);
    let count: usize = sums.values().map(|[group, _]| group.1).sum();
    if count == 0 {
        return None;
    }
    let total = count as f64;
    let usual = |others: &(f64, usize)| others.0 / others.1 as f64;
    let over = sums
        .values()
        .map(|[group, others]| group.0 - usual(others) * group.1 as f64);
    let mean = over.sum::<f64>() / total;
    // What each match pulls the answer by.
    let mut pulls: BTreeMap<u32, f64> = BTreeMap::new();
    for one in all {
        let Some([group, others]) = sums.get(&one.key) else {
            continue;
        };
        let off = one.figure - usual(others);
        let pull = match one.has {
            true => off - mean,
            false => -off * group.1 as f64 / others.1 as f64,
        };
        *pulls.entry(one.game).or_default() += pull / total;
    }
    Some(Score {
        mean,
        doubt: spread(pulls.values().copied()),
        count,
    })
}
