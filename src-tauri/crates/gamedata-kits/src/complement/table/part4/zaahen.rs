use super::super::super::piece::{Fix, Piece};

// A bonus per stack, not a hit.
pub const PIECES: &[Piece] = &[Piece::Fix(Fix::Drop("P", "PercentBonusADCalc"))];
