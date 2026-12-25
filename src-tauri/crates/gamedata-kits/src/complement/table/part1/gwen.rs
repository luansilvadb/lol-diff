use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

// The passive's number left there is the cap of the heal, not what each hit restores.
pub const PIECES: &[Piece] =
    &[Piece::Fix(Fix::PerAttack("E", "OnHitDamage")), Piece::Fix(Fix::When("P", "healcap", IfCondition))];
