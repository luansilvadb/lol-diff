//! Keys where one cast does only one of the things the tooltip lists, or the bigger figure needs
//! something first: what a plain fight does not get is marked apart instead of added up.

use gamedata::kit::When::{Always, AtBest, IfCondition};

use super::super::piece::{Fix, Piece};

// The falling star is the upgrade of the stardust.
pub const AURELIONSOL: &[Piece] =
    &[Piece::Fix(Fix::When("R", "R2Damage", IfCondition)), Piece::Fix(Fix::When("R", "ShockwaveDamage", IfCondition))];
pub const BARD: &[Piece] = &[Piece::Fix(Fix::When("W", "MaxHeal", AtBest))];
// The ultimate empowers one of the basic keys: the rockets are the one taken.
pub const HEIMERDINGER: &[Piece] = &[
    Piece::Fix(Fix::When("R", "WUltDamage", IfCondition)),
    Piece::Fix(Fix::When("R", "WUltTotalDamage", Always)),
    Piece::Fix(Fix::When("R", "QUltDamageBeam", IfCondition)),
    Piece::Fix(Fix::When("R", "EUltDamage", IfCondition)),
];
pub const PANTHEON: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "HoldDamageCalc", IfCondition)),
    Piece::Fix(Fix::When("Q", "EmpoweredDamageCalc", IfCondition)),
];
pub const RUMBLE: &[Piece] = &[Piece::Fix(Fix::When("W", "EmpoweredShield", AtBest))];
// The dragon's versions are the ultimate's.
pub const SHYVANA: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "Calc_Dragon_Form_Damage", IfCondition)),
    Piece::Fix(Fix::When("E", "Calc_Dragon_Damage", IfCondition)),
    Piece::Fix(Fix::When("E", "DamagePerSecond", IfCondition)),
];
pub const SMOLDER: &[Piece] = &[Piece::Fix(Fix::When("Q", "Tier3_Burn", IfCondition))];
// The chord comes every third spell.
pub const SONA: &[Piece] = &[Piece::Fix(Fix::When("Q", "TotalStaccatoDamage", IfCondition))];
pub const TALIYAH: &[Piece] = &[Piece::Fix(Fix::When("E", "DetonationDamage", IfCondition))];
// Awakened versions.
pub const UDYR: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "EmpoweredLightningBonusMax", IfCondition)),
    Piece::Fix(Fix::When("W", "RecastShield", IfCondition)),
    Piece::Fix(Fix::When("W", "RecastHeal", IfCondition)),
    Piece::Fix(Fix::When("W", "LifeOnHitAwakened", IfCondition)),
    Piece::Fix(Fix::When("R", "PercentHPBlast", IfCondition)),
];
pub const VLADIMIR: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "EmpoweredHealTooltip", IfCondition)),
    Piece::Fix(Fix::When("R", "SecondaryHealingTooltip", IfCondition)),
];
pub const YUUMI: &[Piece] = &[Piece::Fix(Fix::When("Q", "TotalMissileDamageEmpowered", AtBest))];
