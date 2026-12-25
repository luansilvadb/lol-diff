use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] =
    &[Piece::Fix(Fix::PerAttack("Q", "Calc_Passive_Damage")), Piece::Fix(Fix::PerAttack("Q", "Calc_Damage"))];
