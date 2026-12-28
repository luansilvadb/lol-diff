use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::{Drowsy, Sleep};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of};

pub const PIECES: &[Piece] = &[
    // The figure is the whole of the dust's six ticks.
    Piece::Fix(Fix::Over("P", "ChampionHealTT", Of("P", "Duration"))),
    // Each champion burning beyond the first heals 15% as much, which only the wiki says.
    // <https://wiki.leagueoflegends.com/en-us/Lillia>
    Piece::Fix(Fix::FurtherHeals("P", Hundredths(15))),
    Piece::Fix(Fix::CastTime("W", Of("W", "MaximumCastTime"))),
    Piece::Fix(Fix::When("R", "TotalDamage", Always)),
    // The slow of the drowsiness only deepens from where the files have it begin.
    Piece::Fix(Fix::Strength("R", Drowsy, "InitialSlow*-100")),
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
