use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{every_nth, Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[every_nth(&[Attack], Said(3), &[Take("P", "TotalDamage")])];
