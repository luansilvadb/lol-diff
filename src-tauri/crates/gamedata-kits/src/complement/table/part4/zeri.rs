use gamedata::kit::Slot::{E, P, R};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The burst is the attack she lives by: as often as she attacks, up to a cap.
    Piece::AttackIs { hits: &[Take("Q", "ActiveDamageThatCanCrit")] },
    Piece::SpeedCap { cap: Of("Q", "AttackSpeedCap"), excess_to_attack_damage: Of("Q", "ExcessAttackSpeedToADMult") },
    Piece::Fix(Fix::Explained("Q", "cooldown")),
    // Each burst gives a tenth of the charge; walking gives about as much again.
    every_nth(&[Attack], Said(5), &[Take("P", "PassiveMaxDamage")]),
    // The plain zap is weaker than a burst: only what it finishes off is worth it.
    Piece::Fix(Fix::Drop("P", "MinDamage")),
    Piece::ExecuteUnder { slot: P, at: "Q", health: "PassiveExecuteThreshold" },
    Piece::Fix(Fix::PerAttack("E", "BonusDamageTotal")),
    Piece::Fix(Fix::NoOnHit("E", "BonusDamageTotal")),
    Piece::During {
        slot: E,
        seconds: Some(Of("E", "BuffDuration")),
        on: &[Attack],
        hits: &[Take("E", "BonusDamageTotal")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // What passes through the first enemy.
    Piece::Fix(Fix::Drop("E", "PenDamagePercent")),
    Piece::Fix(Fix::GivenBackByCrit { at: "E", plain: Some("CDReductionPerHit"), critical: "CritCDReductionPerHit" }),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "MaxDistance")), blink: false }),
    Piece::Fix(Fix::NoOnHit("R", "TotalActiveDamage")),
    // It jumps to the enemies near the target, never to the target.
    Piece::Fix(Fix::When("R", "ChainPhysicalDamage", IfCondition)),
    Piece::Extends { slot: R, on: &[Attack, AbilityHit], seconds: ("R", "DurationIncreasePerHit") },
    Piece::Fix(Fix::QuickerCast {
        at: "W",
        from: Of("W", "BaseCastTime"),
        least: Of("W", "MinCastTime"),
        per_hundredth: Of("W", "ASpeedCastTimeScalarPerHundrethSecond"),
    }),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["W"], Target::Single)),
];
