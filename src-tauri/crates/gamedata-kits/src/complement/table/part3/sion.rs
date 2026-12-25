use gamedata::kit::BoostStat;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("W", "TotalDamage", Always)),
    Piece::Fix(Fix::DropBoost("W", BoostStat::Health)),
    // Stacks come from farming: a takedown is worth more than the one stack it would add.
    Piece::Counter {
        name: "SoulFurnaceKills",
        stacks: None,
        per: &[],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "W", stat: BoostStat::Health, value: "HPPerKill", less: None }],
    },
];
