use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[Piece::Fix(Fix::When("E", "DetonationDamage", IfCondition))];
