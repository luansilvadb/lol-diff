use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Form(Q, "JayceShockBlast")),
    Piece::Fix(Fix::Form(W, "JayceHyperCharge")),
    Piece::Fix(Fix::Form(E, "JayceAccelerationGate")),
    // Only through the gate.
    Piece::Fix(Fix::When("JayceShockBlast", "EmpoweredDamage", IfCondition)),
    // The base keys are the hammer's; the ultimate swaps to the cannon.
    Piece::Transform {
        slot: Some(R),
        forms: &["JayceShockBlast", "JayceHyperCharge", "JayceAccelerationGate"],
        seconds: None,
        boosts_of: None,
        gains: &[],
        attack_range: Some(Of("R", "RangedFormRangeIncrease")),
    },
];
