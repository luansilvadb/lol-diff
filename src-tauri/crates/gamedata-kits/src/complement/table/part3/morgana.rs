use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::AbilityHit;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // Soul Siphon heals for what the abilities deal, not for a hit of its own.
    Piece::Fix(Fix::Drop("P", "HealPercent")),
    Piece::Drain { slot: None, seconds: None, on: &[AbilityHit], share: ("P", "HealPercent") },
    Piece::Fix(Fix::GrowsTo { at: "W", low: "TotalMinDamage", high: "TotalMaxDamage", target: true, full: Said(1) }),
    Piece::Fix(Fix::Every("W", "TotalMaxDamage", Said(1), Some(Of("W", "WDuration")))),
    Piece::Fix(Fix::RefundOfWhole { at: "W", on: AbilityHit, share: "CDRefundPercent*100" }),
    Piece::Fix(Fix::CastTime("E", Said(0))),
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "ChainDuration"))),
    // Whoever is still chained to her at the end.
    Piece::Later {
        slot: R,
        seconds: Of("R", "ChainDuration"),
        within: Some(Reach("R")),
        hits: &[Take("R", "TotalDamage")],
        controls: &[("R", Stun)],
    },
];
