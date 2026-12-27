use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Circumstance::Another;
use gamedata::kit::ControlKind::Root;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said, Width};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::When("Q", "SecondDamage", Always)),
    Piece::Rhythm {
        counted: &[Attack],
        per_attack: None,
        every: Said(3),
        wait: None,
        hits: &[Take("W", "PassiveBonusDamageCalc")],
        controls: &[],
        gains: &[Gain { at: "W", stat: MoveSpeed, value: "PassiveHaste", less: None }],
        lasts: Some(Of("W", "PassiveHasteDuration")),
    },
    // The cast's speed only: the passive's comes with the third attack.
    Piece::Fix(Fix::DropBoost("W", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "Haste", less: None },
        Some(Of("W", "HasteDuration")),
    )),
    // One root, longer once the tangle has gone through an enemy.
    Piece::Fix(Fix::DropControl("E", Root)),
    Piece::Fix(Fix::AddControl("E", Root, Of("E", "MinRootDuration"))),
    Piece::Fix(Fix::LastsBy("E", Root, "MinRootDuration")),
    Piece::Fix(Fix::UpTo("E", Root, Of("E", "MaxRootDuration"))),
    Piece::Fix(Fix::DropDash("R")),
    Piece::Fix(Fix::CastTime("R", Of("R", "DelayUntilExplosion"))),
    // She pops up only then, and falls after that.
    Piece::Fix(Fix::LandsAfter("R", Of("R", "DelayUntilReveal"))),
    // The seed blooms twice more where it fell, on whoever is still there.
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "RepeatDelay"),
        within: Some(Width("Q")),
        hits: &[Take("Q", "SecondDamage")],
        controls: &[],
    },
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "RepeatDelay*2"),
        within: Some(Width("Q")),
        hits: &[Take("Q", "SecondDamage")],
        controls: &[],
    },
    Piece::Fix(Fix::ControlNeeds("E", Root, Another)),
];
