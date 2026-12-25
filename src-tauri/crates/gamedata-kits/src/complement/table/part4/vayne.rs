use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack, Cast(E)],
    every: Said(3),
    hits: &[Take("W", "TotalDamage")],
    per_stack: &[],
    controls: &[],
}];
