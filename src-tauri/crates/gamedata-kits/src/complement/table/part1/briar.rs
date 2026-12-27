use gamedata::kit::BoostStat::{Armor, AttackSpeed, HealingReceived, LifeSteal, MagicResist, MoveSpeed};
use gamedata::kit::Circumstance::Wall;
use gamedata::kit::ControlKind::{Fear, Stun};
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::{LeapTo, Target};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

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
    Piece::Fix(Fix::CastTime("E", Num::Channel("E"))),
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
    // The hunt is a frenzy too, but one with that of the W: with it on for half of the hunt, half of
    // the attack speed is left to add.
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: AttackSpeed, value: "spell.BriarW:BerserkAS*50", less: None },
        Some(Of("R", "HuntDuration")),
    )),
    Piece::Fix(Fix::NoCast(&["Q"])),
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["W", "R"], Target::Single)),
    // Held to the end it goes all the way.
    Piece::Fix(Fix::Reaches("E", Of("E", "MaxMissileRange"))),
    // She flies to whom the gem hits; the fear is for the others.
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Reach("R")), blink: false }),
    Piece::Goes(Goes::Leap("R", LeapTo::Enemy)),
    // The landing hurts whoever is near the prey, and scares them off.
    Piece::Fix(Fix::AddControl("R", Fear, Of("R", "FearDuration"))),
    Piece::Fix(Fix::Conditional("R", Fear)),
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("R", "Damage")],
        only: &[],
        controls: &[("R", Fear)],
    },
    Piece::Fix(Fix::HitNeeds("E", "WallHitDamage", Wall)),
    Piece::Fix(Fix::ControlNeeds("E", Stun, Wall)),
];
