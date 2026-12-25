use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[Piece::OnCooldown {
    counted: &[Attack],
    cooldown: Of("P", "PassiveCooldownModified"),
    hits: &[Take("P", "TotalDamage")],
}];
