use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Slot::W;
use gamedata::kit::StateKind::{CcImmune, SpellShield};
use gamedata::kit::Target;
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::AtBest;

use super::super::super::piece::{passes_on, Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // For four seconds every attack bounces, to others first.
    Piece::Fix(Fix::PerAttack("W", "BounceDamage")),
    Piece::Fix(Fix::Crit("W", "BounceDamage")),
    passes_on(&[Hit(W)], Target::Area, &[Take("W", "BounceDamage")]),
    Piece::Fix(Fix::DropState("E", CcImmune)),
    Piece::Fix(Fix::StateFor("E", SpellShield, Of("E", "SpellShieldDuration"))),
    Piece::Fix(Fix::SelfToo("R", MoveSpeed)),
    Piece::Fix(Fix::NoCast(&["R"])),
    // Only when it stops an ability.
    Piece::Fix(Fix::When("E", "TotalHeal", AtBest)),
];
