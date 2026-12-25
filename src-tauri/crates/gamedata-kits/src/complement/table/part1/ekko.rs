use gamedata::kit::Trigger::{AnyCast, Attack};

use super::super::super::piece::{Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack, AnyCast],
    every: Said(3),
    hits: &[Take("P", "ThreeHitDamage")],
    per_stack: &[],
    controls: &[],
}];
