use gamedata::kit::ControlKind::Pull;
use gamedata::kit::Slot::R;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Shatters { slot: R, needs: None },
    Piece::WhileReady { slot: R, hits: &[Take("R", "PassiveDamage")] },
    Piece::Lifeline {
        below: Of("P", "HealthThreshold"),
        cooldown: ("P", "Cooldown"),
        hits: &[Take("P", "ShieldAmount")],
    },
    // Neither makes him stop: the records time the animation.
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::Fix(Fix::CastTime("E", Said(0))),
    // Held until he lets go, in no file.
    Piece::Fix(Fix::Lasts("Q", Pull, Hundredths(65))),
];
