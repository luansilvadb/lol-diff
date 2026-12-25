use gamedata::kit::BoostStat::{AbilityPower, Health};
use gamedata::kit::Stat;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Convert {
        at: "P",
        to: AbilityPower,
        from: Stat::Health,
        bonus: true,
        share: Num::Inverse("P", "HPforAP"),
    }),
    Piece::Fix(Fix::Convert {
        at: "P",
        to: Health,
        from: Stat::AbilityPower,
        bonus: false,
        share: Num::Of("P", "APRatioBonusHP"),
    }),
    Piece::Fix(Fix::When("Q", "EmpoweredHealTooltip", IfCondition)),
    Piece::Fix(Fix::When("R", "SecondaryHealingTooltip", IfCondition)),
];
