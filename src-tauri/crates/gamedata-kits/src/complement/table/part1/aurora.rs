use gamedata::kit::Trigger::{AnyCast, Attack};

use super::super::super::piece::{every_nth, Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[every_nth(&[Attack, AnyCast], Said(3), &[Take("P", "ProcDamage")])];
