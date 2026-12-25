use gamedata::kit::Refunded;
use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::{AbilityHit, Attack};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Refund { at: "P", on: Attack, what: Refunded::Itself, seconds: Some("HitCooldown"), share: None }),
    Piece::Fix(Fix::AlsoRefund {
        at: "P",
        on: AbilityHit,
        what: Refunded::Itself,
        seconds: Some("HitCooldown"),
        share: None,
    }),
    // It comes by itself; being in a fight is all it waits for.
    Piece::OnCooldown {
        counted: &[Attack, AbilityHit],
        cooldown: Of("P", "ShieldCooldown"),
        hits: &[Take("P", "TotalShield")],
    },
    Piece::Recast {
        slot: E,
        times: Said(1),
        seconds: Some(Of("E", "RecastWindow")),
        hits: &[Take("E", "TotalShield")],
    },
    Piece::Fix(Fix::NoCast(&["E"])),
];
