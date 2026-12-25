use gamedata::kit::HitKind::Physical;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // The passive burst needs a unit to die.
    Piece::Fix(Fix::When("E", "PassiveDamage", IfCondition)),
    Piece::Fix(Fix::AddPerStack("E", Physical, "ActiveDamage", Some("ActivePerStackAmp"))),
    // How many stacks the bomb takes before it goes off.
    Piece::Stored {
        counted: &[Attack],
        release: None,
        max: Some(Of("E", "ActiveMaxStacks")),
        seconds: Some(Of("E", "ActiveDuration")),
        while_held: &[],
        first: &[],
        each: &[],
        at_max: None,
    },
];
