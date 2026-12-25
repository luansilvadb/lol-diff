use gamedata::kit::HitKind::Physical;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Past, Said};

pub const PIECES: &[Piece] = &[
    Piece::EveryNth {
        counted: &[Attack],
        every: Past("P", "PMaxStacks"),
        hits: &[Take("P", "PExecutePercentage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::Fix(Fix::PerAttack("P", "PBaseDamage")),
    // One full missile, the other five weaker on the same target.
    Piece::Fix(Fix::Count("Q", "TotalIndividualMissileDamage", Said(1))),
    Piece::Fix(Fix::AddWeaker {
        at: "Q",
        kind: Physical,
        value: "TotalIndividualMissileDamage",
        share: "ExtraHitReduction",
        count: 5,
    }),
];
