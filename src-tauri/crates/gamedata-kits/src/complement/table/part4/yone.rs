use super::super::super::piece::{Fix, Num, Piece};

use Num::{Of, Past};

// Half of every second attack turns magic: no damage is added.
pub const PIECES: &[Piece] = &[
    Piece::CritRule {
        chance: Some(Past("P", "CritChanceMultiplier")),
        damage: Some(Of("P", "CritDamageMod")),
        excess_to_attack_damage: Some(Of("P", "YoneCritToAD*0.01")),
        excess_to_life_steal: None,
    },
    // On the way back the spirit repeats a share of what it dealt, as true damage.
    Piece::Fix(Fix::AddShareOfDealt("E", gamedata::kit::HitKind::True, "DeathmarkPercent")),
    Piece::Fix(Fix::Drop("P", "MagicDamageSplit")),
    // Critical chance turned into attack damage, not a hit.
    Piece::Fix(Fix::Drop("P", "YoneCritToAD")),
    Piece::Fix(Fix::Single("Q", "QDamage")),
];
