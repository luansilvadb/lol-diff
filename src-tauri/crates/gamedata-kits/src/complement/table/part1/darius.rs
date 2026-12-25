use gamedata::kit::HitKind::True;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Stored {
        counted: &[Attack, Cast(Q), Cast(W), Cast(gamedata::kit::Slot::R)],
        release: None,
        max: Some(Of("P", "MaxStacks")),
        seconds: Some(Of("P", "BleedDuration")),
        while_held: &[Take("P", "BleedDamagePerStack")],
        first: &[],
        each: &[],
        at_max: Some("P"),
    },
    // Blade or handle, never both.
    Piece::Fix(Fix::When("Q", "HandleDamage", IfCondition)),
    Piece::Fix(Fix::AddPerStack("R", True, "Damage", Some("RDamagePercentPerHemoStack"))),
];
