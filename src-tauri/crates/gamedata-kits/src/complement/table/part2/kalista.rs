use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Spears pile up with attacks and Pierce; Rend pulls them all out.
    Piece::Stored {
        counted: &[Attack, Cast(Q)],
        release: Some(E),
        max: Some(Of("E", "MaxSpears")),
        seconds: None,
        while_held: &[],
        first: &[Take("E", "NormalDamage")],
        each: &[Take("E", "AdditionalDamage")],
        at_max: None,
    },
    // Soul-Mark needs the bound ally to mark the same target.
    Piece::Fix(Fix::When("W", "MaxHealthDamage", IfCondition)),
];
