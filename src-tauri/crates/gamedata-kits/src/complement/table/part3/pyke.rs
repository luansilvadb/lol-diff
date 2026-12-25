use gamedata::kit::BoostStat::AttackDamage;
use gamedata::kit::ControlKind::Pull;
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::Takedown;

use super::super::super::piece::{Fix, Num, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::HealthBecomes { at: "P", to: AttackDamage, per: Num::Of("P", "HPPerBAD") }),
    // Where the tooltip writes one hit once for each way of casting, only one way happens.
    Piece::Fix(Fix::Single("Q", "TotalDamage")),
    Piece::Fix(Fix::Conditional("Q", Pull)),
    Piece::ExecuteUnder { slot: R, at: "R", health: "RDamage" },
    Piece::Fix(Fix::Renewed("R", Takedown)),
    // The phantom comes back only then.
    Piece::Fix(Fix::LandsAfter("E", Num::Of("E", "StunDelay"))),
];
