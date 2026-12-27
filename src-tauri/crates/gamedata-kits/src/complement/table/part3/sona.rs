use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::When::IfCondition;
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // The chord comes every third spell, and the last one played changes it.
    Piece::EveryNth {
        counted: &[Cast(Q), Cast(W), Cast(E)],
        every: Of("P", "PowerChordPassiveCountMax"),
        hits: &[Take("P", "PowerChordDamage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::Fix(Fix::When("Q", "TotalStaccatoDamage", IfCondition)),
    Piece::Fix(Fix::Conditional("P", Slow)),
    // One for each champion her song hurts, or heals when it was needed.
    Piece::Counter {
        name: "Accelerando",
        stacks: Some("{1705b20f}"),
        per: &[Hit(Q), Hit(W)],
        max: Some(Num::Ratio("P", "AccelerandoCap", "AccelerandoAHPerStack")),
        boosts_of: None,
        gains: &[Gain {
            at: "P",
            stat: gamedata::kit::BoostStat::AbilityHaste,
            value: "AccelerandoAHPerStack",
            less: None,
        }],
    },
    Piece::Fix(Fix::Explained("P", "refund")),
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
    Piece::Goes(Goes::Boost("E", MoveSpeed, Whom::Team)),
    // An ally in the aura gets it on the next attack too.
    Piece::Goes(Goes::To("Q", "TotalOnHitDamage", Whom::Both)),
    // The heal goes to someone far; the shield to whoever is in the aura around her.
    Piece::Goes(Goes::Within("W", "TotalShield", Of("W", "AuraRange"))),
];
