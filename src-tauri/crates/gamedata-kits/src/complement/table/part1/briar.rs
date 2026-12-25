use gamedata::kit::BoostStat::{Armor, HealingReceived, LifeSteal, MagicResist, MoveSpeed};
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Drop("P", "BleedMaxDamageOverDurationTooltip")),
    Piece::Fix(Fix::Over("P", "BleedDamageOverDurationTooltip", Of("P", "BleedDuration"))),
    Piece::Fix(Fix::AddShareOfDealt("P", Heal, "HealPercent")),
    Piece::Fix(Fix::Explained("P", "healing")),
    // The bite is an attack, already counted as one.
    Piece::Bleed {
        counted: &[Attack, Hit(Q), Hit(E), Hit(R)],
        max: Of("P", "MaxBleedStacks"),
        seconds: Of("P", "BleedDuration"),
        while_held: &[Take("P", "BleedDamageOverDurationTooltip"), Take("P", "HealPercent")],
        further: Of("P", "BleedPercentAdd"),
    },
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: HealingReceived, value: "TotalHealPerMissingHPPercentTooltip", less: None },
        None,
    )),
    Piece::Fix(Fix::BoostByMissingHealth("P", HealingReceived)),
    // The bite is the next attack, whole: its figure already holds the attack damage.
    Piece::Fix(Fix::ReplacesAttack("W", "TotalAttackBonusDamage")),
    // Held to the end, as it is in a fight: that is the second the tooltip heals over.
    Piece::Fix(Fix::CastTime("E", Said(1))),
    // From the landing until the prey dies.
    Piece::Fix(Fix::DropBoosts("R")),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: Armor, value: "TotalResists", less: None },
        Some(Of("R", "HuntDuration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: MagicResist, value: "TotalResists", less: None },
        Some(Of("R", "HuntDuration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: LifeSteal, value: "LifestealPercent*100", less: None },
        Some(Of("R", "HuntDuration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: MoveSpeed, value: "ExtraMoveSpeedPercent*100", less: None },
        Some(Of("R", "HuntDuration")),
    )),
    Piece::Fix(Fix::NoCast(&["Q"])),
];
