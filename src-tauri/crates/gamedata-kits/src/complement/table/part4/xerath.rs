use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Times("R", "TooltipTotalDamage", "NumberOfShots")),
    Piece::Fix(Fix::Times("R", "RampDamageCalc", "NumberOfShots")),
];
