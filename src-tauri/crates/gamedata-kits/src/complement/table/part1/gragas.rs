use gamedata::kit::Trigger::AnyCast;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Channel, Of};

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown { counted: &[AnyCast], cooldown: Of("P", "HealCooldown"), hits: &[Take("P", "HealAmount")] },
    // It is the cask that rolls.
    Piece::Fix(Fix::DropDash("Q")),
    // He drinks before he can attack.
    Piece::Fix(Fix::CastTime("W", Channel("W"))),
    Piece::Fix(Fix::NoCast(&["E"])),
];
