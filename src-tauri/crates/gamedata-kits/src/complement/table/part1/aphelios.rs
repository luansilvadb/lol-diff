use gamedata::kit::BoostStat::{AttackDamage, AttackRange, AttackSpeed, Lethality, MoveSpeed};
use gamedata::kit::Circumstance::Among;
use gamedata::kit::ControlKind::{Root, Slow};
use gamedata::kit::HitKind::{Heal, Magic, Physical};
use gamedata::kit::Slot::Q;
use gamedata::kit::Target;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

// The weapons come round in turn and two are in hand, so a fight can fall on any pair. The key and
// the attacks are the average of the five: each weapon is on a fifth of the attacks, and with both
// keys used in one cooldown each Q is cast two times in five.
const fn a_share_of(of: Take) -> Piece {
    Piece::Fix(Fix::AddPartOf { at: "Q", of, share: None, count: Hundredths(40), kind: None })
}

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
    a_share_of(Take("ApheliosCalibrumQ", "SpellDamage")),
    a_share_of(Take("ApheliosCalibrumQ", "BonusDamagePerMark")),
    a_share_of(Take("ApheliosSeverumQ", "TotalDamage")),
    a_share_of(Take("ApheliosGravitumQ", "Damage")),
    a_share_of(Take("ApheliosInfernumQ", "QWaveDamage")),
    a_share_of(Take("ApheliosInfernumQ", "AttackDamage")),
    a_share_of(Take("ApheliosCrescendumQ", "TurretDamage")),
    // One attack in each of two of them, three to six in Severum: about one a cast.
    Piece::Fix(Fix::OnHit("Q", "AttackDamage")),
    // What an attack of each adds, a fifth of it: Infernum's 10%, and four chakrams of Crescendum,
    // each weaker than the last (3.45 times the first one in all).
    Piece::Fix(Fix::AddShareOfAttack(
        "P",
        Physical,
        "spell.ApheliosInfernumQ:InfernumDamageMultiplier*20+-20+spell.ApheliosCrescendumQ:MiniDamageRatioMax*69",
    )),
    Piece::Drain { slot: None, seconds: None, on: &[Attack], share: ("ApheliosSeverumQ", "HealAmount*0.2") },
    Piece::Fix(Fix::DropBoost("ApheliosE", AttackRange)),
    Piece::Fix(Fix::Explained("ApheliosE", "boost AttackRange")),
    Piece::Fix(Fix::Grant(Gain {
        at: "P",
        stat: AttackRange,
        value: "spell.ApheliosCalibrumQ:BonusRange*0.2",
        less: None,
    })),
    Piece::Fix(Fix::AddSlow {
        at: "P",
        percent: "spell.ApheliosGravitumQ:SlowAmountInitial",
        seconds: Of("ApheliosGravitumQ", "SlowDuration"),
    }),
    Piece::EveryNth { counted: &[Attack], every: Said(5), hits: &[], per_stack: &[], controls: &[("P", Slow)] },
    // The blast, then an attack of the weapon in hand on everyone it caught. It goes no farther than
    // the first champion it meets and explodes there, on all around.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Area)),
    Piece::Fix(Fix::PlusAttack("R", "MaxDamage")),
    // What each weapon adds to it: a fifth of each, whichever is in hand.
    Piece::Fix(Fix::When("R", "CalibrumRMarkBonusDamage", Always)),
    Piece::Fix(Fix::Scale("R", "CalibrumRMarkBonusDamage", Hundredths(20))),
    Piece::Fix(Fix::Add("R", Physical, "InfernumRBonusDamage", Always)),
    Piece::Fix(Fix::Scale("R", "InfernumRBonusDamage", Hundredths(20))),
    Piece::Fix(Fix::Add("R", Heal, "SeverumRHealBonus", Always)),
    Piece::Fix(Fix::Scale("R", "SeverumRHealBonus", Hundredths(20))),
    Piece::Fix(Fix::AddControl("R", Root, Of("R", "GravitumRRootDuration*0.2"))),
    // It grows by itself, so that all eighteen points go to the three stats.
    Piece::Fix(Fix::FollowsUltimate("R")),
    Piece::Fix(Fix::When("ApheliosE", "BonusDamagePerMark", IfCondition)),
    Piece::Fix(Fix::Cooldown("ApheliosCalibrumQ", "CalibrumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosSeverumQ", "SeverumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosGravitumQ", "GravitumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosInfernumQ", "InfernumQCD")),
    Piece::Fix(Fix::Cooldown("ApheliosCrescendumQ", "CrescendumQCD")),
    // One of the five weapons holds, of the two he has at a time.
    Piece::Fix(Fix::AddControl("Q", Root, Of("ApheliosGravitumQ", "RootDuration"))),
    Piece::Fix(Fix::ControlNeeds("Q", Root, Among { have: 2, of: 5 })),
];
