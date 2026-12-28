use gamedata::kit::BoostStat::AttackDamage;
use gamedata::kit::ControlKind::Pull;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Trigger::{Hit, Takedown};
use gamedata::kit::{Stat, Target};

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Restore};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::HealthBecomes { at: "P", to: AttackDamage, per: Num::Of("P", "HPPerBAD") }),
    // Where the tooltip writes one hit once for each way of casting, only one way happens.
    Piece::Fix(Fix::Single("Q", "TotalDamage")),
    // Held for as long as it takes to reach the farthest: thrown, it pulls whoever it hits.
    Piece::Fix(Fix::Certain("Q", Pull)),
    Piece::Fix(Fix::AimedAs("Q", "PykeQRange")),
    Piece::Fix(Fix::CastTime("Q", Num::Of("Q", "ChargeTimeToGetMaxRange"))),
    Piece::Fix(Fix::DefaultCast(&["R"])),
    Piece::ExecuteUnder { slot: R, at: "R", health: "RDamage" },
    Piece::Fix(Fix::Renewed("R", Takedown)),
    // The phantom comes back only then.
    Piece::Fix(Fix::LandsAfter("E", Num::Of("E", "StunDelay"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // The grey health comes back while nobody sees him: what he keeps of the damage taken is little from one
    // enemy and four times as much from several, so halfway between the two.
    Piece::Fix(Fix::AddShareOf {
        at: "W",
        kind: Heal,
        value: "spell.PykePassive:OneEnemy*50+spell.PykePassive:AdditionalBonus*50",
        of: Stat::MissingHealth,
        target: false,
    }),
    // How wide the cross is is in no file.
    Piece::Goes(Goes::Width("R", Num::Of("R", "125"))),
    // A share of the cost back on a champion it hurts.
    Piece::Restores(Restore {
        amount: None,
        of_cost: Some((Q, Num::Of("Q", "ManaRefund"))),
        ..restore(Q, &[Hit(Q)], "")
    }),
];
