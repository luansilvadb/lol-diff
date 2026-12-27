use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AnyCast, Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::NoCast(&["W", "E"])),
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackSpeed, value: "BonusAS", less: None })),
    Piece::Stacking {
        counted: &[AnyCast],
        max: Said(1),
        seconds: Of("P", "BuffDuration"),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "EmpoweredAS", less: Some("BonusAS") }],
    },
    Piece::EveryNth {
        counted: &[Attack],
        every: Of("P", "AttackCount"),
        hits: &[Take("P", "CleaveDamage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::Reset { applied: &[Cast(Q)], reset: E, seconds: Of("Q", "MoonlightDuration") },
    // In melee range all three spheres burst, which gives the shield once more.
    Piece::Fix(Fix::When("W", "ShieldValue", Always)),
    // Only with a second champion in the circle.
    Piece::Fix(Fix::When("R", "RMultihitAmplification", IfCondition)),
    // It pulls everyone in, and the moon falls on them after.
    Piece::Fix(Fix::LandsAfter("R", Of("R", "Delay"))),
    // The third attack cuts everyone near.
    Piece::Spreads {
        on: &[Attack],
        every: Of("P", "AttackCount"),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("P", "CleaveDamage")],
        only: &[],
        controls: &[],
    },
];
