use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

// Jab, then the hook: every second punch hits harder.
pub const PIECES: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack],
    every: Of("P", "NumHits"),
    hits: &[Take("P", "RightPunchBonus")],
    per_stack: &[],
    controls: &[],
}];
