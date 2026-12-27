use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::Q;
use gamedata::kit::StateKind::Undying;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Her attack hurts more only when the target is not marked; an ally spends the mark.
    Piece::Fix(Fix::When("P", "PercentAmpCalc", IfCondition)),
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "PassiveDuration"),
        hits: &[Take("P", "PercentAmpCalcSelf")],
    },
    // Only whoever the target is thrown into.
    Piece::Fix(Fix::Conditional("Q", Stun)),
    // The death comes three seconds later, unless a takedown stops it.
    Piece::Fix(Fix::State("W", Undying, Some(Said(3)))),
    // The berserk enemy is the one that attacks faster.
    Piece::Fix(Fix::DropBoost("R", AttackSpeed)),
    // Only if the ally takes someone down with it.
    Piece::Fix(Fix::When("W", "TriumphPercent", IfCondition)),
    Piece::Goes(Goes::State("W", Undying, Whom::AllyOrSelf)),
    Piece::Goes(Goes::Boost("W", MoveSpeed, Whom::AllyOrSelf)),
    Piece::Goes(Goes::Boost("W", AttackSpeed, Whom::AllyOrSelf)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // Whoever the target is thrown into.
    Piece::Spreads {
        on: &[Hit(Q)],
        every: Said(1),
        cooldown: None,
        over: Target::Line,
        from: None,
        also: &[Take("Q", "TotalDamage")],
        only: &[],
        controls: &[("Q", Stun)],
    },
];
