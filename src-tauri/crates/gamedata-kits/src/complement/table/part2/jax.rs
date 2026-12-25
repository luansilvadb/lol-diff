use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::Trigger::Attack;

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
];
