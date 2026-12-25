use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Refunded;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::{AbilityHit, Attack, Hit};

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Of, Past};

pub const PIECES: &[Piece] = &[
    Piece::Waits {
        counted: &[AbilityHit],
        cooldown: ("P", "ShieldCooldown"),
        hits: &[Take("P", "TotalShield")],
        controls: &[],
    },
    every_nth(&[Attack, Hit(Q)], Past("W", "StacksBeforeEffect"), &[Take("W", "TotalDamageTooltip")]),
    // Every third attack gives the whole of it: a third for each.
    Piece::Fix(Fix::Refund {
        at: "P",
        on: Attack,
        what: Refunded::Itself,
        seconds: Some("CDReductionOn3Hit*0.3333"),
        share: None,
    }),
    Piece::Fix(Fix::Explained("W", "refund ")),
    Piece::Fix(Fix::Lasts("R", KnockUp, Of("R", "RStunDuration"))),
    // Those pushed out of the way.
    Piece::Fix(Fix::Conditional("R", Stun)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
];
