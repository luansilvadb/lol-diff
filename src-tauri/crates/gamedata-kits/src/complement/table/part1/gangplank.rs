use super::super::super::piece::{Fix, Num, Piece};

use Num::{Ratio, Said};

pub const PIECES: &[Piece] = &[
    // The keg deals the damage of the attack that blows it up.
    Piece::Fix(Fix::PlusAttack("E", "BonusDamageToChampions")),
    // The waves are spread over the whole barrage, one after another.
    Piece::Fix(Fix::Count("R", "OneWaveDamage", Said(1))),
    Piece::Fix(Fix::Every(
        "R",
        "OneWaveDamage",
        Ratio("R", "ZoneDuration", "TotalWavesTooltip"),
        Some(Num::Of("R", "ZoneDuration")),
    )),
];
