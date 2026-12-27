use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Goes, Num, Piece};

// Grows with the distance the wave has travelled.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::UpTo("R", Slow, Num::Of("R", "MaxSlowDuration"))),
    // The wave goes from one to the next: one friend and one enemy are always there.
    Piece::Goes(Goes::To("W", "TotalHeal", Whom::AllyOrSelf)),
    // The bubble rises and falls, however far it goes.
    Piece::Fix(Fix::Flight("Q", "NamiQMissile")),
    // The three blows are the ally's, herself when there is none.
    Piece::Goes(Goes::To("E", "TotalDamage", Whom::AllyOrSelf)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
    Piece::Fix(Fix::ControlNeeds("R", Slow, Far)),
];
