use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Mark {
        applied: &[Cast(Q), Cast(E), Cast(R)],
        spent: &[Attack, Cast(R)],
        seconds: Some(Of("P", "DebuffDuration")),
        hits: &[Take("P", "TotalDamage")],
    },
    // The barrier shields her going out and coming back.
    Piece::Fix(Fix::Count("W", "TotalShieldTT", Said(2))),
];
