use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::R;
use gamedata::kit::StateKind::{Stasis, Untargetable};
use gamedata::kit::Target;
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Reach, Said};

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
    // The ice comes out of the one she froze.
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("R", "CalculatedDamage")],
        only: &[],
        controls: &[("R", Slow)],
    },
    // The radius of the ring, which its record keeps apart from how far it can be cast.
    Piece::Fix(Fix::Reaches("W", Of("W", "275"))),
];
