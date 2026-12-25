use gamedata::kit::BoostStat::{AttackSpeed, DamageReduction};
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Stacking {
        counted: &[Attack],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "BuffDuration"),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "AttackSpeedPerStack", less: None }],
    },
    Piece::EveryNth {
        counted: &[Attack],
        every: Said(3),
        hits: &[Take("R", "OnHitDamage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::CountsSooner { slot: R, seconds: ("R", "Duration"), every: Said(2) },
    // Only against abilities that hit an area.
    Piece::Fix(Fix::ConditionalBoost("E", DamageReduction)),
    Piece::Fix(Fix::When("E", "MaxDamage", AtBest)),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
];
