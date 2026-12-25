use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Stacking {
        counted: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "StackDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::Mark {
        applied: &[Cast(W)],
        spent: &[Attack, Cast(Q), Cast(E), Cast(R)],
        seconds: None,
        hits: &[Take("W", "Damage")],
    },
];
