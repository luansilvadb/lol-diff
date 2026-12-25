use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    // Percentages the tooltip repeats as numbers; the number itself is BasicAttackTOOLTIP.
    Piece::Fix(Fix::Drop("P", "AttackConversion")),
    Piece::Fix(Fix::Drop("P", "CriticalStrikeTOOLTIP")),
];
