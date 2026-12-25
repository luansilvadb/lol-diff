use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

// Attacks build the stacks an ability detonates.
pub const PIECES: &[Piece] = &[Piece::Stored {
    counted: &[Attack],
    release: Some(Q),
    max: Some(Of("W", "MaxStacks")),
    seconds: Some(Of("W", "DebuffDuration")),
    while_held: &[],
    first: &[],
    each: &[Take("W", "PercentHPPerStack")],
    at_max: None,
}];
