use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::R;
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of};

pub const PIECES: &[Piece] = &[
    // The second cast, held for its time, is the stronger attack.
    Piece::Fix(Fix::PartlyTrue { at: "Q", value: "EmpoweredBonusDamage", share: "DamageConversionPercentage" }),
    Piece::Fix(Fix::Drop("W", "OuterConeHealingRatio")),
    Piece::Fix(Fix::Drain("W", "OuterEdgeTooltip")),
    // She gets back what got past the armor. <https://wiki.leagueoflegends.com/en-us/Camille>
    Piece::Fix(Fix::HealsOffDealt("W")),
    Piece::Fix(Fix::Instantly("W", "OuterEdgeTooltip")),
    Piece::Fix(Fix::Explained("W", "healing")),
    // Only for the leap; the time read is the trap's.
    Piece::Fix(Fix::StateFor("R", Untargetable, Hundredths(50))),
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "RDuration")),
        on: &[Attack],
        hits: &[Take("R", "RPercentCurrentHPDamage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::NoCast(&["Q", "E"])),
    // She cannot attack while she winds the sweep up.
    Piece::Fix(Fix::CastTime("W", Hundredths(110))),
    // The leap takes half a second wherever it goes.
    Piece::Fix(Fix::CastTime("R", Hundredths(50))),
    // Only with the outer half.
    Piece::Fix(Fix::HitNeeds("W", "OuterEdgeTooltip", Spot)),
    Piece::Fix(Fix::ControlNeeds("W", Slow, Spot)),
];
