use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{restore, Fix, Num, Piece, Restore, Take};

use Num::{Hundredths, Of};

pub const PIECES: &[Piece] = &[
    // What the shuriken deals past the first enemy.
    Piece::Fix(Fix::When("Q", "PassThroughDamage", IfCondition)),
    // A shadow repeats the shuriken; its slash never adds damage.
    Piece::Echo { slot: W, copied: &[Q], seconds: Of("W", "ShadowDuration"), hits: &[Take("Q", "TotalDamage")] },
    Piece::Echo {
        slot: R,
        copied: &[Q],
        seconds: Of("R", "RShadowDurationDisplayed"),
        hits: &[Take("Q", "TotalDamage")],
    },
    // Slashes from him or his shadow bring the shadow back sooner.
    Piece::Fix(Fix::Refund {
        at: "W",
        on: Hit(E),
        what: Refunded::Itself,
        seconds: Some("spell.ZedE:ShadowHitCDR"),
        share: None,
    }),
    // The shadow's slash, not his own.
    Piece::Fix(Fix::Conditional("E", Slow)),
    Piece::Fix(Fix::AddShareOfDealt("R", Physical, "RDamageAmp")),
    Piece::Fix(Fix::Over("R", "RDamageAmp", Of("R", "RDeathMarkDuration"))),
    // The wait and the dash.
    Piece::Fix(Fix::State("R", Untargetable, Some(Hundredths(95)))),
    Piece::Fix(Fix::CastTime("R", Hundredths(95))),
    Piece::Fix(Fix::NoCast(&["W", "E"])),
    // Once for each shadow, and only if one of his abilities lands.
    Piece::Restores(Restore { every: Num::Wait("ZedW"), ..restore(W, &[Hit(Q), Hit(E)], "EnergyRestoreDoubleHit") }),
];
