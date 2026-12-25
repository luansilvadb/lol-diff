use gamedata::kit::When::Total;

use super::super::super::piece::{Fix, Piece, Take};

// The dagger she picks up after placing it.
pub const PIECES: &[Piece] = &[
    Piece::AfterCast { seconds: None, hits: &[Take("P", "TotalDamage")] },
    // The figures per knife restate the figures for the whole channel.
    Piece::Fix(Fix::When("R", "DamageCalc", Total)),
    Piece::Fix(Fix::When("R", "ADDamageCalc", Total)),
];
