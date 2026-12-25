use gamedata::kit::Trigger::Takedown;

use super::super::super::piece::Piece;

pub const PIECES: &[Piece] = &[Piece::Counter {
    name: "KindredMarks",
    stacks: Some("{64290302}"),
    per: &[Takedown],
    max: None,
    boosts_of: None,
    gains: &[],
}];
