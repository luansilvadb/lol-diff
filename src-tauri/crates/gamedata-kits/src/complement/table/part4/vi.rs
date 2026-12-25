use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{every_nth, Num, Piece, Take};

use Num::Past;

pub const PIECES: &[Piece] =
    &[every_nth(&[Attack], Past("W", "StacksBeforeEffect"), &[Take("W", "TotalDamageTooltip")])];
