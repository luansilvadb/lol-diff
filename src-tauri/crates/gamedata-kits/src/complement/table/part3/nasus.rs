use gamedata::kit::BoostStat::{AttackSpeed, Health};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{CritPart, Fix, Gain, Num, Piece};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Counter {
        name: "SiphoningStrikeStacks",
        stacks: Some("{1b1d7345}"),
        per: &[Cast(Q)],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    Piece::Fix(Fix::CastTime("Q", Said(0))),
    Piece::Fix(Fix::Empowers("Q", Said(1), Some(Of("Q", "BuffDuration")))),
    Piece::Fix(Fix::CritSplit("Q", "TotalDamage", CritPart::ExceptStacks)),
    Piece::Fix(Fix::Lasts("W", Slow, Of("W", "Duration"))),
    // It grows evenly from the first figure to the last: the middle of the two over the whole time.
    Piece::Fix(Fix::Strength("W", Slow, "SlowBase*0.5+MaxSlowTooltipOnly*0.5")),
    Piece::Weaken {
        slot: W,
        seconds: Of("W", "Duration"),
        takes: &[Gain {
            at: "W",
            stat: AttackSpeed,
            value: "SlowBase*AttackSpeedSlowMult*0.5+MaxSlowTooltipOnly*AttackSpeedSlowMult*0.5",
            less: None,
        }],
    },
    Piece::Fix(Fix::Every("R", "DamageCalc", Said(1), Some(Of("R", "Duration")))),
    Piece::Fix(Fix::Bounded { at: "R", value: "DamageCalc", least: None, most: Some("MaxDamageCap") }),
    // The storm's health is a bonus, not a heal.
    Piece::Fix(Fix::Drop("R", "BonusHealth")),
    Piece::Fix(Fix::Boost(Gain { at: "R", stat: Health, value: "BonusHealth", less: None }, Some(Of("R", "Duration")))),
    Piece::Transform {
        slot: Some(R),
        forms: &[],
        seconds: Some(Of("R", "Duration")),
        boosts_of: None,
        gains: &[],
        attack_range: Some(Of("R", "AttackRangeIncrease")),
    },
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "Duration")),
        on: &[Cast(Q)],
        hits: &[],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: Some(("R", "QCDR*100")),
    },
];
