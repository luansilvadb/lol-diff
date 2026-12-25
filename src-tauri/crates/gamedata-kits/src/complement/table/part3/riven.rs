use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Single("Q", "FirstSlashDamage")),
    // Only the third slash knocks up.
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(3), hits: &[], per_stack: &[], controls: &[("Q", KnockUp)] },
    Piece::Recast { slot: Q, times: Said(2), seconds: None, hits: &[Take("Q", "FirstSlashDamage")] },
    Piece::Fix(Fix::NoCast(&["Q"])),
    Piece::Fix(Fix::Crit("P", "TotalDamage")),
    Piece::AfterCast { seconds: Some(Said(6)), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::GrowsTo { at: "R", low: "MinDamage", high: "MaxDamage", target: true, full: Hundredths(75) }),
    Piece::Transform {
        slot: Some(R),
        forms: &[],
        seconds: Some(Of("R", "Duration")),
        boosts_of: None,
        gains: &[],
        attack_range: Some(Of("R", "TooltipAttackRange")),
    },
    // The key first draws the sword; the wind it then throws is what lands.
    Piece::Goes(Goes::Aimed("R", true)),
];
