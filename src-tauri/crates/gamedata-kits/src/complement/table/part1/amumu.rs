use gamedata::kit::HitKind::True;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    // Cursed enemies take that share of magic damage again as true damage.
    Piece::Fix(Fix::AddShareOfDealt("P", True, "DamageAmp")),
];
