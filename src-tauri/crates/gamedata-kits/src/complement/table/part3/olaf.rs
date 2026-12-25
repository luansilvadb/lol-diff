use gamedata::kit::BoostStat::{AttackSpeed, LifeSteal};
use gamedata::kit::HitKind::Shield;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::BoostByMissingHealth("P", AttackSpeed)),
    Piece::Fix(Fix::BoostByMissingHealth("P", LifeSteal)),
    // Picking the axe up is the normal use, and this is what is left of the cooldown then.
    Piece::Fix(Fix::CooldownByRank("Q", "MinimumCooldown")),
    Piece::Fix(Fix::Drop("W", "BaseShield")),
    Piece::Fix(Fix::Add("W", Shield, "ShieldCalc", Always)),
    Piece::Fix(Fix::Explained("W", "Shield ThresholdForMax")),
    Piece::Fix(Fix::Refund {
        at: "E",
        on: Attack,
        what: Refunded::Itself,
        seconds: Some("ChampionRefresh"),
        share: None,
    }),
    Piece::Cleanse { slot: R, only_slows: false },
    Piece::Extends { slot: R, on: &[Attack, Hit(E)], seconds: ("R", "DurationExtension") },
];
