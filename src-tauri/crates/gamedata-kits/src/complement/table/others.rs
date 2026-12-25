//! Mages, tanks and shapeshifters.

use gamedata::kit::ControlKind::Stun;
use gamedata::kit::HitKind::True;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{AnyCast, Attack, Cast};
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const LUX: &[Piece] = &[
    Piece::Mark {
        applied: &[Cast(Q), Cast(E), Cast(R)],
        spent: &[Attack, Cast(R)],
        seconds: Some(Of("P", "DebuffDuration")),
        hits: &[Take("P", "TotalDamage")],
    },
    // The barrier shields her going out and coming back.
    Piece::Fix(Fix::Count("W", "TotalShieldTT", Said(2))),
];

pub const VIKTOR: &[Piece] = &[
    // Only after staying in the field.
    Piece::Fix(Fix::Conditional("W", Stun)),
];

pub const SWAIN: &[Piece] = &[
    Piece::Fix(Fix::When("P", "PassiveHealPercent", IfCondition)),
    Piece::Counter { name: "SoulFragment", per: &[Cast(W), Cast(E)], max: None, boosts_of: None },
];

pub const BLITZCRANK: &[Piece] = &[Piece::WhileReady { slot: R, hits: &[Take("R", "PassiveDamage")] }];

// The bonuses of the big form, which he does not have all the time.
pub const GNAR: &[Piece] = &[Piece::Fix(Fix::DropBoosts("P")), super::procs::GNAR_PROC];

pub const JAYCE: &[Piece] = &[
    Piece::Fix(Fix::Form(Q, "JayceShockBlast")),
    Piece::Fix(Fix::Form(W, "JayceHyperCharge")),
    Piece::Fix(Fix::Form(E, "JayceAccelerationGate")),
    // Only through the gate.
    Piece::Fix(Fix::When("JayceShockBlast", "EmpoweredDamage", IfCondition)),
];

pub const NIDALEE: &[Piece] =
    &[Piece::Fix(Fix::Form(Q, "Takedown")), Piece::Fix(Fix::Form(W, "Pounce")), Piece::Fix(Fix::Form(E, "Swipe"))];

pub const MASTERYI: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack],
    every: Of("P", "AttackCount"),
    hits: &[Take("P", "TotalDamage")],
    per_stack: &[],
    controls: &[],
}];

// Jab, then the hook: every second punch hits harder.
pub const SETT: &[Piece] = &[Piece::EveryNth {
    counted: &[Attack],
    every: Of("P", "NumHits"),
    hits: &[Take("P", "RightPunchBonus")],
    per_stack: &[],
    controls: &[],
}];

pub const SYLAS: &[Piece] =
    &[Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "PassiveDamage")] }];

pub const TARIC: &[Piece] = &[
    Piece::AfterCast { seconds: Some(Of("P", "Duration")), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::When("Q", "MaxStackHealing", AtBest)),
];

pub const VELKOZ: &[Piece] = &[Piece::EveryNth {
    counted: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
    every: Of("P", "MaxStacks"),
    hits: &[Take("P", "TotalDamage")],
    per_stack: &[],
    controls: &[],
}];

pub const HWEI: &[Piece] = &[
    Piece::Mark {
        applied: &[AnyCast],
        spent: &[AnyCast],
        seconds: Some(Of("P", "Duration")),
        hits: &[Take("P", "TotalDamage")],
    },
    // One of the three spells of the key is cast, not all.
    Piece::Fix(Fix::Drop("E", "Tooltip_EWDamage")),
    Piece::Fix(Fix::Drop("E", "Tooltip_EEDamage")),
    // One subject per cast: the first of each palette is the one counted.
    Piece::Fix(Fix::When("Q", "Tooltip_QWDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QEDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QEDamagePerSecond", IfCondition)),
    Piece::Fix(Fix::When("W", "Tooltip_WWShieldAmount", IfCondition)),
];

pub const GALIO: &[Piece] = &[Piece::OnCooldown {
    counted: &[Attack],
    cooldown: Of("P", "PassiveCooldownModified"),
    hits: &[Take("P", "TotalDamage")],
}];

pub const AMUMU: &[Piece] = &[
    // Cursed enemies take that share of magic damage again as true damage.
    Piece::Fix(Fix::AddShareOfDealt("P", True, "DamageAmp")),
];

pub const CORKI: &[Piece] = &[
    // Percentages the tooltip repeats as numbers; the number itself is BasicAttackTOOLTIP.
    Piece::Fix(Fix::Drop("P", "AttackConversion")),
    Piece::Fix(Fix::Drop("P", "CriticalStrikeTOOLTIP")),
];
