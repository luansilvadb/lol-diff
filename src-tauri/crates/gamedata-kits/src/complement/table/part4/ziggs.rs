use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Refunded;
use gamedata::kit::Trigger::{AnyCast, Attack};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Hundredths;

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Num::Wait("ZiggsPassiveBuff"),
        hits: &[Take("P", "TotalDamage")],
    },
    Piece::Fix(Fix::Refund { at: "P", on: AnyCast, what: Refunded::Itself, seconds: Some("SpellCDR"), share: None }),
    // Half a second, whatever the distance: the records give the most of both and no time.
    Piece::Fix(Fix::Lasts("W", KnockBack, Hundredths(50))),
    // Whoever crosses the field sets off a second one.
    Piece::Fix(Fix::AddWeaker {
        at: "E",
        kind: Magic,
        value: "TotalDamage",
        share: "SubsequentMineDamageMod",
        count: 1,
    }),
    // The mines take that long to arm, which no record says.
    Piece::Fix(Fix::LandsAfter("E", Hundredths(50))),
    // It bounces on past where it is thrown, to this far in all (wiki): the files hold only the throw.
    Piece::Fix(Fix::Reaches("Q", Num::Of("Q", "1400"))),
];
