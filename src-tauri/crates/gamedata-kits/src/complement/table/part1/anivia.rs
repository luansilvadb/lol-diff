use gamedata::kit::ControlKind::Slow;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The resistances are the egg's.
    Piece::Fix(Fix::Explained("P", "boost")),
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Rebirth { cooldown: ("P", "Cooldown"), seconds: Said(6) },
    Piece::Fix(Fix::StrengthByUltimate("Q", Slow, "SlowAmount")),
    // Doubled on whom the wave or the storm has chilled, as they come first.
    Piece::Fix(Fix::When("E", "TotalDamage", IfCondition)),
    Piece::Fix(Fix::When("E", "EmpoweredDamage", Always)),
    // The storm is whole after a second and a half: that is what a fight sees.
    Piece::Fix(Fix::When("R", "EmpoweredDamagePerSecondTooltipOnly", Always)),
    Piece::Fix(Fix::When("R", "TotalDamagePerSecond", IfCondition)),
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "ChillDuration"))),
    Piece::Fix(Fix::Strength("R", Slow, "SlowPercentEmpoweredTT")),
    Piece::Fix(Fix::CastTime("R", Said(0))),
];
