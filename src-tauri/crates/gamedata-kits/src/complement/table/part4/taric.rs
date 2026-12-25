use gamedata::kit::BoostStat::{Armor, AttackSpeed};
use gamedata::kit::Refunded::BasicAbilities;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::AtBest;
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::AfterCast { seconds: Some(Of("P", "Duration")), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::Empowers("P", Said(2), Some(Of("P", "Duration")))),
    Piece::Fix(Fix::WrittenBoost { at: "P", stat: AttackSpeed, percent: 100, seconds: Some(Of("P", "Duration")) }),
    // Only the two empowered attacks give it back.
    Piece::Fix(Fix::Refund { at: "P", on: Attack, what: BasicAbilities, seconds: Some("CDR"), share: None }),
    Piece::Fix(Fix::When("Q", "MaxStackHealing", AtBest)),
    Piece::SpendsCharges { slot: Q, gained_by: &[Attack] },
    // Whoever bears his mark and himself.
    Piece::Goes(Goes::To("W", "ShieldHPRatio", Whom::Both)),
    Piece::Goes(Goes::Boost("W", Armor, Whom::Both)),
    Piece::Fix(Fix::LandsAfter("E", Of("E", "ChargeDuration"))),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
];
