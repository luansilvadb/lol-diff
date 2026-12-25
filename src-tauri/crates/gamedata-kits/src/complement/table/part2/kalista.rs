use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::{Attack, Cast, Takedown};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The string table lacks the passive's text: a dash with each attack, which hurts no one.
    Piece::Fix(Fix::Explained("P", "tooltip")),
    Piece::Fix(Fix::Dash { at: "P", distance: None, blink: false }),
    // Spears pile up with attacks and Pierce; Rend pulls them all out.
    Piece::Stored {
        counted: &[Attack, Cast(Q)],
        release: Some(E),
        max: Some(Of("E", "MaxSpears")),
        seconds: Some(Said(4)),
        while_held: &[],
        first: &[Take("E", "NormalDamage")],
        each: &[Take("E", "AdditionalDamage")],
        at_max: None,
    },
    Piece::Fix(Fix::Renewed("E", Takedown)),
    // Soul-Mark needs the bound ally to mark the same target, and Fate's Call throws that ally.
    Piece::Fix(Fix::When("W", "MaxHealthDamage", IfCondition)),
    Piece::Fix(Fix::Conditional("R", KnockBack)),
    Piece::Fix(Fix::NoCast(&["R"])),
    // The bound ally is thrown along a line.
    Piece::Fix(Fix::AimedAs("R", "KalistaRMis")),
    // The words speak of the dash of the passive, not of one of its own.
    Piece::Fix(Fix::DropDash("Q")),
];
