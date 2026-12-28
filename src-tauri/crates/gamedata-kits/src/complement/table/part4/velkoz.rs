use gamedata::kit::Circumstance::Combo;
use gamedata::kit::ControlKind::{KnockBack, Slow};
use gamedata::kit::HitKind::True;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Hit, Takedown};
use gamedata::kit::When::AtBest;

use super::super::super::piece::{every_nth, restore, Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Width};

pub const PIECES: &[Piece] = &[
    // The rift strikes twice, and the ray leaves a stack every 0.7 seconds.
    every_nth(
        &[Hit(Q), Hit(W), Hit(W), Hit(E), Hit(R), Hit(R), Hit(R)],
        Of("P", "MaxStacks"),
        &[Take("P", "TotalDamage")],
    ),
    // Only whom it kills brings it back.
    Piece::Fix(Fix::OwnBlow("Q")),
    Piece::Restores(restore(Q, &[Takedown], "TooltipManaRefund")),
    // Those close to him, in place of being knocked up.
    Piece::Fix(Fix::Conditional("E", KnockBack)),
    Piece::Fix(Fix::AsLongAs("R", Slow, "TotalDamage")),
    // On a target three stacks have gone off on.
    Piece::Fix(Fix::AsKind { at: "R", value: "TotalDamage", kind: True, when: AtBest }),
    Piece::Fix(Fix::LandsAfter("E", Of("E", "MaxDetonationTime"))),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // He stands still for the whole ray.
    Piece::Fix(Fix::CastTime("R", Num::Channel("R"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // The rift closes a while after it opened, on whoever is still over it.
    Piece::Later {
        slot: W,
        seconds: Hundredths(75),
        within: Some(Width("W")),
        hits: &[Take("W", "SecondaryDamage")],
        controls: &[],
    },
    // How wide the ray is is in no file.
    Piece::Goes(Goes::Width("R", Of("R", "175"))),
    Piece::Fix(Fix::HitNeeds("R", "TotalDamage", Combo)),
];
