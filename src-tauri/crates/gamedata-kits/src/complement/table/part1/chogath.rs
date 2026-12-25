use gamedata::kit::BoostStat::Health;
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Gain, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoost("R", Health)),
    Piece::Counter {
        name: "FeastStacks",
        stacks: Some("{8682fc00}"),
        per: &[Cast(R)],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "R", stat: Health, value: "RHealthPerStack", less: None }],
    },
];
