use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Only from an ally's side, once the missile has flown a while; then it slows more too.
    Piece::Fix(Fix::When("Q", "TotalMissileDamageEmpowered", AtBest)),
    Piece::Fix(Fix::DropControl("Q", Slow)),
    Piece::Fix(Fix::AddSlow { at: "Q", percent: "SlowAmount", seconds: Of("Q", "SlowDuration") }),
    // Both need an ally to sit on, and the healing is theirs.
    Piece::Fix(Fix::DropState("W", Untargetable)),
    Piece::Fix(Fix::When("W", "HealthOnHit", IfCondition)),
    // Healing past full health becomes one, no number of its own.
    Piece::Fix(Fix::Explained("R", "shield")),
    // The waves after the first.
    Piece::Fix(Fix::AddWeaker {
        at: "R",
        kind: Magic,
        value: "TotalMissileDamage",
        share: "MultiMissileReduction",
        count: 4,
    }),
];
