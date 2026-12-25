use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Single("R", "DamageCalc")),
    // His passive's attack damage, not a hit.
    Piece::Fix(Fix::Drop("P", "TotalADPercent")),
    Piece::CritRule {
        chance: None,
        damage: Some(Num::Rest("P", "CritReductionPercent")),
        excess_to_attack_damage: None,
        excess_to_life_steal: None,
    },
    Piece::Magazine {
        shots: Of("P", "MaxAmmo"),
        reload: Some(Of("P", "ReloadTime")),
        last: &[Take("P", "FourthShotExecutePercent")],
    },
    // The fourth bullet of the curtain lands twice as hard.
    Piece::Fix(Fix::Again("R", "DamageCalc")),
];
