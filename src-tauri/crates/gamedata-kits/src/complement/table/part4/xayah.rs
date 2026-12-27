use gamedata::kit::ControlKind::Root;
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::W;
use gamedata::kit::Target;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{passes_on, Fix, Num, Piece, Take};

use Num::{Hundredths, Of};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Empowers("P", Of("P", "PStacksPerCast"), Some(Of("P", "PEmpoweredDuration")))),
    Piece::Fix(Fix::AddShareOfAttack("W", Physical, "BonusDamagePercent")),
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "WAttackSpeedDuration")),
        on: &[Attack],
        hits: &[Take("W", "BonusDamagePercent")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // She calls back at least the three feathers that root, each weaker than the one before.
    Piece::Fix(Fix::Ramped { at: "E", value: "FeatherDamage", step: Some("FeatherFalloff*-1"), more: 2 }),
    Piece::Fix(Fix::Certain("E", Root)),
    // Straight up: the distance is the reach of the daggers, which the range shown cuts short.
    Piece::Fix(Fix::DropDash("R")),
    Piece::Fix(Fix::Reaches("R", Num::Reach("XayahRMissile"))),
    // Up there she does nothing else; the tooltip writes the time in words.
    Piece::Fix(Fix::CastTime("R", Hundredths(150))),
    Piece::Fix(Fix::QuickerCast {
        at: "Q",
        from: Of("Q", "StartingCastTime"),
        least: Of("Q", "MinCastTime"),
        per_hundredth: Of("Q", "ASpeedCastTimeScalarPerHundrethSecond"),
    }),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // The feathers leave while she is up there, not once she is back.
    Piece::Fix(Fix::Over("R", "Damage", Hundredths(150))),
    // The feathers of her attacks go through whoever is behind the target. A key arms three of them and she
    // casts often enough to have them on nearly all.
    Piece::Fix(Fix::AddShareOfAttack("P", Physical, "PDamageFalloffMid*100")),
    passes_on(&[Attack], Target::Line, &[Take("P", "PDamageFalloffMid")]),
];
