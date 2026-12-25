use gamedata::kit::BoostStat::{AttackSpeed, Health, MoveSpeed};

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::PerAttack("P", "CombinedDamage")),
    // The speed is for whoever she casts it on when that is no enemy.
    Piece::Fix(Fix::ConditionalBoost("W", MoveSpeed)),
    Piece::Fix(Fix::ConditionalBoost("W", AttackSpeed)),
    // Pix jumps, not her.
    Piece::Fix(Fix::DropDash("E")),
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    // She can cast it on herself.
    Piece::Fix(Fix::SelfToo("R", Health)),
];
