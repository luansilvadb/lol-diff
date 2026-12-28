use gamedata::kit::ControlKind::{KnockUp, Pull, Slow};
use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::AbilityHit;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece};

pub const PIECES: &[Piece] = &[
    // The bursts of the breath, said again under the passive.
    Piece::Fix(Fix::Drop("P", "QPassiveScaling")),
    // One burst for each full second on the same enemy.
    Piece::Fix(Fix::When("Q", "BurstDamage", Always)),
    Piece::Fix(Fix::Alike("Q", "DamagePerSecond", "BurstDamage")),
    Piece::Fix(Fix::When("Q", "BurstBonusTrueDamageToChamps", Always)),
    Piece::Fix(Fix::Alike("Q", "DamagePerSecond", "BurstBonusTrueDamageToChamps")),
    Piece::Fix(Fix::Endless("Q", "MaxChannelDuration")),
    // The record's cast range (1500): how far he flies before any stardust.
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Num::Reach("W")), blink: false }),
    // The hole drags, it does not stop anyone from acting.
    Piece::Fix(Fix::DropControl("E", Pull)),
    Piece::ExecuteUnder { slot: E, at: "P", health: "ExecuteHealthThreshold" },
    // The falling star is the upgrade of the stardust: it throws up instead of stunning.
    Piece::Fix(Fix::When("R", "R2Damage", IfCondition)),
    Piece::Fix(Fix::When("R", "ShockwaveDamage", IfCondition)),
    Piece::Fix(Fix::Conditional("R", KnockUp)),
    Piece::Fix(Fix::Conditional("R", Slow)),
    Piece::Fix(Fix::CastTime("Q", Num::Of("Q", "MaxChannelDuration"))),
    Piece::Counter {
        name: "Stardust",
        stacks: Some("{c9372c6b}"),
        per: &[AbilityHit],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    // The star falls from above, however far.
    Piece::Fix(Fix::Flight("R", "AurelionSolRMissile")),
];
