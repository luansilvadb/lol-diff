use gamedata::kit::BoostStat::{AttackSpeed, LifeSteal};
use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Shield;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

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
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W", "R"])),
    Piece::Fix(Fix::ShieldLasts("W", Of("W", "ShieldDuration"))),
    // One second at the closest he can throw it, and three only from afar.
    Piece::Fix(Fix::Lasts("Q", Slow, Of("Q", "MinSlowDuration"))),
    Piece::Fix(Fix::UpTo("Q", Slow, Of("Q", "MaxSlowDuration"))),
    Piece::Fix(Fix::ControlNeeds("Q", Slow, Far)),
];
