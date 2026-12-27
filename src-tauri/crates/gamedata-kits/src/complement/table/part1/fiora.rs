use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::Slot::{R, W};
use gamedata::kit::StateKind::{CcImmune, Invulnerable};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // One vital at a time. The next shows up at once and can be struck 1.75 seconds later, on a side
    // she has to reach against someone who turns away: about three seconds in all.
    Piece::Fix(Fix::Instantly("P", "PassiveHealAmount")),
    Piece::OnCooldown {
        counted: &[Attack, AbilityHit],
        cooldown: Said(3),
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
    // All four vitals, one after another: with the Q she is around the target in half the time the
    // challenge lasts.
    Piece::Fix(Fix::Over("R", "RDamageTotal", Of("R", "MarkDuration*0.5"))),
    // The ring that heals is there once the four are done.
    Piece::Later {
        slot: R,
        seconds: Of("R", "MarkDuration*0.5"),
        within: None,
        hits: &[Take("R", "HealPerSecondCalc")],
        controls: &[],
    },
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    // The stab finds its target by itself, one of them, and so does the first champion stop the parry.
    Piece::Fix(Fix::LandsOn(&["Q", "W"], Target::Single)),
    Piece::Goes(Goes::Aimed("Q", false)),
    // Whoever takes the riposte attacks slower as well.
    Piece::Weaken {
        slot: W,
        seconds: Of("W", "CCDuration"),
        takes: &[Gain { at: "W", stat: AttackSpeed, value: "AttackSlowPercent*-100", less: None }],
    },
];
