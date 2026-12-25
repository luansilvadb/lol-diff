use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    // Get Excited needs a takedown.
    Piece::Fix(Fix::DropBoosts("P")),
];
