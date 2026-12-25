use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[Piece::EveryNth {
    counted: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
    every: Of("P", "MaxStacks"),
    hits: &[Take("P", "TotalDamage")],
    per_stack: &[],
    controls: &[],
}];
