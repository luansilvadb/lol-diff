use gamedata::kit::BoostStat::Health;
use gamedata::kit::ControlKind::Pull;
use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Hit, Takedown};

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Pulling the rooted champion takes a second cast.
    Piece::Fix(Fix::AddControl("E", Pull, Said(0))),
    // The drain feeds itself while it touches a champion, so it has no end; the flare repeats.
    Piece::Fix(Fix::Every("R", "DemonflareDamageTotal", Of("R", "DemonflareCooldownTooltip"), None)),
    // Each fragment heals as it arrives, those of the champions who fall too.
    every_nth(&[Hit(W), Hit(E), Takedown], Said(1), &[Take("P", "PassiveHealPercent")]),
    Piece::Counter {
        name: "SoulFragment",
        stacks: Some("{0dc6979e}"),
        per: &[Hit(W), Hit(E)],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "P", stat: Health, value: "HealthIncrement", less: None }],
    },
    // The tooltip writes the wait in words.
    Piece::Fix(Fix::LandsAfter("W", Hundredths(150))),
    Piece::Fix(Fix::DefaultCast(&["R"])),
];
