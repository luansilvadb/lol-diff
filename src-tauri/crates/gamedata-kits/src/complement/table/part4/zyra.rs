use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Drop("P", "PlantDamage")),
    // Each of the two keys wakes the seeds it touches. A plant attacks 0.8 times a second, and
    // those that join another on the same target deal half. Two attacks from afar kill one, or a single
    // one from near: they live for six tenths of their time.
    Piece::Summons {
        slot: Q,
        max: Said(2),
        seconds: Some(Of("P", "PlantDuration*0.6")),
        interval: Some(Hundredths(125)),
        hits: &[Take("Q", "PlantDamage")],
        replaces: false,
        further: Some(Hundredths(50)),
        on_hit_share: None,
    },
    Piece::Summons {
        slot: E,
        max: Said(1),
        seconds: Some(Of("P", "PlantDuration*0.6")),
        interval: Some(Hundredths(125)),
        hits: &[Take("E", "PlantDamage")],
        replaces: false,
        further: Some(Hundredths(50)),
        on_hit_share: None,
    },
    // The plants slow, not the roots.
    Piece::Fix(Fix::Conditional("E", Slow)),
    // For the plants inside, which also deal half as much again.
    Piece::Fix(Fix::Explained("R", "Heal ")),
];
