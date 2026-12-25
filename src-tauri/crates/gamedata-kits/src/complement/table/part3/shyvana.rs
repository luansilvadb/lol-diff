use gamedata::kit::BoostStat::Health;
use gamedata::kit::Slot::R;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Gain, Piece};

// The dragon's versions are the ultimate's.
pub const PIECES: &[Piece] = &[
    // The dragon lasts while fury does, and the health with it.
    Piece::Fix(Fix::DropBoost("R", Health)),
    Piece::Transform {
        slot: Some(R),
        forms: &[],
        seconds: None,
        boosts_of: None,
        gains: &[Gain { at: "R", stat: Health, value: "Calc_Bonus_Health", less: None }],
        attack_range: None,
    },
    Piece::Fix(Fix::When("Q", "Calc_Dragon_Form_Damage", IfCondition)),
    Piece::Fix(Fix::When("E", "Calc_Dragon_Damage", IfCondition)),
    Piece::Fix(Fix::When("E", "DamagePerSecond", IfCondition)),
];
