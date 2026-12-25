use gamedata::kit::BoostStat::{Armor, MagicResist, MoveSpeed};
use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Target;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Building {
        counted: &[Attack],
        max: Some(Of("P", "StackCount")),
        seconds: Some(Of("P", "StackDuration")),
        hits: &[Take("P", "StackDamage")],
    },
    Piece::Fix(Fix::Drop("P", "StackDamageMax")),
    Piece::Fix(Fix::SelfToo("W", MoveSpeed)),
    // It only starts to decay once out of the field.
    Piece::Fix(Fix::BoostLasts("W", MoveSpeed, Of("W", "FieldDuration+SlowAndHasteDuration"))),
    // Hers only while the Ball is on her.
    Piece::Fix(Fix::Boost(Gain { at: "E", stat: Armor, value: "DefenseBonus", less: None }, None)),
    Piece::Fix(Fix::Boost(Gain { at: "E", stat: MagicResist, value: "DefenseBonus", less: None }, None)),
    Piece::Fix(Fix::ConditionalBoost("E", Armor)),
    Piece::Fix(Fix::ConditionalBoost("E", MagicResist)),
    Piece::Fix(Fix::DropControl("R", KnockUp)),
    Piece::Fix(Fix::AddControl("R", Stun, Of("R", "StunDuration"))),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
    // It is aimed at one, and reaches whoever is on the way.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Line)),
];
