use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Rhythm {
        counted: &[Attack, Hit(Q)],
        per_attack: None,
        every: Of("P", "StackCap"),
        wait: Some(("P", "StunCD")),
        hits: &[Take("P", "TotalDamage")],
        controls: &[("P", Stun)],
        gains: &[],
        lasts: None,
    },
    // Dealt only while the target cannot be stunned again.
    Piece::Fix(Fix::PerAttack("P", "OnHitDamage")),
    Piece::Fix(Fix::When("P", "OnHitDamage", IfCondition)),
    Piece::BlocksFirst { slot: E, seconds: ("E", "ShieldHoldDuration") },
];
