use gamedata::kit::Slot::Q;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Said;

pub const PIECES: &[Piece] = &[
    Piece::Boomerang { slot: Q, held: Said(2), flight: Num::Flight("DravenSpinningReturn") },
    // The axes hit going and coming back.
    Piece::Fix(Fix::Count("R", "RCalculatedDamage", Said(2))),
];
