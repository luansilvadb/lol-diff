use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    // The death explosion is no part of a duel.
    Piece::Fix(Fix::When("P", "PassiveDamage", IfCondition)),
    Piece::Fix(Fix::DropBoosts("P")),
];
