use gamedata::kit::Circumstance::Unseen;
use gamedata::kit::ControlKind::Charm;
use gamedata::kit::Target;
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::super::piece::{Fix, Num, Piece};

use Num::Hundredths;

pub const PIECES: &[Piece] = &[
    // The shade heals only out of a fight.
    Piece::Fix(Fix::When("P", "HealPerSecondTOOLTIP", IfCondition)),
    Piece::Fix(Fix::Drop("P", "HealingThresholdTOOLTIP")),
    // The first spike and the three casts that follow; the three empowered hits are read.
    Piece::Fix(Fix::Ramped { at: "Q", value: "MissileDamage", step: None, more: 2 }),
    // The longer charm and the damage are for monsters.
    Piece::Fix(Fix::DropControl("W", Charm)),
    Piece::Fix(Fix::AddControl("W", Charm, Num::Of("W", "CharmDuration"))),
    Piece::Fix(Fix::LastsBy("W", Charm, "CharmDuration")),
    Piece::Fix(Fix::Explained("W", "damage")),
    // The tooltip writes the line in words.
    Piece::Fix(Fix::Below("R", "CritDamage", Hundredths(30))),
    // Only out of the shade.
    Piece::Fix(Fix::DropDash("E")),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // The mark holds nobody until this long after it is put, in no file.
    Piece::Fix(Fix::LandsAfter("W", Hundredths(250))),
    Piece::Fix(Fix::When("E", "EmpoweredDamage", AtBest)),
    Piece::Fix(Fix::HitNeeds("E", "EmpoweredDamage", Unseen)),
    // Neither the reach nor the way back is in the files (wiki): without them it reached across a fight.
    Piece::Fix(Fix::Reaches("R", Num::Of("R", "500"))),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Of("R", "700")), blink: true }),
];
