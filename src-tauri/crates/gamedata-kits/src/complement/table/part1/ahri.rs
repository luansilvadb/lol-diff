use super::super::super::piece::{Fix, Num, Piece};

use Num::Said;

pub const PIECES: &[Piece] = &[
    // Three flames: the first in full, the other two weaker.
    Piece::Fix(Fix::Count("W", "MultiFireDamage", Said(2))),
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::Fix(Fix::Times("R", "RCalculatedDamage", "RMaxCasts")),
];
