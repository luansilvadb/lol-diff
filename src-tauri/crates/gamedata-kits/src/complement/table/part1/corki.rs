use gamedata::kit::Refunded::Itself;
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Hundredths, Inverse, Of, Said};

pub const PIECES: &[Piece] = &[
    // Percentages the tooltip repeats as numbers; the number itself is BasicAttackTOOLTIP.
    Piece::Fix(Fix::Drop("P", "AttackConversion")),
    Piece::Fix(Fix::Drop("P", "CriticalStrikeTOOLTIP")),
    Piece::Fix(Fix::Crit("P", "BasicAttackTOOLTIP")),
    Piece::Fix(Fix::Over("W", "MaximumDamage", Of("W", "TrailDuration"))),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Of("W", "MaximumRange")), blink: false }),
    // The Big One deals double: the third missile once more.
    Piece::Fix(Fix::Scale("R", "RBigMissileDamage", Inverse("R", "RBigOneMultiplier"))),
    every_nth(&[Cast(R)], Said(3), &[Take("R", "RBigMissileDamage")]),
    Piece::Fix(Fix::AlsoRefund { at: "R", on: Attack, what: Itself, seconds: Some("AttackRefund"), share: None }),
    Piece::Fix(Fix::NoCast(&["E"])),
    // Quicker than the quarter of a second of a record without a time.
    Piece::Fix(Fix::CastTime("R", Hundredths(18))),
    // Every bullet starts it over: it is gone only some time after the last one.
    Piece::Fix(Fix::ShredLasts("E", Of("E", "SprayDuration+ShredDuration"))),
];
