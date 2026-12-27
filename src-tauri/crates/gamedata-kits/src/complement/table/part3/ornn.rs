use gamedata::kit::Circumstance::ChosenWall;
use gamedata::kit::ControlKind::{KnockUp, Slow};
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::StateKind::CcImmune;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::{BoostStat, Stat};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Convert {
        at: "P",
        to: BoostStat::Armor,
        from: Stat::Armor,
        bonus: true,
        share: Of("P", "BaseStatAmp"),
    }),
    Piece::Fix(Fix::Convert {
        at: "P",
        to: BoostStat::MagicResist,
        from: Stat::MagicResist,
        bonus: true,
        share: Of("P", "BaseStatAmp"),
    }),
    Piece::Fix(Fix::Bounded {
        at: "W",
        value: "MaxPercentHPPerTickTooltip",
        least: Some("TotalMinimumDamage"),
        most: None,
    }),
    Piece::Fix(Fix::State("W", CcImmune, Some(Of("W", "BreathDuration")))),
    // Brittle: the flames leave it, an attack or a control spends it.
    Piece::Mark {
        applied: &[Hit(W), Hit(R)],
        spent: &[Attack, Hit(E), Hit(R)],
        seconds: Some(Of("W", "BrittleDuration")),
        hits: &[Take("W", "BrittlePercentMaxHPCalc")],
    },
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "DashRange")), blink: false }),
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "RSlowDuration"))),
    // Both passes count: the second one is what knocks up.
    Piece::Fix(Fix::DropControl("R", KnockUp)),
    Piece::Fix(Fix::AddControl("R", KnockUp, Of("R", "RStunDuration"))),
    // The range is the elemental's.
    Piece::Fix(Fix::Dash { at: "R", distance: None, blink: false }),
    // He charges the elemental, not an enemy.
    Piece::Fix(Fix::DropDash("R")),
    // He walks on breathing fire, and does nothing else.
    Piece::Fix(Fix::CastTime("W", Of("W", "BreathDuration"))),
    Piece::Fix(Fix::Reaches("W", Of("W", "RectangleLength"))),
    // Against the pillar of his own Q, or a wall.
    Piece::Fix(Fix::ControlNeeds("E", KnockUp, ChosenWall)),
];
