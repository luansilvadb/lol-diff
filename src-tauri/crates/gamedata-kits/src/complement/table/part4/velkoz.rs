use gamedata::kit::ControlKind::{KnockBack, Slow};
use gamedata::kit::HitKind::True;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::AtBest;

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // The rift strikes twice, and the ray leaves a stack every 0.7 seconds.
    every_nth(
        &[Hit(Q), Hit(W), Hit(W), Hit(E), Hit(R), Hit(R), Hit(R)],
        Of("P", "MaxStacks"),
        &[Take("P", "TotalDamage")],
    ),
    // Those close to him, in place of being knocked up.
    Piece::Fix(Fix::Conditional("E", KnockBack)),
    Piece::Fix(Fix::AsLongAs("R", Slow, "TotalDamage")),
    // On a target three stacks have gone off on.
    Piece::Fix(Fix::AsKind { at: "R", value: "TotalDamage", kind: True, when: AtBest }),
    Piece::Fix(Fix::LandsAfter("E", Of("E", "MaxDetonationTime"))),
];
