use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack],
    every: Said(5),
    hits: &[Take("W", "TotalDamagePassive")],
    per_stack: &[],
    controls: &[],
}];
