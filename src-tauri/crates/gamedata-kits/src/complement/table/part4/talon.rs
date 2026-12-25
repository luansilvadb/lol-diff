use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{every_nth, Num, Piece, Take};

use Num::Said;

// Three wounds from his abilities, then the attack that makes them bleed.
pub const PIECES: &[Piece] = &[every_nth(&[Cast(Q), Cast(W), Cast(R)], Said(3), &[Take("P", "BleedDamage")])];
