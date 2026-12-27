use gamedata::kit::BoostStat::Health;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Cast, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{spreads, CritPart, Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Stacking {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("P", "BounceCounterMax"),
        seconds: Of("P", "BuffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    // The lightning comes with the last stack.
    Piece::AtMaxStacks {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E), Cast(R)],
        max: Of("P", "BounceCounterMax"),
        seconds: Of("P", "BuffDuration"),
        hits: &[Take("P", "ChainLightningDamage")],
        times: None,
    },
    // Only the ordinary attack can crit; Thundering Smash's bonus damage cannot.
    Piece::Fix(Fix::CritSplit("Q", "CalculatedDamage", CritPart::BaseAttack)),
    // A second bite on the wound also deals and heals this.
    Piece::Fix(Fix::OnlyMore { at: "W", of: "EmpoweredDamage", over: "TotalDamage" }),
    Piece::Mark {
        applied: &[Hit(W)],
        spent: &[Hit(W)],
        seconds: Some(Of("W", "MarkDuration")),
        hits: &[Take("W", "EmpoweredDamage"), Take("W", "BaseHeal")],
    },
    // He stands in his own storm.
    Piece::Fix(Fix::When("E", "ShieldAPRatioTooltip", Always)),
    // More health for as long as the form lasts, not a heal.
    Piece::Fix(Fix::Drop("R", "HealthAmount")),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: Health, value: "HealthAmount", less: None },
        Some(Of("R", "TransformDuration")),
    )),
    Piece::Fix(Fix::Drop("R", "TowerDamageTooltip")),
    // The leap takes a second wherever it goes; calling the lightning does not stop him.
    Piece::Fix(Fix::CastTime("R", Said(1))),
    Piece::Fix(Fix::NoCast(&["E"])),
    // The bolt falls two seconds after the cloud shows, in no file.
    Piece::Fix(Fix::LandsAfter("E", Hundredths(200))),
    // The lightning jumps to those closest to the target.
    spreads(&[Attack], Target::Area, &[Take("P", "ChainLightningDamage")]),
];
