use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::{Hit, Takedown};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The passive counts the controls of his abilities, it has none.
    Piece::Fix(Fix::DropControl("P", Stun)),
    Piece::Fix(Fix::DropControl("P", KnockUp)),
    Piece::Fix(Fix::When("P", "AllyHeal", IfCondition)),
    Piece::Rhythm {
        counted: &[Hit(Q), Hit(W), Hit(gamedata::kit::Slot::E), Takedown],
        per_attack: None,
        every: Of("P", "PassiveMaxStacks"),
        wait: None,
        hits: &[Take("P", "BaseHeal")],
        controls: &[],
        gains: &[],
        lasts: None,
    },
    Piece::Fix(Fix::Dash { at: "W", distance: None, blink: false }),
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::Fix(Fix::AddControl("E", Stun, Of("E", "StunDuration"))),
    Piece::Fix(Fix::CastTime("E", Said(0))),
    Piece::Cleanse { slot: R, only_slows: false },
];
