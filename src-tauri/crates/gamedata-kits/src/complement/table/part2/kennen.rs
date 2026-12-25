use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Trigger::{AbilityHit, Attack};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The third mark on a target stuns it.
    Piece::EveryNth { counted: &[AbilityHit], every: Said(3), hits: &[], per_stack: &[], controls: &[("P", Stun)] },
    // Its critical strikes multiply it by 1.4, not by 2, and by as much less of what items add.
    Piece::Fix(Fix::CritWeight("W", "TotalDamagePassive", Hundredths(40))),
    Piece::EveryNth {
        counted: &[Attack],
        every: Said(5),
        hits: &[Take("W", "TotalDamagePassive")],
        per_stack: &[],
        controls: &[],
    },
    // Six bolts, each a tenth of the first stronger than the one before.
    Piece::Fix(Fix::Ramped { at: "R", value: "PerTickDamageCalculated", step: Some("DamageAmp"), more: 5 }),
    Piece::Fix(Fix::Over("R", "PerTickDamageCalculated", Of("R", "KennenRDuration"))),
];
