use gamedata::kit::BoostStat::AttackSpeed;

use super::super::super::piece::{Fix, Gain, Num, Piece};

// The standard gives him, near it, once more what he always has.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("E")),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: AttackSpeed, value: "BaseAuraAS*100", less: None },
        Some(Num::Of("E", "Effect4Amount")),
    )),
    Piece::Fix(Fix::Grant(Gain { at: "E", stat: AttackSpeed, value: "PermanentAttackSpeed*100", less: None })),
    Piece::Fix(Fix::NoCast(&["W", "E", "R"])),
    // The records hold the animation, which ends before he can act.
    Piece::Fix(Fix::CastTime("Q", Num::Hundredths(40))),
];
