use gamedata::kit::Slot::{E, Q, R, W};

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Form(Q, "Takedown")),
    Piece::Fix(Fix::Form(W, "Pounce")),
    Piece::Fix(Fix::Form(E, "Swipe")),
    Piece::Transform {
        slot: Some(R),
        forms: &["Takedown", "Pounce", "Swipe"],
        seconds: None,
        boosts_of: None,
        gains: &[],
        attack_range: None,
    },
];
