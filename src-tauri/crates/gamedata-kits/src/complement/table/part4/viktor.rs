use gamedata::kit::ControlKind::Stun;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    // Only after staying in the field.
    Piece::Fix(Fix::Conditional("W", Stun)),
];
