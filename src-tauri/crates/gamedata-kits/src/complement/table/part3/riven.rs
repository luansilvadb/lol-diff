use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Single("Q", "FirstSlashDamage")),
    // Only the third slash knocks up.
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(3), hits: &[], per_stack: &[], controls: &[("Q", KnockUp)] },
    Piece::Recast { slot: Q, times: Said(2), seconds: None, hits: &[Take("Q", "FirstSlashDamage")] },
    Piece::AfterCast { seconds: Some(Said(6)), hits: &[Take("P", "TotalDamage")] },
];
