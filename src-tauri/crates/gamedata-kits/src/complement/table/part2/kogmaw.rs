use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::R;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Beyond, Hundredths, Of, Ratio, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Explained("P", "trigger")),
    Piece::PastDeath {
        seconds: Of("P", "TooltipPassiveDuration"),
        casts: false,
        attacks: false,
        hits: &[Take("P", "PassiveDamage")],
        attack_speed: None,
    },
    Piece::Fix(Fix::NoCast(&["W"])),
    // The ooze slows for as long as the target stays on it.
    Piece::Fix(Fix::UpTo("E", Slow, Of("E", "TrailDuration"))),
    // Below 40% health the doubled shot takes over, which is the other hit.
    Piece::Fix(Fix::ByMissingHealth {
        at: "R",
        value: "BaseDamageCalc",
        target: true,
        most: Beyond("R", "MidDamageMult"),
        full: Hundredths(60),
    }),
    Piece::Fix(Fix::Below("R", "MaxDamageCalc", Hundredths(40))),
    Piece::Fix(Fix::Explained("R", "Magic")),
    // What it spits up takes this long to come down, in no file.
    Piece::Fix(Fix::LandsAfter("R", Hundredths(60))),
    // Each one more in the eight seconds costs as much again, up to the most.
    Piece::CostGrows {
        slot: R,
        factor: Said(1),
        step: Of("R", "BaseCost"),
        most: Ratio("R", "MaxExtraCost", "BaseCost"),
        seconds: Of("R", "ManaCostDuration"),
    },
];
