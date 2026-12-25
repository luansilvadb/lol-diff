use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

// Awakened versions.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "EmpoweredLightningBonusMax", IfCondition)),
    Piece::Fix(Fix::When("W", "RecastShield", IfCondition)),
    Piece::Fix(Fix::When("W", "RecastHeal", IfCondition)),
    Piece::Fix(Fix::When("W", "LifeOnHitAwakened", IfCondition)),
    Piece::Fix(Fix::When("R", "PercentHPBlast", IfCondition)),
];
