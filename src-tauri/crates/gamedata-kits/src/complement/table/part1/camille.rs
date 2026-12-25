use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] =
    &[Piece::Fix(Fix::Drop("W", "OuterConeHealingRatio")), Piece::Fix(Fix::Drain("W", "OuterEdgeTooltip"))];
