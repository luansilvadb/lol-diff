use gamedata::kit::BoostStat::AttackDamage;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Goes, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::PerAttack("P", "BonusDamage")),
    Piece::Fix(Fix::Explained("P", "trigger")),
    // Whatever slows, lifts or pushes a champion brings the shield back sooner.
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(Q), share: "ECDRefundforCC*100" }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(W), share: "ECDRefundforCC*100" }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(R), share: "ECDRefundforCC*100" }),
    Piece::Fix(Fix::NoCast(&["E"])),
    // She stands there for as long as it heals, which the records leave to the script.
    Piece::Fix(Fix::CastTime("R", Of("R", "Duration"))),
    Piece::Fix(Fix::Channeled("R")),
    Piece::Goes(Goes::Boost("E", AttackDamage, Whom::AllyOrSelf)),
];
