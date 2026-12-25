use gamedata::kit::HitKind::Physical;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::AddShareOfDealt("R", Physical, "RDamageAmp")),
    // What the shuriken deals past the first enemy.
    Piece::Fix(Fix::When("Q", "PassThroughDamage", IfCondition)),
    Piece::Echo { slot: W, copied: &[Q], seconds: Of("W", "ShadowDuration"), hits: &[Take("Q", "TotalDamage")] },
    // Slashes from him or his shadow bring the shadow back sooner.
    Piece::Fix(Fix::Refund {
        at: "W",
        on: Hit(E),
        what: Refunded::Itself,
        seconds: Some("spell.ZedE:ShadowHitCDR"),
        share: None,
    }),
];
