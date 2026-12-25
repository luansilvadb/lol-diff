use gamedata::kit::Slot::R;

use super::super::super::piece::{Piece, Take};

pub const PIECES: &[Piece] = &[Piece::WhileReady { slot: R, hits: &[Take("R", "PassiveDamage")] }];
