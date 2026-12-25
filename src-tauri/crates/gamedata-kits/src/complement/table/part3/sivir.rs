use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::StateKind::{CcImmune, SpellShield};
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // For four seconds every attack bounces, to others first.
    Piece::Fix(Fix::PerAttack("W", "BounceDamage")),
    Piece::Fix(Fix::Crit("W", "BounceDamage")),
    Piece::Fix(Fix::When("W", "BounceDamage", IfCondition)),
    Piece::Fix(Fix::DropState("E", CcImmune)),
    Piece::Fix(Fix::StateFor("E", SpellShield, Of("E", "SpellShieldDuration"))),
    Piece::Fix(Fix::SelfToo("R", MoveSpeed)),
    Piece::Fix(Fix::NoCast(&["R"])),
    // Only when it stops an ability.
    Piece::Fix(Fix::When("E", "TotalHeal", AtBest)),
];
