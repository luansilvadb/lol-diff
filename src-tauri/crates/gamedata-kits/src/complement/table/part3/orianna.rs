use gamedata::kit::BoostStat::{Armor, MagicResist, MoveSpeed};
use gamedata::kit::ControlKind::{KnockUp, Pull, Stun};
use gamedata::kit::Slot::Q;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{passes_on, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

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
    // Towards the Ball, as far as the shockwave reaches.
    Piece::Fix(Fix::AddControl("R", Pull, Said(0))),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
    // It is aimed at one, and reaches whoever is on the way.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Line)),
    // Whole on the first the Ball meets, and weaker from there on.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    passes_on(&[Hit(Q)], Target::Area, &[Take("Q", "ReducedDamage")]),
];
