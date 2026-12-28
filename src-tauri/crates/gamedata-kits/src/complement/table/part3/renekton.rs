use gamedata::kit::BoostStat::Armor;
use gamedata::kit::Circumstance::{self, Among};
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, W};
use gamedata::kit::When::AtBest;

use super::super::super::piece::{CritPart, Fix, Num, Piece, Take};

use Num::{Of, Said};

/// He spends the fury on one of the three keys that take it.
const FURY: Circumstance = Among { have: 1, of: 3 };

pub const PIECES: &[Piece] = &[
    // Fury makes one ability in every few the stronger one.
    Piece::Fix(Fix::Add("Q", Heal, "EmpChampHealing", AtBest)),
    Piece::Fix(Fix::ReplacesAttack("W", "EmpTotalDamage")),
    Piece::Fix(Fix::When("W", "EmpTotalDamage", AtBest)),
    Piece::Fix(Fix::Empowers("W", Said(1), Some(Of("W", "BuffDuration")))),
    // The first strike's critical is the ordinary attack's, items and all; nothing else of it crits.
    Piece::Fix(Fix::CritSplit("W", "BasicTotalDamage", CritPart::BaseAttack)),
    Piece::Fix(Fix::CritSplit("W", "EmpTotalDamage", CritPart::BaseAttack)),
    // Two strikes, each with its on-hit effects.
    Piece::OnHitShare { slot: W, take: Take("W", "BasicTotalDamage"), share: Said(2), times: None },
    Piece::Fix(Fix::Explained("W", "shield")),
    Piece::Recast { slot: E, times: Said(1), seconds: Some(Of("E", "DiceTimer")), hits: &[Take("E", "BasicDamage")] },
    // The armor is the target's to lose, with fury.
    Piece::Fix(Fix::DropBoost("E", Armor)),
    Piece::Fix(Fix::Shred {
        at: "E",
        armor: Some("EnragedArmorShred"),
        magic_resist: None,
        percent: true,
        seconds: Of("E", "ShredTimer"),
    }),
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
    Piece::Fix(Fix::Every("R", "TotalDamagePerSecond", Said(1), Some(Of("R", "BuffDuration")))),
    Piece::Fix(Fix::HitNeeds("Q", "EmpDamage", FURY)),
    Piece::Fix(Fix::HitNeeds("Q", "EmpChampHealing", FURY)),
    Piece::Fix(Fix::HitNeeds("W", "EmpTotalDamage", FURY)),
    // With fury the three strikes destroy the target's shields first.
    Piece::Shatters { slot: W, needs: Some(FURY) },
    // With fury the stun is longer, not one more.
    Piece::Fix(Fix::DropControl("W", Stun)),
    Piece::Fix(Fix::AddControl("W", Stun, Of("W", "StunDuration"))),
    Piece::Fix(Fix::UpTo("W", Stun, Of("W", "EnragedStunDuration"))),
    Piece::Fix(Fix::ControlNeeds("W", Stun, FURY)),
    Piece::Fix(Fix::HitNeeds("E", "EmpDamage", FURY)),
    Piece::Fix(Fix::ShredNeeds("E", FURY)),
];
