use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The passive speed is gone for as long as someone hits him.
    Piece::Fix(Fix::ConditionalBoost("W", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "ActiveMoveSpeedBonus*100", less: None },
        Some(Of("W", "ActiveMoveSpeedBuffDuration")),
    )),
    // A new dart renews the poison, it does not add another.
    Piece::Fix(Fix::Drop("E", "TotalDotDamage")),
    Piece::Fix(Fix::Add("E", Magic, "TickCalculatedDamage", Always)),
    Piece::Fix(Fix::Every("E", "TickCalculatedDamage", Of("E", "TickFrequency"), Some(Of("E", "PoisonDuration")))),
    Piece::Stored {
        counted: &[Attack],
        release: None,
        max: Some(Said(1)),
        seconds: Some(Of("E", "PoisonDuration")),
        while_held: &[Take("E", "TickCalculatedDamage")],
        first: &[],
        each: &[],
        at_max: None,
    },
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "DebuffDuration"))),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    Piece::Goes(Goes::Shared("E", "Poisoned")),
    Piece::Goes(Goes::Shared("R", "Poisoned")),
];
