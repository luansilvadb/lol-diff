use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::AfterCast { seconds: Some(Of("P", "Duration")), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::When("Q", "MaxStackHealing", AtBest)),
];
