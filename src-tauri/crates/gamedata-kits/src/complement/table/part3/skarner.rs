use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    every_nth(&[Attack, Cast(Q), Cast(E)], Of("P", "StacksToTriggerPassive"), &[Take("P", "PercentHealthDamage")]),
    // Throwing the boulder ends the empowered attacks: one or the other.
    Piece::Fix(Fix::When("Q", "spell.SkarnerQ:AbilityDamage", IfCondition)),
];
