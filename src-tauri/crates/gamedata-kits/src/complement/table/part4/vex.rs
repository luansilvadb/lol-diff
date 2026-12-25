use gamedata::kit::ControlKind::{Fear, KnockUp};
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Trigger::{Attack, Hit, Takedown};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Reach};

pub const PIECES: &[Piece] = &[
    // The enemy's dashes, not hers.
    Piece::Fix(Fix::DropDash("P")),
    Piece::Fix(Fix::DropControl("P", KnockUp)),
    Piece::Waits { counted: &[Hit(Q), Hit(W), Hit(E)], cooldown: ("P", "DoomCD"), hits: &[], controls: &[("P", Fear)] },
    // An enemy that dashes is marked too.
    Piece::Mark {
        applied: &[Hit(E)],
        spent: &[Attack, Hit(Q), Hit(W)],
        seconds: Some(Of("P", "GloomDuration")),
        hits: &[Take("P", "GloomProcCalc")],
    },
    // The mark gives it back once spent, which is right after she leaves it.
    Piece::Fix(Fix::Refund {
        at: "P",
        on: Hit(E),
        what: Refunded::Itself,
        seconds: None,
        share: Some("GloomCDChamp*100"),
    }),
    Piece::Fix(Fix::Explained("E", "refund ")),
    Piece::Fix(Fix::Renewed("R", Takedown)),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Reach("R")), blink: false }),
];
