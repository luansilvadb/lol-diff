use gamedata::kit::BoostStat::{AttackRange, AttackSpeed, Health};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Takedown};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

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
    // 0.2 of ability haste for each percent of attack speed: close to 15% less for each 100%.
    Piece::Fix(Fix::CooldownByAttackSpeed {
        at: "Q",
        per_bonus: Of("Q", "PerSideCDAttackSpeedMultiplier*0.75"),
        at_most: Of("Q", "PerSideCDAttackSpeedMultiplier*2"),
    }),
    Piece::Fix(Fix::Crit("Q", "BaseDamage")),
    // Every slash goes for the one with the least health, and she does nothing else meanwhile.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    Piece::Fix(Fix::CastTime("E", Of("E", "TotalDuration"))),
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
    // The key needs a Void Coral, which only a takedown leaves: its cooldown of a second is not a
    // pace, and until then she has nothing from it but what it adds to attacks.
    Piece::Gate { slot: R, counted: &[Takedown], count: Said(1) },
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropBoosts("R")),
    Piece::Fix(Fix::Explained("R", "boost ")),
    Piece::Transform {
        slot: None,
        forms: &[],
        seconds: Some(Of("R", "SteroidDuration")),
        boosts_of: None,
        gains: &[
            Gain { at: "R", stat: Health, value: "MaxHealthOnDevour", less: None },
            Gain { at: "R", stat: AttackSpeed, value: "TotalASMod*100", less: None },
            Gain { at: "R", stat: AttackRange, value: "BonusAARange", less: None },
        ],
        attack_range: None,
    },
    // The coral bursts as she eats it, after the takedown that leaves it.
    Piece::Fix(Fix::When("R", "TotalExplosionDamage", Always)),
    Piece::Waits {
        counted: &[Takedown],
        cooldown: ("R", "SteroidDuration"),
        hits: &[Take("R", "TotalExplosionDamage")],
        controls: &[],
    },
    // The width of the dash is in no file.
    Piece::Goes(Goes::Width("Q", Of("Q", "200"))),
];
