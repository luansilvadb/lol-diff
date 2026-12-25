use gamedata::kit::BoostStat::{AbilityPower, Armor};
use gamedata::kit::ControlKind::{Pull, Stun};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    // Souls are picked up off the ground, so no action of a fight counts them.
    Piece::Counter {
        name: "Souls",
        stacks: Some("{5fbfbf13}"),
        per: &[],
        max: None,
        boosts_of: None,
        gains: &[
            Gain { at: "ThreshPassiveSouls", stat: Armor, value: "StatValuePerSoul", less: None },
            Gain { at: "ThreshPassiveSouls", stat: AbilityPower, value: "StatValuePerSoul", less: None },
        ],
    },
    // The tugs happen within the stun; the second cast takes him to the target.
    Piece::Fix(Fix::Lasts("Q", Stun, Of("Q", "TauntLength"))),
    Piece::Fix(Fix::DropControl("Q", Pull)),
    Piece::Fix(Fix::Dash { at: "Q", distance: None, blink: false }),
    // The lantern moves an ally.
    Piece::Fix(Fix::DropDash("W")),
    Piece::BuildsUp {
        seconds: Of("E", "FullChargeDuration"),
        least: &[Take("E", "PAttackDamageMin")],
        most: &[Take("E", "PAttackDamageMax")],
    },
];
