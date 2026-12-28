//! How often each thing that may be recommended was tried, in a thousand of the matches: what tells
//! by how much a rarer choice has to be ahead. `shares.rs` counts it, `handicap.rs` asks it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::table::ALL;

/// Ids, or numbers standing for more than one, and their shares.
pub type Shares = BTreeMap<u32, u32>;

/// Of a champion in a lane. Each part comes from a count of its own, and one that is empty says
/// nothing: whoever reads it goes by all the lanes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<Vec<u32>>", into = "Vec<Vec<u32>>")]
pub struct Usage {
    /// In the order of the lists of `Tried` of the same names.
    pub items: Vec<u32>,
    pub first: Vec<u32>,
    pub second: Vec<u32>,
    /// The boots that are not `unworn`.
    pub boots: Shares,
    pub keystones: Shares,
    pub spells: Shares,
    /// The abilities finished first and second, by the numbers of `Keys::pairs`.
    pub pairs: Shares,
    pub begins: Shares,
    /// Three shards as one number, as `Outset` writes them.
    pub shards: Shares,
}

/// Those that are not in the order of another list are written as id, share, id, share.
impl From<Vec<Vec<u32>>> for Usage {
    fn from(lists: Vec<Vec<u32>>) -> Usage {
        let mut lists = lists.into_iter();
        let mut next = || lists.next().unwrap_or_default();
        let shares = |flat: Vec<u32>| -> Shares {
            let (pairs, _) = flat.as_chunks::<2>();
            pairs.iter().map(|&[id, share]| (id, share)).collect()
        };
        Usage {
            items: next(),
            first: next(),
            second: next(),
            boots: shares(next()),
            keystones: shares(next()),
            spells: shares(next()),
            pairs: shares(next()),
            begins: shares(next()),
            shards: shares(next()),
        }
    }
}

impl From<Usage> for Vec<Vec<u32>> {
    fn from(one: Usage) -> Vec<Vec<u32>> {
        let flat = |all: Shares| all.into_iter().flat_map(<[u32; 2]>::from).collect();
        vec![
            one.items,
            one.first,
            one.second,
            flat(one.boots),
            flat(one.keystones),
            flat(one.spells),
            flat(one.pairs),
            flat(one.begins),
            flat(one.shards),
        ]
    }
}

/// The part that `get` reads, of the lane where it says anything, or else of all of them.
pub(super) fn told<'u, T: ?Sized>(
    all: Option<&'u BTreeMap<String, Usage>>,
    lane: &str,
    get: impl Fn(&'u Usage) -> &'u T,
    empty: impl Fn(&T) -> bool,
) -> Option<&'u T> {
    let all = all?;
    let here = all.get(lane).map(&get).filter(|part| !empty(part));
    here.or_else(|| all.get(ALL).map(&get).filter(|part| !empty(part)))
}
