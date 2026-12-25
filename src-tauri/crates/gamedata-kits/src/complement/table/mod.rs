//! Which champion is made of which pieces. The only place with champion names, split in four
//! runs of the alphabet with an index each.

mod part1;
mod part2;
mod part3;
mod part4;

use super::piece::Piece;

pub fn pieces(champion: &str) -> &'static [Piece] {
    part1::pieces(champion)
        .or_else(|| part2::pieces(champion))
        .or_else(|| part3::pieces(champion))
        .or_else(|| part4::pieces(champion))
        .unwrap_or(&[])
}
