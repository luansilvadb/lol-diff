use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Takedown;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{CritPart, Fix, Num, Piece};

use Num::{Of, Past, Ratio};

pub const PIECES: &[Piece] = &[
    // Courage already gives its armor and magic resist through the W's passive.
    Piece::Counter {
        name: "CourageKills",
        stacks: Some("{9e10ce18}"),
        per: &[Takedown],
        max: Some(Ratio("W", "ResistMax", "ResistGainOnKill")),
        boosts_of: None,
        gains: &[],
    },
    Piece::Cleanse { slot: Q, only_slows: true },
    // Decisive Strike's added damage does not crit; only the base attack can.
    Piece::Fix(Fix::CritSplit("Q", "TotalDamage", CritPart::BaseAttack)),
    Piece::Fix(Fix::MoreByAttackSpeed {
        at: "E",
        value: "TotalDamage",
        base: Of("E", "NumTicks"),
        per: Of("E", "ASPerTick"),
    }),
    // The one he fights is the nearest.
    Piece::Fix(Fix::Scale("E", "TotalDamage", Past("E", "NearestEnemyBonus"))),
    Piece::Fix(Fix::CritWeight("E", "TotalDamage", Of("E", "CritMod"))),
    Piece::Fix(Fix::Over("E", "TotalDamage", Of("E", "Duration"))),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // He cannot attack while he spins.
    Piece::Fix(Fix::CastTime("E", Of("E", "Duration"))),
    // Only out of combat.
    Piece::Fix(Fix::When("P", "RegenCalc", IfCondition)),
];
