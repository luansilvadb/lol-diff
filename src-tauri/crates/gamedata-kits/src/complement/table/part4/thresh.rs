use gamedata::kit::BoostStat::{AbilityPower, Armor};

use super::super::super::piece::{Fix, Gain, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    // Souls are picked up off the ground, so no action of a fight counts them.
    Piece::Counter {
        name: "Souls",
        stacks: Some("{5fbfbf13}"),
        per: &[],
        max: None,
        boosts_of: None,
        gains: &[
            Gain { at: "ThreshPassiveSouls", stat: Armor, value: "StatValuePerSoul", less: None },
            Gain { at: "ThreshPassiveSouls", stat: AbilityPower, value: "StatValuePerSoul", less: None },
        ],
    },
];
