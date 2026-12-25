use super::super::super::piece::{Fix, Piece};

// The first spike and the three casts that follow; the three empowered hits are read.
pub const PIECES: &[Piece] = &[Piece::Fix(Fix::Ramped { at: "Q", value: "MissileDamage", step: None, more: 2 })];
