use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::Hit;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::PerAttack("P", "BonusDamage")),
    Piece::Fix(Fix::Explained("P", "trigger")),
    // Whatever slows, lifts or pushes a champion brings the shield back sooner.
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(Q), share: "ECDRefundforCC*100" }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(W), share: "ECDRefundforCC*100" }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(R), share: "ECDRefundforCC*100" }),
    Piece::Fix(Fix::NoCast(&["E"])),
];
