use gamedata::kit::BoostStat::{AttackRange, Health};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, P};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Hit, Takedown};

use super::super::super::piece::{restore, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: AttackRange, value: "AttackRangeIncrease", less: None },
        Some(Of("E", "BuffDuration")),
    )),
    Piece::Fix(Fix::DropBoost("R", Health)),
    Piece::Fix(Fix::Explained("R", "boost Health")),
    // Only what the bite kills feeds him.
    Piece::Counter {
        name: "FeastStacks",
        stacks: Some("{8682fc00}"),
        per: &[Takedown],
        max: None,
        boosts_of: None,
        gains: &[
            Gain { at: "R", stat: Health, value: "RHealthPerStack", less: None },
            Gain { at: "R", stat: AttackRange, value: "AttackRangePerStack", less: None },
        ],
    },
    Piece::Fix(Fix::DefaultCast(&["Q", "W"])),
    Piece::Fix(Fix::NoCast(&["E"])),
    // The ground bursts under whoever is still there.
    Piece::Fix(Fix::LandsAfter("Q", Of("Q", "Effect4Amount"))),
    // The spikes go on past the target.
    Piece::Spreads {
        on: &[Hit(E)],
        every: Said(1),
        cooldown: None,
        over: Target::Cone,
        from: None,
        also: &[Take("E", "FlatDamageCalc")],
        only: &[],
        controls: &[("E", Slow)],
    },
    Piece::Restores(restore(P, &[Takedown], "ChogathCarnivoreMana")),
];
