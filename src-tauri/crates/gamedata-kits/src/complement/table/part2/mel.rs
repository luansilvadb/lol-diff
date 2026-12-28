use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::Root;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::P;
use gamedata::kit::StateKind::Block;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "PassiveBonusMissileDamage", Of("P", "PassiveBonusMissiles"))),
    Piece::AfterCast { seconds: Some(Of("P", "BonusAttackDuration")), hits: &[Take("P", "PassiveBonusMissileDamage")] },
    // Overwhelm kills whoever has less left than it stores: here, what one whole Q has stored. It
    // grows with R; the bolts grow with Q's rank, 6 to 10 (MelQ's Count), which a figure of R's
    // ranks cannot follow, so 8, halfway, stands for them.
    Piece::ExecuteUnder { slot: P, at: "R", health: "PassiveFlatDamage+8*PassiveStackDamage" },
    Piece::Fix(Fix::Drop("R", "PassiveFlatDamage")),
    // The nova destroys the projectiles that touch it, and shields and hurries her and the allies in
    // it. Only when it destroyed one does it hurt anybody: one blow for whoever threw it.
    Piece::Fix(Fix::StateFor("W", Block, Of("W", "Duration"))),
    Piece::Fix(Fix::When("W", "SubsequentDamage", IfCondition)),
    Piece::Fix(Fix::When("W", "InitialDamage", IfCondition)),
    // The orb goes on after it roots: a second in its light.
    Piece::Fix(Fix::Over("E", "AreaDamagePerSecond", Said(1))),
    // The reading took the flat part with one stack; a whole Q leaves as many as it has bolts.
    Piece::Fix(Fix::Drop("R", "UltFlatDamage")),
    Piece::Fix(Fix::Add("R", Magic, "UltFlatDamage", Always)),
    Piece::Fix(Fix::Add("R", Magic, "UltStackDamage", Always)),
    Piece::Fix(Fix::Times("R", "UltStackDamage", "spell.MelQ:Count")),
    Piece::Fix(Fix::LandsAfter("R", Of("R", "DisintegrateDelay"))),
    Piece::Fix(Fix::ControlNeeds("E", Root, Far)),
];
