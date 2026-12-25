use gamedata::kit::HitKind::{Magic, Physical};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Piece};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Add("ApheliosSeverumQ", Physical, "TotalDamage", Always)),
    Piece::Fix(Fix::Add("ApheliosGravitumQ", Magic, "Damage", Always)),
    Piece::Fix(Fix::Add("ApheliosInfernumQ", Physical, "QWaveDamage", Always)),
    // The sentry's own shot; the other numbers of this key are the chakrams' bonus.
    Piece::Fix(Fix::Add("ApheliosCrescendumQ", Physical, "TurretDamage", Always)),
    // Bonuses of the Calibrum marks.
    Piece::Fix(Fix::When("R", "CalibrumRMarkBonusDamage", IfCondition)),
    Piece::Fix(Fix::When("ApheliosE", "BonusDamagePerMark", IfCondition)),
    Piece::Fix(Fix::Cooldown("ApheliosCalibrumQ", "CalibrumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosSeverumQ", "SeverumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosGravitumQ", "GravitumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosInfernumQ", "InfernumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosCrescendumQ", "CrescendumQCD")),
];
