use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    every_nth(&[Attack], Said(3), &[Take("W", "PassiveBonusDamageCalc")]),
    // The cast's speed is the one counted; the passive's comes with its third attack only.
    Piece::Fix(Fix::DropBoost("W", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "PassiveHaste", less: None },
        Some(Of("W", "PassiveHasteDuration")),
    )),
    Piece::Fix(Fix::ConditionalBoost("W", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "Haste", less: None },
        Some(Of("W", "HasteDuration")),
    )),
];
