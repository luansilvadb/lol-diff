use gamedata::kit::Slot::R;

use super::super::super::piece::Piece;

pub const PIECES: &[Piece] = &[Piece::Transform {
    slot: Some(R),
    forms: &["SpiderQ", "SpiderW", "SpiderE"],
    seconds: None,
    boosts_of: None,
    gains: &[],
    attack_range: None,
}];
