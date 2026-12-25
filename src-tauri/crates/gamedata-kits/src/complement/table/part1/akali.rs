use gamedata::kit::ControlKind::Slow;
use gamedata::kit::LeapTo;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Reach, Rest, Said};

pub const PIECES: &[Piece] = &[
    // The ring opens on a champion an ability hurts; leaving it readies the attack.
    Piece::Mark {
        applied: &[Hit(Q), Hit(E), Hit(R)],
        spent: &[Attack],
        seconds: Some(Said(4)),
        hits: &[Take("P", "Damage")],
    },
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
];
