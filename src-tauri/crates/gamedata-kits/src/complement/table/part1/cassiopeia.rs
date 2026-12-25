use gamedata::kit::ControlKind::{Ground, Slow};

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // For as long as the enemy stands in the clouds.
    Piece::Fix(Fix::Lasts("W", Ground, Of("W", "CloudDuration"))),
    Piece::Fix(Fix::Lasts("W", Slow, Of("W", "CloudDuration"))),
    Piece::Fix(Fix::Every("W", "DamagePerSecond", Said(1), Some(Of("W", "CloudDuration")))),
    // Stunned facing her, slowed facing away.
    Piece::Fix(Fix::Conditional("R", Slow)),
    Piece::Fix(Fix::DefaultCast(&["R"])),
];
