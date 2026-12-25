use gamedata::kit::Trigger::AbilityHit;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "Tier3_Burn", IfCondition)),
    Piece::Counter {
        name: "DragonPractice",
        stacks: Some("{32bcea5d}"),
        per: &[AbilityHit],
        max: None,
        boosts_of: None,
        gains: &[],
    },
];
