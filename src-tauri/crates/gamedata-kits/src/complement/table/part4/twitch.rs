use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Cast, Takedown};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The cask leaves one stack, and one more each second to whoever stays in the cloud.
    Piece::Stored {
        counted: &[Attack, Cast(W)],
        release: Some(E),
        max: Some(Of("P", "MaxStacks")),
        seconds: Some(Of("P", "Duration")),
        while_held: &[Take("P", "DamagePerSecond")],
        // The first stack counts too, on top of the flat part.
        first: &[Take("E", "BaseDamage"), Take("E", "PhysicalDamagePerStack"), Take("E", "MagicDamagePerStack")],
        each: &[Take("E", "PhysicalDamagePerStack"), Take("E", "MagicDamagePerStack")],
        at_max: None,
    },
    Piece::Fix(Fix::Lasts("W", gamedata::kit::ControlKind::Slow, Of("W", "Duration"))),
    Piece::Fix(Fix::Renewed("Q", Takedown)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q"])),
    Piece::Fix(Fix::Ground("W", Said(0))),
    Piece::Goes(Goes::Shared("P", "Poisoned")),
    Piece::Goes(Goes::Shared("W", "Poisoned")),
];
