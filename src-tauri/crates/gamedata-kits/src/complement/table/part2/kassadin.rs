use gamedata::kit::BoostStat::MagicReduction;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{R, W};
use gamedata::kit::Trigger::{AnyCast, Cast};

use super::super::super::piece::{restore, Fix, Gain, Num, Piece, Restore};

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
    // None the first time and four from the fifth on; past the third its cost keeps him from
    // casting, so one of them on average.
    Piece::Fix(Fix::Count("R", "BonusDamage", Num::Said(1))),
    Piece::CostGrows {
        slot: R,
        factor: Num::Of("R", "RManaRatio"),
        step: Num::Said(0),
        most: Num::Of("R", "MaxStacks"),
        seconds: Num::Of("R", "RStackDuration"),
    },
    Piece::Restores(Restore { of_missing: true, ..restore(W, &[Cast(W)], "ChampionMissingManaRatio") }),
];
