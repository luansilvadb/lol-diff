use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Said;

// The active gives the passive's bonuses for 8 seconds, whatever the enemy's health.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Boost(Gain { at: "W", stat: MoveSpeed, value: "PassiveMSBonus", less: None }, Some(Said(8)))),
    Piece::Fix(Fix::Boost(Gain { at: "W", stat: AttackSpeed, value: "PassiveASBonus", less: None }, Some(Said(8)))),
];
