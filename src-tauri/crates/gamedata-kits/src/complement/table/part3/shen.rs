use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::Circumstance::Combo;
use gamedata::kit::StateKind::Dodge;
use gamedata::kit::Trigger::{AnyCast, Cast, Hit};
use gamedata::kit::When::{Always, IfCondition};
use gamedata::kit::{Slot::{E, Q}, Whom};

use super::super::super::piece::{restore, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown { counted: &[AnyCast], cooldown: Of("P", "ShieldCooldown"), hits: &[Take("P", "ShieldValue")] },
    // The blade through a champion makes the three attacks stronger; the flat part stays.
    Piece::Fix(Fix::Single("Q", "BaseFlatDamage")),
    Piece::Fix(Fix::Count("Q", "BaseFlatDamage", Of("Q", "NumEnhancedAttacks"))),
    Piece::Fix(Fix::NextAttack("Q", "EmpPercentHealth")),
    // With the blade called through a champion the three attacks are the strong ones, and quicker for as
    // long as they take.
    Piece::Fix(Fix::When("Q", "EmpPercentHealth", Always)),
    Piece::Fix(Fix::HitNeeds("Q", "EmpPercentHealth", Combo)),
    Piece::Fix(Fix::When("Q", "BasePercentHealth", IfCondition)),
    Piece::Fix(Fix::HitLacks("Q", "BasePercentHealth", Combo)),
    Piece::Fix(Fix::Count("Q", "EmpPercentHealth", Of("Q", "NumEnhancedAttacks"))),
    Piece::Fix(Fix::DropBoost("Q", AttackSpeed)),
    Piece::Fix(Fix::Boost(Gain { at: "Q", stat: AttackSpeed, value: "SteroidAS", less: None }, Some(Said(3)))),
    Piece::Fix(Fix::BoostNeeds("Q", AttackSpeed, Combo)),
    Piece::Fix(Fix::Empowers("Q", Of("Q", "NumEnhancedAttacks"), Some(Of("Q", "AttackBuffDuration")))),
    // Attacks on whoever stands in the zone, himself included, do nothing.
    Piece::Fix(Fix::StateFor("W", Dodge, Of("W", "ZoneDuration"))),
    Piece::Fix(Fix::CastTime("R", Of("R", "ChannelDuration"))),
    // It stands from the start of the channel, and is stronger on whoever has lost more.
    Piece::Fix(Fix::GrowsTo {
        at: "R",
        low: "Shield",
        high: "MaxShield",
        target: false,
        full: Num::Rest("R", "MaxShieldThreshold"),
    }),
    Piece::Fix(Fix::Over("R", "Shield", Of("R", "ChannelDuration"))),
    Piece::Goes(Goes::State("W", Dodge, Whom::Team)),
    // Hurting with the blade or with the dash gives energy back.
    Piece::Restores(restore(E, &[Cast(Q)], "energyrefund")),
    // Once a use, however many the dash goes through.
    Piece::Restores(restore(E, &[Hit(E)], "energyrefund")),
];
