use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Trigger::Hit;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Said;

pub const PIECES: &[Piece] = &[
    Piece::Boomerang { slot: Q, held: Said(2), flight: Num::Flight("DravenSpinningReturn") },
    // The axes hit going and coming back.
    Piece::Fix(Fix::Count("R", "RCalculatedDamage", Said(2))),
    // Each axe that lands and is caught.
    Piece::Fix(Fix::Renewed("W", Hit(Q))),
    Piece::Fix(Fix::CastTime("Q", Said(0))),
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::Fix(Fix::Explained("P", "mechanic")),
    Piece::Counter {
        name: "Adoration",
        stacks: Some("{577427b5}"),
        per: &[Hit(Q)],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    Piece::ExecuteUnder { slot: R, at: "R", health: "RPassiveTrueDamage" },
];
