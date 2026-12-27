use gamedata::kit::Circumstance::ChosenWall;
use gamedata::kit::ControlKind::{Stun, Suppress};
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::StateKind::SlowImmune;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{spreads, Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The poison of three stacks starts over with each new one: once every four seconds at most.
    Piece::Fix(Fix::Over("P", "PercentHealthDamage", Of("P", "Duration"))),
    Piece::Rhythm {
        counted: &[Attack, Hit(Q), Hit(R)],
        per_attack: None,
        every: Of("P", "StacksToTriggerPassive"),
        wait: Some(("P", "Duration")),
        hits: &[Take("P", "PercentHealthDamage")],
        controls: &[],
        gains: &[],
        lasts: None,
    },
    // Three attacks, the last with the health; throwing the boulder ends them for the same blow.
    Piece::Fix(Fix::Single("Q", "AbilityDamage")),
    Piece::Fix(Fix::Count("Q", "AbilityDamage", Said(3))),
    Piece::Fix(Fix::NextAttack("Q", "AbilityDamage")),
    Piece::Fix(Fix::NextAttack("Q", "MaxHPPercent")),
    Piece::Fix(Fix::Empowers("Q", Said(3), Some(Of("Q", "RockHoldDuration")))),
    // Whoever he runs into is carried for the last second of the charge; the rest wants a wall.
    Piece::Fix(Fix::AddControl("E", Suppress, Said(1))),
    Piece::Fix(Fix::When("E", "PinDamage", IfCondition)),
    Piece::Fix(Fix::Conditional("E", Stun)),
    Piece::Fix(Fix::StateFor("E", SlowImmune, Of("E", "ChargeDuration"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    Piece::Goes(Goes::Width("E", Of("E", "GrabHitboxRadius*2"))),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Num::Reach("E")), blink: false }),
    // The boulder also hurts those around the target.
    spreads(&[Hit(Q)], Target::Area, &[Take("Q", "AbilityDamage")]),
    Piece::Fix(Fix::HitNeeds("E", "PinDamage", ChosenWall)),
    Piece::Fix(Fix::ControlNeeds("E", Stun, ChosenWall)),
];
