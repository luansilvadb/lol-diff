use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Ratio, Said};

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown { counted: &[Attack], cooldown: Of("P", "Cooldown"), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::Renewed("P", Hit(E))),
    Piece::Cleanse { slot: W, only_slows: false },
    // The keg deals the damage of the attack that blows it up.
    Piece::Fix(Fix::PlusCritAttack("E", "BonusDamageToChampions")),
    Piece::Pierces { slot: E, armor: ("E", "BarrelArmorPenetration") },
    // The waves are spread over the whole barrage, one after another.
    Piece::Fix(Fix::Count("R", "OneWaveDamage", Said(1))),
    Piece::Fix(Fix::Every(
        "R",
        "OneWaveDamage",
        Ratio("R", "ZoneDuration", "TotalWavesTooltip"),
        Some(Of("R", "ZoneDuration")),
    )),
];
