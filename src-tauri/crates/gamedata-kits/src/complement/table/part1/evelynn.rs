use gamedata::kit::ControlKind::Charm;
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

pub const PIECES: &[Piece] = &[
    // The shade heals and hides only out of a fight.
    Piece::Fix(Fix::When("P", "HealPerSecondTOOLTIP", IfCondition)),
    Piece::Fix(Fix::Drop("P", "HealingThresholdTOOLTIP")),
    Piece::Fix(Fix::DropState("P", Invisible)),
    // The first spike and the three casts that follow; the three empowered hits are read.
    Piece::Fix(Fix::Ramped { at: "Q", value: "MissileDamage", step: None, more: 2 }),
    // The longer charm and the damage are for monsters.
    Piece::Fix(Fix::DropControl("W", Charm)),
    Piece::Fix(Fix::AddControl("W", Charm, Num::Of("W", "CharmDuration"))),
    Piece::Fix(Fix::LastsBy("W", Charm, "CharmDuration")),
    Piece::Fix(Fix::Explained("W", "damage")),
    // Only out of the shade.
    Piece::Fix(Fix::DropDash("E")),
];
