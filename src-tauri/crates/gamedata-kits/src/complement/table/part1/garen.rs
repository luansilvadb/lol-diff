use gamedata::kit::Trigger::Takedown;

use super::super::super::piece::{Num, Piece};

// Courage already gives its armor and magic resist through the W's passive.
pub const PIECES: &[Piece] = &[Piece::Counter {
    name: "CourageKills",
    stacks: Some("{9e10ce18}"),
    per: &[Takedown],
    max: Some(Num::Ratio("W", "ResistMax", "ResistGainOnKill")),
    boosts_of: None,
    gains: &[],
}];
