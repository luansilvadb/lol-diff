use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Hit};

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Hundredths, Said};

pub const PIECES: &[Piece] = &[
    // The times and the counts are the tooltip's words.
    Piece::Stored {
        counted: &[AbilityHit],
        release: None,
        max: Some(Said(3)),
        seconds: Some(Said(4)),
        while_held: &[Take("P", "PercentHealthDamage")],
        first: &[],
        each: &[],
        at_max: None,
    },
    every_nth(&[AbilityHit], Said(3), &[Take("P", "ExplosionDamage")]),
    // Only on a target already ablaze.
    Piece::Primed {
        counted: &[Hit(W), Hit(E), Hit(R)],
        needs: Said(1),
        seconds: Some(Said(4)),
        on: &[Hit(Q)],
        hits: &[],
        controls: &[("Q", Stun)],
    },
    // Of the first throw and five bounces at most, a lone target takes every other one.
    Piece::Fix(Fix::Count("R", "TotalDamage", Said(3))),
    // The pillar rises a moment after the ground glows, in no file.
    Piece::Fix(Fix::LandsAfter("W", Hundredths(63))),
    // From one who burns, as whoever fights him does, it jumps to those around.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Area)),
];
