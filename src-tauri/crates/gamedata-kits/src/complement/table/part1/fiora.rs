use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::StateKind::{CcImmune, Invulnerable};
use gamedata::kit::Trigger::{AbilityHit, Attack};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // One vital at a time; the next one can be struck about two seconds later.
    Piece::Fix(Fix::Instantly("P", "PassiveHealAmount")),
    Piece::OnCooldown {
        counted: &[Attack, AbilityHit],
        cooldown: Said(2),
        hits: &[Take("P", "PassiveDamageTotal"), Take("P", "PassiveHealAmount")],
    },
    Piece::Fix(Fix::BoostByUltimate { at: "P", stat: MoveSpeed, value: "PercentMS*100" }),
    // She stands still while she parries.
    Piece::Fix(Fix::CastTime("W", Of("W", "ParryDuration"))),
    Piece::Fix(Fix::StateFor("W", Invulnerable, Of("W", "ParryDuration"))),
    Piece::Fix(Fix::StateFor("W", CcImmune, Of("W", "ParryDuration"))),
    // Two empowered attacks: the second is the one that crits, the first only comes sooner.
    Piece::Fix(Fix::Empowers("E", Said(1), Some(Of("E", "BuffDuration")))),
    Piece::Fix(Fix::ReplacesAttack("E", "AttackTwopercentTAD")),
    // All four vitals, one after another while the challenge lasts.
    Piece::Fix(Fix::Over("R", "RDamageTotal", Of("R", "MarkDuration"))),
    Piece::Fix(Fix::NoCast(&["E", "R"])),
];
