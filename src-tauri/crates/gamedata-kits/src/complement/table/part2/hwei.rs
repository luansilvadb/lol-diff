use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Trigger::AnyCast;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Mark {
        applied: &[AnyCast],
        spent: &[AnyCast],
        seconds: Some(Of("P", "Duration")),
        hits: &[Take("P", "TotalDamage")],
    },
    // One of the three spells of the key is cast, not all.
    Piece::Fix(Fix::Drop("E", "Tooltip_EWDamage")),
    Piece::Fix(Fix::Drop("E", "Tooltip_EEDamage")),
    // One subject per cast: the first of each palette is the one counted.
    Piece::Fix(Fix::When("Q", "Tooltip_QWDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QEDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QEDamagePerSecond", IfCondition)),
    Piece::Fix(Fix::When("W", "Tooltip_WWShieldAmount", IfCondition)),
    // The current lasts as long as its own area, not as the lights of another spell.
    Piece::Fix(Fix::DropBoost("W", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "Tooltip_WQMoveSpeed", less: None },
        Some(Of("W", "Tooltip_WQAreaDuration")),
    )),
];
