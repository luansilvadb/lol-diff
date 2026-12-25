use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

pub const PIECES: &[Piece] = &[
    // The passive makes the next basic ability the Mortal Will version listed on each key.
    Piece::Empower { counted: &[Attack, AbilityHit], every: Num::Of("P", "ActionsToEmpower") },
    Piece::Fix(Fix::When("Q", "HoldDamageCalc", IfCondition)),
    Piece::Fix(Fix::When("Q", "EmpoweredDamageCalc", IfCondition)),
];
