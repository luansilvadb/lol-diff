use gamedata::kit::BoostStat::AbilityPower;
use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::{AbilityHit, Takedown};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::{Hundredths, Of};

const STACKS: &str = "PhenomenalEvil";

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    // A takedown gives five.
    Piece::Counter {
        name: STACKS,
        stacks: None,
        per: &[AbilityHit, Takedown, Takedown, Takedown, Takedown, Takedown],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AbilityPower, value: "APPerStack", less: None }],
    },
    Piece::Fix(Fix::Explained("W", "refund ")),
    Piece::QuickerBy {
        slot: W,
        name: STACKS,
        every: Of("P", "PStacksPerDarkMatterCDR"),
        less: ("P", "DarkMatterCDRIncrement*100"),
    },
    Piece::Fix(Fix::LandsAfter("W", Of("W", "ImpactDelay"))),
    Piece::Fix(Fix::LandsAfter("E", Of("E", "CageDelay"))),
    // The tooltip writes in words where it stops growing: at a third of the target's health.
    Piece::Fix(Fix::GrowsTo { at: "R", low: "MinDamage", high: "MaxDamage", target: true, full: Hundredths(67) }),
    // Only whoever touches the edge of the cage.
    Piece::Fix(Fix::ControlNeeds("E", Stun, Spot)),
];
