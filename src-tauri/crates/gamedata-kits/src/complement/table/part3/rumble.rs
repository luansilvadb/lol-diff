use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Overheated, for four seconds once the heat is full: no abilities, but faster and hotter fists.
    Piece::Transform {
        slot: None,
        forms: &[],
        seconds: Some(Of("P", "OverheatDuration")),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "OverheatAS", less: None }],
        attack_range: None,
    },
    Piece::Fix(Fix::DropBoost("P", AttackSpeed)),
    Piece::Fix(Fix::When("P", "TotalBaseDamage", IfCondition)),
    Piece::Fix(Fix::Over("Q", "FlatDamage", Of("Q", "FlamespitterDuration"))),
    Piece::Fix(Fix::Over("Q", "EmpoweredDamage", Of("Q", "FlamespitterDuration"))),
    Piece::Fix(Fix::When("W", "EmpoweredShield", AtBest)),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
];
