use gamedata::kit::BoostStat::FlatMoveSpeed;
use gamedata::kit::Target;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Only the first attack on a target she was not on already, and so is the time it gives back: once
    // in a duel of ordinary length, and in a longer fight whenever she turns to another.
    Piece::OnCooldown { counted: &[Attack], cooldown: Said(8), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::Explained("P", "refund")),
    Piece::Fix(Fix::Explained("W", "refund")),
    // Only the bounce can be a critical strike.
    Piece::Fix(Fix::NoCrit("Q", "TotalDamageTooltip")),
    // The passive speed is lost to any damage; the cast gives all of it back.
    Piece::Fix(Fix::DropBoost("W", FlatMoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: FlatMoveSpeed, value: "PassiveMaxMS", less: None },
        Some(Of("W", "ActiveDuration")),
    )),
    Piece::Fix(Fix::CritWeight("R", "PhysicalDamagePerWave", Of("R", "CritDamageMultiplier"))),
    Piece::Fix(Fix::CastTime("R", Of("R", "BaseChannelDuration"))),
    Piece::Fix(Fix::Channeled("R")),
    Piece::Fix(Fix::Reaches("R", Num::Reach("MissFortuneBullets"))),
    // The shot bounces to whoever is behind the first.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Line)),
    Piece::Fix(Fix::Ground("E", Said(0))),
];
