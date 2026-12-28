//! Which orders of the abilities real players have tried with a champion: which is finished first
//! and which second, and where the first three points go.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::lanes::{by_lane, ByLane};
use super::table::Enough;

/// Ranks at which the count takes an ability to be finished, though a few have one more.
pub(crate) const FINISHED: u8 = 5;

/// Matches by keys. Q, W, E and R are the digits 1 to 4, and several keys are one number: 132 is
/// Q, then E, then W.
type Times = BTreeMap<u32, u32>;
/// Matches in which somebody finished a basic ability, and how many finished each one first, each
/// two of them first and second, and put the first three points in each way.
type Of = (u32, Times, Times, Times);

/// What was counted, each under `champion|LANE`.
pub type Ranked = BTreeMap<String, Of>;

/// What was tried with a champion in a lane, by those same numbers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "(Vec<u32>, Vec<u32>)", into = "(Vec<u32>, Vec<u32>)")]
pub struct Keys {
    /// The basic abilities finished first and second.
    pub pairs: Vec<u32>,
    /// The first three points.
    pub starts: Vec<u32>,
}

impl From<(Vec<u32>, Vec<u32>)> for Keys {
    fn from((pairs, starts): (Vec<u32>, Vec<u32>)) -> Keys {
        Keys { pairs, starts }
    }
}

impl From<Keys> for (Vec<u32>, Vec<u32>) {
    fn from(keys: Keys) -> Self {
        (keys.pairs, keys.starts)
    }
}

pub(super) fn add(sum: &mut Of, more: &Of) {
    sum.0 += more.0;
    let all = [&mut sum.1, &mut sum.2, &mut sum.3];
    for (sum, more) in all.into_iter().zip([&more.1, &more.2, &more.3]) {
        for (&keys, times) in more {
            *sum.entry(keys).or_default() += times;
        }
    }
}

fn tried((matches, first, pairs, starts): &Of, enough: &Enough) -> Keys {
    // Not every match lasts until a second ability is finished: each list is held against those
    // that got as far.
    let list = |all: &Times| -> Vec<u32> {
        let of = all.values().sum();
        let often = all.iter().filter(|(_, &times)| enough.often(times, of));
        often.map(|(&keys, _)| keys).collect()
    };
    let begins = |pair: &u32| {
        let times = first.get(&(pair / 10)).copied().unwrap_or(0);
        enough.often(times, *matches)
    };
    Keys {
        pairs: list(pairs).into_iter().filter(begins).collect(),
        starts: list(starts),
    }
}

/// Makes the part of the table that is about abilities.
pub fn ranked(counted: &Ranked) -> ByLane<Keys> {
    by_lane(counted, (|of| of.0, add), tried)
}
