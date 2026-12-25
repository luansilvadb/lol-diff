use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("P", "PassiveHealPercent", IfCondition)),
    Piece::Counter {
        name: "SoulFragment",
        stacks: None,
        per: &[Cast(W), Cast(E)],
        max: None,
        boosts_of: None,
        gains: &[],
    },
];
