use gamedata::kit::BoostStat::Armor;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, W};
use gamedata::kit::When::AtBest;

use super::super::super::piece::{CritPart, Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Fury makes one ability in every few the stronger one.
    Piece::Fix(Fix::Add("Q", Heal, "EmpChampHealing", AtBest)),
    Piece::Fix(Fix::ReplacesAttack("W", "EmpTotalDamage")),
    Piece::Fix(Fix::When("W", "EmpTotalDamage", AtBest)),
    Piece::Fix(Fix::Empowers("W", Said(1), Some(Of("W", "BuffDuration")))),
    // One ordinary attack crits; the first strike adds another 30% AD on that crit.
    Piece::Fix(Fix::CritSplit("W", "BasicTotalDamage", CritPart::BaseAttackWithExtra(0.3))),
    Piece::Fix(Fix::CritSplit("W", "EmpTotalDamage", CritPart::BaseAttackWithExtra(0.3))),
    // Two strikes, each with its on-hit effects.
    Piece::OnHitShare { slot: W, take: Take("W", "BasicTotalDamage"), share: Said(2), times: None },
    Piece::Fix(Fix::Explained("W", "shield")),
    Piece::Recast { slot: E, times: Said(1), seconds: Some(Of("E", "DiceTimer")), hits: &[Take("E", "BasicDamage")] },
    // Only with fury, which he keeps for the other two.
    Piece::Fix(Fix::DropBoost("E", Armor)),
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
    Piece::Fix(Fix::Every("R", "TotalDamagePerSecond", Said(1), Some(Of("R", "BuffDuration")))),
];
