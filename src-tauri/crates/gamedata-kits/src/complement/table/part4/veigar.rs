use gamedata::kit::BoostStat::AbilityPower;
use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::{AbilityHit, Takedown};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Of;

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
];
