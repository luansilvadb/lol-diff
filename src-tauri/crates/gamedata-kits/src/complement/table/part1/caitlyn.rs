use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Cast, Hit};

use super::super::super::piece::{passes_on, Fix, Num, Piece, Take};

use Num::{Hundredths, Past, Said};

pub const PIECES: &[Piece] = &[
    Piece::Mark {
        applied: &[Cast(W)],
        spent: &[Attack],
        seconds: None,
        hits: &[Take("P", "HeadShotBonusDamage"), Take("W", "HeadshotBonusDamage")],
    },
    Piece::Mark { applied: &[Cast(E)], spent: &[Attack], seconds: None, hits: &[Take("P", "HeadShotBonusDamage")] },
    Piece::EveryNth {
        counted: &[Attack],
        every: Past("P", "AttacksPerHeadshot"),
        hits: &[Take("P", "HeadShotBonusDamage")],
        per_stack: &[],
        controls: &[],
    },
    // She aims for a second after the cast the records hold.
    Piece::Fix(Fix::CastTime("R", Hundredths(138))),
    // The trap arms a second after it is set, and who sprang one springs no other for three: neither is
    // in the files.
    Piece::Fix(Fix::LandsAfter("W", Said(1))),
    Piece::Fix(Fix::TargetCooldown("W", "3")),
    // Whole on the first it meets, and wider and weaker from there on.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    passes_on(&[Hit(Q)], Target::Line, &[Take("Q", "SecondaryDamage")]),
    // How far the net throws her back, in no file (wiki).
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Num::Of("E", "390")), blink: false }),
];
