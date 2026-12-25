use gamedata::kit::BoostStat::{AttackSpeed, Health, MoveSpeed};
use gamedata::kit::When::Always;
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{Fix, Goes, Piece};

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
    Piece::Goes(Goes::Boost("R", Health, Whom::AllyOrSelf)),
    // A shield on a friend or damage on an enemy, for the same cooldown.
    Piece::Fix(Fix::When("E", "TotalShield", Always)),
    Piece::Goes(Goes::Either("E")),
    // It is aimed at one, and reaches those around as well.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Area)),
];
