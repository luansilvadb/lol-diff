use gamedata::kit::BoostStat::MagicReduction;
use gamedata::kit::Refunded;
use gamedata::kit::Trigger::AnyCast;

use super::super::super::piece::{Fix, Gain, Num, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: MagicReduction, value: "DamageReductionPercent*100", less: None })),
    // Whoever casts it, but in a duel most of them are his.
    Piece::Fix(Fix::Refund {
        at: "E",
        on: AnyCast,
        what: Refunded::Itself,
        seconds: Some("ReductionPerSpellCast"),
        share: None,
    }),
    // None the first time, four from the fifth on: two of them in the middle of a fight.
    Piece::Fix(Fix::Count("R", "BonusDamage", Num::Said(2))),
];
