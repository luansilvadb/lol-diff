use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::StateKind::{Invisible, Untargetable};
use gamedata::kit::Trigger::{Attack, Cast, Hit};
use gamedata::kit::{LeapTo, Target};

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Take};

use Num::{Of, Reach, Rest, Said};

pub const PIECES: &[Piece] = &[
    // The ring opens on a champion an ability hurts; leaving it readies the attack.
    Piece::Mark {
        applied: &[Hit(Q), Hit(E), Hit(R)],
        spent: &[Attack],
        seconds: Some(Said(4)),
        hits: &[Take("P", "Damage")],
    },
    // The shroud fills the energy back up.
    Piece::Restores(restore(W, &[Cast(W)], "EnergyRestore")),
    // Only at the tip.
    Piece::Fix(Fix::Conditional("Q", Slow)),
    Piece::Fix(Fix::DropState("W", Untargetable)),
    Piece::Fix(Fix::GrowsTo {
        at: "R",
        low: "Cast2DamageMin",
        high: "Cast2DamageMax",
        target: true,
        full: Rest("R", "MaxExecuteThreshold"),
    }),
    // She flips away and, if the shuriken lands, comes back on whoever it marked: in a fight, on them.
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    Piece::Goes(Goes::Leap("E", LeapTo::Enemy)),
    // It is aimed at one, and reaches whoever is on the way.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Line)),
    // Five knives, fanned out.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Cone)),
    // Each attack or ability shows her for about a second: hidden for half of the shroud.
    Piece::Fix(Fix::StateFor("W", Invisible, Of("W", "BaseDuration*0.5"))),
    Piece::Fix(Fix::ControlNeeds("Q", Slow, Spot)),
];
