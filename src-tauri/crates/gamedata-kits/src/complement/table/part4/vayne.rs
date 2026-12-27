use gamedata::kit::Circumstance::Wall;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::{Attack, Cast, Takedown};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::EveryNth {
        counted: &[Attack, Cast(E)],
        every: Said(3),
        hits: &[Take("W", "TotalDamage")],
        per_stack: &[],
        controls: &[],
    },
    // Tumbling hides her, and comes back sooner, only while the ultimate lasts.
    Piece::Fix(Fix::DropState("Q", Invisible)),
    Piece::Fix(Fix::DropState("R", Invisible)),
    Piece::Fix(Fix::NoCast(&["R", "Q"])),
    Piece::Fix(Fix::Drop("R", "TumbleCDReduction")),
    Piece::Extends { slot: R, on: &[Takedown], seconds: ("R", "DurationToAdd") },
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "BaseDuration")),
        on: &[Cast(Q)],
        hits: &[],
        controls: &[],
        gains: &[],
        states: &[(Invisible, Some(Of("R", "TumbleStealthDuration")))],
        cooldown_less: Some(("R", "TumbleCDReduction")),
    },
    Piece::Fix(Fix::HitNeeds("E", "EmpoweredDamageTT", Wall)),
    Piece::Fix(Fix::ControlNeeds("E", Stun, Wall)),
];
