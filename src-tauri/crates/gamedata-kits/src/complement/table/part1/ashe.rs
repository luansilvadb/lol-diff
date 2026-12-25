use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    // The flurry's damage is the attack's own.
    Piece::Fix(Fix::ReplacesAttack("Q", "EmpoweredDamage")),
    // The flurry is every attack while Ranger's Focus lasts.
    Piece::Fix(Fix::When("Q", "EmpoweredDamage", Always)),
    // The damage of her plain attacks, which the tooltip leaves without a type.
    Piece::Fix(Fix::AttackShare("P", "DamageBonus")),
];
