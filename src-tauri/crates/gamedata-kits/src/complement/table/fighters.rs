//! Champions who fight in close quarters.

use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::{KnockUp, Root, Stun};
use gamedata::kit::HitKind::{Physical, True};
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Trigger::{AnyCast, Attack, Cast};
use gamedata::kit::When::IfCondition;

use super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const DIANA: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackSpeed, value: "BonusAS", less: None })),
    Piece::Stacking {
        counted: &[AnyCast],
        max: Said(1),
        seconds: Of("P", "BuffDuration"),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "EmpoweredAS", less: Some("BonusAS") }],
    },
    Piece::EveryNth {
        counted: &[Attack],
        every: Of("P", "AttackCount"),
        hits: &[Take("P", "CleaveDamage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::Reset { applied: &[Cast(Q)], reset: E, seconds: Of("Q", "MoonlightDuration") },
    // Only with a second champion in the circle.
    Piece::Fix(Fix::When("R", "RMultihitAmplification", IfCondition)),
];

pub const EKKO: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack, AnyCast],
    every: Said(3),
    hits: &[Take("P", "ThreeHitDamage")],
    per_stack: &[],
    controls: &[],
}];

pub const RIVEN: &[Piece] = &[
    Piece::Fix(Fix::Single("Q", "FirstSlashDamage")),
    // Only the third slash knocks up.
    Piece::Fix(Fix::Conditional("Q", KnockUp)),
    Piece::Recast { slot: Q, times: Said(2), seconds: None, hits: &[Take("Q", "FirstSlashDamage")] },
    Piece::AfterCast { seconds: Some(Said(6)), hits: &[Take("P", "TotalDamage")] },
];

pub const YASUO: &[Piece] = &[
    // Every third Steel Tempest is the whirlwind.
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(3), hits: &[], per_stack: &[], controls: &[("Q", KnockUp)] },
    // Critical chance past the cap becomes attack damage; not a bonus he starts with.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::When("E", "BonusDamagePerStack", IfCondition)),
];

pub const ZED: &[Piece] = &[
    Piece::Fix(Fix::AddShareOfDealt("R", Physical, "RDamageAmp")),
    // What the shuriken deals past the first enemy.
    Piece::Fix(Fix::When("Q", "PassThroughDamage", IfCondition)),
    Piece::Echo { slot: W, copied: &[Q], seconds: Of("W", "ShadowDuration"), hits: &[Take("Q", "TotalDamage")] },
];

pub const DARIUS: &[Piece] = &[
    Piece::Stored {
        counted: &[Attack, Cast(Q), Cast(W), Cast(gamedata::kit::Slot::R)],
        release: None,
        max: Some(Of("P", "MaxStacks")),
        seconds: Some(Of("P", "BleedDuration")),
        while_held: &[Take("P", "BleedDamagePerStack")],
        first: &[],
        each: &[],
        at_max: Some("P"),
    },
    // Blade or handle, never both.
    Piece::Fix(Fix::When("Q", "HandleDamage", IfCondition)),
    Piece::Fix(Fix::AddPerStack("R", True, "Damage", Some("RDamagePercentPerHemoStack"))),
];

pub const URGOT: &[Piece] = &[
    Piece::Fix(Fix::Count("W", "DamagePerShot", Said(1))),
    Piece::RapidFire {
        slot: W,
        per_second: Of("W", "WAttacksPerSecond"),
        seconds: Of("W", "Duration"),
        on_hit_share: Some(Of("W", "OnHitDamageReduction")),
        replaces: true,
    },
    Piece::OnCooldown { counted: &[Attack], cooldown: Of("P", "PerLegCD"), hits: &[Take("P", "ADDamage")] },
    Piece::Execute { slot: gamedata::kit::Slot::R, below: Of("R", "RHealthThreshold") },
];

pub const AZIR: &[Piece] = &[
    Piece::Proxy {
        slot: W,
        max: Num::Charges("W"),
        seconds: Some(Of("W", "SoldierDuration")),
        hits: &[Take("W", "TotalDamage")],
        replaces: true,
    },
    // The Sun Disc is a turret, not part of a fight between champions.
    Piece::Fix(Fix::Drop("P", "TowerDamage")),
    Piece::Fix(Fix::DropBoosts("P")),
];

pub const LEBLANC: &[Piece] = &[
    // The mimic deals one of these, after which ability she cast last.
    Piece::Fix(Fix::Give(Take("R", "RQ1Damage"), "LeblancRQ")),
    Piece::Fix(Fix::Give(Take("R", "RQ2Damage"), "LeblancRQ")),
    Piece::Fix(Fix::Give(Take("R", "RWDamage"), "LeblancRW")),
    Piece::Fix(Fix::Give(Take("R", "RE1Damage"), "LeblancRE")),
    Piece::Fix(Fix::Give(Take("R", "RE2Damage"), "LeblancRE")),
    Piece::Fix(Fix::DropControl("R", Root)),
];

pub const BRAUM: &[Piece] = &[
    Piece::EveryNth {
        counted: &[Attack, Cast(Q)],
        every: Of("P", "StackCap"),
        hits: &[Take("P", "TotalDamage")],
        per_stack: &[],
        controls: &[("P", Stun)],
    },
    // Dealt only while the target cannot be stunned again.
    Piece::Fix(Fix::When("P", "OnHitDamage", IfCondition)),
];
