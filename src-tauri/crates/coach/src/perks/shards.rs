//! The stat shards there are to choose from: one of each row, and always three together.

use crate::tested::Allowed;

/// The game's three rows, which the sheets do not tell.
const ROWS: [[u32; 3]; 3] = [[5008, 5005, 5007], [5008, 5010, 5001], [5011, 5013, 5001]];

/// Every three the game accepts and `allowed` lets through, or all of them where that leaves none:
/// a table from before the rows changed has nothing to say of the ones there are now.
pub(crate) fn shards(allowed: &Allowed) -> Vec<Vec<u32>> {
    let [first, second, third] = ROWS;
    let two = first.iter().flat_map(|&a| second.map(|b| [a, b]));
    let all: Vec<Vec<u32>> = two
        .flat_map(|[a, b]| third.map(|c| vec![a, b, c]))
        .collect();
    let tried = all.iter().filter(|three| allowed.shards(three));
    let tried: Vec<Vec<u32>> = tried.cloned().collect();
    if tried.is_empty() {
        all
    } else {
        tried
    }
}
