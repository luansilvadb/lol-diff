use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The ultimate spends the mark and leaves a new one.
    Piece::Mark {
        applied: &[Cast(Q), Cast(E), Cast(R)],
        spent: &[Attack, Cast(R)],
        seconds: Some(Of("P", "DebuffDuration")),
        hits: &[Take("P", "TotalDamage")],
    },
    // The barrier shields her going out and coming back.
    Piece::Fix(Fix::Count("W", "TotalShieldTT", Said(2))),
    // Only as long as the light stays, if she lets it.
    Piece::Fix(Fix::UpTo("E", Slow, Of("E", "SlowZoneDuration"))),
    // The record times the whole animation: the ray leaves after a second.
    Piece::Fix(Fix::CastTime("R", Said(1))),
];
