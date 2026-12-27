use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::Sleep;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // The figure is the whole of the dust's six ticks.
    Piece::Fix(Fix::Over("P", "ChampionHealTT", Of("P", "Duration"))),
    Piece::Fix(Fix::CastTime("W", Of("W", "MaximumCastTime"))),
    Piece::Fix(Fix::When("R", "TotalDamage", Always)),
    Piece::Stacking {
        counted: &[Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("Q", "PranceMaxStacks"),
        seconds: Of("Q", "PranceDuration"),
        boosts_of: Some("Q"),
        gains: &[],
    },
    // Sleep comes after the drowsiness, wherever the target goes; what wakes it hurts more.
    Piece::Later {
        slot: R,
        seconds: Of("R", "DrowsyDuration"),
        within: None,
        hits: &[Take("R", "TotalDamage")],
        controls: &[("R", Sleep)],
    },
    Piece::Fix(Fix::HitNeeds("W", "FlatDamageSweetSpot", Spot)),
];
