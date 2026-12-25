use gamedata::kit::ControlKind::Slow;

use super::super::super::piece::{Fix, Num, Piece};

// Grows with the distance the wave has travelled.
pub const PIECES: &[Piece] = &[Piece::Fix(Fix::UpTo("R", Slow, Num::Of("R", "MaxSlowDuration")))];
