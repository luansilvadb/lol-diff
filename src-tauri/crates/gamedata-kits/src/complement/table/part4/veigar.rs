use gamedata::kit::BoostStat::AbilityPower;
use gamedata::kit::Trigger::{AbilityHit, Takedown};

use super::super::super::piece::{Fix, Gain, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Counter {
        name: "PhenomenalEvil",
        stacks: None,
        per: &[AbilityHit, Takedown],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AbilityPower, value: "APPerStack", less: None }],
    },
];
