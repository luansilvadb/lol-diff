use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Drop("R", "TowerDamageTooltip")),
    Piece::Stacking {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Said(5),
        seconds: Of("P", "BuffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
];
