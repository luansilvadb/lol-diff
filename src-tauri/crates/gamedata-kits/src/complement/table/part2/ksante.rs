use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[Piece::Mark {
    applied: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
    spent: &[Attack],
    seconds: Some(Of("P", "MarkDuration")),
    hits: &[Take("P", "FlatDamage")],
}];
