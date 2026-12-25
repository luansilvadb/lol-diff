use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Refunded;
use gamedata::kit::Trigger::{AnyCast, Attack};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Said};

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown { counted: &[Attack], cooldown: Said(12), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::Refund { at: "P", on: AnyCast, what: Refunded::Itself, seconds: Some("SpellCDR"), share: None }),
    Piece::Fix(Fix::Lasts("W", KnockBack, Hundredths(50))),
    // Whoever crosses the field sets off a second one.
    Piece::Fix(Fix::AddWeaker {
        at: "E",
        kind: Magic,
        value: "TotalDamage",
        share: "SubsequentMineDamageMod",
        count: 1,
    }),
];
