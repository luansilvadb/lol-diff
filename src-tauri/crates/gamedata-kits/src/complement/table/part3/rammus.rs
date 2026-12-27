use gamedata::kit::ControlKind::{KnockBack, KnockUp, Slow, Stun};
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attacked, Cast, Hit};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Pushed a step away and held for a moment: the hold is what counts.
    Piece::Fix(Fix::DropControl("Q", KnockBack)),
    Piece::Fix(Fix::AddControl("Q", Stun, Of("Q", "StunDuration"))),
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "BuffDuration")),
        on: &[Attacked],
        hits: &[Take("W", "ReturnDamageCalc")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::NoCast(&["W", "R"])),
    // The aftershocks renew it for whoever stays.
    Piece::Fix(Fix::UpTo("R", Slow, Of("R", "BuffDuration"))),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Of("R", "BaseCastRange")), blink: false }),
    // He comes down on everybody around the place he chose.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Area)),
    Piece::Fix(Fix::Reaches("R", Of("R", "BaseCastRange"))),
    Piece::Goes(Goes::Width("R", Of("R", "TremorsAoERange"))),
    // Only when it ends the ball he came rolling in, whose own blow is counted with it.
    Piece::Primed {
        counted: &[Cast(Q)],
        needs: Num::Said(1),
        seconds: Some(Of("Q", "RollDuration")),
        on: &[Hit(R)],
        hits: &[],
        controls: &[("R", KnockUp)],
    },
];
