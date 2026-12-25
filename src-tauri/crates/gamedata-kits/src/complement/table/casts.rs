//! Keys cast several times in a row, and bonuses or damage that build up.

use gamedata::kit::BoostStat::{Armor, AttackSpeed};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

// Each slash after the first is stronger than the one before.
pub const AATROX: &[Piece] = &[
    Piece::Fix(Fix::Ramped { at: "Q", value: "QDamage", step: Some("QRampBonus"), more: 2 }),
    Piece::Fix(Fix::Ramped { at: "Q", value: "QEdgeDamage", step: Some("QRampBonus"), more: 2 }),
];
pub const AHRI: &[Piece] = &[Piece::Fix(Fix::Times("R", "RCalculatedDamage", "RMaxCasts"))];
// The first spike, the three casts that follow and the three hits they empower.
pub const EVELYNN: &[Piece] = &[
    Piece::Fix(Fix::Ramped { at: "Q", value: "MissileDamage", step: None, more: 2 }),
    Piece::Fix(Fix::Ramped { at: "Q", value: "TotalBonusDamage", step: None, more: 2 }),
];
pub const XERATH: &[Piece] = &[
    Piece::Fix(Fix::Times("R", "TooltipTotalDamage", "NumberOfShots")),
    Piece::Fix(Fix::Times("R", "RampDamageCalc", "NumberOfShots")),
];

pub const JAX: &[Piece] = &[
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
];

pub const KENNEN: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack],
    every: Said(5),
    hits: &[Take("W", "TotalDamagePassive")],
    per_stack: &[],
    controls: &[],
}];

// Attacks build the stacks an ability detonates.
pub const VARUS: &[Piece] = &[Piece::Stored {
    counted: &[Attack],
    release: Some(Q),
    max: Some(Of("W", "MaxStacks")),
    seconds: Some(Of("W", "DebuffDuration")),
    while_held: &[],
    first: &[],
    each: &[Take("W", "PercentHPPerStack")],
    at_max: None,
}];

pub const VOLIBEAR: &[Piece] = &[
    Piece::Fix(Fix::Drop("R", "TowerDamageTooltip")),
    Piece::Stacking {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Said(5),
        seconds: Of("P", "BuffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
];

pub const MONKEYKING: &[Piece] = &[Piece::Stacking {
    counted: &[Attack, Cast(Q), Cast(E), Cast(R)],
    max: Of("P", "MaxStacks"),
    seconds: Of("P", "StackDuration"),
    boosts_of: None,
    gains: &[Gain { at: "P", stat: Armor, value: "BonusArmor", less: None }],
}];

pub const LILLIA_STACKS: Piece = Piece::Stacking {
    counted: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
    max: Of("Q", "PranceMaxStacks"),
    seconds: Of("Q", "PranceDuration"),
    boosts_of: Some("Q"),
    gains: &[],
};
