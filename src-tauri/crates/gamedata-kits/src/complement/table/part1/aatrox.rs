use gamedata::kit::BoostStat::{HealingReceived, Omnivamp};
use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::{KnockUp, Pull};
use gamedata::kit::Refunded::Itself;
use gamedata::kit::Slot::{R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack, Takedown};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "PCooldown"),
        hits: &[Take("P", "PDamage"), Take("P", "PHealingRatio")],
    },
    Piece::Fix(Fix::AlsoRefund { at: "P", on: Attack, what: Itself, seconds: Some("PChargeRate"), share: None }),
    Piece::Fix(Fix::AlsoRefund { at: "P", on: AbilityHit, what: Itself, seconds: Some("PChargeRate"), share: None }),
    // Each slash after the first is stronger than the one before.
    Piece::Fix(Fix::Ramped { at: "Q", value: "QDamage", step: Some("QRampBonus"), more: 2 }),
    Piece::Fix(Fix::Ramped { at: "Q", value: "QEdgeDamage", step: Some("QRampBonus"), more: 2 }),
    // Three swings, each one a stop of its own.
    Piece::Fix(Fix::CastTime("Q", Num::Casts("AatroxQWrapperCast", 2, "AatroxQWrapperCast"))),
    Piece::Fix(Fix::Over("Q", "QDamage", Num::Casts("AatroxQWrapperCast", 2, "AatroxQWrapperCast"))),
    // Again when the chain pulls the target back.
    Piece::Fix(Fix::Count("W", "WDamage", Said(2))),
    // A passive of the key: the dash heals nothing.
    Piece::Fix(Fix::Drop("E", "TotalEVamp")),
    Piece::Fix(Fix::Boost(Gain { at: "E", stat: Omnivamp, value: "TotalEVamp", less: None }, None)),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "EMaxRange")), blink: false }),
    Piece::Fix(Fix::CastTime("E", Said(0))),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: HealingReceived, value: "RHealingAmp*100", less: None },
        Some(Of("R", "RDuration")),
    )),
    Piece::Fix(Fix::Explained("R", "healing")),
    Piece::Extends { slot: R, on: &[Takedown], seconds: ("R", "RExtension") },
    // Only who is still in the ground the chain is tied to.
    Piece::Later {
        slot: W,
        seconds: Of("W", "WSlowDuration"),
        within: Some(Said(250)),
        hits: &[Take("W", "WDamage")],
        controls: &[("W", Pull)],
    },
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["W"], Target::Single)),
    // Each swing reaches as far as its script says; the first is the farthest.
    Piece::Fix(Fix::Reaches("Q", Of("Q", "625"))),
    // Only with the edge of the blade, on each of the three swings.
    Piece::Fix(Fix::Over("Q", "QEdgeDamage", Num::Casts("AatroxQWrapperCast", 2, "AatroxQWrapperCast"))),
    Piece::Fix(Fix::Lasts("Q", KnockUp, Num::Multiple("Q", "QKnockupDuration", 3))),
    Piece::Fix(Fix::HitNeeds("Q", "QEdgeDamage", Spot)),
    Piece::Fix(Fix::ControlNeeds("Q", KnockUp, Spot)),
];
