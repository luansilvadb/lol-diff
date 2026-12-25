use gamedata::kit::ControlKind::{Root, Slow, Stun};
use gamedata::kit::Slot::W;
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // A new element gives the slash back.
    Piece::Fix(Fix::Renewed("Q", Cast(W))),
    // One element at a time: ice holds, rock hurts, grass hides.
    Piece::Fix(Fix::Conditional("Q", Root)),
    Piece::Fix(Fix::Conditional("Q", Slow)),
    Piece::Fix(Fix::DropState("Q", Invisible)),
    Piece::Fix(Fix::Explained("Q", "boost MoveSpeed")),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Of("W", "TravelDistance")), blink: false }),
    Piece::Fix(Fix::NoCast(&["E"])),
    // One stun, shorter the further the shockwave has gone.
    Piece::Fix(Fix::DropControl("R", Stun)),
    Piece::Fix(Fix::AddControl("R", Stun, Of("R", "StunDurationMin"))),
    Piece::Fix(Fix::UpTo("R", Stun, Of("R", "StunDuration"))),
];
