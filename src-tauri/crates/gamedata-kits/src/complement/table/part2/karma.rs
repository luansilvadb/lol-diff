use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

// The shield of the allies around is not a second one on herself.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Drop("R", "REBonusShieldArea")),
    // The mantra empowers one of the keys: the first is the one counted.
    Piece::Fix(Fix::When("R", "RWHealAmount", IfCondition)),
    Piece::Fix(Fix::When("R", "REBonusShield", IfCondition)),
];
