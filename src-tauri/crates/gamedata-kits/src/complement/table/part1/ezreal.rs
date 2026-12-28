use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack, Cast, Hit};

use super::super::super::piece::{restore, Fix, Num, Piece, Restore, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Stacking {
        counted: &[AbilityHit],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "StackDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::Mark {
        applied: &[Cast(W)],
        spent: &[Attack, Cast(Q), Cast(E), Cast(R)],
        seconds: Some(Of("W", "DetonationTimeout")),
        hits: &[Take("W", "Damage")],
    },
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // Set off by an ability, most of the time the shot, it gives back that cost and more.
    Piece::Restores(Restore {
        of_cost: Some((Q, Said(1))),
        share: Hundredths(75),
        ..restore(W, &[Hit(W)], "ManaReturn")
    }),
];
