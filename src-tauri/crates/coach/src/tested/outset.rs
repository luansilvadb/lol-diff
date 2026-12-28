//! What real players have tried to begin a match with: the first thing they buy, and their three
//! stat shards. The shards go by all three at once: each row on its own would let through three
//! that nobody takes together.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::lanes::{by_lane, ByLane};
use super::table::Enough;

/// The matches of a champion, how many of them began with each item, and how many had each three
/// shards, by row and written `5008-5008-5001`.
type Of = (u32, BTreeMap<u32, u32>, BTreeMap<String, u32>);

/// What was counted, each under `champion|LANE`.
pub type Begun = BTreeMap<String, Of>;

/// The ids of the shards begin here, and two digits tell them apart.
const SHARDS: u32 = 5000;
const DIGITS: u32 = 100;

/// What was tried with a champion in a lane. A list that is empty refuses nothing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "(Vec<u32>, Vec<u32>)", into = "(Vec<u32>, Vec<u32>)")]
pub struct Outset {
    /// Starting items and the jungle's. The one of a support is given and not bought: no count
    /// has it, and nothing is said of it.
    pub items: Vec<u32>,
    /// One of each row.
    pub shards: Vec<[u32; 3]>,
}

/// As they are written, there being thousands, three shards are one number: 80801 is 5008, 5008
/// and 5001.
impl From<(Vec<u32>, Vec<u32>)> for Outset {
    fn from((items, shards): (Vec<u32>, Vec<u32>)) -> Outset {
        let three = |all: u32| {
            [all / DIGITS / DIGITS, all / DIGITS % DIGITS, all % DIGITS].map(|id| SHARDS + id)
        };
        Outset {
            items,
            shards: shards.into_iter().map(three).collect(),
        }
    }
}

/// The one number three shards are written as.
pub(super) fn code(three: [u32; 3]) -> u32 {
    let digits = |id: u32| id.saturating_sub(SHARDS) % DIGITS;
    three
        .into_iter()
        .fold(0, |sum, id| sum * DIGITS + digits(id))
}

impl From<Outset> for (Vec<u32>, Vec<u32>) {
    fn from(outset: Outset) -> Self {
        let shards = outset.shards.into_iter().map(code);
        (outset.items, shards.collect())
    }
}

/// The three shards of `text`, when they are three and ids of shards.
pub(super) fn three(text: &str) -> Option<[u32; 3]> {
    let ids = text.split('-').map(|id| id.parse::<u32>().ok());
    let ids: Vec<u32> = ids.collect::<Option<_>>()?;
    let right = ids.iter().all(|id| (SHARDS..SHARDS + DIGITS).contains(id));
    ids.try_into().ok().filter(|_| right)
}

pub(super) fn add(sum: &mut Of, more: &Of) {
    sum.0 += more.0;
    for (&id, times) in &more.1 {
        *sum.1.entry(id).or_default() += times;
    }
    for (shards, times) in &more.2 {
        *sum.2.entry(shards.clone()).or_default() += times;
    }
}

/// Makes the part of the table that is about how a match begins. `items` are all that may be
/// recommended to begin with: many buy a plain part instead, and nobody is ever told to.
pub fn begun(counted: &Begun, items: &[u32]) -> ByLane<Outset> {
    let tried = |(matches, bought, shards): &Of, enough: &Enough| {
        let often = |times: u32| enough.often(times, *matches);
        let bought = bought.iter().filter(|(_, &times)| often(times));
        let shards = shards.iter().filter(|(_, &times)| often(times));
        Outset {
            items: bought
                .map(|(&id, _)| id)
                .filter(|id| items.contains(id))
                .collect(),
            shards: shards.filter_map(|(text, _)| three(text)).collect(),
        }
    };
    by_lane(counted, (|of| of.0, add), tried)
}
