use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::EveryNth {
        counted: &[Attack, Cast(Q)],
        every: Of("P", "StackCap"),
        hits: &[Take("P", "TotalDamage")],
        per_stack: &[],
        controls: &[("P", Stun)],
    },
    // Dealt only while the target cannot be stunned again.
    Piece::Fix(Fix::When("P", "OnHitDamage", IfCondition)),
];
