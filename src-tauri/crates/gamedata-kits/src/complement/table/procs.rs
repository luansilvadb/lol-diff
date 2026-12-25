//! Champions whose damage waits for a count of hits, a mark or a cast.

use gamedata::kit::ControlKind::{Ground, Slow, Suppress};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger;
use gamedata::kit::Trigger::{AnyCast, Attack, Cast};
use gamedata::kit::When::{Always, IfCondition, Total};

use super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Past, Said};

macro_rules! every_nth {
    ($counted:expr, $every:expr, $take:expr) => {
        Piece::EveryNth { counted: $counted, every: $every, hits: $take, per_stack: &[], controls: &[] }
    };
}

pub const AURORA: &[Piece] = &[every_nth!(&[Attack, AnyCast], Said(3), &[Take("P", "ProcDamage")])];
pub const NEEKO: &[Piece] = &[every_nth!(&[Attack], Said(3), &[Take("W", "PassiveBonusDamageCalc")])];
pub const TWISTEDFATE: &[Piece] = &[
    every_nth!(&[Attack], Said(4), &[Take("E", "BonusDamage")]),
    // One card per cast: the gold one, thrown as the attack itself.
    Piece::Fix(Fix::When("W", "BlueDamage", IfCondition)),
    Piece::Fix(Fix::When("W", "RedDamage", IfCondition)),
    Piece::Fix(Fix::ReplacesAttack("W", "GoldDamage")),
];
pub const VI: &[Piece] = &[every_nth!(&[Attack], Past("W", "StacksBeforeEffect"), &[Take("W", "TotalDamageTooltip")])];
pub const XINZHAO: &[Piece] = &[every_nth!(&[Attack], Said(3), &[Take("P", "TotalDamage")])];
pub const SKARNER: &[Piece] =
    &[every_nth!(&[Attack, Cast(Q), Cast(E)], Of("P", "StacksToTriggerPassive"), &[Take("P", "PercentHealthDamage")])];
pub const GNAR_PROC: Piece = every_nth!(&[Attack, Cast(Q)], Said(3), &[Take("W", "MiniTotalDamage")]);
// Three wounds from his abilities, then the attack that makes them bleed.
pub const TALON: &[Piece] = &[every_nth!(&[Cast(Q), Cast(W), Cast(R)], Said(3), &[Take("P", "BleedDamage")])];

// The dagger she picks up after placing it.
pub const KATARINA: &[Piece] = &[
    Piece::AfterCast { seconds: None, hits: &[Take("P", "TotalDamage")] },
    // The figures per knife restate the figures for the whole channel.
    Piece::Fix(Fix::When("R", "DamageCalc", Total)),
    Piece::Fix(Fix::When("R", "ADDamageCalc", Total)),
];

pub const MEL: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "PassiveBonusMissileDamage", Of("P", "PassiveBonusMissiles"))),
    Piece::AfterCast { seconds: Some(Of("P", "BonusAttackDuration")), hits: &[Take("P", "PassiveBonusMissileDamage")] },
];

pub const KSANTE: &[Piece] = &[Piece::Mark {
    applied: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
    spent: &[Attack],
    seconds: Some(Of("P", "MarkDuration")),
    hits: &[Take("P", "FlatDamage")],
}];

const BLEEDERS: &[Trigger] = &[Attack, Cast(Q), Cast(W), Cast(E)];

pub const BRIAR: &[Piece] = &[
    Piece::Fix(Fix::Drop("P", "BleedMaxDamageOverDurationTooltip")),
    Piece::Stored {
        counted: BLEEDERS,
        release: None,
        max: Some(Of("P", "MaxBleedStacks")),
        seconds: Some(Of("P", "BleedDuration")),
        while_held: &[Take("P", "BleedDamageOverDurationTooltip")],
        first: &[],
        each: &[],
        at_max: None,
    },
];

// The tooltip gives the bonus at full stacks, which a fight reaches at once.
pub const IRELIA: &[Piece] = &[
    Piece::Fix(Fix::PerAttack("P", "OnHitBonus")),
    Piece::Stacking {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "BuffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
];
pub const CAMILLE: &[Piece] =
    &[Piece::Fix(Fix::Drop("W", "OuterConeHealingRatio")), Piece::Fix(Fix::Drain("W", "OuterEdgeTooltip"))];
// The passive's number left there is the cap of the heal, not what each hit restores.
pub const GWEN: &[Piece] =
    &[Piece::Fix(Fix::PerAttack("E", "OnHitDamage")), Piece::Fix(Fix::When("P", "healcap", IfCondition))];
pub const JANNA: &[Piece] = &[Piece::Fix(Fix::PerAttack("P", "BonusDamage"))];
pub const LULU: &[Piece] = &[Piece::Fix(Fix::PerAttack("P", "CombinedDamage"))];
pub const YUNARA: &[Piece] =
    &[Piece::Fix(Fix::PerAttack("Q", "Calc_Passive_Damage")), Piece::Fix(Fix::PerAttack("Q", "Calc_Damage"))];
pub const ZERI: &[Piece] = &[Piece::Fix(Fix::PerAttack("E", "BonusDamageTotal"))];
pub const LILLIA: &[Piece] = &[Piece::Fix(Fix::When("R", "TotalDamage", Always)), super::casts::LILLIA_STACKS];
pub const SION: &[Piece] = &[Piece::Fix(Fix::When("W", "TotalDamage", Always))];
// Two empowered attacks: the second is the one that crits.
pub const FIORA: &[Piece] = &[Piece::Fix(Fix::ReplacesAttack("E", "AttackTwopercentTAD"))];

// The keg deals the damage of the attack that blows it up.
pub const GANGPLANK: &[Piece] = &[Piece::Fix(Fix::PlusAttack("E", "BonusDamageToChampions"))];
pub const TRUNDLE: &[Piece] = &[Piece::Fix(Fix::Drain("R", "TotalPercentHPDamage"))];
// Half of every second attack turns magic: no damage is added.
pub const YONE: &[Piece] = &[
    // On the way back the spirit repeats a share of what it dealt, as true damage.
    Piece::Fix(Fix::AddShareOfDealt("E", gamedata::kit::HitKind::True, "DeathmarkPercent")),
    Piece::Fix(Fix::Drop("P", "MagicDamageSplit")),
    // Critical chance turned into attack damage, not a hit.
    Piece::Fix(Fix::Drop("P", "YoneCritToAD")),
    Piece::Fix(Fix::Single("Q", "QDamage")),
];
// A bonus per stack, not a hit.
pub const ZAAHEN: &[Piece] = &[Piece::Fix(Fix::Drop("P", "PercentBonusADCalc"))];

// Where the tooltip writes one hit once for each way of casting, only one way happens.
pub const PYKE: &[Piece] = &[Piece::Fix(Fix::Single("Q", "TotalDamage"))];
pub const SYNDRA: &[Piece] = &[Piece::Fix(Fix::Single("E", "TotalDamage"))];
// The shield of the allies around is not a second one on herself.
pub const KARMA: &[Piece] = &[
    Piece::Fix(Fix::Drop("R", "REBonusShieldArea")),
    // The mantra empowers one of the keys: the first is the one counted.
    Piece::Fix(Fix::When("R", "RWHealAmount", IfCondition)),
    Piece::Fix(Fix::When("R", "REBonusShield", IfCondition)),
];

// Devouring an enemy suppresses them; the slow and the grounding are his own.
pub const TAHMKENCH: &[Piece] = &[
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropControl("R", Ground)),
    Piece::Fix(Fix::AddControl("R", Suppress, Of("R", "EnemyDuration"))),
];
