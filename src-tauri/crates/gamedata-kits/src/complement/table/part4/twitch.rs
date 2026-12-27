use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Cast, Hit, Takedown};

use super::super::super::piece::{passes_on, Fix, Goes, Num, Piece, Take};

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
    // The bolts go through whoever is behind the target, a little weaker.
    Piece::Fix(Fix::AddShareOfAttack("R", Physical, "FallOffDamage*-100+100")),
    passes_on(&[Hit(R)], Target::Line, &[Take("R", "FallOffDamage")]),
];
