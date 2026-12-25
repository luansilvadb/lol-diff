use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::Trigger::Takedown;

use super::super::super::piece::{Fix, Gain, Num, Piece};

pub const PIECES: &[Piece] = &[
    // The two readings are one the passive times and one that stacks: only the first stays.
    Piece::Fix(Fix::DropBoost("P", AttackSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackSpeed, value: "SheenSpeedPerStack", less: None },
        Some(Num::Of("P", "SheenDuration")),
    )),
    Piece::Counter {
        name: "Lavender",
        stacks: Some("{7f3c01cf}"),
        per: &[Takedown],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "AttackSpeedPerStack", less: None }],
    },
];
