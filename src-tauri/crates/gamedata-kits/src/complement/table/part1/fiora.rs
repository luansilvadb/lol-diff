use super::super::super::piece::{Fix, Piece};

// Two empowered attacks: the second is the one that crits.
pub const PIECES: &[Piece] = &[Piece::Fix(Fix::ReplacesAttack("E", "AttackTwopercentTAD"))];
