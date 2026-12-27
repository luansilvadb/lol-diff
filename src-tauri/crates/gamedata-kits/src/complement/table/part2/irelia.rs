use gamedata::kit::BoostStat::{MagicReduction, PhysicalReduction};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{AbilityHit, Hit, Takedown};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Only whom it kills brings it back.
    Piece::Fix(Fix::OwnBlow("Q")),
    // Abilities that land give the stacks; attacks only keep them, so in a fight they never run out.
    Piece::Stacking {
        counted: &[AbilityHit],
        max: Of("P", "MaxStacks"),
        seconds: Said(0),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::AtMaxStacks {
        counted: &[AbilityHit],
        max: Of("P", "MaxStacks"),
        seconds: Said(0),
        hits: &[Take("P", "OnHitBonus")],
        times: None,
    },
    Piece::Reset { applied: &[Hit(E), Hit(R)], reset: Q, seconds: Of("E", "MarkDuration") },
    Piece::Fix(Fix::Renewed("Q", Takedown)),
    Piece::Fix(Fix::Explained("Q", "damage MinionDamage")),
    // Held until it is worth all it can be, and no longer.
    Piece::Fix(Fix::When("W", "MaxDamageCalc", Always)),
    Piece::Fix(Fix::When("W", "MinDamageCalc", IfCondition)),
    Piece::Fix(Fix::CastTime("W", Of("W", "ChargeTimeForMax"))),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: PhysicalReduction, value: "FinalPhysicalDR", less: None },
        Some(Of("W", "ChargeTimeForMax")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MagicReduction, value: "FinalMagicDR", less: None },
        Some(Of("W", "ChargeTimeForMax")),
    )),
    // Only for walking through the blades around the one hit.
    Piece::Fix(Fix::When("R", "ZoneDamage", IfCondition)),
    Piece::Fix(Fix::Conditional("R", Slow)),
];
