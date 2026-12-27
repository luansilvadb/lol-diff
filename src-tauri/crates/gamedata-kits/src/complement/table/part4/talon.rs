use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Only whom it kills brings it back.
    Piece::Fix(Fix::OwnBlow("Q")),
    // The blades of W and R wound on the way out and on the way back; the attack makes it bleed.
    Piece::Primed {
        counted: &[Hit(Q), Hit(W), Hit(W), Hit(R), Hit(R)],
        needs: Said(3),
        seconds: Some(Of("P", "StackDuration")),
        on: &[Attack],
        hits: &[Take("P", "BleedDamage")],
        controls: &[],
    },
    Piece::Fix(Fix::DropState("R", Untargetable)),
    // Only if it kills.
    Piece::Fix(Fix::When("Q", "TotalHealing", IfCondition)),
    // Only over walls, which a fight in the open has none of.
    Piece::Fix(Fix::DropDash("E")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E", "R"])),
];
