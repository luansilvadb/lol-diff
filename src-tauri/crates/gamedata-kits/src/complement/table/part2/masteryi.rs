use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack],
    every: Of("P", "AttackCount"),
    hits: &[Take("P", "TotalDamage")],
    per_stack: &[],
    controls: &[],
}];
