use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "PassiveBonusMissileDamage", Of("P", "PassiveBonusMissiles"))),
    Piece::AfterCast { seconds: Some(Of("P", "BonusAttackDuration")), hits: &[Take("P", "PassiveBonusMissileDamage")] },
];
