use gamedata::kit::BoostStat::AbilityHaste;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Said;

// The three spheres that orbit her are always there; the others depend on what is on the field.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Single("E", "TotalDamage")),
    Piece::Fix(Fix::Count("R", "DamageCalc", Said(3))),
    // The haste is the Dark Sphere's, not the champion's.
    Piece::Fix(Fix::DropBoost("R", AbilityHaste)),
];
