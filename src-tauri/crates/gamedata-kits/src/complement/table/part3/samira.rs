use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::StateKind::Block;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Trigger::{AbilityHit, Attack, Hit, Takedown};
use gamedata::kit::When::IfCondition;
use gamedata::kit::{LeapTo, Target};

use super::super::super::piece::{spreads, Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Inferno Trigger wants Style S: six grades, each from a hit unlike the last.
    Piece::Gate { slot: R, counted: &[Attack, AbilityHit], count: Said(6) },
    Piece::Stacking {
        counted: &[Attack, AbilityHit],
        max: Said(6),
        seconds: Of("P", "DurationTOOLTIP"),
        boosts_of: Some("P"),
        gains: &[],
    },
    // Only within blade range, and twice as much on a dying target.
    Piece::Fix(Fix::GrowsTo {
        at: "P",
        low: "BonusMeleeDamage",
        high: "EmpoweredMeleeDamageTooltip",
        target: true,
        full: Said(1),
    }),
    Piece::Fix(Fix::Drop("P", "EmpoweredMeleeDamageTooltip")),
    Piece::Fix(Fix::When("P", "BonusMeleeDamage", IfCondition)),
    Piece::Fix(Fix::Lasts("P", KnockUp, Of("P", "spell.SamiraPJuggle:Duration"))),
    // The shot or the slash, never both.
    Piece::Fix(Fix::Single("Q", "DamageCalc")),
    Piece::Fix(Fix::CritWeight("Q", "DamageCalc", Of("Q", "CritDamageMod"))),
    Piece::Fix(Fix::LifeSteal("Q", Of("Q", "LifestealMod"))),
    Piece::Fix(Fix::Count("W", "DamageCalc", Said(2))),
    // The whirl destroys the projectiles that come at her: the same wall as any other.
    Piece::Fix(Fix::State("W", Block, Some(Of("W", "SlashDuration")))),
    Piece::Fix(Fix::Renewed("E", Takedown)),
    // She neither attacks nor shoots while she whirls, nor for as long as the ultimate fires: ten shots,
    // the first of them after a moment.
    Piece::Fix(Fix::CastTime("W", Of("W", "SlashDuration"))),
    Piece::Fix(Fix::CastTime("R", Hundredths(228))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // Her attacks reach farther to whoever cannot move, by anyone's doing, and take her there.
    Piece::Fix(Fix::DashWith {
        at: "P",
        distance: Of("P", "spell.SamiraPJuggle:RangeCheck"),
        barefoot: None,
        with: Attack,
    }),
    Piece::Goes(Goes::Leap("P", LeapTo::Enemy)),
    Piece::Goes(Goes::Shared("P", "Immobilized")),
    // The dash cuts whoever it goes through.
    spreads(&[Hit(E)], Target::Line, &[Take("E", "DashDamage")]),
    // For as long as it fires.
    Piece::TakesLifeSteal { slot: R, seconds: Hundredths(228), share: ("R", "LifestealMod*100") },
];
