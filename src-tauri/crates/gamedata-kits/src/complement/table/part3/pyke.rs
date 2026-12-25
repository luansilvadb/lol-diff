use super::super::super::piece::{Fix, Piece};

// Where the tooltip writes one hit once for each way of casting, only one way happens.
pub const PIECES: &[Piece] = &[Piece::Fix(Fix::Single("Q", "TotalDamage"))];
