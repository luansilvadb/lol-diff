use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Piece};

// The ultimate empowers one of the basic keys: the rockets are the one taken.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("R", "WUltDamage", IfCondition)),
    Piece::Fix(Fix::When("R", "WUltTotalDamage", Always)),
    Piece::Fix(Fix::When("R", "QUltDamageBeam", IfCondition)),
    Piece::Fix(Fix::When("R", "EUltDamage", IfCondition)),
];
