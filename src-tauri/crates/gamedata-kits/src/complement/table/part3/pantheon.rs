use gamedata::kit::Slot::{Q, W};
use gamedata::kit::StateKind::Invulnerable;
use gamedata::kit::Trigger::{AnyCast, Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};
use gamedata::kit::{Refunded, Target};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The passive makes the next basic ability the Mortal Will version listed on each key.
    Piece::Empower { counted: &[Attack, AnyCast], every: Of("P", "ActionsToEmpower") },
    // Only the wiki says it: he comes from the fountain with all of them.
    Piece::Fix(Fix::ComesCounted("P")),
    // Tapped, as in a fight; held it only reaches further.
    Piece::Fix(Fix::Drop("Q", "HoldDamageCalc")),
    Piece::Fix(Fix::Refund {
        at: "Q",
        on: Cast(Q),
        what: Refunded::Itself,
        seconds: None,
        share: Some("TapCooldownRefund*100"),
    }),
    Piece::Fix(Fix::Below("Q", "ExecuteDamageCalcModified", Of("Q", "CritHealthThreshold"))),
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
    // A thrust; thrown, it takes longer and hurts as much.
    Piece::Fix(Fix::CastTime("Q", Hundredths(20))),
    // He holds the shield up and thrusts meanwhile.
    Piece::Fix(Fix::CastTime("E", Num::Channel("E"))),
    // He gathers himself, leaps and falls: the tooltip writes both times in words.
    Piece::Fix(Fix::CastTime("R", Said(4))),
    // The thrusts go on for as long as the shield is up.
    Piece::Fix(Fix::Over("E", "DamageCalc", Num::Channel("E"))),
    // The spears open like a fan before him, 60 degrees wide.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Cone)),
    Piece::Fix(Fix::Reaches("E", Of("E", "SpearStrikesRadius"))),
    Piece::Goes(Goes::Width("E", Of("E", "SpearStrikesRadius*0.577"))),
];
