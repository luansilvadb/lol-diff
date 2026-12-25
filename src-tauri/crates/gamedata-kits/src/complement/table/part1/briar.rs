use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Drop("P", "BleedMaxDamageOverDurationTooltip")),
    // The bite is the next attack, whole: its figure already holds the attack damage.
    Piece::Fix(Fix::ReplacesAttack("W", "TotalAttackBonusDamage")),
    Piece::Stored {
        counted: &[Attack, Cast(Q), Cast(W), Cast(E)],
        release: None,
        max: Some(Of("P", "MaxBleedStacks")),
        seconds: Some(Of("P", "BleedDuration")),
        while_held: &[Take("P", "BleedDamageOverDurationTooltip")],
        first: &[],
        each: &[],
        at_max: None,
    },
];
