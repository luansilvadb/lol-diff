use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[Piece::Fix(Fix::When("Q", "TotalMissileDamageEmpowered", AtBest))];
