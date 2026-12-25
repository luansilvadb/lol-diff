use gamedata::kit::Refunded;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::StateKind::Invulnerable;
use gamedata::kit::Trigger::{AnyCast, Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The passive makes the next basic ability the Mortal Will version listed on each key.
    Piece::Empower { counted: &[Attack, AnyCast], every: Of("P", "ActionsToEmpower") },
    // Tapped, as in a fight; held it only reaches further.
    Piece::Fix(Fix::Drop("Q", "HoldDamageCalc")),
    Piece::Fix(Fix::Refund {
        at: "Q",
        on: Cast(Q),
        what: Refunded::Itself,
        seconds: None,
        share: Some("TapCooldownRefund*100"),
    }),
    Piece::Fix(Fix::When("Q", "EmpoweredDamageCalc", IfCondition)),
    Piece::Fix(Fix::When("W", "EmpoweredDamageMultCalcModified", IfCondition)),
    Piece::OnHitShare {
        slot: W,
        take: Take("W", "EmpoweredDamageMultCalcModified"),
        share: Said(1),
        times: Some(("W", "EmpoweredNumHits")),
    },
    // From the front only, which is where a duel comes from.
    Piece::Fix(Fix::State("E", Invulnerable, Some(Of("E", "ShieldDuration")))),
    Piece::Fix(Fix::When("R", "DamageCalc", Always)),
];
