use gamedata::kit::BoostStat::{Armor, AttackSpeed, MoveSpeed};
use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::{Stat, Target};

use super::super::super::piece::{spreads, Fix, Gain, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // The speed the target loses is his.
    Piece::Fix(Fix::Boost(
        Gain { at: "Q", stat: MoveSpeed, value: "SpeedSteal", less: None },
        Some(Of("Q", "SlowDuration")),
    )),
    Piece::Fix(Fix::NoCast(&["W"])),
    // Three times the armor while the shield holds: the plain part, and what the shield adds.
    Piece::Fix(Fix::DropBoost("W", Armor)),
    Piece::Fix(Fix::Boost(
        Gain {
            at: "W",
            stat: Armor,
            value: "BonusArmorPassive*BonusArmorPassiveMultiplier",
            less: Some("BonusArmorPassive"),
        },
        None,
    )),
    Piece::Fix(Fix::ConditionalBoost("W", Armor)),
    Piece::Fix(Fix::Boost(Gain { at: "W", stat: Armor, value: "BonusArmorPassive", less: None }, None)),
    Piece::Fix(Fix::OfOwn("W", Armor, Stat::Armor)),
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "ThunderclapBuffDuration")),
        on: &[Attack],
        hits: &[Take("W", "ThunderclapSplash")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Weaken {
        slot: E,
        seconds: Of("E", "Duration"),
        takes: &[Gain { at: "E", stat: AttackSpeed, value: "ASReduction", less: None }],
    },
    // The aftershock goes on past the target.
    Piece::Fix(Fix::PerAttack("W", "ThunderclapSplash")),
    spreads(&[Hit(W)], Target::Cone, &[Take("W", "ThunderclapSplash")]),
    // The record's 700 is not the charge: 1500 plus his 335 base movement speed (wiki and game data).
    Piece::Fix(Fix::Speed("R", Of("R", "1835"))),
];
