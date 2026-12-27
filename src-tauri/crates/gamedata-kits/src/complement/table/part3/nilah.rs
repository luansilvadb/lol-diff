use gamedata::kit::BoostStat::{AttackRange, MagicReduction};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::StateKind::Dodge;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{passes_on, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // An ally's healing and shields only: nothing of her own.
    Piece::Fix(Fix::Explained("P", "Shield")),
    Piece::Fix(Fix::Explained("P", "healing")),
    Piece::Fix(Fix::Explained("P", "shield")),
    Piece::Fix(Fix::Drop("Q", "CritLifesteal")),
    Piece::Drain { slot: None, seconds: None, on: &[Attack, Hit(Q)], share: ("Q", "CritLifesteal") },
    Piece::Fix(Fix::Explained("Q", "shield")),
    Piece::Fix(Fix::Boost(
        Gain { at: "Q", stat: AttackRange, value: "RangeIncrease", less: None },
        Some(Of("Q", "BuffDuration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MagicReduction, value: "MagicDamageReduction*100", less: None },
        Some(Of("W", "BaseDuration")),
    )),
    // She whirls for a second, which the tooltip writes in words, without attacking.
    Piece::Fix(Fix::CastTime("R", Said(1))),
    // The burst comes at the end, all at once.
    Piece::Fix(Fix::Instantly("R", "DamageCalc")),
    Piece::Drain {
        slot: Some(R),
        seconds: None,
        on: &[Hit(R)],
        share: ("R", "ChampHealingPercent+spell.NilahQ:CritLifesteal"),
    },
    Piece::Fix(Fix::Explained("R", "Heal")),
    Piece::Fix(Fix::Explained("R", "healing")),
    Piece::Fix(Fix::Explained("R", "shield")),
    Piece::Fix(Fix::AddSlow { at: "R", percent: "Microslow*-100", seconds: Said(1) }),
    // Allies have to walk into her for a share of it.
    Piece::Goes(Goes::State("W", Dodge, Whom::Caster)),
    // It is aimed at one, and reaches whoever is on the way.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Line)),
    // Meanwhile her attacks, whole, land on everyone in a cone.
    Piece::Fix(Fix::AddShareOfAttack("Q", Physical, "100")),
    passes_on(&[Hit(Q)], Target::Cone, &[Take("Q", "100")]),
];
