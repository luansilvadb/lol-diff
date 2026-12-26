use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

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
];
