use gamedata::kit::ControlKind::Silence;
use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::Hit;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Bounded { at: "Q", value: "TotalPercentHealthDamage", least: Some("MinimumDamage"), most: None }),
    Piece::Fix(Fix::Bounded {
        at: "Q",
        value: "TotalPercentHealthDamageFeared",
        least: Some("MinimumDamage*2"),
        most: None,
    }),
    Piece::Fix(Fix::CastTime("W", Of("W", "DrainDuration"))),
    Piece::Fix(Fix::WrittenRefund { at: "W", on: Hit(W), percent: 60 }),
    // The middle of the slash alone.
    Piece::Fix(Fix::Conditional("E", Silence)),
    Piece::Fix(Fix::CastTime("R", Of("R", "ChannelTime"))),
];
