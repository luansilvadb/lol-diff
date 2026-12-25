//! Champions whose damage comes from their attacks.

use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};

use super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Past, Said};

pub const KALISTA: &[Piece] = &[
    // Spears pile up with attacks and Pierce; Rend pulls them all out.
    Piece::Stored {
        counted: &[Attack, Cast(Q)],
        release: Some(E),
        max: Some(Of("E", "MaxSpears")),
        seconds: None,
        while_held: &[],
        first: &[Take("E", "NormalDamage")],
        each: &[Take("E", "AdditionalDamage")],
        at_max: None,
    },
    // Soul-Mark needs the bound ally to mark the same target.
    Piece::Fix(Fix::When("W", "MaxHealthDamage", IfCondition)),
];

pub const DRAVEN: &[Piece] = &[
    Piece::Boomerang { slot: Q, held: Said(2), flight: Num::Flight("DravenSpinningReturn") },
    // The axes hit going and coming back.
    Piece::Fix(Fix::Count("R", "RCalculatedDamage", Said(2))),
];

pub const VAYNE: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack, Cast(E)],
    every: Said(3),
    hits: &[Take("W", "TotalDamage")],
    per_stack: &[],
    controls: &[],
}];

pub const ASHE: &[Piece] = &[
    // The flurry's damage is the attack's own.
    Piece::Fix(Fix::ReplacesAttack("Q", "EmpoweredDamage")),
    // The flurry is every attack while Ranger's Focus lasts.
    Piece::Fix(Fix::When("Q", "EmpoweredDamage", Always)),
    // The damage of her plain attacks, which the tooltip leaves without a type.
    Piece::Fix(Fix::AttackShare("P", "DamageBonus")),
];

pub const EZREAL: &[Piece] = &[
    Piece::Stacking {
        counted: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "StackDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::Mark {
        applied: &[Cast(W)],
        spent: &[Attack, Cast(Q), Cast(E), Cast(R)],
        seconds: None,
        hits: &[Take("W", "Damage")],
    },
];

pub const TWITCH: &[Piece] = &[
    Piece::Stored {
        counted: &[Attack, Cast(W)],
        release: Some(E),
        max: Some(Of("P", "MaxStacks")),
        seconds: Some(Of("P", "Duration")),
        while_held: &[Take("P", "DamagePerSecond")],
        first: &[Take("E", "BaseDamage")],
        each: &[Take("E", "PhysicalDamagePerStack"), Take("E", "MagicDamagePerStack")],
        at_max: None,
    },
    Piece::Fix(Fix::Lasts("W", gamedata::kit::ControlKind::Slow, Of("W", "Duration"))),
];

pub const CAITLYN: &[Piece] = &[
    Piece::Mark {
        applied: &[Cast(W)],
        spent: &[Attack],
        seconds: None,
        hits: &[Take("P", "HeadShotBonusDamage"), Take("W", "HeadshotBonusDamage")],
    },
    Piece::Mark { applied: &[Cast(E)], spent: &[Attack], seconds: None, hits: &[Take("P", "HeadShotBonusDamage")] },
    Piece::EveryNth {
        counted: &[Attack],
        every: Past("P", "AttacksPerHeadshot"),
        hits: &[Take("P", "HeadShotBonusDamage")],
        per_stack: &[],
        controls: &[],
    },
];

pub const LUCIAN: &[Piece] = &[
    Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "TotalDamage")] },
    // Vigilance needs an ally's heal or shield, or an enemy held near him.
    Piece::Fix(Fix::When("P", "PassiveTotalDamage", IfCondition)),
    Piece::Fix(Fix::Count("R", "DamagePerBullet", Said(1))),
    Piece::RapidFire {
        slot: R,
        per_second: Num::Ratio("R", "NumShots", "Duration"),
        seconds: Of("R", "Duration"),
        on_hit_share: None,
        replaces: true,
    },
];
