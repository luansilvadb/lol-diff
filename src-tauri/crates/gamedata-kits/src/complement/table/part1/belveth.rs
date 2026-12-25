use gamedata::kit::BoostStat::{AttackRange, AttackSpeed, Health};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::{Attack, Takedown};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The two readings are one the passive times and one that stacks: only the first stays.
    Piece::Fix(Fix::DropBoost("P", AttackSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackSpeed, value: "SheenSpeedPerStack", less: None },
        Some(Of("P", "SheenDuration")),
    )),
    Piece::Counter {
        name: "Lavender",
        stacks: Some("{7f3c01cf}"),
        per: &[Takedown],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "AttackSpeedPerStack", less: None }],
    },
    // Four directions, each waiting on its own; the key's cooldown is the pause between two.
    Piece::Fix(Fix::SideBySide { at: "Q", held: Said(4), each: "PerSideCooldown" }),
    Piece::Fix(Fix::Crit("Q", "BaseDamage")),
    Piece::Fix(Fix::Count("E", "DamagePerStrike", Said(1))),
    Piece::Fix(Fix::Count("E", "MaxDamagePerStrikeTooltip", Said(1))),
    Piece::Fix(Fix::Times("E", "DamagePerStrike", "TotalStrikes")),
    Piece::Fix(Fix::Times("E", "MaxDamagePerStrikeTooltip", "TotalStrikes")),
    Piece::Fix(Fix::Over("E", "DamagePerStrike", Of("E", "TotalDuration"))),
    Piece::Fix(Fix::Crit("E", "DamagePerStrike")),
    Piece::Fix(Fix::GrowsTo {
        at: "E",
        low: "DamagePerStrike",
        high: "MaxDamagePerStrikeTooltip",
        target: true,
        full: Said(1),
    }),
    Piece::OnHitShare {
        slot: E,
        take: Take("E", "DamagePerStrike"),
        share: Of("E", "OnHitRatio"),
        times: Some(("E", "TotalStrikes")),
    },
    Piece::Building {
        counted: &[Attack],
        max: None,
        seconds: Some(Of("R", "RPassiveStackDuration")),
        hits: &[Take("R", "FinalOnHitDamage")],
    },
    // The key needs a Void Coral, which a takedown leaves.
    Piece::Fix(Fix::When("R", "TotalExplosionDamage", IfCondition)),
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropBoosts("R")),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: Health, value: "MaxHealthOnDevour", less: None },
        Some(Of("R", "SteroidDuration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: AttackRange, value: "BonusAARange", less: None },
        Some(Of("R", "SteroidDuration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: AttackSpeed, value: "TotalASMod*100", less: None },
        Some(Of("R", "SteroidDuration")),
    )),
    Piece::Fix(Fix::ConditionalBoost("R", Health)),
    Piece::Fix(Fix::ConditionalBoost("R", AttackRange)),
    Piece::Fix(Fix::ConditionalBoost("R", AttackSpeed)),
];
