use gamedata::kit::BoostStat::FlatReduction;
use gamedata::kit::ControlKind::{KnockBack, KnockUp};
use gamedata::kit::Slot::{R, W};
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: FlatReduction, value: "DamageReductionCalc", less: None })),
    // One strike in two parts: it applies on-hit effects once.
    Piece::Fix(Fix::NoOnHit("Q", "QDamage")),
    // Every attack starts the bleed over.
    Piece::Stored {
        counted: &[Attack],
        release: None,
        max: Some(Said(1)),
        seconds: Some(Of("W", "BleedDuration")),
        while_held: &[Take("W", "DoTDamage")],
        first: &[],
        each: &[],
        at_max: None,
    },
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "OnHitBuffDuration")),
        on: &[Attack],
        hits: &[Take("W", "OnHitBuffDamage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // For those around the one who carries the fish.
    Piece::Fix(Fix::DropControl("R", KnockBack)),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // On top of the trident he does not attack; the tooltip writes the time in words.
    Piece::Fix(Fix::CastTime("E", Hundredths(75))),
    // The shark comes up under whoever the fish holds on to.
    Piece::Fix(Fix::When("R", "BigSharkDamage", IfCondition)),
    Piece::Later {
        slot: R,
        seconds: Of("R", "DetonationTime"),
        within: None,
        hits: &[Take("R", "SmallSharkDamage")],
        controls: &[("R", KnockUp)],
    },
];
