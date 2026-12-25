use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Multiple, Of};

const FRAGMENTS: &str = "HexFragments";

pub const PIECES: &[Piece] = &[
    // Only after staying in the field, which slows for as long as they do.
    Piece::Fix(Fix::Conditional("W", Stun)),
    Piece::Fix(Fix::Lasts("W", Slow, Of("W", "FieldDuration"))),
    // The storm strikes a whole number of times.
    Piece::Fix(Fix::Every("R", "SubsequentBurstDamage", Of("R", "TickCadence"), Some(Of("R", "MaxTicks")))),
    // Minions give one and a takedown twenty, which no value holds: a fight counts none.
    Piece::Counter { name: FRAGMENTS, stacks: None, per: &[], max: None, boosts_of: None, gains: &[] },
    // Every hundred upgrades a key of the player's choice; this is the usual order.
    Piece::Milestone {
        name: FRAGMENTS,
        at: Of("P", "EvolutionStackBreakpoint"),
        slot: Some(E),
        hits: &[Take("E", "AftershockDamage")],
        controls: &[],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: None,
    },
    Piece::Fix(Fix::When("Q", "TotalAugmentedShieldValue", AtBest)),
    Piece::Milestone {
        name: FRAGMENTS,
        at: Multiple("P", "EvolutionStackBreakpoint", 2),
        slot: Some(Q),
        hits: &[Take("Q", "TotalAugmentedShieldValue")],
        controls: &[],
        boosts_of: Some("Q"),
        gains: &[],
        charges: None,
        execute_below: None,
    },
    // The third one makes his other keys slow.
    Piece::Fix(Fix::AddSlow { at: "P", percent: "spell.ViktorW:AugmentSlow", seconds: Of("W", "SlowDuration") }),
    Piece::Milestone {
        name: FRAGMENTS,
        at: Multiple("P", "EvolutionStackBreakpoint", 3),
        slot: None,
        hits: &[],
        controls: &[("P", Slow)],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: None,
    },
    // Whoever stays in the field for that long.
    Piece::Later {
        slot: W,
        seconds: Of("W", "StackCadence*StacksForStun"),
        within: Some(Of("W", "Size")),
        hits: &[],
        controls: &[("W", Stun)],
    },
];
