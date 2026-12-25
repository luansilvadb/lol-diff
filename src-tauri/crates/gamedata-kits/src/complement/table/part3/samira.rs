use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Said;

pub const PIECES: &[Piece] = &[
    // Inferno Trigger wants Style S: six grades, each from a hit unlike the last.
    Piece::Gate { slot: R, counted: &[Attack, AbilityHit], count: Said(6) },
    // Only within blade range.
    Piece::Fix(Fix::When("P", "BonusMeleeDamage", IfCondition)),
    Piece::Fix(Fix::Count("W", "DamageCalc", Said(2))),
];
