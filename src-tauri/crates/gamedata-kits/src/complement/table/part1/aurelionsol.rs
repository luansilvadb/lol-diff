use gamedata::kit::Trigger::AbilityHit;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

// The falling star is the upgrade of the stardust.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("R", "R2Damage", IfCondition)),
    Piece::Fix(Fix::When("R", "ShockwaveDamage", IfCondition)),
    Piece::Counter {
        name: "Stardust",
        stacks: Some("{c9372c6b}"),
        per: &[AbilityHit],
        max: None,
        boosts_of: None,
        gains: &[],
    },
];
