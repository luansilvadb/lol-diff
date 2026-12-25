use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

// The tooltip gives the bonus at full stacks, which a fight reaches at once.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::PerAttack("P", "OnHitBonus")),
    Piece::Stacking {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "BuffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
];
