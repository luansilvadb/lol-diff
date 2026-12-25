use gamedata::kit::ControlKind::{Ground, Slow, Suppress};

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

// Devouring an enemy suppresses them; the slow and the grounding are his own.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropControl("R", Ground)),
    Piece::Fix(Fix::AddControl("R", Suppress, Of("R", "EnemyDuration"))),
];
