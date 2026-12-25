use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Stored {
        counted: &[Attack, Cast(W)],
        release: Some(E),
        max: Some(Of("P", "MaxStacks")),
        seconds: Some(Of("P", "Duration")),
        while_held: &[Take("P", "DamagePerSecond")],
        first: &[Take("E", "BaseDamage")],
        each: &[Take("E", "PhysicalDamagePerStack"), Take("E", "MagicDamagePerStack")],
        at_max: None,
    },
    Piece::Fix(Fix::Lasts("W", gamedata::kit::ControlKind::Slow, Of("W", "Duration"))),
];
