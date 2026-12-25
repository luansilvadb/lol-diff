use gamedata::kit::BoostStat::{AttackDamage, AttackRange, AttackSpeed, Lethality, MoveSpeed};
use gamedata::kit::ControlKind::{Root, Slow};
use gamedata::kit::HitKind::{Magic, Physical};
use gamedata::kit::Slot::Q;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Points go into stats, not ranks, and each stat takes six.
    Piece::Fix(Fix::Points("Q", 6)),
    Piece::Fix(Fix::Points("W", 6)),
    Piece::Fix(Fix::Points("E", 6)),
    Piece::Fix(Fix::PerPoint { to: "Q", gain: Gain { at: "P", stat: AttackDamage, value: "ADPerRank", less: None } }),
    Piece::Fix(Fix::PerPoint {
        to: "W",
        gain: Gain { at: "P", stat: AttackSpeed, value: "ASPerRank*100", less: None },
    }),
    Piece::Fix(Fix::PerPoint { to: "E", gain: Gain { at: "P", stat: Lethality, value: "APPerRank", less: None } }),
    // Each Q ends in attacks of the other weapon, at 100% of attack damage.
    Piece::Fix(Fix::Add("ApheliosCalibrumQ", Physical, "BonusDamagePerMark", Always)),
    Piece::Fix(Fix::PlusAttack("ApheliosCalibrumQ", "BonusDamagePerMark")),
    Piece::Fix(Fix::OnHit("ApheliosCalibrumQ", "BonusDamagePerMark")),
    Piece::Fix(Fix::Add("ApheliosInfernumQ", Physical, "QWaveDamage", Always)),
    Piece::Fix(Fix::Add("ApheliosInfernumQ", Physical, "spell.ApheliosSeverumQ:AttackDamage", Always)),
    Piece::Fix(Fix::OnHit("ApheliosInfernumQ", "AttackDamage")),
    Piece::Fix(Fix::Crit("ApheliosInfernumQ", "AttackDamage")),
    Piece::Fix(Fix::Add("ApheliosSeverumQ", Physical, "TotalDamage", Always)),
    Piece::Fix(Fix::Crit("ApheliosSeverumQ", "TotalDamage")),
    Piece::Fix(Fix::OnHit("ApheliosSeverumQ", "TotalDamage")),
    Piece::OnHitShare {
        slot: Q,
        take: Take("ApheliosSeverumQ", "TotalDamage"),
        share: Num::Percent("ApheliosSeverumQ", "OnHitDamageReduction"),
        times: Some(("ApheliosSeverumQ", "NumAttacks")),
    },
    Piece::Fix(Fix::Boost(
        Gain { at: "ApheliosSeverumQ", stat: MoveSpeed, value: "Haste", less: None },
        Some(Of("ApheliosSeverumQ", "Duration")),
    )),
    Piece::Fix(Fix::Add("ApheliosGravitumQ", Magic, "Damage", Always)),
    Piece::Fix(Fix::AddControl("ApheliosGravitumQ", Root, Of("ApheliosGravitumQ", "RootDuration"))),
    // The sentry's own shot; the other numbers of this key are the chakrams' bonus.
    Piece::Fix(Fix::Add("ApheliosCrescendumQ", Physical, "TurretDamage", Always)),
    Piece::Fix(Fix::Crit("ApheliosCrescendumQ", "TurretDamage")),
    Piece::Fix(Fix::AtAttackSpeed(
        "ApheliosCrescendumQ",
        "TurretDamage",
        Of("ApheliosCrescendumQ", "TurretDurationActive"),
    )),
    // Their tooltips are the client's; what they say is above.
    Piece::Fix(Fix::Explained("Q", "tooltip")),
    Piece::Fix(Fix::Explained("E", "tooltip")),
    Piece::Fix(Fix::Explained("ApheliosSeverumQ", "tooltip")),
    Piece::Fix(Fix::Explained("ApheliosGravitumQ", "tooltip")),
    Piece::Fix(Fix::Explained("ApheliosInfernumQ", "tooltip")),
    Piece::Fix(Fix::Explained("ApheliosCrescendumQ", "tooltip")),
    // What the attacks of each weapon add. Crescendum's grow with the chakrams he holds.
    Piece::Fix(Fix::DropBoost("ApheliosE", AttackRange)),
    Piece::Fix(Fix::Explained("ApheliosE", "boost AttackRange")),
    Piece::InForm {
        form: Some("CalibrumQ"),
        hits: &[],
        controls: &[],
        gains: &[Gain { at: "ApheliosCalibrumQ", stat: AttackRange, value: "BonusRange", less: None }],
    },
    Piece::Fix(Fix::AddSlow {
        at: "P",
        percent: "spell.ApheliosGravitumQ:SlowAmountInitial",
        seconds: Of("ApheliosGravitumQ", "SlowDuration"),
    }),
    Piece::InForm { form: Some("GravitumQ"), hits: &[], controls: &[("P", Slow)], gains: &[] },
    Piece::Fix(Fix::Add("P", Physical, "spell.ApheliosInfernumQ:AttackDamage", Always)),
    Piece::Fix(Fix::ReplacesAttack("P", "AttackDamage")),
    Piece::Fix(Fix::Crit("P", "AttackDamage")),
    Piece::InForm { form: Some("InfernumQ"), hits: &[Take("P", "AttackDamage")], controls: &[], gains: &[] },
    // The blast, then an attack of the weapon in hand on everyone it caught.
    Piece::Fix(Fix::PlusAttack("R", "MaxDamage")),
    Piece::Fix(Fix::When("R", "CalibrumRMarkBonusDamage", IfCondition)),
    Piece::Fix(Fix::Add("R", Physical, "InfernumRBonusDamage", IfCondition)),
    Piece::Fix(Fix::When("ApheliosE", "BonusDamagePerMark", IfCondition)),
    Piece::Fix(Fix::Cooldown("ApheliosCalibrumQ", "CalibrumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosSeverumQ", "SeverumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosGravitumQ", "GravitumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosInfernumQ", "InfernumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosCrescendumQ", "CrescendumQCD")),
];
