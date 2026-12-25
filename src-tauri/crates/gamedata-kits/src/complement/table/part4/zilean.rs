use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // A bomb thrown on another sets the first one off.
    Piece::Fix(Fix::AddControl("Q", Stun, Of("Q", "StunDuration"))),
    Piece::Fix(Fix::LastsBy("Q", Stun, "StunDuration")),
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(2), hits: &[], per_stack: &[], controls: &[("Q", Stun)] },
    Piece::Fix(Fix::Refund {
        at: "Q",
        on: Cast(W),
        what: Refunded::Itself,
        seconds: Some("spell.ZileanW:CooldownReduction"),
        share: None,
    }),
    Piece::Fix(Fix::Refund {
        at: "E",
        on: Cast(W),
        what: Refunded::Itself,
        seconds: Some("spell.ZileanW:CooldownReduction"),
        share: None,
    }),
    // On himself when he fights alone.
    Piece::RevivedBy { slot: R, health: Take("R", "RTotalHeal"), seconds: Of("R", "ReviveStateDuration") },
    // Speed for a friend or a slow for an enemy: the slow is the one counted.
    Piece::Fix(Fix::ConditionalBoost("E", MoveSpeed)),
    // The bomb sticks to whoever it falls on: nobody walks out of it.
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "FuseDuration"),
        within: None,
        hits: &[Take("Q", "TotalDamage")],
        controls: &[],
    },
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W", "E", "R"])),
];
