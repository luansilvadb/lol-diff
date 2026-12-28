use gamedata::kit::Circumstance::{Combo, Far};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::IfCondition;
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Reach, Rest, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Form(Q, "Takedown")),
    Piece::Fix(Fix::Form(W, "Pounce")),
    Piece::Fix(Fix::Form(E, "Swipe")),
    Piece::Transform {
        slot: Some(R),
        forms: &["Takedown", "Pounce", "Swipe"],
        seconds: None,
        boosts_of: None,
        gains: &[],
        attack_range: None,
    },
    Piece::Fix(Fix::GrowsTo {
        at: "E",
        low: "TotalHealing",
        high: "MaxHealing",
        target: false,
        full: Rest("E", "MaxHealThreshold"),
    }),
    // So much more for each percent of health the target is missing.
    Piece::Fix(Fix::GrowsTo {
        at: "Takedown",
        low: "TotalTakedownDamage",
        high: "spell.AspectOfTheCougar:TotalTakedownDamage+\
               spell.AspectOfTheCougar:TotalTakedownDamage*spell.AspectOfTheCougar:TakedownDamageAmp",
        target: true,
        full: Said(1),
    }),
    // Whom the spear or the trap landed on is hunted, and takes that share more of the bite. The share
    // goes in before the bite takes the attack's place, which it does only once.
    Piece::Fix(Fix::AddPartOf {
        at: "Takedown",
        of: Take("Takedown", "TotalTakedownDamage"),
        share: Some("Effect5Amount"),
        count: Said(1),
        kind: None,
    }),
    Piece::Fix(Fix::When("Takedown", "Effect5Amount", IfCondition)),
    Piece::Fix(Fix::HitNeeds("Takedown", "Effect5Amount", Combo)),
    Piece::Fix(Fix::ReplacesAttack("Takedown", "TotalTakedownDamage")),
    Piece::Fix(Fix::Explained("Takedown", "Magic spell.AspectOfTheCougar:TakedownDamageAmp")),
    Piece::Fix(Fix::CastTime("Takedown", Said(0))),
    Piece::Fix(Fix::CastTime("Pounce", Said(0))),
    Piece::Fix(Fix::Dash { at: "Pounce", distance: None, blink: false }),
    Piece::Fix(Fix::FollowsUltimate("Takedown")),
    Piece::Fix(Fix::FollowsUltimate("Pounce")),
    Piece::Fix(Fix::FollowsUltimate("Swipe")),
    Piece::Fix(Fix::CastTime("R", Said(0))),
    // A spear that lands gives the change of shape back.
    Piece::Fix(Fix::Renewed("R", Hit(Q))),
    Piece::Goes(Goes::To("E", "TotalHealing", Whom::AllyOrSelf)),
    Piece::Goes(Goes::To("E", "MaxHealing", Whom::AllyOrSelf)),
    // The speed goes with the heal.
    Piece::Goes(Goes::Boost("E", gamedata::kit::BoostStat::AttackSpeed, Whom::AllyOrSelf)),
    Piece::Fix(Fix::Dash { at: "Pounce", distance: Some(Reach("Pounce")), blink: false }),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    Piece::Fix(Fix::HitNeeds("Q", "HumanMaximumDamage", Far)),
];
