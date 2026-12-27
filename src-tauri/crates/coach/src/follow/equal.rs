//! What is held equal between two people before what they made is held against how it went.

use super::told::Told;
use crate::matches::bends;

/// The minute, my gold, my gold over the lane opponent, that of my team over the other, my level, how
/// strong the ten champions are, and how common what I made is.
pub const FIGURES: usize = 7;
/// The last one is only held equal where it is asked for.
const COMMON: usize = FIGURES - 1;
/// Places where the effect of a figure may bend.
const BENDS: usize = 4;
pub(super) const WIDTH: usize = FIGURES * (1 + BENDS);

/// For each of `all`, what is held equal: columns of zeros are not.
pub(super) fn equal(all: &[&Told], common: bool) -> Vec<[f64; WIDTH]> {
    let mut out = vec![[0.0; WIDTH]; all.len()];
    let kept = if common { FIGURES } else { COMMON };
    for at in 0..kept {
        let column: Vec<f64> = all.iter().map(|one| one.equal[at]).collect();
        let bends: [f64; BENDS] = bends(&column);
        for (row, value) in out.iter_mut().zip(column) {
            row[at] = value;
            for (n, bend) in bends.iter().enumerate() {
                row[FIGURES + at * BENDS + n] = (value - bend).max(0.0);
            }
        }
    }
    out
}
