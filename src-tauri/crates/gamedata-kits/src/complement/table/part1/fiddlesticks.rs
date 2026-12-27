use gamedata::kit::Circumstance::{Spot, Unseen};
use gamedata::kit::ControlKind::{Fear, Silence};
use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Bounded { at: "Q", value: "TotalPercentHealthDamage", least: Some("MinimumDamage"), most: None }),
    Piece::Fix(Fix::Bounded {
        at: "Q",
        value: "TotalPercentHealthDamageFeared",
        least: Some("MinimumDamage*2"),
        most: None,
    }),
    Piece::Fix(Fix::CastTime("W", Of("W", "DrainDuration"))),
    Piece::Fix(Fix::WrittenRefund { at: "W", on: Hit(W), percent: 60 }),
    // The middle of the slash alone.
    Piece::Fix(Fix::Conditional("E", Silence)),
    Piece::Fix(Fix::CastTime("R", Of("R", "ChannelTime"))),
    Piece::Fix(Fix::ControlNeeds("E", Silence, Spot)),
    // He comes down on them from where nobody sees, and whoever that scares the Q hurts twice as much.
    Piece::Fix(Fix::AddControl("R", Fear, Of("Q", "FearDuration"))),
    Piece::Fix(Fix::LastsBy("R", Fear, "spell.FiddleSticksQ:FearDuration")),
    Piece::Fix(Fix::ControlNeeds("R", Fear, Unseen)),
    Piece::Fix(Fix::When("Q", "TotalPercentHealthDamageFeared", AtBest)),
    Piece::Fix(Fix::HitNeeds("Q", "TotalPercentHealthDamageFeared", Unseen)),
];
