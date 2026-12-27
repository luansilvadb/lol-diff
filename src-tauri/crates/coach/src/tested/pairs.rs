//! Which of the items tried with a champion do not go together: whoever builds one of them leaves
//! the other out. Each is asked about on its own everywhere else, and a champion played in two ways
//! would get half a build of each.

use std::collections::BTreeMap;

use advisor::Apart;

use super::table::Enough;

/// Matches in which the same player finished both items of a pair, under `champion|LANE` and then
/// by the pair: the lower id times this, and the other. One that is not there never happened.
const FIRST: u32 = 10_000;
pub type Pairs = BTreeMap<String, BTreeMap<u32, u32>>;

/// The pairs of `items`, all of them tried in the lane, that hardly anybody finished in the same
/// match. `times` is how many of `matches` had each item. By chance alone a pair comes up as often
/// as one item does among those who have the other; where that is a handful, nothing is proven.
pub(super) fn apart(
    (matches, times): (u32, &BTreeMap<u32, u32>),
    both: &BTreeMap<u32, u32>,
    items: &[u32],
    enough: &Enough,
) -> Apart {
    let of = |id: u32| f64::from(times.get(&id).copied().unwrap_or(0));
    let refused = |&(a, b): &(u32, u32)| {
        let expected = of(a) * of(b) / f64::from(matches.max(1));
        let found = f64::from(both.get(&(a * FIRST + b)).copied().unwrap_or(0));
        expected >= enough.expected && 100.0 * found < enough.together * expected
    };
    let pairs = items.iter().flat_map(|&a| {
        let others = items.iter().filter(move |&&b| a < b);
        others.map(move |&b| (a, b))
    });
    Apart(pairs.filter(refused).collect())
}
