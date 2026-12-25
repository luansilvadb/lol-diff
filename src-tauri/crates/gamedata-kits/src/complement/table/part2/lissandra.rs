use gamedata::kit::StateKind::{Stasis, Untargetable};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Reach, Said};

pub const PIECES: &[Piece] = &[
    // A champion has to die near her first.
    Piece::Fix(Fix::Explained("P", "trigger")),
    Piece::Fix(Fix::NoCast(&["W"])),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: true }),
    // On an enemy it stuns; the stasis and the heal are what it does on herself instead.
    Piece::Fix(Fix::DropState("R", Stasis)),
    Piece::Fix(Fix::DropState("R", Untargetable)),
    Piece::Fix(Fix::ByMissingHealth { at: "R", value: "HealAmount", target: false, most: Said(1), full: Said(1) }),
    // Only cast on herself, where it stuns nobody.
    Piece::Fix(Fix::When("R", "HealAmount", IfCondition)),
];
