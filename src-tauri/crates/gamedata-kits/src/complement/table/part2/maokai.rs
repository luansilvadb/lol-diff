use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::{KnockBack, Root};
use gamedata::kit::Refunded::Itself;
use gamedata::kit::Slot::E;
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::{AnyCast, Attack, Hit};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Ratio};

const fn sooner(on: gamedata::kit::Trigger) -> Piece {
    Piece::Fix(Fix::AlsoRefund { at: "P", on, what: Itself, seconds: Some("PassiveCooldownReduction"), share: None })
}

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "PassiveCooldown"),
        hits: &[Take("P", "PassiveHealingTotal")],
    },
    // Each ability of his, once more when a sapling hits. Enemy abilities do it too, but the only
    // trigger for being hit counts attacks as well, which do not.
    Piece::Fix(Fix::DropRefunds("P")),
    sooner(AnyCast),
    sooner(Hit(E)),
    Piece::Fix(Fix::Lasts("Q", KnockBack, Ratio("Q", "KnockbackDistance", "KnockbackSpeed"))),
    Piece::Fix(Fix::NoCast(&["W"])),
    Piece::Fix(Fix::DefaultCast(&["R"])),
    // The dash: its range at 1300 a second.
    Piece::Fix(Fix::StateFor("W", Untargetable, Hundredths(40))),
    // The sapling is lobbed, however far.
    Piece::Fix(Fix::Flight("E", "MaokaiEMissile")),
    Piece::Fix(Fix::ControlNeeds("R", Root, Far)),
];
