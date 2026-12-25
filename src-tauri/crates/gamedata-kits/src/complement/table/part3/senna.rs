use gamedata::kit::BoostStat::{AttackRange, CritChance};
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Range and critical chance come once every twenty souls, not with each.
    Piece::Fix(Fix::Per("P", AttackRange, Of("P", "StacksForBonus"))),
    Piece::Fix(Fix::Per("P", CritChance, Of("P", "StacksForBonus"))),
    Piece::Counter {
        name: "SennaSouls",
        stacks: Some("{e88568f8}"),
        per: &[Attack],
        max: None,
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::CritRule {
        chance: None,
        damage: Some(Of("P", "CritDamageMod")),
        excess_to_attack_damage: None,
        excess_to_life_steal: Some(Of("P", "CritToLifestealConversionPercent")),
    },
    Piece::Fix(Fix::PerAttack("P", "BonusOnHitDamage")),
    Piece::Mark {
        applied: &[Attack, Cast(Q), Cast(W)],
        spent: &[Attack],
        seconds: Some(Of("P", "MarkDuration")),
        hits: &[Take("P", "BonusCurentHealthDamage")],
    },
];
