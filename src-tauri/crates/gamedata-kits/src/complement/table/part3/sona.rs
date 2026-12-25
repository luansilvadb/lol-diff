use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

// The chord comes every third spell.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "TotalStaccatoDamage", IfCondition)),
    Piece::EveryNth {
        counted: &[Cast(Q), Cast(W), Cast(E)],
        every: Num::Of("P", "PowerChordPassiveCountMax"),
        hits: &[Take("P", "PowerChordDamage")],
        per_stack: &[],
        controls: &[],
    },
];
