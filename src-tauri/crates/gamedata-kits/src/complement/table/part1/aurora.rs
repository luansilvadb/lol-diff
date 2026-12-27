use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Trigger::{AbilityHit, Attack, Takedown};
use gamedata::kit::When::Always;

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The time in the tooltip is the spirit's, which heals; the damage is one blow.
    Piece::Fix(Fix::Instantly("P", "ProcDamage")),
    every_nth(&[Attack, AbilityHit], Said(3), &[Take("P", "ProcDamage"), Take("P", "HealCalc")]),
    // The recast pulls the curse back, stronger with the health missing.
    Piece::Fix(Fix::Add("Q", Magic, "{f7c018c7}", Always)),
    Piece::Fix(Fix::GrowsTo { at: "Q", low: "{f7c018c7}", high: "Q2DamageMax", target: true, full: Said(1) }),
    Piece::Fix(Fix::NoOnHit("Q", "damage")),
    Piece::Fix(Fix::NoOnHit("Q", "Q2DamageMax")),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Of("W", "JumpDistance")), blink: false }),
    Piece::Fix(Fix::Renewed("W", Takedown)),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "SelfKnockBackDistance")), blink: false }),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Of("R", "JumpMaxDistance")), blink: false }),
    // The second slow is for who crosses the edge.
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::AddSlow { at: "R", percent: "ExitSlowPercent*-100", seconds: Of("R", "StunDuration") }),
    Piece::Fix(Fix::Conditional("R", Slow)),
    Piece::Fix(Fix::AddSlow { at: "R", percent: "SlowPercent*-100", seconds: Said(2) }),
    Piece::Fix(Fix::NoCast(&["W"])),
    Piece::Fix(Fix::ControlNeeds("R", Slow, Spot)),
];
