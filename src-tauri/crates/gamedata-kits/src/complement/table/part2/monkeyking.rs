use gamedata::kit::BoostStat::Armor;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Gain, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[Piece::Stacking {
    counted: &[Attack, Cast(Q), Cast(E), Cast(R)],
    max: Of("P", "MaxStacks"),
    seconds: Of("P", "StackDuration"),
    boosts_of: None,
    gains: &[Gain { at: "P", stat: Armor, value: "BonusArmor", less: None }],
}];
