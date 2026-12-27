use gamedata::kit::BoostStat::{AttackSpeed, Health, MoveSpeed};
use gamedata::kit::When::Always;
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{Fix, Goes, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::PerAttack("P", "CombinedDamage")),
    // Speed for an ally or a polymorph for an enemy, for the same cooldown.
    Piece::Goes(Goes::Boost("W", MoveSpeed, Whom::OtherAlly)),
    Piece::Goes(Goes::Boost("W", AttackSpeed, Whom::OtherAlly)),
    Piece::Goes(Goes::Either("W")),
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
