use gamedata::kit::BoostStat::{Damage, MoveSpeed};
use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::StateKind::{SlowImmune, Untargetable};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

const ASSASSIN: &str = "ShadowAssassin";
const SLAYER: &str = "Rhaast";

// The base sheet is Kayn before he chooses; the keys a form changes come once more under its name.
pub const PIECES: &[Piece] = &[
    // The key is for walking into walls, which is when it heals.
    Piece::Fix(Fix::When("E", "TotalHealing", Always)),
    Piece::Fix(Fix::NoCast(&["Q", "R"])),
    Piece::Fix(Fix::StateFor("R", Untargetable, Of("R", "InfestDuration"))),
    Piece::Fix(Fix::Explained("R", "Heal HealValue")),
    Piece::Fix(Fix::Explained("R", "healing")),
    // Never longer than that with a champion near.
    Piece::Fix(Fix::DropBoost("E", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: MoveSpeed, value: "MS", less: None },
        Some(Of("E", "MaxInCombatTime")),
    )),
    Piece::Fix(Fix::Variant("P", SLAYER)),
    Piece::Fix(Fix::Variant("Q", SLAYER)),
    Piece::Fix(Fix::Variant("W", SLAYER)),
    Piece::Fix(Fix::Variant("R", SLAYER)),
    Piece::Fix(Fix::Variant("P", ASSASSIN)),
    Piece::Fix(Fix::Variant("W", ASSASSIN)),
    Piece::Fix(Fix::Variant("E", ASSASSIN)),
    Piece::Fix(Fix::Variant("R", ASSASSIN)),
    // What each form has does not belong to the base.
    Piece::Fix(Fix::Drop("P", "KaynAssBonusDamage")),
    Piece::Fix(Fix::Drop("Q", "DarkinFlatDamage")),
    Piece::Fix(Fix::DropControl("W", KnockUp)),
    Piece::Fix(Fix::Drop("R", "SlayerDamage")),
    // Rhaast: health for what he deals, shares of the target's health instead of flat damage.
    Piece::Fix(Fix::Drop("Rhaast/P", "KaynAssBonusDamage")),
    Piece::Fix(Fix::AddShareOfDealt("Rhaast/P", Heal, "KaynSlayerHealing*0.01")),
    Piece::Fix(Fix::Drop("Rhaast/Q", "TotalDamage")),
    Piece::Fix(Fix::When("Rhaast/Q", "DarkinFlatDamage", Always)),
    Piece::Fix(Fix::Count("Rhaast/Q", "DarkinFlatDamage", Said(2))),
    Piece::Fix(Fix::Certain("Rhaast/W", KnockUp)),
    Piece::Fix(Fix::Drop("Rhaast/R", "Damage")),
    Piece::Fix(Fix::When("Rhaast/R", "SlayerDamage", Always)),
    Piece::Fix(Fix::AddPartOf {
        at: "Rhaast/R",
        of: Take("Rhaast/R", "SlayerDamage"),
        share: Some("SlayerHealPercent"),
        count: Said(1),
        kind: Some(Heal),
    }),
    // The assassin: more of everything he deals as a fight starts, a longer and freer scythe.
    Piece::Fix(Fix::Drop("ShadowAssassin/P", "KaynAssBonusDamage")),
    Piece::Fix(Fix::Boost(
        Gain { at: "ShadowAssassin/P", stat: Damage, value: "KaynAssBonusDamage*0.01", less: None },
        Some(Of("P", "PAmpDurationAss")),
    )),
    Piece::Fix(Fix::DropControl("ShadowAssassin/W", KnockUp)),
    Piece::Fix(Fix::AimedAs("ShadowAssassin/W", "KaynAssW")),
    Piece::Fix(Fix::NoCast(&["ShadowAssassin/W"])),
    Piece::Fix(Fix::DropBoosts("ShadowAssassin/E")),
    Piece::Fix(Fix::Boost(
        Gain { at: "ShadowAssassin/E", stat: MoveSpeed, value: "AssMS", less: None },
        Some(Of("E", "MaxInCombatTime")),
    )),
    Piece::Fix(Fix::State("ShadowAssassin/E", SlowImmune, Some(Of("E", "MaxInCombatTime")))),
    Piece::Fix(Fix::CooldownByRank("ShadowAssassin/E", "AssassinCDReduction")),
    Piece::Fix(Fix::Drop("ShadowAssassin/R", "SlayerDamage")),
    Piece::Transform {
        slot: None,
        forms: &[ASSASSIN, SLAYER],
        seconds: None,
        boosts_of: None,
        gains: &[],
        attack_range: None,
    },
    // He is inside the target, and strikes when he comes out.
    Piece::Fix(Fix::CastTime("R", Of("R", "InfestDuration"))),
    Piece::Fix(Fix::Over("R", "Damage", Of("R", "InfestDuration"))),
    Piece::Fix(Fix::CastTime("Rhaast/R", Of("R", "InfestDuration"))),
    Piece::Fix(Fix::Over("Rhaast/R", "SlayerDamage", Of("R", "InfestDuration"))),
    Piece::Fix(Fix::Over("Rhaast/R", "SlayerHealPercent", Of("R", "InfestDuration"))),
    Piece::Fix(Fix::CastTime("ShadowAssassin/R", Of("R", "InfestDuration"))),
    Piece::Fix(Fix::Over("ShadowAssassin/R", "Damage", Of("R", "InfestDuration"))),
];
