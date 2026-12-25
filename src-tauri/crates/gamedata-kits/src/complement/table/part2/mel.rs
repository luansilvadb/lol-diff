use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::P;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "PassiveBonusMissileDamage", Of("P", "PassiveBonusMissiles"))),
    Piece::AfterCast { seconds: Some(Of("P", "BonusAttackDuration")), hits: &[Take("P", "PassiveBonusMissileDamage")] },
    // Overwhelm kills whoever has less left than it stores: here, what one whole Q has stored.
    Piece::ExecuteUnder { slot: P, at: "R", health: "PassiveFlatDamage+spell.MelQ:Count*PassiveStackDamage" },
    Piece::Fix(Fix::Drop("R", "PassiveFlatDamage")),
    // Only against a projectile she throws back.
    Piece::Fix(Fix::When("W", "SubsequentDamage", IfCondition)),
    Piece::Fix(Fix::When("W", "InitialDamage", IfCondition)),
    // The orb goes on after it roots: a second in its light.
    Piece::Fix(Fix::Over("E", "AreaDamagePerSecond", Said(1))),
    // The reading took the flat part with one stack; a whole Q leaves as many as it has bolts.
    Piece::Fix(Fix::Drop("R", "UltFlatDamage")),
    Piece::Fix(Fix::Add("R", Magic, "UltFlatDamage", Always)),
    Piece::Fix(Fix::Add("R", Magic, "UltStackDamage", Always)),
    Piece::Fix(Fix::Times("R", "UltStackDamage", "spell.MelQ:Count")),
];
