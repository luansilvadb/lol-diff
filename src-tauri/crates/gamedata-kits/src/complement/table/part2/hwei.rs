use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::{Pull, Root, Slow};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{restore, Fix, Gain, Goes, Num, Piece, Restore, Take};

use Num::{Of, Said};

// Each key opens three spells and one is cast: the first of Q and E, the lights of W.
pub const PIECES: &[Piece] = &[
    Piece::Mark {
        applied: &[Hit(Q), Hit(E), Hit(R)],
        spent: &[Hit(Q), Hit(E), Hit(R)],
        seconds: Some(Of("P", "Duration")),
        hits: &[Take("P", "TotalDamage")],
    },
    Piece::Fix(Fix::AimedAs("Q", "HweiQQ")),
    Piece::Fix(Fix::When("Q", "Tooltip_QWDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QWBonusDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QEDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "Tooltip_QEDamagePerSecond", IfCondition)),
    Piece::Fix(Fix::Conditional("Q", Slow)),
    // The lights go with his next three attacks.
    Piece::Fix(Fix::NextAttack("W", "Tooltip_WEOnHitDamage")),
    Piece::Fix(Fix::Empowers("W", Said(3), Some(Of("HweiWE", "Duration")))),
    Piece::Fix(Fix::When("W", "Tooltip_WWShieldAmount", IfCondition)),
    // The current lasts as long as its own area, not as the lights of another spell.
    Piece::Fix(Fix::DropBoost("W", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "Tooltip_WQMoveSpeed", less: None },
        Some(Of("W", "Tooltip_WQAreaDuration")),
    )),
    Piece::Fix(Fix::ConditionalBoost("W", MoveSpeed)),
    Piece::Fix(Fix::AimedAs("E", "HweiEQ")),
    Piece::Fix(Fix::Drop("E", "Tooltip_EWDamage")),
    Piece::Fix(Fix::Drop("E", "Tooltip_EEDamage")),
    Piece::Fix(Fix::Conditional("E", Root)),
    Piece::Fix(Fix::DropControl("E", Pull)),
    Piece::Fix(Fix::DropControl("E", Slow)),
    Piece::Fix(Fix::Every("R", "DamageOverTime", Said(1), Some(Of("R", "Duration")))),
    // One more stack each quarter of a second, up to twelve: about six of them on average.
    Piece::Fix(Fix::Strength("R", Slow, "SlowPercentPerStack*6")),
    Piece::Fix(Fix::Explained("R", "control Slow")),
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "Duration"))),
    Piece::Fix(Fix::NoCast(&["W"])),
    // The face goes along a line to the first it meets, as wide as the bolt of the Q; what was read is
    // the radius of another of the three.
    Piece::Goes(Goes::Width("E", Num::Width("Q"))),
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // What stuck to the target goes off at the end.
    Piece::Later { slot: R, seconds: Of("R", "Duration"), within: None, hits: &[Take("R", "Damage")], controls: &[] },
    // Each of the three attacks with the lights.
    Piece::Restores(Restore { woven: true, ..restore(W, &[Cast(W)], "Tooltip_WEOnHitManaRestore*3") }),
];
