use gamedata::kit::BoostStat::{AttackRange, CritChance, MoveSpeed};
use gamedata::kit::ControlKind::Root;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Range and critical chance come once every twenty souls, not with each.
    Piece::Fix(Fix::Per("P", AttackRange, Of("P", "StacksForBonus"))),
    Piece::Fix(Fix::Per("P", CritChance, Of("P", "StacksForBonus"))),
    // A champion gives one each few seconds at most: next to those of the match, nothing.
    Piece::Counter {
        name: "SennaSouls",
        stacks: Some("{e88568f8}"),
        per: &[],
        max: None,
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::CritRule {
        chance: None,
        damage: Some(Of("P", "CritDamageMod")),
        excess_to_attack_damage: None,
        excess_to_life_steal: Some(Of("P", "CritToLifestealConversionPercent")),
    },
    Piece::Fix(Fix::PerAttack("P", "BonusOnHitDamage")),
    // One hit marks, the next takes the mist; then the same champion is left alone for a while.
    Piece::Rhythm {
        counted: &[Attack, Hit(Q), Hit(W), Hit(R)],
        per_attack: None,
        every: Said(2),
        wait: Some(("P", "DebuffDuration")),
        hits: &[Take("P", "BonusCurentHealthDamage")],
        controls: &[],
        gains: &[],
        lasts: None,
    },
    // As long as most of an attack, which the records leave to the script.
    Piece::Fix(Fix::CastTime("Q", Hundredths(40))),
    Piece::Fix(Fix::DropState("W", Invisible)),
    Piece::Fix(Fix::StateFor("E", Invisible, Of("E", "BuffDuration"))),
    Piece::Goes(Goes::State("E", Invisible, Whom::Team)),
    Piece::Goes(Goes::Boost("E", MoveSpeed, Whom::Team)),
    // The mist grabs a while after it hit.
    Piece::Later { slot: W, seconds: Of("W", "DelayTime"), within: None, hits: &[], controls: &[("W", Root)] },
    // It is aimed at one, and reaches whoever is on the way.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Line)),
];
