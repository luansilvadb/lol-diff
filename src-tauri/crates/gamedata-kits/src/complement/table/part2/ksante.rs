use gamedata::kit::BoostStat::{DamageReduction, Health};
use gamedata::kit::ControlKind::{KnockBack, Pull, Stun};
use gamedata::kit::HitKind::{Physical, True};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Stat;
use gamedata::kit::StateKind::CcImmune;
use gamedata::kit::Trigger::{Attack, Cast, Hit};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Mark {
        applied: &[Hit(Q), Hit(W), Hit(R)],
        spent: &[Attack],
        seconds: Some(Of("P", "MarkDuration")),
        hits: &[Take("P", "FlatDamage")],
    },
    // Two strikes that hit turn the third into a wave.
    Piece::EveryNth {
        counted: &[Cast(Q)],
        every: Said(3),
        hits: &[],
        per_stack: &[],
        controls: &[("Q", Stun), ("Q", Pull)],
    },
    Piece::Fix(Fix::Explained("Q", "refund")),
    Piece::Fix(Fix::NoCast(&["E"])),
    // The least it may be held; what a usual charge adds comes on top.
    Piece::Fix(Fix::CastTime("W", Of("W", "MinDurationTOOLTIP"))),
    Piece::Fix(Fix::ChargedIn("W", Of("W", "TimeToFullCharge"))),
    // The dash of a full hold (MaxDashBase). Held to it too, or it would grow on to the range shown.
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Of("W", "MaxDashBase")), blink: false }),
    Piece::Fix(Fix::ChargesTo("W", Of("W", "MaxDashBase"))),
    Piece::Fix(Fix::CertainBoost("W", DamageReduction)),
    Piece::Fix(Fix::BoostLasts("W", DamageReduction, Of("W", "MinDurationTOOLTIP"))),
    Piece::Fix(Fix::StateFor("W", CcImmune, Of("W", "MinDurationTOOLTIP"))),
    Piece::Fix(Fix::Lasts("W", Stun, Of("W", "MinKnockbackDuration"))),
    Piece::Fix(Fix::UpTo("W", Stun, Of("W", "MaxKnockbackDuration"))),
    // All Out: less health, faster keys and a share of the target's health with everything.
    Piece::Fix(Fix::Lasts("R", KnockBack, Of("R", "NoWallStunDuration"))),
    Piece::Fix(Fix::StateFor("R", CcImmune, Of("R", "CastTime"))),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: Health, value: "HealthLost*-1", less: None },
        Some(Of("R", "AllOutDuration")),
    )),
    Piece::Fix(Fix::OfOwn("R", Health, Stat::Health)),
    Piece::Fix(Fix::Renewed("W", Cast(R))),
    Piece::Fix(Fix::AddShareOf {
        at: "P",
        kind: Physical,
        value: "MaxHealthDamagePercent",
        of: Stat::Health,
        target: true,
    }),
    Piece::Fix(Fix::AddPartOf {
        at: "W",
        of: Take("W", "BaseDamage"),
        share: Some("RDamageIncreaseMin"),
        count: Said(1),
        kind: Some(True),
    }),
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "AllOutDuration")),
        on: &[Attack, Hit(Q), Hit(W)],
        hits: &[Take("P", "MaxHealthDamagePercent")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "AllOutDuration")),
        on: &[Hit(W)],
        hits: &[Take("W", "RDamageIncreaseMin")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "AllOutDuration")),
        on: &[Cast(Q)],
        hits: &[],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: Some(("Q", "RCooldownReduction*100")),
    },
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "AllOutDuration")),
        on: &[Cast(E)],
        hits: &[],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: Some(("E", "CooldownModAO*100")),
    },
    // The push, as fast as he carries, and the stun at the end of it.
    Piece::Fix(Fix::AddControl("R", Stun, Of("R", "TackleRange*0.001+NoWallStunDuration"))),
];
