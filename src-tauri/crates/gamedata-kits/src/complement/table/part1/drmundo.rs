use gamedata::kit::Slot::W;

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Beyond, Of};

pub const PIECES: &[Piece] = &[
    // The canister gives back about what the blow it stopped cost.
    Piece::Fix(Fix::Drop("P", "MaxHealthGain")),
    Piece::Fix(Fix::Explained("P", "refund")),
    Piece::Shrugs { cooldown: ("P", "PassiveCooldown") },
    Piece::Fix(Fix::Bounded { at: "Q", value: "CurrentHealthDamage", least: Some("MinimumDamage"), most: None }),
    Piece::GivesBack {
        slot: W,
        seconds: Of("W", "Duration"),
        first: ("W", "GrayHealthStorageInitial*0.01"),
        first_seconds: Of("W", "GrayHealthInitialDuration"),
        share: ("W", "GrayHealthStorage"),
        most: None,
        // Half of it when the blow that ends it finds no champion.
        missed: Some(("W", "GrayHealthSmallMod")),
    },
    Piece::Fix(Fix::ByMissingHealth {
        at: "E",
        value: "AdditionalDamage",
        target: false,
        most: Beyond("E", "MaxDamageAmp"),
        full: Of("E", "MaxMissingHealthThreshold"),
    }),
    Piece::Fix(Fix::NoCast(&["E", "R"])),
];
