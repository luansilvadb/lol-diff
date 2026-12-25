//! More of the champions whose damage comes from their attacks.

use gamedata::kit::HitKind::{Magic, Physical};
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};

use super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Past, Said};

pub const KAISA: &[Piece] = &[
    Piece::EveryNth {
        counted: &[Attack],
        every: Past("P", "PMaxStacks"),
        hits: &[Take("P", "PExecutePercentage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::Fix(Fix::PerAttack("P", "PBaseDamage")),
    // One full missile, the other five weaker on the same target.
    Piece::Fix(Fix::Count("Q", "TotalIndividualMissileDamage", Said(1))),
    Piece::Fix(Fix::AddWeaker {
        at: "Q",
        kind: Physical,
        value: "TotalIndividualMissileDamage",
        share: "ExtraHitReduction",
        count: 5,
    }),
];

pub const TRISTANA: &[Piece] = &[
    // The passive burst needs a unit to die.
    Piece::Fix(Fix::When("E", "PassiveDamage", IfCondition)),
    Piece::Fix(Fix::AddPerStack("E", Physical, "ActiveDamage", Some("ActivePerStackAmp"))),
    // How many stacks the bomb takes before it goes off.
    Piece::Stored {
        counted: &[Attack],
        release: None,
        max: Some(Of("E", "ActiveMaxStacks")),
        seconds: Some(Of("E", "ActiveDuration")),
        while_held: &[],
        first: &[],
        each: &[],
        at_max: None,
    },
];

pub const JHIN: &[Piece] = &[
    Piece::Fix(Fix::Single("R", "DamageCalc")),
    // His passive's attack damage, not a hit.
    Piece::Fix(Fix::Drop("P", "TotalADPercent")),
    Piece::Magazine {
        shots: Of("P", "MaxAmmo"),
        reload: Some(Of("P", "ReloadTime")),
        last: &[Take("P", "FourthShotExecutePercent")],
    },
    // The fourth bullet of the curtain lands twice as hard.
    Piece::Fix(Fix::Again("R", "DamageCalc")),
];

pub const GRAVES: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "MultiBulletDamage", Said(3))),
    Piece::AttackIs { hits: &[Take("P", "SingleBulletDamage"), Take("P", "MultiBulletDamage")] },
    Piece::Magazine { shots: Said(2), reload: None, last: &[] },
    Piece::Fix(Fix::When("R", "FalloffDamage", IfCondition)),
];

pub const SENNA: &[Piece] = &[
    // The range comes once every twenty souls, not with each.
    Piece::Fix(Fix::DropBoost("P", gamedata::kit::BoostStat::AttackRange)),
    Piece::Counter { name: "SennaSouls", per: &[Attack], max: None, boosts_of: Some("P") },
    Piece::Fix(Fix::PerAttack("P", "BonusOnHitDamage")),
    Piece::Mark {
        applied: &[Attack, Cast(Q), Cast(W)],
        spent: &[Attack],
        seconds: Some(Of("P", "MarkDuration")),
        hits: &[Take("P", "BonusCurentHealthDamage")],
    },
];

pub const SAMIRA: &[Piece] = &[
    // Only within blade range.
    Piece::Fix(Fix::When("P", "BonusMeleeDamage", IfCondition)),
    Piece::Fix(Fix::Count("W", "DamageCalc", Said(2))),
];

pub const JINX: &[Piece] = &[
    // Get Excited needs a takedown.
    Piece::Fix(Fix::DropBoosts("P")),
];

pub const APHELIOS: &[Piece] = &[
    Piece::Fix(Fix::Add("ApheliosSeverumQ", Physical, "TotalDamage", Always)),
    Piece::Fix(Fix::Add("ApheliosGravitumQ", Magic, "Damage", Always)),
    Piece::Fix(Fix::Add("ApheliosInfernumQ", Physical, "QWaveDamage", Always)),
    // The sentry's own shot; the other numbers of this key are the chakrams' bonus.
    Piece::Fix(Fix::Add("ApheliosCrescendumQ", Physical, "TurretDamage", Always)),
    // Bonuses of the Calibrum marks.
    Piece::Fix(Fix::When("R", "CalibrumRMarkBonusDamage", IfCondition)),
    Piece::Fix(Fix::When("ApheliosE", "BonusDamagePerMark", IfCondition)),
    Piece::Fix(Fix::Cooldown("ApheliosCalibrumQ", "CalibrumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosSeverumQ", "SeverumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosGravitumQ", "GravitumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosInfernumQ", "InfernumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosCrescendumQ", "CrescendumQCD")),
];

pub const KOGMAW: &[Piece] = &[
    // The death explosion is no part of a duel.
    Piece::Fix(Fix::When("P", "PassiveDamage", IfCondition)),
    Piece::Fix(Fix::DropBoosts("P")),
];
