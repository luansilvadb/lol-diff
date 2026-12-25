use gamedata::kit::BoostStat::Health;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Gain, Num, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Counter {
        name: "SiphoningStrikeStacks",
        stacks: Some("{1b1d7345}"),
        per: &[Cast(Q)],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    Piece::Fix(Fix::Lasts("W", Slow, Num::Of("W", "Duration"))),
    // The storm's health is a bonus, not a heal.
    Piece::Fix(Fix::Drop("R", "BonusHealth")),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: Health, value: "BonusHealth", less: None },
        Some(Num::Of("R", "Duration")),
    )),
    Piece::Transform {
        slot: Some(R),
        forms: &[],
        seconds: Some(Num::Of("R", "Duration")),
        boosts_of: None,
        gains: &[],
        attack_range: Some(Num::Of("R", "AttackRangeIncrease")),
    },
];
