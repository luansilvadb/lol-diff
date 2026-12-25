use super::super::super::piece::{Fix, Piece};

// Each slash after the first is stronger than the one before.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Ramped { at: "Q", value: "QDamage", step: Some("QRampBonus"), more: 2 }),
    Piece::Fix(Fix::Ramped { at: "Q", value: "QEdgeDamage", step: Some("QRampBonus"), more: 2 }),
];
