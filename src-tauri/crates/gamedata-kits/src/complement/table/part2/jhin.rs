use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Target;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Rest, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Single("R", "DamageCalc")),
    // His passive's attack damage, not a hit.
    Piece::Fix(Fix::Drop("P", "TotalADPercent")),
    Piece::Fix(Fix::OwnPace("P", "PercentAttackSpeedPerLevel")),
    Piece::CritRule {
        chance: None,
        damage: Some(Rest("P", "CritReductionPercent")),
        excess_to_attack_damage: None,
        excess_to_life_steal: None,
    },
    // The last shot is always a critical strike.
    Piece::Fix(Fix::SureCrit { at: "P", name: "FourthShotDamageMult", weight: Rest("P", "CritReductionPercent") }),
    Piece::Magazine {
        shots: Of("P", "MaxAmmo"),
        reload: Some(Of("P", "ReloadTime")),
        last: &[Take("P", "FourthShotExecutePercent"), Take("P", "FourthShotDamageMult")],
    },
    Piece::Fix(Fix::Lasts("E", Slow, Of("E", "TrapDetonationTime"))),
    // Four shots, each a wait after the one before, and no attack meanwhile.
    Piece::Fix(Fix::CastTime("R", Of("R", "MInimumDelayBetweenShots*4"))),
    Piece::Fix(Fix::Channeled("R")),
    // The fourth bullet of the curtain is a sure critical strike, for the whole multiplier, which his
    // own reduction does not touch.
    Piece::Fix(Fix::SureCritShot {
        at: "R",
        value: "DamageCalc",
        multiplier: Of("R", "FourthShotMultiplier"),
        weight: Rest("P", "CritReductionPercent"),
    }),
    Piece::Fix(Fix::ByMissingHealth {
        at: "R",
        value: "DamageCalc",
        target: true,
        most: Of("R", "PercentMissingAmp"),
        full: Said(1),
    }),
    Piece::Fix(Fix::LandsAfter("E", Of("E", "TrapDetonationTime"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["W"], Target::Single)),
    // Shot by shot, not all of them once he puts the rifle down.
    Piece::Fix(Fix::Over("R", "DamageCalc", Of("R", "MInimumDelayBetweenShots*4"))),
    // It bounces to somebody else each time.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Area)),
    Piece::Fix(Fix::Reaches("R", Num::Reach("JhinRShot"))),
];
