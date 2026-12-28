use gamedata::kit::BoostStat::DamageReduction;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::StateKind::CcImmune;
use gamedata::kit::Trigger::{Attacked, Hit, Takedown};

use super::super::super::piece::{restore, Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Past, Said};

pub const PIECES: &[Piece] = &[
    // Up until something hits him or would hold him, then for a moment more.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::DropState("P", CcImmune)),
    Piece::Rhythm {
        counted: &[Attacked],
        per_attack: None,
        every: Said(1),
        wait: Some(("P", "ShieldCooldown")),
        hits: &[],
        controls: &[],
        gains: &[Gain { at: "P", stat: DamageReduction, value: "DRPercent", less: None }],
        lasts: Some(Of("P", "LingerDuration")),
    },
    Piece::Shrugs { cooldown: ("P", "ShieldCooldown") },
    // One, and one more for each other ability cast before; 0.665 attacks a second each.
    Piece::Proxy {
        slot: W,
        max: Past("W", "StackCap"),
        seconds: Some(Of("W", "VoidlingDuration")),
        interval: Some(Hundredths(150)),
        hits: &[Take("W", "VoidlingBonusDamageTooltip")],
        replaces: false,
    },
    Piece::Fix(Fix::NoCast(&["W"])),
    Piece::Extends { slot: E, on: &[Hit(Q), Hit(R)], seconds: ("E", "Duration") },
    Piece::Fix(Fix::CastTime("R", Of("R", "CCDuration"))),
    Piece::Fix(Fix::Channeled("R")),
    // Both portals open first.
    Piece::Fix(Fix::LandsAfter("Q", Of("Q", "DelayPostCast"))),
    // Whoever he lets go is still in the middle of the zone, and is out of it a second later.
    Piece::Fix(Fix::Scale("R", "ZoneDamageTooltip", Hundredths(70))),
    Piece::Fix(Fix::Over("R", "ZoneDamageTooltip", Of("R", "3.5"))),
    // Whoever dies with the visions on them gives mana back.
    Piece::Restores(restore(E, &[Takedown], "ManaRestore")),
];
